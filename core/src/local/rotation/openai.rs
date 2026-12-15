//! OpenAI project service-account keys only. No configurable production origin.
//! https://developers.openai.com/api/docs/guides/api-keys
use anyhow::{anyhow, ensure, Result};
use reqwest::{Client, RequestBuilder};
use serde::{de::IgnoredAny, Deserialize};
use serde_json::json;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use zeroize::Zeroizing;

const API: &str = "https://api.openai.com/v1";
const INVALID: &str = "Destino ou parâmetros de rotação OpenAI inválidos.";
const UNVERIFIED: &str = "A OpenAI não confirmou a operação. Confira o projeto antes de repetir.";
const MODEL_CHECK: &str =
    "Não foi possível listar modelos. Confira a chave e a permissão de leitura de modelos.";
const MAX_RESPONSE: usize = 512 * 1024;

pub(crate) struct OpenAI {
    // Keep the credential out of default headers, Debug and request URLs.
    admin: Zeroizing<String>,
    project: String,
    service_account: String,
    http: Client,
    // The first credential inspected during a rotation bounds any replacement
    // when the provider exposes its scopes. Older metadata may omit the field.
    reported_scopes: std::sync::OnceLock<Vec<String>>,
    #[cfg(test)]
    fixture: Option<String>,
}

fn valid_id(value: &str, prefix: &str) -> bool {
    value.strip_prefix(prefix).is_some_and(|suffix| {
        (1..=128).contains(&suffix.len())
            && suffix
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    })
}

fn valid_token(value: &str) -> bool {
    (1..=4096).contains(&value.len()) && value.bytes().all(|b| b.is_ascii_graphic())
}

fn check_scopes(scopes: &[String]) -> Result<()> {
    ensure!(
        (1..=128).contains(&scopes.len())
            && scopes.iter().all(|s| {
                s.len() <= 128
                    && s.contains('.')
                    && s.split('.').all(|part| {
                        !part.is_empty()
                            && part
                                .bytes()
                                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
                    })
            }),
        INVALID
    );
    ensure!(scopes.iter().any(|s| s == "api.model.read"), MODEL_CHECK);
    Ok(())
}

fn now() -> Result<i64> {
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| anyhow!(INVALID))?;
    i64::try_from(time.as_secs()).map_err(|_| anyhow!(INVALID))
}

fn client(https_only: bool) -> Result<Client> {
    Client::builder()
        .https_only(https_only)
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        // Replaying a POST after losing its response could orphan a second key.
        .retry(reqwest::retry::never())
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|_| anyhow!(UNVERIFIED))
}

async fn receive(request: RequestBuilder) -> Result<Zeroizing<Vec<u8>>> {
    // Never propagate URLs, headers, API error bodies or JSON parsing errors.
    let mut response = request.send().await.map_err(|_| anyhow!(UNVERIFIED))?;
    ensure!(response.status().is_success(), UNVERIFIED);
    let size = response.content_length().unwrap_or(0);
    ensure!(size <= MAX_RESPONSE as u64, UNVERIFIED);
    let mut body = Zeroizing::new(Vec::with_capacity(MAX_RESPONSE));
    while let Some(part) = response.chunk().await.map_err(|_| anyhow!(UNVERIFIED))? {
        ensure!(part.len() <= MAX_RESPONSE - body.len(), UNVERIFIED);
        body.extend_from_slice(&part);
    }
    Ok(body)
}

#[derive(Deserialize)]
struct Owner<'a> {
    #[serde(rename = "type")]
    kind: &'a str,
    service_account: Option<Account<'a>>,
    user: Option<IgnoredAny>,
}

#[derive(Deserialize)]
struct Account<'a> {
    id: &'a str,
}

#[derive(Deserialize)]
struct Metadata<'a> {
    object: &'a str,
    id: &'a str,
    status: &'a str,
    owner_project_access: &'a str,
    owner: Owner<'a>,
    deleted_at: Option<i64>,
    spend_limit: Option<IgnoredAny>,
    scopes: Option<Vec<String>>,
}

#[derive(Deserialize)]
struct Created<'a> {
    object: &'a str,
    id: &'a str,
    // Borrow directly from the zeroizing input, never through a JSON Value.
    value: &'a str,
    created_at: i64,
    expires_at: i64,
    scopes: Option<Vec<String>>,
}

#[derive(Deserialize)]
struct Deleted<'a> {
    object: &'a str,
    id: &'a str,
    deleted: bool,
}

#[derive(Deserialize)]
struct Models<'a> {
    object: &'a str,
    data: Vec<IgnoredAny>,
}

