//! Single-use STS sessions for the local terminal. No dispatch or MCP method.
//! Neither the session material nor the command line enters SQLite.
use crate::{
    access,
    dotenv::Values,
    provider::{self, Workspace},
    runtime::{self, Channel, Target},
    store::{Project, Store},
};
use anyhow::{anyhow, ensure, Context, Result};
use aws_config::{
    profile::ProfileFileCredentialsProvider, provider_config::ProviderConfig, Region,
};
use aws_credential_types::{provider::ProvideCredentials, Credentials};
use aws_sdk_sts::Client;
use std::time::{Duration, Instant, SystemTime};
use tokio::time::timeout;
use zeroize::Zeroizing;

const INVALID: &str = "A AWS não devolveu uma sessão temporária válida para a duração solicitada.";
const MISMATCH: &str = "A conta ou a identidade da sessão AWS não confere.";
const STALE: &str = "A revisão venceu ou mudou. Confira novamente antes de executar.";
const MAX_AGE: Duration = Duration::from_secs(300);

/// An immutable, one-shot review. There is intentionally no reusable grant.
pub struct Review {
    ws: Workspace,
    role: Option<String>,
    lifetime: Duration,
    project: Project,
    command: Vec<String>,
    target: Target,
    opened: Instant,
}

fn partition(region: &str) -> &'static str {
    if region.starts_with("us-gov-") {
        "aws-us-gov"
    } else {
        "aws"
    }
}

fn validate(ws: &Workspace, role: Option<&str>, minutes: Option<u16>) -> Result<Duration> {
    ensure!(!ws.local && !ws.demo, "Selecione um espaço AWS cadastrado.");
    provider::validate(&ws.profile, &ws.region)?;
    ensure!(
        ws.account.len() == 12 && ws.account.bytes().all(|x| x.is_ascii_digit()),
        MISMATCH
    );
    let mins = match role {
        Some(arn) => {
            let prefix = format!("arn:{}:iam::{}:role/", partition(&ws.region), ws.account);
            let path = arn.strip_prefix(&prefix).context(MISMATCH)?;
            ensure!(
                path.len() <= 576
                    && path.split('/').all(|part| !part.is_empty()
                        && !matches!(part, "." | "..")
                        && part
                            .bytes()
                            .all(|c| c.is_ascii_alphanumeric() || b"_+=,.@-".contains(&c)))
                    && path.rsplit('/').next().is_some_and(|name| name.len() <= 64),
                "ARN de função IAM inválido."
            );
            minutes.unwrap_or(15)
        }
        None => {
            ensure!(minutes.is_none(), "A duração exige uma função IAM.");
            60
        }
    };
    ensure!((15..=60).contains(&mins), "Escolha de 15 a 60 minutos.");
    Ok(Duration::from_secs(u64::from(mins) * 60))
}

/// The existing AWS workspace pins the profile, expected account and region.
/// No local project bindings or SSM values are read in this flow.
pub fn review(
    workspace: &str,
    role: Option<String>,
    minutes: Option<u16>,
    command: Vec<String>,
) -> Result<Review> {
    let ws = Store::open(&crate::data_dir()?)?.workspace(workspace)?;
    let lifetime = validate(&ws, role.as_deref(), minutes)?;
    let dir = std::env::current_dir()?;
    let project = Project {
        dir: runtime::directory(dir.to_str().context("Pasta inválida.")?, false)?,
        ..Default::default()
    };
    ensure!(
        command
            .first()
            .is_some_and(|arg| std::path::Path::new(arg).is_absolute()),
        "Use o caminho absoluto do executável."
    );
    let target = runtime::prepare(&project, &command, false)?.target;
    Ok(Review {
        ws,
        role,
        lifetime,
        project,
        command,
        target,
        opened: Instant::now(),
    })
}

impl Review {
    /// Never present shell-joined or terminal-interpreted arguments.
    pub fn description(&self) -> String {
        let mode = match &self.role {
            Some(role) => format!(
                "AssumeRole {role} por {} minutos",
                self.lifetime.as_secs() / 60
            ),
            None => "Sessão temporária existente, com até 60 minutos restantes".into(),
        };
        format!(
            "Perfil {} | Conta {} | Região {}\n{}\nPasta {:?}\nPrograma {:?}\nSHA-256 {}\nArgumentos {:?}",
            self.ws.profile, self.ws.account, self.ws.region, mode, self.project.dir,
            self.target.executable, self.target.digest, &self.command[1..]
        )
    }

