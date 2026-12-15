//! MCP has exactly two entry points here: propose and proposalStatus. Only
//! the authenticated desktop supplies a reviewed decision or a local value.
use crate::{
    check_bindings, check_path, dotenv, field, identifier, import_values, project,
    provider::{Provider, Workspace},
    store::{Bindings, Project, Request, Store},
    transfer,
};
use anyhow::{bail, ensure, Context, Result};
use rand_core::{OsRng, RngCore};
use serde_json::{json, Value};
use std::{fmt::Write, path::Path};
use zeroize::Zeroizing;

const INVALID: &str = "Pedido inválido. Revise a operação e o destino.";
const MAX_COMPARE: usize = 60;

#[path = "batch.rs"]
mod batch;

#[cfg(test)]
mod tests;

fn only(data: &Value, allowed: &[&str]) -> Result<()> {
    ensure!(
        data.as_object()
            .is_some_and(|map| map.keys().all(|key| allowed.contains(&key.as_str()))),
        INVALID
    );
    Ok(())
}

fn new_path(w: &Workspace, project: &str, env: &str, name: &str) -> String {
    format!(
        "{}/{project}/{env}/{}",
        w.prefix.trim_end_matches('/'),
        name.to_ascii_lowercase()
    )
}

fn propose(store: &mut Store, w: &Workspace, data: &Value) -> Result<Value> {
    only(
        data,
        &[
            "workspace",
            "project",
            "env",
            "revision",
            "kind",
            "name",
            "reference",
        ],
    )?;
    let p = project(store, w, data)?;
    ensure!(field(data, "revision")? == p.revision, INVALID);
    propose_for(store, w, &p, data, None)
}

pub(crate) fn propose_for(
    store: &mut Store,
    w: &Workspace,
    p: &Project,
    data: &Value,
    pinned_id: Option<&str>,
) -> Result<Value> {
    let kind = field(data, "kind")?;
    let name = match kind {
        "generate" | "save" | "bind" => {
            let name = field(data, "name")?;
            ensure!(
                dotenv::valid_name(name) && !name.bytes().any(|b| b.is_ascii_lowercase()),
                INVALID
            );
            ensure!(
                !p.bindings
                    .keys()
                    .any(|existing| existing.eq_ignore_ascii_case(name)),
                "Esse nome já está vinculado. Revise o projeto."
            );
            if kind != "bind" {
                check_path(w, &new_path(w, &p.project, &p.env, name))?;
            }
            Some(name)
        }
        "import" if data.get("name").is_none() => None,
        _ => bail!(INVALID),
    };
    let reference = match data.get("reference") {
        Some(Value::String(path)) if kind == "bind" => {
            check_path(w, path)?;
            Some(path.as_str())
        }
        None => None,
        _ => bail!(INVALID),
    };
    store.enqueue(&w.workspace, p, kind, name, reference, pinned_id)
}

fn view(req: &Request, w: &Workspace) -> Result<Value> {
    let mut out = json!(req);
    if req.new_project() {
        ensure!(w.local && req.env == "dev", INVALID);
        out["newProject"] = json!(true);
    }
    if matches!(req.kind.as_str(), "generate" | "save") {
        let name = req.name.as_deref().context(INVALID)?;
        let path = new_path(w, &req.project, &req.env, name);
        check_path(w, &path)?;
        out["defaultPath"] = json!(path);
    }
    Ok(out)
}

fn generate() -> Result<Zeroizing<String>> {
    let mut bytes = Zeroizing::new([0u8; 32]);
    OsRng
        .try_fill_bytes(bytes.as_mut())
        .map_err(|_| anyhow::anyhow!("Gerador seguro indisponível."))?;
    let mut value = Zeroizing::new(String::with_capacity(64));
    for byte in bytes.iter() {
        write!(value, "{byte:02x}")?;
    }
    Ok(value)
}

fn preview_scope(req: &Request) -> String {
    // ':' is forbidden in workspace names. Normal import previews and those
    // belonging to other requests cannot be substituted for this decision.
    format!("request:{}:{}", req.id, req.revision)
}