impl OpenAI {
    pub(crate) fn new(
        admin: Zeroizing<String>,
        project: &str,
        service_account: &str,
    ) -> Result<Self> {
        ensure!(
            valid_token(&admin)
                && valid_id(project, "proj_")
                && valid_id(service_account, "svc_acct_"),
            INVALID
        );
        Ok(Self {
            admin,
            project: project.to_owned(),
            service_account: service_account.to_owned(),
            http: client(true)?,
            reported_scopes: std::sync::OnceLock::new(),
            #[cfg(test)]
            fixture: None,
        })
    }

    fn api(&self) -> &str {
        #[cfg(test)]
        if let Some(url) = &self.fixture {
            return url;
        }
        API
    }

    fn key_url(&self, id: &str) -> Result<String> {
        ensure!(valid_id(id, "key_"), INVALID);
        Ok(format!(
            "{}/organization/projects/{}/api_keys/{id}",
            self.api(),
            self.project
        ))
    }

    pub(crate) async fn inspect(&self, id: &str) -> Result<()> {
        let bytes = receive(
            self.http
                .get(self.key_url(id)?)
                .bearer_auth(self.admin.as_str()),
        )
        .await?;
        let key: Metadata<'_> = serde_json::from_slice(&bytes).map_err(|_| anyhow!(UNVERIFIED))?;
        ensure!(
            key.object == "organization.project.api_key"
                && key.id == id
                && key.status == "active"
                && key.owner_project_access == "active"
                && key.deleted_at.is_none()
                && key.owner.kind == "service_account"
                && key.owner.user.is_none()
                && key
                    .owner
                    .service_account
                    .is_some_and(|owner| owner.id == self.service_account),
            "A chave não corresponde a uma conta de serviço ativa no projeto aprovado."
        );
        // The policy has no replacement budget. Never remove a spending cap silently.
        ensure!(
            key.spend_limit.is_none(),
            "Chave com teto de gastos. Preserve o limite em uma troca assistida."
        );
        if let Some(scopes) = key.scopes {
            check_scopes(&scopes)?;
            self.reported_scopes.get_or_init(|| scopes);
        }
        Ok(())
    }

    pub(crate) async fn create(
        &self,
        name: &str,
        scopes: &[String],
        expires_at: i64,
    ) -> Result<(String, Zeroizing<String>)> {
        let issued = now()?;
        let ttl = expires_at
            .checked_sub(issued)
            .ok_or_else(|| anyhow!(INVALID))?;
        ensure!(
            (1..=31_536_000).contains(&ttl)
                && (1..=128).contains(&name.len())
                && !name.trim().is_empty()
                && !name.chars().any(char::is_control),
            INVALID
        );
        check_scopes(scopes)?;
        ensure!(
            self.reported_scopes
                .get()
                .is_none_or(|old| scopes.iter().all(|s| old.contains(s))),
            "A nova chave não pode ampliar as permissões da anterior."
        );
        let url = format!(
            "{}/organization/projects/{}/service_accounts/{}/api_keys",
            self.api(),
            self.project,
            self.service_account
        );
        let request = self
            .http
            .post(url)
            .bearer_auth(self.admin.as_str())
            .json(&json!({
                "name": name, "scopes": scopes, "expires_in_seconds": ttl,
            }));
        let bytes = receive(request).await?;
        let key: Created<'_> = serde_json::from_slice(&bytes).map_err(|_| anyhow!(UNVERIFIED))?;
        ensure!(
            key.object == "organization.project.service_account.api_key"
                && valid_id(key.id, "key_")
                && valid_token(key.value)
                && key.value != self.admin.as_str()
                && key
                    .scopes
                    .as_ref()
                    .is_none_or(|actual| actual.len() == scopes.len()
                        && actual.iter().all(|s| scopes.contains(s))
                        && scopes.iter().all(|s| actual.contains(s)))
                && key.created_at.abs_diff(issued) <= 60
                && key.expires_at > now()?
                && key.expires_at.checked_sub(key.created_at) == Some(ttl),
            UNVERIFIED
        );
        Ok((key.id.to_owned(), Zeroizing::new(key.value.to_owned())))
    }

    /// Authenticated, read-only probe. It does not exercise inference or a consumer.
    pub(crate) async fn validate(&self, key: &str) -> Result<()> {
        ensure!(valid_token(key) && key != self.admin.as_str(), MODEL_CHECK);
        let request = self
            .http
            .get(format!("{}/models", self.api()))
            .bearer_auth(key);
        let bytes = receive(request).await.map_err(|_| anyhow!(MODEL_CHECK))?;
        let result: Models<'_> =
            serde_json::from_slice(&bytes).map_err(|_| anyhow!(MODEL_CHECK))?;
        ensure!(
            result.object == "list" && !result.data.is_empty(),
            MODEL_CHECK
        );
        Ok(())
    }

