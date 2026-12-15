//! The MCP peer can propose a change, but only the unlocked desktop can
//! decide it. Build consent from a fresh catalogue snapshot, not a WebView
//! copy. The core checks this exact snapshot again after native consent.
use super::{confirm, confirmation, destination, get, Gate, Locale};
use anyhow::{bail, ensure, Context, Result};
use serde_json::{json, Value};
use vaultcenter_core::{dispatch, provider};
use zeroize::Zeroizing;

const INVALID: &str = "Pedido inválido. Atualize a lista de pedidos da IA.";

fn validate_fields(action: &str, data: &Value) -> Result<()> {
    let allowed: &[&str] = match action {
        "pendingRequests" => &["workspace"],
        "rejectRequest" => &["workspace", "id"],
        "previewRequest" => &["workspace", "id", "file"],
        "approveRequest" => &["workspace", "id", "bindings", "file"],
        _ => bail!(INVALID),
    };
    ensure!(
        data.as_object()
            .is_some_and(|o| o.keys().all(|key| allowed.contains(&key.as_str()))),
        INVALID
    );
    ensure!(get(data, "workspace")? != "demo", "Escolha um cofre real.");
    if action != "pendingRequests" {
        get(data, "id")?;
    }
    Ok(())
}

// Only non-secret, allowlisted fields reach the native dialog. Caller-supplied
// paths represent the owner's selection and must be displayed in full.
fn localized_message(
    action: &str,
    data: &Value,
    review: &Value,
    workspace: &Value,
    has_value: bool,
    locale: Locale,
) -> Result<String> {
    ensure!(
        get(review, "workspace")? == get(data, "workspace")?
            && get(review, "workspace")? == get(workspace, "workspace")?
            && get(review, "id")? == get(data, "id")?
            && workspace["demo"] != true,
        INVALID
    );
    let kind = get(review, "kind")?;
    let label = match (action, kind) {
        ("previewRequest", "import") if workspace["local"] == true =>
            "Ler o arquivo .env e comparar os valores em memória com até 60 chaves do cofre local. A prévia fica no app.",
        ("previewRequest", "import") =>
            "Ler o arquivo .env para revisar as variáveis. A prévia fica no app.",
        ("approveRequest", "generate") => "Gerar uma chave aleatória e vinculá-la ao projeto.",
        ("approveRequest", "save") => "Salvar a chave digitada no app e vinculá-la ao projeto.",
        ("approveRequest", "bind") => "Vincular uma chave existente ao projeto.",
        ("approveRequest", "import") => "Importar e vincular somente as variáveis selecionadas.",
        _ => bail!(INVALID),
    };
    ensure!(has_value == (kind == "save"), INVALID);
    let mut target = json!({
        "workspace": get(review, "workspace")?,
        "project": get(review, "project")?,
        "env": get(review, "env")?,
        "revision": get(review, "revision")?,
        "dir": get(review, "dir")?,
    });
    if kind == "import" {
        target["file"] = json!(get(data, "file")?);
    } else {
        ensure!(data.get("file").is_none(), INVALID);
    }
    let mut description = format!(
        "{} · {}",
        locale.label("Pedido da IA"),
        locale.notice(label)
    );
    if action == "approveRequest" {
        if let Some(new_project) = review.get("newProject") {
            if new_project.as_bool().context(INVALID)? {
                ensure!(workspace["local"] == true, INVALID);
                description.push('\n');
                description.push_str(&locale.notice("O novo projeto também será cadastrado no cofre local com a pasta e o ambiente exibidos."));
            }
        }
        let bindings = data["bindings"].as_object().context(INVALID)?;
        let prefix = get(workspace, "prefix")?;
        ensure!(
            (1..=512).contains(&bindings.len())
                && bindings.values().all(|path| path
                    .as_str()
                    .is_some_and(|p| provider::authorized(prefix, p))),
            INVALID
        );
        if kind != "import" {
            let name = get(review, "name")?;
            let selected = get(&data["bindings"], name)?;
            let expected = if kind == "bind" {
                review["reference"].as_str()
            } else {
                Some(get(review, "defaultPath")?)
            };
            ensure!(
                bindings.len() == 1 && expected.is_none_or(|p| p == selected),
                INVALID
            );
        }
        target["bindings"] = data["bindings"].clone();
        description.push('\n');
        description.push_str(&locale.notice("Alterar vínculos revoga as permissões dos comandos. A IA receberá nomes e caminhos aprovados, sem os valores."));
    }
    Ok(confirmation(&description, &target, workspace, locale))
}