    fn unchanged(&self, store: &Store) -> Result<()> {
        ensure!(
            self.opened.elapsed() < MAX_AGE && store.workspace(&self.ws.workspace)? == self.ws,
            STALE
        );
        Ok(())
    }

    /// The CLI asks for approval before calling this method. The password is
    /// checked here and dropped before any request for AWS credentials.
    pub async fn execute(
        self,
        mut prompt: impl FnMut(usize) -> Result<Zeroizing<String>>,
    ) -> Result<i32> {
        let file = access::password_file()?;
        for attempt in 1..=3 {
            ensure!(self.opened.elapsed() < MAX_AGE, STALE);
            let password = prompt(attempt)?;
            ensure!(!password.is_empty(), "Cancelado.");
            let auth = access::authenticate(&file, &password, false);
            drop(password);
            match auth {
                Ok(()) => break,
                Err(e) if e.is::<access::IncorrectPassword>() && attempt < 3 => {
                    tokio::time::sleep(Duration::from_secs(attempt as u64)).await;
                }
                Err(e) => return Err(e),
            }
        }
        let store = Store::open(&crate::data_dir()?)?;
        self.unchanged(&store)?;
        let result = self.launch(&store).await;
        // Avoid persisting arguments, role/session names or process output.
        store.record(
            &self.ws.workspace,
            "awsSession",
            &self.ws.region,
            result.as_ref().is_ok_and(|status| *status == 0),
        )?;
        result
    }

    async fn launch(&self, store: &Store) -> Result<i32> {
        let credentials = session(&self.ws, self.role.as_deref(), self.lifetime).await?;
        self.launch_verified(store, credentials).await
    }

    async fn launch_verified(&self, store: &Store, credentials: Credentials) -> Result<i32> {
        self.unchanged(store)?;
        let prepared = runtime::prepare(&self.project, &self.command, false)?;
        ensure!(prepared.target == self.target, STALE);
        self.unchanged(store)?;
        let ttl = remaining(&credentials, self.lifetime, SystemTime::now())?;
        let values = environment(&credentials, &self.ws.region)?;
        // Reuse the existing restricted channel to clear the environment,
        // suppress stdin/stdout/stderr and isolate the child process group.
        let mut child = runtime::spawn(
            &self.project,
            &self.command,
            prepared,
            &values,
            Channel::Agent,
        )?;
        drop(values);
        drop(credentials);
        let status = runtime::wait_bounded(&mut child, ttl)
            .await
            .context("Sessão encerrada ou prazo de execução atingido.")?;
        Ok(status.code().unwrap_or(1))
    }
}

fn environment(creds: &Credentials, region: &str) -> Result<Values> {
    let token = creds.session_token().context(INVALID)?;
    Ok([
        ("AWS_ACCESS_KEY_ID", creds.access_key_id()),
        ("AWS_SECRET_ACCESS_KEY", creds.secret_access_key()),
        ("AWS_SESSION_TOKEN", token),
        ("AWS_REGION", region),
        ("AWS_DEFAULT_REGION", region),
        ("AWS_EC2_METADATA_DISABLED", "true"),
        ("AWS_IGNORE_CONFIGURED_ENDPOINT_URLS", "true"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), Zeroizing::new(v.to_owned())))
    .collect())
}

fn remaining(creds: &Credentials, limit: Duration, now: SystemTime) -> Result<Duration> {
    let ttl = creds
        .expiry()
        .and_then(|t| t.duration_since(now).ok())
        .context(INVALID)?;
    let valid = |v: &str| !v.is_empty() && v.bytes().all(|c| c.is_ascii_graphic());
    ensure!(
        creds.access_key_id().starts_with("ASIA")
            && valid(creds.access_key_id())
            && valid(creds.secret_access_key())
            && creds.session_token().is_some_and(valid)
            && ttl >= Duration::from_secs(30)
            && ttl <= limit,
        INVALID
    );
    Ok(ttl)
}

