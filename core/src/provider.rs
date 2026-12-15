//! Bound AWS sessions. A single snapshot of the selected profile's credentials
//! signs STS and SSM requests. The process environment cannot select an account.
use anyhow::{anyhow, bail, ensure, Context, Result};
use aws_config::{
    profile::ProfileFileCredentialsProvider, provider_config::ProviderConfig, Region,
};
use aws_credential_types::provider::ProvideCredentials;
use aws_sdk_ssm::{
    types::{ParameterStringFilter, ParameterTier, ParameterType},
    Client,
};
use rusqlite::{params, Connection, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::{process::Stdio, time::Duration};
use tokio::{process::Command, time::timeout};
use zeroize::Zeroizing;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Workspace {
    pub workspace: String,
    pub profile: String,
    pub region: String,
    pub account: String,
    pub prefix: String,
    pub demo: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Meta {
    pub path: String,
    pub version: i64,
    pub updated: i64,
}

pub struct Provider {
    ws: Workspace,
    backend: Backend,
}
enum Backend {
    Demo,
    Aws(Client),
}

fn profile_valid(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && !s.starts_with('-')
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.@+=-".contains(&b))
}

fn validate(profile: &str, region: &str) -> Result<()> {
    ensure!(profile_valid(profile), "Perfil AWS inválido.");
    ensure!(
        regex::Regex::new(r"^[a-z]{2}(-[a-z]+){1,3}-[0-9]{1,2}$")
            .unwrap()
            .is_match(region)
            && !region.starts_with("cn-"),
        "Região AWS inválida ou sem suporte."
    );
    Ok(())
}

/// Strict segment boundaries prevent a grant for /dev from accepting /developer.
pub fn authorized(prefix: &str, name: &str) -> bool {
    let root = prefix.trim_end_matches('/');
    let allowed = |part: &str| {
        !part.is_empty()
            && part != "."
            && part != ".."
            && part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
    };
    prefix.starts_with('/')
        && !prefix.contains("//")
        && name.starts_with('/')
        && name.len() <= 1011
        && name[1..].split('/').count() <= 15
        && name[1..].split('/').all(allowed)
        && name
            .strip_prefix(root)
            .is_some_and(|tail| tail.starts_with('/') && tail.len() > 1)
}

pub async fn profiles() -> Result<Vec<String>> {
    let output = timeout(
        Duration::from_secs(12),
        Command::new("aws")
            .args(["configure", "list-profiles", "--no-cli-pager"])
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .output(),
    )
    .await
    .context("A AWS CLI demorou a responder.")?
    .map_err(|_| anyhow!("Instale a AWS CLI v2 e confira o PATH."))?;
    ensure!(
        output.status.success(),
        "Não consegui listar os perfis. Confira a configuração da AWS CLI."
    );
    let mut names: Vec<_> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|s| profile_valid(s))
        .map(str::to_owned)
        .collect();
    names.sort();
    names.dedup();
    Ok(names)
}

pub async fn login(profile: &str, region: &str, sso: bool) -> Result<String> {
    validate(profile, region)?;
    ensure!(
        profiles().await?.iter().any(|n| n == profile),
        "Selecione um perfil AWS já configurado."
    );
    let mut cmd = Command::new("aws");
    if sso {
        cmd.arg("sso");
    }
    let result = timeout(
        Duration::from_secs(240),
        cmd.args([
            "login",
            "--profile",
            profile,
            "--region",
            region,
            "--no-cli-pager",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .status(),
    )
    .await;
    ensure!(
        matches!(result,Ok(Ok(s)) if s.success()),
        "O login não foi concluído. Renove a sessão do perfil pela AWS CLI e tente novamente."
    );
    identify(profile, region).await
}

async fn session(profile: &str, region: &str) -> Result<(String, Client)> {
    validate(profile, region)?;
    // Resolve this profile only. Disable credential_process in Cargo, since it
    // would turn a config value into an executable selected outside the app.
    let reg = Region::new(region.to_owned());
    let creds = ProfileFileCredentialsProvider::builder()
        .configure(&ProviderConfig::without_region().with_region(Some(reg.clone())))
        .profile_name(profile)
        .build();
    let creds = timeout(Duration::from_secs(20), creds.provide_credentials())
        .await
        .context("Tempo esgotado ao abrir a sessão AWS.")?
        .map_err(|_| {
            anyhow!("Sessão AWS indisponível. Renove o login do perfil e tente novamente.")
        })?;
    let cfg = aws_config::defaults(aws_config::BehaviorVersion::latest())
        .region(reg)
        .profile_name(profile)
        .credentials_provider(creds)
        .timeout_config(
            aws_config::timeout::TimeoutConfig::builder()
                .operation_timeout(Duration::from_secs(22))
                .build(),
        )
        .load()
        .await;
    let sts = aws_sdk_sts::Client::from_conf(
        aws_sdk_sts::config::Builder::from(&cfg)
            .endpoint_url(format!("https://sts.{region}.amazonaws.com"))
            .build(),
    );
    let id = sts.get_caller_identity().send().await.map_err(|_| {
        anyhow!("Não consegui validar a identidade na AWS. Confira a rede, região e sessão.")
    })?;
    let account = id.account().context("Resposta STS incompleta.")?;
    ensure!(
        account.len() == 12 && account.bytes().all(|c| c.is_ascii_digit()),
        "Conta AWS inválida."
    );
    let client = Client::from_conf(
        aws_sdk_ssm::config::Builder::from(&cfg)
            .endpoint_url(format!("https://ssm.{region}.amazonaws.com"))
            // A timed-out PutParameter may already have created a version.
            .retry_config(aws_config::retry::RetryConfig::standard().with_max_attempts(1))
            .build(),
    );
    Ok((account.to_owned(), client))
}

pub async fn identify(profile: &str, region: &str) -> Result<String> {
    Ok(session(profile, region).await?.0)
}

fn demo_db() -> Result<Connection> {
    let conn = Connection::open(crate::data_dir()?.join("demo.sqlite3"))?;
    conn.busy_timeout(Duration::from_secs(4))?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS sample_versions (
        path TEXT, version INTEGER, updated INTEGER, PRIMARY KEY(path,version));
        INSERT OR IGNORE INTO sample_versions VALUES ('/demo/shared/openai',1,unixepoch()),
         ('/demo/shared/storage',1,unixepoch());",
    )?;
    Ok(conn)
}

fn demo_list(path: Option<&str>) -> Result<Vec<Meta>> {
    let db = demo_db()?;
    let sql = if path.is_some() {
        "SELECT path,version,updated FROM sample_versions WHERE path=?1 ORDER BY version DESC"
    } else {
        "SELECT path,max(version),max(updated) FROM sample_versions WHERE ?1 IS NULL GROUP BY path ORDER BY path"
    };
    let mut stmt = db.prepare(sql)?;
    let rows = stmt.query_map([path], |r| {
        Ok(Meta {
            path: r.get(0)?,
            version: r.get(1)?,
            updated: r.get(2)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

fn filter(key: &str, op: &str, value: &str) -> Result<ParameterStringFilter> {
    ParameterStringFilter::builder()
        .key(key)
        .option(op)
        .values(value)
        .build()
        .map_err(|_| anyhow!("Filtro SSM inválido."))
}
const STALE: &str = "A versão mudou. Atualize a lista antes de confirmar novamente.";
const SSM_ERROR: &str =
    "SSM indisponível. Confira a conexão, o perfil e a permissão para este parâmetro.";

impl Provider {
    pub async fn new(w: &Workspace) -> Result<Self> {
        ensure!(w.demo == (w.workspace == "demo"), "Espaço inválido.");
        let backend = if w.demo {
            ensure!(
                w.prefix.trim_end_matches('/') == "/demo",
                "Prefixo de demonstração inválido."
            );
            Backend::Demo
        } else {
            ensure!(
                authorized(&w.prefix, &format!("{}/x", w.prefix.trim_end_matches('/'))),
                "Prefixo inválido."
            );
            let (account, client) = session(&w.profile, &w.region).await?;
            ensure!(
                account == w.account,
                "O perfil aponta para outra conta. A operação foi bloqueada."
            );
            Backend::Aws(client)
        };
        Ok(Self {
            ws: w.clone(),
            backend,
        })
    }

    fn check(&self, path: &str) -> Result<()> {
        ensure!(
            authorized(&self.ws.prefix, path),
            "Caminho inválido ou fora do espaço selecionado."
        );
        Ok(())
    }

    pub async fn list(&self) -> Result<Vec<Meta>> {
        let Backend::Aws(client) = &self.backend else {
            return demo_list(None);
        };
        let mut token = None;
        let mut out = Vec::new();
        loop {
            let r = client
                .describe_parameters()
                .parameter_filters(filter(
                    "Name",
                    "BeginsWith",
                    &format!("{}/", self.ws.prefix.trim_end_matches('/')),
                )?)
                .parameter_filters(filter("Type", "Equals", "SecureString")?)
                .set_next_token(token)
                .send()
                .await
                .map_err(|_| anyhow!(SSM_ERROR))?;
            for p in r.parameters() {
                let Some(path) = p.name() else { continue };
                if self.check(path).is_ok() && p.r#type() == Some(&ParameterType::SecureString) {
                    out.push(Meta {
                        path: path.to_owned(),
                        version: p.version(),
                        updated: p.last_modified_date().map_or(0, |t| t.secs()),
                    });
                }
            }
            token = r.next_token().map(str::to_owned);
            if token.is_none() {
                break;
            }
        }
        out.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(out)
    }

    pub async fn history(&self, path: &str) -> Result<Vec<Meta>> {
        self.check(path)?;
        let Backend::Aws(client) = &self.backend else {
            return demo_list(Some(path));
        };
        let mut token = None;
        let mut versions = Vec::new();
        loop {
            let r = client
                .get_parameter_history()
                .name(path)
                .with_decryption(false)
                .set_next_token(token)
                .send()
                .await
                .map_err(|_| anyhow!(SSM_ERROR))?;
            for p in r.parameters() {
                if p.name() == Some(path) && p.r#type() == Some(&ParameterType::SecureString) {
                    versions.push(Meta {
                        path: path.to_owned(),
                        version: p.version(),
                        updated: p.last_modified_date().map_or(0, |t| t.secs()),
                    });
                }
            }
            token = r.next_token().map(str::to_owned);
            if token.is_none() {
                break;
            }
        }
        versions.sort_by_key(|x| std::cmp::Reverse(x.version));
        Ok(versions)
    }

    pub async fn read(&self, path: &str, version: Option<i64>) -> Result<Zeroizing<String>> {
        self.check(path)?;
        if let Some(v) = version {
            ensure!(v > 0, "Versão inválida.");
        }
        let Backend::Aws(client) = &self.backend else {
            let versions = demo_list(Some(path))?;
            let v = versions
                .iter()
                .find(|r| version.is_none() || Some(r.version) == version)
                .context("Versão de exemplo ausente.")?;
            return Ok(Zeroizing::new(format!("simulado-v{}", v.version)));
        };
        let name = version.map_or_else(|| path.to_owned(), |n| format!("{path}:{n}"));
        let result = client
            .get_parameter()
            .name(name)
            .with_decryption(true)
            .send()
            .await
            .map_err(|_| anyhow!("Não foi possível ler esta versão. Confira SSM e KMS."))?;
        let mut p = result.parameter.context("Resposta SSM incompleta.")?;
        let arn = p.arn().unwrap_or_default();
        let suffix = format!(
            ":ssm:{}:{}:parameter{}",
            self.ws.region, self.ws.account, path
        );
        ensure!(
            p.r#type() == Some(&ParameterType::SecureString)
                && p.name() == Some(path)
                && arn.starts_with("arn:")
                && arn.ends_with(&suffix)
                && version.is_none_or(|v| p.version() == v),
            "Parâmetro fora da conta, tipo ou versão esperada."
        );
        Ok(Zeroizing::new(p.value.take().context("Valor ausente.")?))
    }

    pub async fn put(&self, path: &str, value: &str, expected_version: i64) -> Result<i64> {
        self.check(path)?;
        ensure!(
            expected_version >= 0
                && !value.is_empty()
                && value.len() <= 4096
                && !value.contains('\0'),
            "Informe um valor de 1 a 4096 bytes sem caracteres nulos."
        );
        let Backend::Aws(client) = &self.backend else {
            let mut db = demo_db()?;
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let version: i64 = tx.query_row(
                "SELECT coalesce(max(version),0) FROM sample_versions WHERE path=?1",
                [path],
                |r| r.get(0),
            )?;
            ensure!(version == expected_version, STALE);
            tx.execute(
                "INSERT INTO sample_versions VALUES (?1,?2,unixepoch())",
                params![path, version + 1],
            )?;
            tx.commit()?;
            return Ok(version + 1);
        };
        let mut req = client
            .put_parameter()
            .name(path)
            .r#type(ParameterType::SecureString)
            .value(value)
            .overwrite(expected_version > 0);
        if expected_version == 0 {
            req = req.tier(ParameterTier::Standard).key_id("alias/aws/ssm");
        } else {
            // SSM has no compare-and-swap on PutParameter. Check just before the
            // call, retain the original KMS key and check the returned version.
            let meta = client
                .describe_parameters()
                .parameter_filters(filter("Name", "Equals", path)?)
                .send()
                .await
                .map_err(|_| anyhow!(SSM_ERROR))?;
            let p = meta
                .parameters()
                .iter()
                .find(|p| p.name() == Some(path))
                .context(STALE)?;
            ensure!(
                p.version() == expected_version && p.r#type() == Some(&ParameterType::SecureString),
                STALE
            );
            req = req
                .key_id(
                    p.key_id()
                        .context("A chave KMS original não pôde ser confirmada.")?,
                )
                .set_tier(p.tier().cloned());
        }
        let result = req.send().await.map_err(|_| {
            anyhow!("Gravação não confirmada. Verifique a versão no SSM antes de repetir. A criação nunca substitui uma chave existente.")
        })?;
        let version = result.version();
        ensure!(
            version == expected_version + 1,
            "Outra gravação ocorreu ao mesmo tempo. Confira o histórico antes de repetir."
        );
        for delay in [0, 250, 750, 1500] {
            if delay > 0 {
                tokio::time::sleep(Duration::from_millis(delay)).await
            }
            if let Ok(read) = self.read(path, Some(version)).await {
                if read.as_str() == value {
                    return Ok(version);
                }
            }
        }
        bail!("O SSM aceitou a escrita, mas a releitura não foi confirmada. Confira o histórico antes de repetir.")
    }
}

#[cfg(test)]
mod wire;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_hierarchies() {
        for path in [
            "/developer/key",
            "/dev/../secret",
            "/dev/",
            "/dev//key",
            "/dev/x:2",
            "/dev/a b",
            "/dev/x\n",
            "arn:aws:ssm:us-east-1:123:parameter/dev/key",
        ] {
            assert!(!authorized("/dev/", path), "{path}");
        }
        assert!(authorized("/dev", "/dev/db/pass-2"));
        assert!(authorized("/", "/dev/key"));
        assert!(validate("--debug", "us-east-1").is_err());
        assert!(validate("dev", "us-east-1.evil").is_err());
    }
    #[tokio::test]
    async fn refuses_demo_confusion() {
        let w = Workspace {
            workspace: "demo".into(),
            account: "".into(),
            region: "".into(),
            prefix: "/prod/".into(),
            profile: "".into(),
            demo: true,
        };
        assert!(Provider::new(&w).await.is_err());
    }
}