pub(super) async fn handle(
    gate: &Gate,
    ticket: u64,
    action: &str,
    mut data: Value,
    secret: Option<Zeroizing<String>>,
    locale: Locale,
) -> Result<Value> {
    // Authentication has consumed this field, leaving a null placeholder.
    if let Some(fields) = data.as_object_mut() {
        fields.remove("password");
    }
    validate_fields(action, &data)?;
    gate.verify(ticket)?;
    if matches!(action, "previewRequest" | "approveRequest") {
        let scope = json!({"workspace": data["workspace"], "id": data["id"]});
        let review = dispatch("requestReview", scope).await?;
        let workspace = destination(action, &data).await?;
        let description =
            localized_message(action, &data, &review, &workspace, secret.is_some(), locale)?;
        gate.verify(ticket)?;
        confirm(description, locale).await?;
        gate.verify(ticket)?;
        data["review"] = review;
        if let Some(mut value) = secret {
            data["value"] = Value::String(std::mem::take(&mut *value));
        }
    }
    let out = dispatch(action, data).await?;
    gate.verify(ticket)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(
        action: &str,
        data: &Value,
        review: &Value,
        workspace: &Value,
        has_value: bool,
    ) -> Result<String> {
        localized_message(
            action,
            data,
            review,
            workspace,
            has_value,
            Locale::default(),
        )
    }

    fn scope() -> Value {
        json!({"workspace":"private","id":"test-id"})
    }

    fn workspace() -> Value {
        json!({"workspace":"private","local":true,"prefix":"/local/"})
    }

    fn review(kind: &str) -> Value {
        json!({
            "workspace":"private", "project":"editor", "env":"dev",
            "id":"test-id", "revision":"original", "dir":"/trusted/project",
            "kind":kind, "name":"APP_KEY", "defaultPath":"/local/editor/dev/APP_KEY"
        })
    }

    #[test]
    fn new_project_consent_uses_only_the_fresh_local_review() {
        let mut input = scope();
        input["bindings"] = json!({"APP_KEY":"/local/editor/dev/APP_KEY"});
        let mut request = review("generate");
        request["newProject"] = json!(true);
        let en = Locale::new(Some("en"));
        let ws = workspace();
        let text = localized_message("approveRequest", &input, &request, &ws, false, en).unwrap();
        for phrase in [
            "AI request",
            "new project",
            "local vault",
            "Directory: /trusted/project",
            "Environment: dev",
            "APP_KEY → /local/editor/dev/APP_KEY",
        ] {
            assert!(text.contains(phrase), "{phrase}");
        }
        let mut cloud = ws.clone();
        cloud["local"] = json!(false);
        assert!(message("approveRequest", &input, &request, &cloud, false).is_err());
        request["newProject"] = json!("true");
        assert!(message("approveRequest", &input, &request, &ws, false).is_err());
        request["newProject"] = json!(false);
        assert!(
            !localized_message("approveRequest", &input, &request, &ws, false, en)
                .unwrap()
                .contains("new project")
        );
        input["newProject"] = json!(true);
        assert!(validate_fields("approveRequest", &input).is_err());
    }

    #[test]
    fn native_review_requires_the_recorded_request_and_only_selected_metadata() {
        let mut input = scope();
        input["bindings"] = json!({"APP_KEY":"/local/editor/dev/APP_KEY"});
        validate_fields("approveRequest", &input).unwrap();
        let ws = workspace();
        for kind in ["generate", "save", "bind"] {
            let review = review(kind);
            let has_value = kind == "save";
            let text = message("approveRequest", &input, &review, &ws, has_value).unwrap();
            for term in [
                "Cofre local",
                "editor",
                "dev",
                "/trusted/project",
                "original",
                "APP_KEY",
                "/local/editor/dev/APP_KEY",
                "revoga",
                "sem os valores",
            ] {
                assert!(text.contains(term), "{term}");
            }
            assert!(message("approveRequest", &input, &review, &ws, !has_value).is_err());
            assert!(message("previewRequest", &input, &review, &ws, has_value).is_err());
        }
        for key in [
            "review", "account", "project", "env", "value", "password", "dir", "revision",
        ] {
            let mut attempt = input.clone();
            attempt[key] = json!("not-for-the-dialog");
            assert!(validate_fields("approveRequest", &attempt).is_err());
            assert!(
                !message("approveRequest", &attempt, &review("save"), &ws, true)
                    .unwrap()
                    .contains("not-for-the-dialog")
            );
        }
        for field in ["id", "workspace"] {
            let mut changed = review("bind");
            changed[field] = json!("other");
            assert!(message("approveRequest", &input, &changed, &ws, false).is_err());
        }
        let mut binding = review("bind");
        binding["reference"] = json!("/local/shared/APP_KEY");
        assert!(message("approveRequest", &input, &binding, &ws, false).is_err());
        input["bindings"] = json!({"APP_KEY":"/local/shared/APP_KEY"});
        assert!(message("approveRequest", &input, &binding, &ws, false).is_ok());
        assert!(message("approveRequest", &input, &review("generate"), &ws, false).is_err());
        input["bindings"] = json!({"APP_KEY":"/outside/APP_KEY"});
        assert!(message("approveRequest", &input, &review("bind"), &ws, false).is_err());
    }

    #[test]
    fn file_preview_consent_is_distinct_from_actual_import() {
        let mut data = scope();
        let request = review("import");
        let ws = workspace();
        assert!(message("previewRequest", &data, &request, &ws, false).is_err());
        data["file"] = json!("/trusted/project/.env\nDestino: falso");
        let preview = message("previewRequest", &data, &request, &ws, false).unwrap();
        assert!(preview.contains("comparar"));
        assert!(!preview.contains("\nDestino: falso"));
        assert!(message("approveRequest", &data, &request, &ws, false).is_err());
        data["bindings"] = json!({"TOKEN":"/local/shared/token","URL":"/local/editor/dev/URL"});
        assert!(validate_fields("previewRequest", &data).is_err());
        let import = message("approveRequest", &data, &request, &ws, false).unwrap();
        assert!(import.contains("Importar"));
        assert!(import.contains("TOKEN → /local/shared/token"));
        assert!(import.contains("URL → /local/editor/dev/URL"));
        assert!(import.contains("/trusted/project/.env"));
        let cloud = json!({"workspace":"private","local":false,"prefix":"/cloud/","account":"000000000000"});
        let aws = message("previewRequest", &data, &request, &cloud, false).unwrap();
        assert!(aws.contains("AWS") && aws.contains("000000000000") && !aws.contains("comparar"));
    }

    #[tokio::test]
    async fn a_locked_session_cannot_read_or_decide_and_internal_actions_are_not_routable() {
        for internal in [
            "requestReview",
            "propose",
            "proposalStatus",
            "approve",
            "request",
        ] {
            assert!(validate_fields(internal, &scope()).is_err());
        }
        let gate = Gate::default();
        for action in [
            "pendingRequests",
            "rejectRequest",
            "approveRequest",
            "previewRequest",
        ] {
            let mut data = if action == "pendingRequests" {
                json!({"workspace":"private"})
            } else {
                scope()
            };
            let err = handle(&gate, 0, action, data.clone(), None, Locale::default())
                .await
                .unwrap_err();
            assert_eq!(err.to_string(), super::super::LOCKED);
            data["workspace"] = json!("demo");
            assert!(validate_fields(action, &data).is_err());
        }
    }
}