async fn preview(
    req: &Request,
    p: &Project,
    w: &Workspace,
    file: &str,
    provider: Option<&Provider>,
) -> Result<Value> {
    let (mut rows, values) =
        transfer::preview_in(&preview_scope(req), file, Some(Path::new(&p.dir)))?;
    let rows = rows.as_array_mut().context(INVALID)?;
    for row in &mut *rows {
        let name = field(row, "name")?;
        let path = p
            .bindings
            .get(name)
            .cloned()
            .unwrap_or_else(|| new_path(w, &p.project, &p.env, name));
        row["defaultPath"] = json!(path);
        row["matchPath"] = Value::Null;
    }
    // Only the owner sees equality hints. No background decryption or AWS scan.
    if let Some(provider) = provider {
        let meta = provider.list().await?;
        if meta.len() > MAX_COMPARE {
            for row in &mut *rows {
                row["comparisonLimited"] = json!(true);
            }
        }
        for key in meta.into_iter().take(MAX_COMPARE) {
            let current = provider.read(&key.path, Some(key.version)).await?;
            for row in &mut *rows {
                let name = field(row, "name")?;
                if row["matchPath"].is_null() && !current.is_empty() && values[name] == current {
                    row["matchPath"] = json!(key.path);
                }
            }
        }
    }
    Ok(Value::Array(std::mem::take(rows)))
}

fn selection(
    w: &Workspace,
    p: &Project,
    req: &Request,
    data: &Value,
    secret: &str,
) -> Result<Bindings> {
    let bindings: Bindings =
        serde_json::from_value(data["bindings"].clone()).map_err(|_| anyhow::anyhow!(INVALID))?;
    ensure!(!bindings.is_empty(), INVALID);
    check_bindings(w, &bindings)?;
    if req.kind == "save" {
        ensure!(
            !secret.is_empty() && secret.len() <= 4096 && !secret.contains('\0'),
            "Informe um valor de 1 a 4096 bytes, sem caracteres nulos."
        );
    } else {
        ensure!(data.get("value").is_none() && secret.is_empty(), INVALID);
    }
    if req.kind != "import" {
        let name = req.name.as_deref().context(INVALID)?;
        let selected = bindings.get(name).context(INVALID)?;
        ensure!(
            bindings.len() == 1 && data.get("file").is_none() && !p.bindings.contains_key(name),
            INVALID
        );
        match req.kind.as_str() {
            "bind" => ensure!(
                req.reference.as_ref().is_none_or(|path| path == selected),
                INVALID
            ),
            "generate" | "save" => {
                ensure!(*selected == new_path(w, &p.project, &p.env, name), INVALID)
            }
            _ => bail!(INVALID),
        }
    }
    let mut combined = p.bindings.clone();
    for (name, path) in &bindings {
        ensure!(
            combined.get(name).is_none_or(|old| old == path),
            "O pedido não pode substituir um vínculo existente."
        );
        combined.insert(name.clone(), path.clone());
    }
    check_bindings(w, &combined)?;
    Ok(bindings)
}

async fn approve(
    store: &mut Store,
    w: &Workspace,
    req: &Request,
    p: &Project,
    data: &Value,
    secret: Zeroizing<String>,
    provider: &Provider,
) -> Result<Value> {
    let bindings = selection(w, p, req, data, &secret)?;
    let values = if req.kind == "import" {
        Some(transfer::selected(
            &preview_scope(req),
            field(data, "file")?,
            &p.dir,
            &bindings,
        )?)
    } else {
        None
    };
    commit(
        store,
        w,
        req,
        provider,
        Prepared {
            bindings,
            values,
            secret,
            binding_version: None,
        },
    )
    .await
}

/// Both the native batch and the individual review consume a pinned preview
/// before claiming the request. A batch stages every selection first.
struct Prepared {
    bindings: Bindings,
    values: Option<dotenv::Values>,
    secret: Zeroizing<String>,
    binding_version: Option<i64>,
}