fn sts(region: &str, creds: Credentials) -> Client {
    // Build directly from the selected snapshot, never a default credential
    // chain or an endpoint override inherited from the caller.
    Client::from_conf(
        aws_sdk_sts::Config::builder()
            .behavior_version_latest()
            .region(Region::new(region.to_owned()))
            .endpoint_url(format!("https://sts.{region}.amazonaws.com"))
            .credentials_provider(creds)
            .retry_config(aws_config::retry::RetryConfig::standard().with_max_attempts(1))
            .timeout_config(
                aws_config::timeout::TimeoutConfig::builder()
                    .operation_timeout(Duration::from_secs(20))
                    .build(),
            )
            .build(),
    )
}

async fn identity(client: &Client, ws: &Workspace, expected: Option<(&str, &str)>) -> Result<()> {
    let response = client
        .get_caller_identity()
        .send()
        .await
        .map_err(|_| anyhow!("Não consegui confirmar a sessão no AWS STS."))?;
    let arn = response.arn().context(MISMATCH)?;
    let user = response.user_id().context(MISMATCH)?;
    let partition = partition(&ws.region);
    ensure!(
        response.account() == Some(&ws.account)
            && !user.is_empty()
            && ["iam", "sts"]
                .iter()
                .any(|kind| arn.starts_with(&format!("arn:{partition}:{kind}::{}:", ws.account)))
            && expected.is_none_or(|pair| pair == (arn, user)),
        MISMATCH
    );
    Ok(())
}

async fn session(ws: &Workspace, role: Option<&str>, limit: Duration) -> Result<Credentials> {
    let reg = Region::new(ws.region.clone());
    let provider = ProfileFileCredentialsProvider::builder()
        .configure(&ProviderConfig::without_region().with_region(Some(reg)))
        .profile_name(&ws.profile)
        .build();
    let source = timeout(Duration::from_secs(20), provider.provide_credentials())
        .await
        .context("Tempo esgotado ao abrir o perfil AWS.")?
        .map_err(|_| anyhow!("Não consegui abrir o perfil AWS. Renove a sessão local."))?;
    let region = &ws.region;
    exchange(ws, role, limit, source, |creds| sts(region, creds)).await
}