    pub(crate) async fn revoke(&self, id: &str) -> Result<()> {
        self.inspect(id).await?;
        let request = self
            .http
            .delete(self.key_url(id)?)
            .bearer_auth(self.admin.as_str());
        let bytes = receive(request).await?;
        let response: Deleted<'_> =
            serde_json::from_slice(&bytes).map_err(|_| anyhow!(UNVERIFIED))?;
        ensure!(
            response.object == "organization.project.api_key.deleted"
                && response.id == id
                && response.deleted,
            UNVERIFIED
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use tokio::{
        io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
        net::TcpListener,
        task::JoinHandle,
    };

    const ADMIN: &str = "fictional-admin-token";
    const FRESH: &str = "fictional-new-token";
    const ACCOUNT: &str = "svc_acct_test";
    const KEY_URL: &str = "/v1/organization/projects/proj_test/api_keys/key_old";
    const CREATE: &str =
        "/v1/organization/projects/proj_test/service_accounts/svc_acct_test/api_keys";

    fn owner() -> Value {
        json!({
            "id":"key_old", "object":"organization.project.api_key",
            "owner":{"type":"service_account","service_account":{"id":ACCOUNT}},
            "status":"active", "owner_project_access":"active", "deleted_at":null
        })
    }

    // A real local HTTP exchange exercises routing, body serialization, credential
    // isolation and response parsing. Only test builds can override the origin.
    async fn fixture(
        steps: Vec<(&'static str, &'static str, u16, Value)>,
    ) -> (OpenAI, JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mut api = OpenAI::new(Zeroizing::new(ADMIN.into()), "proj_test", ACCOUNT).unwrap();
        api.http = client(false).unwrap();
        api.fixture = Some(format!("http://{}/v1", listener.local_addr().unwrap()));
        let server = tokio::spawn(async move {
            for (method, path, status, mut response) in steps {
                let (stream, _) = tokio::time::timeout(Duration::from_secs(5), listener.accept())
                    .await
                    .unwrap()
                    .unwrap();
                let mut reader = BufReader::new(stream);
                let mut line = String::new();
                reader.read_line(&mut line).await.unwrap();
                assert_eq!(line, format!("{method} {path} HTTP/1.1\r\n"));
                let mut len: usize = 0;
                let mut auth = 0;
                loop {
                    line.clear();
                    assert_ne!(reader.read_line(&mut line).await.unwrap(), 0);
                    if line == "\r\n" {
                        break;
                    }
                    if let Some((name, value)) = line.trim().split_once(": ") {
                        if name.eq_ignore_ascii_case("content-length") {
                            len = value.parse().unwrap();
                        }
                        if name.eq_ignore_ascii_case("authorization") {
                            let expected = if path == "/v1/models" { FRESH } else { ADMIN };
                            assert!(value == format!("Bearer {expected}"));
                            auth += 1;
                        }
                    }
                }
                assert_eq!(auth, 1);
                if method == "POST" {
                    assert!((1..4096).contains(&len));
                    let mut data = vec![0; len];
                    reader.read_exact(&mut data).await.unwrap();
                    let params: Value = serde_json::from_slice(&data).unwrap();
                    let ttl = params["expires_in_seconds"].as_i64().unwrap();
                    assert!((3500..=3600).contains(&ttl));
                    assert_eq!(
                        params,
                        json!({
                            "name":"rotation", "scopes":["api.model.read", "api.responses.write"],
                            "expires_in_seconds":ttl
                        })
                    );
                    if response["expires_at"] == "auto" {
                        let at = now().unwrap();
                        response["created_at"] = json!(at);
                        response["expires_at"] = json!(at + ttl);
                    }
                } else {
                    assert_eq!(len, 0);
                }
                let body = response.to_string();
                let redirect = if status == 307 {
                    "Location: /v1/should-not-follow\r\n"
                } else {
                    ""
                };
                let wire = format!("HTTP/1.1 {status} fixture\r\nContent-Type: application/json\r\n{redirect}Connection: close\r\nContent-Length: {}\r\n\r\n{body}",body.len());
                reader.get_mut().write_all(wire.as_bytes()).await.unwrap();
            }
        });
        (api, server)
    }

    fn created() -> Value {
        json!({"id":"key_new","object":"organization.project.service_account.api_key",
               "value":FRESH,"created_at":0,"expires_at":"auto"})
    }

    fn scopes() -> Vec<String> {
        vec!["api.model.read".into(), "api.responses.write".into()]
    }

    #[tokio::test]
    async fn authenticated_create_probe_and_recheck_before_delete() {
        let (api, server) = fixture(vec![
            ("GET", KEY_URL, 200, owner()),
            ("POST", CREATE, 201, created()),
            ("GET", "/v1/models", 200, json!({"object":"list","data":[{"id":"test"}]})),
            ("GET", KEY_URL, 200, owner()),
            ("DELETE", KEY_URL, 200, json!({"id":"key_old","object":"organization.project.api_key.deleted","deleted":true})),
        ]).await;
        api.inspect("key_old").await.unwrap();
        let (id, key) = api
            .create("rotation", &scopes(), now().unwrap() + 3600)
            .await
            .unwrap();
        assert_eq!(id, "key_new");
        assert!(key.as_str() == FRESH);
        api.validate(&key).await.unwrap();
        api.revoke("key_old").await.unwrap();
        server.await.unwrap();
    }

    #[tokio::test]
    async fn never_delete_another_owner_or_silently_drop_budget() {
        let mut wrong_account = owner();
        wrong_account["owner"]["service_account"]["id"] = json!("svc_acct_other");
        let mut cases = vec![wrong_account];
        for (field, value) in [
            ("id", json!("key_other")),
            ("owner", json!({"type":"user","user":{"id":"user_fake"}})),
            ("owner_project_access", json!("inactive")),
            ("status", json!("inactive")),
            ("spend_limit", json!({"threshold_amount":500})),
            ("scopes", json!(["api.responses.write"])),
            ("scopes", json!(["api.model.read", "*"])),
        ] {
            let mut other = owner();
            other[field] = value;
            cases.push(other);
        }
        let (api, server) = fixture(
            cases
                .iter()
                .map(|case| ("GET", KEY_URL, 200, case.clone()))
                .collect(),
        )
        .await;
        for _ in cases {
            assert!(api.revoke("key_old").await.is_err());
        }
        server.await.unwrap();
    }

    #[tokio::test]
    async fn known_scopes_cannot_be_expanded() {
        let mut original = owner();
        original["scopes"] = json!(["api.model.read"]);
        let (api, server) = fixture(vec![("GET", KEY_URL, 200, original)]).await;
        api.inspect("key_old").await.unwrap();
        server.await.unwrap();
        let error = api
            .create("rotation", &scopes(), now().unwrap() + 3600)
            .await
            .err()
            .unwrap();
        assert!(error.to_string().contains("ampliar"));
    }

    #[tokio::test]
    async fn invalid_response_or_redirect_never_reports_success_or_exposes_secrets() {
        let mut missing_expiry = created();
        missing_expiry["expires_at"] = Value::Null;
        let (api, server) = fixture(vec![
            ("POST", CREATE, 200, missing_expiry),
            ("GET", "/v1/models", 307, json!({"error":FRESH})),
            ("GET", "/v1/models", 401, json!({"error":FRESH})),
            ("GET", "/v1/models", 200, json!({"error":FRESH})),
            ("GET", KEY_URL, 200, owner()),
            ("DELETE", KEY_URL, 200, json!({"id":"key_other","object":"organization.project.api_key.deleted","deleted":true})),
        ]).await;
        let error = api
            .create("rotation", &scopes(), now().unwrap() + 3600)
            .await
            .err()
            .unwrap();
        assert!(!format!("{error:?}").contains(FRESH));
        for _ in 0..3 {
            let error = api.validate(FRESH).await.unwrap_err();
            assert!(!format!("{error:?}").contains(FRESH));
        }
        assert!(api.revoke("key_old").await.is_err());
        server.await.unwrap();
    }

    #[tokio::test]
    async fn reject_cross_project_paths_and_unbounded_keys_before_http() {
        for project in [
            "proj_",
            "proj_../other",
            "proj_a/../../",
            "proj_a?x",
            "proj_a%2f",
        ] {
            assert!(OpenAI::new(Zeroizing::new(ADMIN.into()), project, ACCOUNT).is_err());
        }
        let (api, server) = fixture(vec![]).await;
        server.await.unwrap();
        assert!(api.key_url("key_old/../key_other").is_err());
        assert!(api.key_url("key_old#fragment").is_err());
        assert!(api.validate(ADMIN).await.is_err());
        let time = now().unwrap();
        for (scopes, expiry) in [
            (vec![], time + 60),
            (vec!["*".into()], time + 60),
            (vec!["api.responses.write".into()], time + 60),
            (scopes(), time - 1),
            (scopes(), time + 32_000_000),
        ] {
            assert!(api.create("rotation", &scopes, expiry).await.is_err());
        }
    }
}