async fn commit(
    store: &mut Store,
    w: &Workspace,
    req: &Request,
    provider: &Provider,
    prepared: Prepared,
) -> Result<Value> {
    let Prepared {
        bindings,
        values,
        secret,
        binding_version,
    } = prepared;
    let path = bindings.values().next().context(INVALID)?;
    if req.kind == "bind" {
        ensure!(
            provider.list().await?.iter().any(|key| {
                key.path == *path && binding_version.is_none_or(|version| version == key.version)
            }),
            "A chave não está disponível neste cofre. Revise o destino."
        );
    }

    // Writers compete for one durable claim, even across app instances.
    // Provider calls cannot be safely replayed after a timeout or crash.
    let mut reserved = store.claim(req, &bindings)?;
    let result = async {
        match req.kind.as_str() {
            "import" => {
                // A reused reference must still exist. Only project-specific
                // destinations for selected variables may be newly created.
                let fresh: std::collections::BTreeSet<_> = bindings
                    .keys()
                    .map(|name| new_path(w, &req.project, &req.env, name))
                    .collect();
                reserved.extend(
                    bindings
                        .values()
                        .filter(|path| !fresh.contains(*path))
                        .cloned(),
                );
                import_values(
                    store,
                    w,
                    provider,
                    values.as_ref().context(INVALID)?,
                    &reserved,
                )
                .await?;
            }
            "generate" => {
                provider.put(path, &generate()?, 0).await?;
            }
            "save" => {
                provider.put(path, &secret, 0).await?;
            }
            "bind" => (),
            _ => bail!(INVALID),
        }
        store
            .finish(req, &bindings)
            .context("Confira as chaves e os vínculos antes de fazer outro pedido.")
    }
    .await;
    if result.is_err() {
        store.fail_request(req)?;
    }
    result
}

async fn decision(
    store: &mut Store,
    w: &Workspace,
    action: &str,
    data: &Value,
    secret: Zeroizing<String>,
) -> Result<Value> {
    let id = field(data, "id")?;
    if action == "rejectRequest" {
        return store.reject(&w.workspace, id);
    }
    let req = store.pending(&w.workspace, id)?;
    let review = view(&req, w)?;
    let p = store.request_project(&req)?;
    check_bindings(w, &p.bindings)?;
    if action == "requestReview" {
        return Ok(review);
    }
    ensure!(
        review == data["review"],
        "O pedido mudou. Revise o destino novamente."
    );
    if action == "previewRequest" {
        ensure!(req.kind == "import", INVALID);
        let provider = if w.local {
            Some(Provider::new(w).await?)
        } else {
            None
        };
        return preview(&req, &p, w, field(data, "file")?, provider.as_ref()).await;
    }
    ensure!(action == "approveRequest", INVALID);
    let provider = Provider::new(w).await?;
    approve(store, w, &req, &p, data, secret, &provider).await
}

pub(super) async fn handle(
    store: &mut Store,
    w: &Workspace,
    action: &str,
    data: &Value,
    secret: Zeroizing<String>,
) -> Result<Value> {
    ensure!(!w.demo, "Use um cofre real para pedidos da IA.");
    let slug = &w.workspace;
    match action {
        "previewBatch" | "approveBatch" => batch::handle(store, w, action, data).await,
        "propose" => propose(store, w, data),
        "proposalStatus" => {
            only(data, &["workspace", "project", "env", "id"])?;
            store.receipt(
                slug,
                identifier(data, "project")?,
                identifier(data, "env")?,
                identifier(data, "id")?,
            )
        }
        "pendingRequests" => Ok(Value::Array(
            store
                .inbox(slug)?
                .iter()
                .map(|r| view(r, w))
                .collect::<Result<_>>()?,
        )),
        "requestReview" => decision(store, w, action, data, secret).await,
        "previewRequest" | "approveRequest" | "rejectRequest" => {
            let id = identifier(data, "id")?;
            let item = store.pending(slug, id)?;
            let result = decision(store, w, action, data, secret).await;
            let target = format!("{}/{}/{} · {}", item.project, item.env, item.kind, item.id);
            store
                .record(slug, action, &target, result.is_ok())
                .context("Confira o estado do pedido. Não consegui registrar o evento.")?;
            result
        }
        _ => bail!(INVALID),
    }
}