async fn exchange(
    ws: &Workspace,
    role: Option<&str>,
    limit: Duration,
    source: Credentials,
    client: impl Fn(Credentials) -> Client,
) -> Result<Credentials> {
    if role.is_none() {
        remaining(&source, limit, SystemTime::now())
            .context("O perfil precisa de credenciais temporárias com 30 s a 60 min restantes. Para limitar a duração, use --role-arn.")?;
    }
    let original = client(source.clone());
    identity(&original, ws, None).await?;
    let Some(role) = role else { return Ok(source) };
    let name = format!("vaultcenter-{}", uuid::Uuid::new_v4().simple());
    let response = original
        .assume_role()
        .role_arn(role)
        .role_session_name(&name)
        .duration_seconds(i32::try_from(limit.as_secs())?)
        .send()
        .await
        .map_err(|_| {
            anyhow!("Não consegui assumir a função IAM. Confira a sessão e as permissões.")
        })?;
    let principal = response.assumed_role_user.context(MISMATCH)?;
    let expected = format!(
        "arn:{}:sts::{}:assumed-role/{}/{}",
        partition(&ws.region),
        ws.account,
        role.rsplit('/').next().context(MISMATCH)?,
        name
    );
    ensure!(
        principal.arn() == expected && !principal.assumed_role_id().is_empty(),
        MISMATCH
    );
    let c = response.credentials.context(INVALID)?;
    let issued = Credentials::new(
        c.access_key_id,
        c.secret_access_key,
        Some(c.session_token),
        Some(SystemTime::try_from(c.expiration).map_err(|_| anyhow!(INVALID))?),
        "VaultCenterAssumeRole",
    );
    remaining(&issued, limit, SystemTime::now())?;
    identity(
        &client(issued.clone()),
        ws,
        Some((&expected, principal.assumed_role_id())),
    )
    .await?;
    Ok(issued)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::{
        io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
        net::TcpListener,
    };

    const ACCOUNT: &str = "111122223333";
    const ROLE: &str = "arn:aws:iam::111122223333:role/dev/Reader";
    const VALID: Duration = Duration::from_secs(900);

    fn workspace() -> Workspace {
        Workspace {
            workspace: "test".into(),
            profile: "example".into(),
            region: "us-east-1".into(),
            account: ACCOUNT.into(),
            prefix: "/example/".into(),
            demo: false,
            local: false,
            kms_key_id: None,
        }
    }

    fn credentials() -> Credentials {
        Credentials::new(
            "ASIAEXAMPLEONLY",
            "synthetic",
            Some("test-token".into()),
            Some(SystemTime::now() + VALID),
            "test",
        )
    }

    #[test]
    fn role_must_belong_to_the_selected_aws_workspace() {
        let mut w = workspace();
        assert_eq!(validate(&w, Some(ROLE), None).unwrap(), VALID);
        assert_eq!(validate(&w, Some(ROLE), Some(60)).unwrap().as_secs(), 3600);
        for arn in [
            "arn:aws:iam::444455556666:role/Reader",
            "arn:aws:iam::111122223333:role/../Reader",
            "arn:aws:iam::111122223333:role/",
            "arn:aws:iam::111122223333:user/Reader",
        ] {
            assert!(validate(&w, Some(arn), None).is_err());
        }
        for m in [14, 61] {
            assert!(validate(&w, Some(ROLE), Some(m)).is_err());
        }
        assert!(validate(&w, None, Some(15)).is_err());
        w.region = "us-east-1.invalid".into();
        assert!(validate(&w, Some(ROLE), None).is_err());
        w = workspace();
        w.local = true;
        assert!(validate(&w, None, None).is_err());
        w.local = false;
        w.demo = true;
        assert!(validate(&w, None, None).is_err());
    }

    #[tokio::test]
    async fn static_unknown_or_stale_sessions_stop_before_network() {
        let now = SystemTime::now();
        let soon = Some(now + VALID);
        for (id, token, expiry) in [
            ("AKIAEXAMPLE", None, None),
            ("AKIAEXAMPLE", Some("stale"), soon),
            ("ASIAEXAMPLE", None, soon),
            ("ASIAEXAMPLE", Some(""), soon),
            ("ASIAEXAMPLE", Some("invalid\n"), soon),
            ("ASIAEXAMPLE", Some("test"), None),
            ("ASIAEXAMPLE", Some("test"), Some(now - VALID)),
            (
                "ASIAEXAMPLE",
                Some("test"),
                Some(now + Duration::from_secs(22)),
            ),
            ("ASIAEXAMPLE", Some("test"), Some(now + VALID * 2)),
        ] {
            let source =
                Credentials::new(id, "synthetic", token.map(str::to_owned), expiry, "test");
            let err = exchange(&workspace(), None, VALID, source, |_| panic!("network"))
                .await
                .unwrap_err();
            assert!(!err.to_string().contains("synthetic"));
        }
    }

    // Real SDK signing and XML decoding, exclusively against a loopback
    // fixture. A second GetCallerIdentity must use the new credentials.
    async fn exercise_role(wrong_target: bool) -> Result<Credentials> {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endpoint = format!("http://{}", listener.local_addr().unwrap());
        let server = tokio::spawn(async move {
            let mut assumed = String::new();
            for step in 0..3 {
                let (stream, _) = timeout(Duration::from_secs(5), listener.accept())
                    .await
                    .unwrap()
                    .unwrap();
                let mut io = BufReader::new(stream);
                let mut size = 0;
                let mut headers = String::new();
                loop {
                    let mut line = String::new();
                    assert!(io.read_line(&mut line).await.unwrap() > 0);
                    if line == "\r\n" {
                        break;
                    }
                    if let Some((k, v)) = line.split_once(':') {
                        if k.eq_ignore_ascii_case("content-length") {
                            size = v.trim().parse().unwrap();
                        }
                    }
                    headers.push_str(&line.to_ascii_lowercase());
                }
                assert!(size > 0 && size < 8192);
                let mut payload = vec![0; size];
                io.read_exact(&mut payload).await.unwrap();
                let query = String::from_utf8(payload).unwrap();
                assert_eq!(headers.contains("credential=asiaexampleonly/"), step == 2);
                assert_eq!(
                    headers.contains("x-amz-security-token: test-token"),
                    step == 2
                );
                let (action, fields) = if step == 1 {
                    assert!(query.contains("DurationSeconds=900"));
                    let name = query
                        .split('&')
                        .find_map(|s| s.strip_prefix("RoleSessionName="))
                        .unwrap();
                    assert!(name.starts_with("vaultcenter-"));
                    assumed = format!("arn:aws:sts::{ACCOUNT}:assumed-role/Reader/{name}");
                    let expires = aws_sdk_sts::primitives::DateTime::from(
                        SystemTime::now() + VALID - Duration::from_secs(1),
                    );
                    ("AssumeRole",format!("<Credentials><AccessKeyId>ASIAEXAMPLEONLY</AccessKeyId><SecretAccessKey>synthetic</SecretAccessKey><SessionToken>test-token</SessionToken><Expiration>{expires}</Expiration></Credentials><AssumedRoleUser><Arn>{assumed}</Arn><AssumedRoleId>role-id</AssumedRoleId></AssumedRoleUser>"))
                } else {
                    let arn = if step == 0 {
                        format!("arn:aws:iam::{ACCOUNT}:user/example")
                    } else {
                        assumed.clone()
                    };
                    let id = if step == 2 && wrong_target {
                        "wrong-id"
                    } else {
                        "role-id"
                    };
                    (
                        "GetCallerIdentity",
                        format!(
                            "<UserId>{id}</UserId><Account>{ACCOUNT}</Account><Arn>{arn}</Arn>"
                        ),
                    )
                };
                assert!(query.contains(&format!("Action={action}")));
                let body = format!("<{action}Response xmlns=\"https://sts.amazonaws.com/doc/2011-06-15/\"><{action}Result>{fields}</{action}Result></{action}Response>");
                let wire = format!("HTTP/1.1 200 OK\r\nContent-Type: text/xml\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",body.len());
                io.get_mut().write_all(wire.as_bytes()).await.unwrap();
            }
        });
        let source = Credentials::new("AKIAEXAMPLE", "synthetic", None, None, "test");
        let result = exchange(&workspace(), Some(ROLE), VALID, source, |creds| {
            Client::from_conf(
                aws_sdk_sts::Config::builder()
                    .behavior_version_latest()
                    .region(Region::new("us-east-1"))
                    .endpoint_url(&endpoint)
                    .credentials_provider(creds)
                    .retry_config(aws_config::retry::RetryConfig::standard().with_max_attempts(1))
                    .build(),
            )
        })
        .await;
        server.await.unwrap();
        result
    }

    #[tokio::test]
    async fn role_exchange_verifies_the_new_session_and_rejects_wrong_identity() {
        let issued = exercise_role(false).await.unwrap();
        assert_eq!(issued.access_key_id(), "ASIAEXAMPLEONLY");
        assert_eq!(exercise_role(true).await.unwrap_err().to_string(), MISMATCH);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn an_approved_child_only_receives_the_ephemeral_environment() -> Result<()> {
        use std::os::unix::fs::PermissionsExt;
        let home = tempfile::Builder::new()
            .permissions(std::fs::Permissions::from_mode(0o700))
            .tempdir()?;
        let ws = workspace();
        let mut store = Store::open(home.path())?;
        store.add(&ws)?;
        let project = Project {
            dir: home.path().canonicalize()?.to_str().unwrap().into(),
            ..Default::default()
        };
        let command = vec!["/bin/sh".to_owned(), "-c".into(),
            r#"test "$AWS_ACCESS_KEY_ID" = ASIAEXAMPLEONLY && test "$AWS_SECRET_ACCESS_KEY" = synthetic && test "$AWS_SESSION_TOKEN" = test-token && test "$AWS_DEFAULT_REGION" = us-east-1 && test "$AWS_REGION" = us-east-1 && test -z "$HOME$AWS_PROFILE$VAULTCENTER_HOME""#.into()];
        let mut review = Review {
            ws,
            role: None,
            lifetime: VALID,
            target: runtime::prepare(&project, &command, false)?.target,
            project,
            command,
            opened: Instant::now(),
        };
        assert_eq!(review.launch_verified(&store, credentials()).await?, 0);
        review.ws.profile = "other".into();
        assert!(review.launch_verified(&store, credentials()).await.is_err());
        review.ws = workspace();
        review.opened -= MAX_AGE;
        assert!(review.launch_verified(&store, credentials()).await.is_err());
        Ok(())
    }
}
