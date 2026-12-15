//! Build native consent using the fresh inbox. The WebView can choose only
//! IDs, files and bindings available in an in-process preview. No MCP tool
//! or cloud provider can invoke this handler.
use super::{confirm, destination, get, Gate, Locale};
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::{collections::HashSet, path::Path};
use vaultcenter_core::{dispatch, provider};

const INVALID: &str = "Pedido inválido. Atualize a lista de pedidos da IA.";

fn item_summary(item: &Value, req: &Value, ws: &Value, locale: Locale) -> Result<String> {
    ensure!(
        ws["local"] == true
            && ws["demo"] == false
            && get(req, "workspace")? == get(ws, "workspace")?
            && get(item, "id")? == get(req, "id")?
            && req["env"] == "dev",
        INVALID
    );
    let project = get(req, "project")?;
    let dir = get(req, "dir")?;
    let bindings = item["bindings"].as_object().context(INVALID)?;
    ensure!(!bindings.is_empty() && bindings.len() <= 512, INVALID);
    let prefix = get(ws, "prefix")?;
    let destination = format!("{}/{project}/dev/", prefix.trim_end_matches('/'));
    let source = match get(req, "kind")? {
        "import" => {
            let f = get(item, "file")?;
            ensure!(
                Path::new(f).is_absolute() && Path::new(f).starts_with(dir),
                INVALID
            );
            f
        }
        "bind" => {
            ensure!(item.get("file").is_none() && bindings.len() == 1, INVALID);
            dir
        }
        _ => anyhow::bail!(INVALID),
    };
    ensure!(!source.chars().any(|c| c.is_control() || matches!(c, '\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')),INVALID);
    let mut names = Vec::new();
    for (name, value) in bindings {
        let path = value.as_str().context(INVALID)?;
        ensure!(
            provider::authorized(prefix, path)
                && !name.is_empty()
                && name.bytes().all(|b| b == b'_' || b.is_ascii_alphanumeric()),
            INVALID
        );
        if req["kind"] == "bind" {
            ensure!(
                get(req, "name")? == name && get(req, "reference")? == path,
                INVALID
            );
            names.push(format!("{name} → {}", path.escape_debug()));
        } else {
            ensure!(
                path == format!("{destination}{}", name.to_ascii_lowercase()),
                INVALID
            );
            names.push(name.to_owned());
        }
    }
    // Group default paths by their common prefix. The full destination for
    // each variable is also visible in the native review before consent.
    let mut text = format!(
        "{} · dev · {} ({})\n{}\n{}",
        project.escape_debug(),
        locale.label("Vínculos"),
        names.len(),
        source.escape_debug(),
        names.join(", ")
    );
    if req["kind"] == "import" {
        text.push_str(&format!(" → {}", destination.escape_debug()));
    }
    Ok(text)
}

pub(super) async fn handle(
    gate: &Gate,
    ticket: u64,
    action: &str,
    mut data: Value,
    locale: Locale,
) -> Result<Value> {
    let fields = data.as_object_mut().context(INVALID)?;
    fields.remove("password");
    ensure!(
        fields.len() == 2 && fields.contains_key("workspace") && fields.contains_key("items"),
        INVALID
    );
    let workspace = destination(action, &data).await?;
    ensure!(
        workspace["local"] == true && workspace["demo"] == false,
        "Escolha o cofre local."
    );
    let items = data["items"].as_array().context(INVALID)?;
    ensure!((1..=20).contains(&items.len()), INVALID);
    gate.verify(ticket)?;
    if action == "approveBatch" {
        let mut unique = HashSet::new();
        let mut lines = vec![format!(
            "{} · {} ({})",
            locale.label("Cofre local"),
            locale.label("Pedido da IA"),
            items.len()
        )];
        let mut creates = false;
        for item in items {
            let id = get(item, "id")?;
            ensure!(unique.insert(id), INVALID);
            let review = dispatch(
                "requestReview",
                json!({"workspace":workspace["workspace"],"id":id}),
            )
            .await?;
            creates |= review["newProject"] == true;
            lines.push(item_summary(item, &review, &workspace, locale)?);
        }
        if creates {
            lines.push(locale.notice("O novo projeto também será cadastrado no cofre local com a pasta e o ambiente exibidos."));
        }
        lines.push(
            locale.notice(
                "Salvar vínculos do projeto. Alterações revogam as permissões dos comandos.",
            ),
        );
        gate.verify(ticket)?;
        confirm(lines.join("\n\n"), locale).await?;
        gate.verify(ticket)?;
    } else {
        ensure!(action == "previewBatch", INVALID);
    }
    let out = dispatch(action, data).await?;
    gate.verify(ticket)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn consent_matches_local_scope_and_rejects_redirects() {
        let ws = json!({"workspace":"local","prefix":"/local/","local":true,"demo":false});
        let item = json!({"id":"i","file":"/x/.env","previewId":"opaque","bindings":{"API_KEY":"/local/demo/dev/api_key"}});
        let req = json!({"id":"i","workspace":"local","env":"dev","dir":"/x","project":"demo","kind":"import"});
        let message = item_summary(&item, &req, &ws, Locale::default()).unwrap();
        assert!(
            message.contains("API_KEY")
                && message.contains("/x/.env")
                && !message.contains("opaque")
        );
        for (field, bad) in [
            ("file", json!("/y/.env")),
            ("id", json!("other")),
            ("file", json!("/x/.env\nhidden")),
            ("bindings", json!({"API_KEY":"/local/other/dev/api_key"})),
        ] {
            let mut attempt = item.clone();
            attempt[field] = bad;
            assert!(item_summary(&attempt, &req, &ws, Locale::default()).is_err());
        }
        for (field, bad) in [("kind", "save"), ("env", "prod"), ("workspace", "other")] {
            let mut different = req.clone();
            different[field] = json!(bad);
            assert!(item_summary(&item, &different, &ws, Locale::default()).is_err());
        }
    }
    #[test]
    fn binding_cannot_change_the_reviewed_reference() {
        let ws = json!({"workspace":"local","prefix":"/local/","local":true,"demo":false});
        let req = json!({"kind":"bind","env":"dev","dir":"/x","id":"i","project":"web","workspace":"local","name":"API_KEY","reference":"/local/api/dev/key"});
        let mut item = json!({"id":"i","bindings":{"API_KEY":"/local/api/dev/key"}});
        assert!(item_summary(&item, &req, &ws, Locale::default())
            .unwrap()
            .contains("/local/api/dev/key"));
        item["bindings"]["API_KEY"] = json!("/local/other");
        assert!(item_summary(&item, &req, &ws, Locale::default()).is_err());
    }
}
