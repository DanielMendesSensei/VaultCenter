//! Public entry points for the desktop, CLI and metadata-only integrations.
//! Secret material is returned only by the explicit privileged read API.
pub mod access;
mod compare;
mod dotenv;
mod local;
pub mod project_map;
pub mod provider;
mod requests;
pub mod review_signal;
pub mod temporary;
pub use local::rotation;
mod runtime;
mod store;
#[cfg(test)]
mod tests;
mod transfer;

use anyhow::{bail, ensure, Context, Result};
use provider::{Meta, Provider, Workspace};
use serde_json::{json, Value};
use std::{collections::BTreeMap, path::Path};
use store::{Bindings, Project, Store, Versions};
use zeroize::Zeroizing;

#[cfg(target_os = "linux")]
pub use local::{apps, portable};
pub use store::data_dir;

fn field<'a>(data: &'a Value, key: &str) -> Result<&'a str> {
    data.get(key)
        .and_then(Value::as_str)
        .with_context(|| format!("Campo obrigatório: {key}."))
}

fn number(data: &Value, key: &str, min: i64) -> Result<i64> {
    data.get(key)
        .and_then(Value::as_i64)
        .filter(|v| *v >= min)
        .with_context(|| format!("Versão inválida: {key}."))
}

fn identifier<'a>(data: &'a Value, key: &str) -> Result<&'a str> {
    let s = field(data, key)?;
    ensure!(
        (1..=64).contains(&s.len())
            && s != "."
            && s != ".."
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b)),
        "Use de 1 a 64 letras sem acentos, números, ponto, hífen ou sublinhado em {key}."
    );
    Ok(s)
}

fn valid_path(path: &str) -> bool {
    path.starts_with('/')
        && path.len() <= 1011
        && path[1..].split('/').all(|segment| {
            !segment.is_empty()
                && segment != "."
                && segment != ".."
                && segment
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
        })
}

fn check_path(w: &Workspace, path: &str) -> Result<()> {
    ensure!(
        provider::authorized(&w.prefix, path),
        "O caminho precisa estar dentro do prefixo cadastrado, sem segmentos vazios ou relativos."
    );
    Ok(())
}

fn proposed_workspace(data: &Value) -> Result<Workspace> {
    let slug = identifier(data, "workspace")?.to_owned();
    let demo = data.get("demo").and_then(Value::as_bool).unwrap_or(false);
    ensure!(
        demo == (slug == "demo"),
        "O identificador demo é exclusivo da demonstração."
    );
    if demo {
        return Ok(Workspace {
            workspace: slug,
            profile: "demo".into(),
            region: "us-east-1".into(),
            account: "000000000000".into(),
            prefix: "/demo/".into(),
            demo: true,
            local: false,
            kms_key_id: None,
        });
    }
    let account = field(data, "account")?;
    let profile = field(data, "profile")?;
    let region = field(data, "region")?;
    let requested = field(data, "prefix")?;
    let prefix = requested.trim_end_matches('/');
    ensure!(
        account.len() == 12 && account.bytes().all(|b| b.is_ascii_digit()),
        "Informe os 12 dígitos da conta AWS."
    );
    ensure!(
        !profile.is_empty() && profile.len() <= 128 && !profile.chars().any(char::is_control),
        "Perfil AWS inválido."
    );
    ensure!(
        !region.is_empty()
            && region.len() <= 64
            && region
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-'),
        "Região AWS inválida."
    );
    ensure!(
        requested == "/" || (valid_path(prefix) && !requested.contains("//")),
        "Defina um prefixo absoluto para a conta."
    );
    let kms_key_id = match data.get("kmsKeyId") {
        None | Some(Value::Null) => None,
        Some(Value::String(key)) if key.is_empty() => None,
        Some(Value::String(key)) => {
            provider::validate_kms(key, region, account)?;
            Some(key.clone())
        }
        _ => bail!("Chave KMS inválida."),
    };
    Ok(Workspace {
        workspace: slug,
        demo,
        local: false,
        kms_key_id,
        account: account.into(),
        region: region.into(),
        profile: profile.into(),
        prefix: format!("{prefix}/"),
    })
}

fn check_bindings(w: &Workspace, bindings: &Bindings) -> Result<()> {
    ensure!(
        bindings.len() <= 512,
        "Máximo de 512 vínculos por ambiente."
    );
    let mut names = std::collections::HashSet::new();
    for (name, path) in bindings {
        ensure!(dotenv::valid_name(name), "Nome de variável inválido.");
        ensure!(
            names.insert(name.to_ascii_uppercase()),
            "Nomes de variáveis ambíguos por maiúsculas e minúsculas."
        );
        check_path(w, path)?;
    }
    Ok(())
}

fn proposed_project(w: &Workspace, data: &Value) -> Result<Project> {
    let bindings = serde_json::from_value::<Bindings>(data["bindings"].clone())
        .map_err(|_| anyhow::anyhow!("Vínculos inválidos. Informe nomes e caminhos."))?;
    check_bindings(w, &bindings)?;
    Ok(Project {
        project: identifier(data, "project")?.to_owned(),
        env: identifier(data, "env")?.to_owned(),
        dir: runtime::directory(field(data, "dir")?, w.demo)?,
        bindings,
        ..Project::default()
    })
}

fn project(store: &Store, w: &Workspace, data: &Value) -> Result<Project> {
    let p = store.project(
        &w.workspace,
        identifier(data, "project")?,
        identifier(data, "env")?,
    )?;
    check_bindings(w, &p.bindings)?;
    if let Some(revision) = data.get("revision") {
        ensure!(
            revision.as_str() == Some(p.revision.as_str()),
            "O projeto mudou. Atualize e revise os vínculos."
        );
    }
    Ok(p)
}

fn argv(data: &Value) -> Result<Vec<String>> {
    let cmd = serde_json::from_value::<Vec<String>>(data["command"].clone())
        .map_err(|_| anyhow::anyhow!("Informe o comando como lista de argumentos."))?;
    runtime::validate_command(&cmd)?;
    Ok(cmd)
}

fn versions_for(project: &Project, meta: Vec<Meta>) -> Versions {
    let paths: BTreeMap<_, _> = meta.into_iter().map(|m| (m.path, m.version)).collect();
    project
        .bindings
        .iter()
        .filter_map(|(name, path)| paths.get(path).map(|v| (name.clone(), *v)))
        .collect()
}

fn report(project: &Project, versions: &Versions) -> Value {
    let missing: Vec<_> = project
        .bindings
        .keys()
        .filter(|k| !versions.contains_key(*k))
        .collect();
    let outdated: Vec<_> = versions
        .iter()
        .filter_map(|(name, version)| {
            project
                .versions
                .get(name)
                .filter(|v| *v != version)
                .map(|_| name)
        })
        .collect();
    json!({"ok": missing.is_empty() && outdated.is_empty(), "missing": missing, "outdated": outdated})
}

// Resolve each distinct referenced parameter once, pinned to its observed
// version. Two aliases cannot silently receive different values during rotation.
async fn resolve_values(
    provider: &Provider,
    p: &Project,
    versions: &Versions,
) -> Result<dotenv::Values> {
    ensure!(
        versions.len() == p.bindings.len(),
        "Há parâmetros ausentes. Confira o diagnóstico do projeto."
    );
    let mut by_path = dotenv::Values::new();
    let mut out = dotenv::Values::new();
    for (name, path) in &p.bindings {
        if !by_path.contains_key(path) {
            let secret = provider.read(path, Some(versions[name])).await?;
            ensure!(
                !secret.contains('\0'),
                "Uma variável contém caracteres incompatíveis."
            );
            by_path.insert(path.clone(), secret);
        }
        out.insert(name.clone(), by_path[path].clone());
    }
    Ok(out)
}

async fn import(store: &mut Store, w: &Workspace, data: &Value) -> Result<Value> {
    ensure!(!w.demo, "Use um cofre real para importar um arquivo.");
    let mut p = proposed_project(w, data)?;
    let selected = transfer::selected(&w.workspace, field(data, "file")?, &p.dir, &p.bindings)?;
    let count = p.bindings.len();
    store.plan_import(&w.workspace, &mut p)?;
    check_bindings(w, &p.bindings)?;
    let provider = Provider::new(w).await?;
    let total = import_values(store, w, &provider, &selected, &Default::default()).await?;
    store
        .bind(&w.workspace, &p, true)
        .context("Chaves gravadas. Revise os vínculos antes de repetir a importação.")?;
    if w.local {
        store.record(&w.workspace, "importLocal", &p.project, true)?;
    }
    Ok(json!({"imported": count, "created": total}))
}

async fn import_values(
    store: &mut Store,
    w: &Workspace,
    provider: &Provider,
    selected: &dotenv::Values,
    must_exist: &std::collections::BTreeSet<String>,
) -> Result<usize> {
    if w.local {
        return provider.import_local(selected, must_exist);
    }
    let meta = provider.list().await?;
    let mut new = Vec::new();
    // Check all conflicting paths before the first write. AWS does not
    // provide a transaction across multiple SSM parameters.
    for (path, value) in selected {
        if let Some(remote) = meta.iter().find(|m| m.path == *path) {
            let current = provider.read(path, Some(remote.version)).await?;
            ensure!(
                *value == current,
                "Já existe um valor diferente para {path}. Nada foi importado."
            );
        } else {
            ensure!(
                !must_exist.contains(path),
                "Uma referência já vinculada está ausente. Revise o cofre antes de prosseguir."
            );
            new.push((path, value));
        }
    }
    let total = new.len();
    for (done, (path, value)) in new.into_iter().enumerate() {
        let put = provider.put(path, value, 0).await;
        store.record(&w.workspace, "importKey", path, put.is_ok())?;
        if put.is_err() {
            bail!("Importação interrompida após {done} de {total} criações confirmadas. Confira a AWS e refaça a prévia. Os vínculos locais foram preservados.");
        }
    }
    Ok(total)
}

fn review_command(store: &mut Store, w: &Workspace, data: &Value, approve: bool) -> Result<Value> {
    let p = project(store, w, data)?;
    ensure!(
        field(data, "revision")? == p.revision,
        "Atualize a revisão do projeto."
    );
    let cmd = argv(data)?;
    let ttl = match data.get("ttlMinutes") {
        None => 60,
        Some(_) => number(data, "ttlMinutes", 1)?,
    };
    ensure!(ttl <= 1440, "A autorização pode durar até 1440 minutos.");
    let target = runtime::prepare(&p, &cmd, w.demo)?.target;
    let mut review = json!({
        "workspace":w.workspace, "project":p.project, "env":p.env,
        "revision":p.revision, "dir":p.dir, "bindings":p.bindings,
        "command":cmd, "ttlMinutes":ttl, "executable":target.executable,
        "digest":target.digest, "directoryId":target.directory_id,
    });
    let response = if approve {
        Some(field(data, "reviewId")?)
    } else {
        None
    };
    let ticket = runtime::review_ticket(&review, response)?;
    review["reviewId"] = json!(ticket);
    if !approve {
        return Ok(review);
    }
    ensure!(
        *data == review,
        "A autorização mudou. Revise o programa, a pasta e os vínculos novamente."
    );
    let expires = store.approve(&w.workspace, &p, &cmd, &target, ttl)?;
    Ok(json!({"ok":true, "expires":expires}))
}

async fn run(store: &mut Store, w: &Workspace, data: &Value) -> Result<Value> {
    let p = project(store, w, data)?;
    let cmd = argv(data)?;
    let grant = store.approved(&w.workspace, &p, &cmd)?;
    let channel = if data["agent"] == true {
        runtime::Channel::Agent
    } else if data["quiet"] == false {
        runtime::Channel::Foreground
    } else {
        runtime::Channel::Quiet
    };
    channel.validate(&p)?;
    ensure!(
        runtime::prepare(&p, &cmd, w.demo)?.target == grant.target,
        "O programa ou a pasta mudou desde a aprovação. Revise o comando."
    );
    let provider = Provider::new(w).await?;
    let versions = versions_for(&p, provider.list().await?);
    ensure!(
        versions.len() == p.bindings.len(),
        "Faltam parâmetros para iniciar o projeto."
    );
    if w.demo {
        store.launch(&w.workspace, &p, &cmd, &grant, || Ok(()))?;
        store.launched(&p, &versions)?;
        return Ok(json!({"code":0}));
    }
    let values = resolve_values(&provider, &p, &versions).await?;
    // Account authentication can pause this operation while a grant changes.
    let prepared = runtime::prepare(&p, &cmd, false)?;
    ensure!(
        prepared.target == grant.target,
        "O programa ou a pasta mudou. Revise a autorização."
    );
    let mut child = store.launch(&w.workspace, &p, &cmd, &grant, || {
        runtime::spawn(&p, &cmd, prepared, &values, channel)
    })?;
    drop(values);
    store.launched(&p, &versions)?;
    let status = channel.wait(&mut child).await?;
    if w.local {
        store.checked_use(&p, &versions, status.success())?;
    }
    Ok(json!({"code":status.code().unwrap_or(1)}))
}

async fn execute(
    store: &mut Store,
    w: &Workspace,
    action: &str,
    data: &Value,
    secret: Zeroizing<String>,
) -> Result<Value> {
    let slug = &w.workspace;
    match action {
        "addWorkspace" => {
            Provider::new(w).await?;
            store.add(w)?;
            Ok(json!(w))
        }
        "list" => Ok(json!(Provider::new(w).await?.list().await?)),
        "history" | "save" | "restore" => {
            let path = field(data, "path")?;
            check_path(w, path)?;
            let provider = Provider::new(w).await?;
            if action == "history" {
                return Ok(json!(provider.history(path).await?));
            }
            let current = number(
                data,
                "expectedVersion",
                if action == "restore" { 1 } else { 0 },
            )?;
            let value = if action == "restore" {
                let version = number(data, "version", 1)?;
                ensure!(version < current, "Escolha uma versão anterior à atual.");
                provider.read(path, Some(version)).await?
            } else if w.demo {
                Zeroizing::new("demo".to_owned())
            } else {
                secret
            };
            ensure!(
                w.demo || (!value.is_empty() && value.len() <= 4096 && !value.contains('\0')),
                "Informe um valor de 1 a 4096 bytes, sem caracteres nulos."
            );
            Ok(json!({"version": provider.put(path, &value, current).await?}))
        }
        "projects" => Ok(json!(store.projects(slug)?)),
        "compare" => compare::inspect(w, store.projects(slug)?).await,
        "bind" => {
            let p = proposed_project(w, data)?;
            Ok(json!(store.bind(slug, &p, false)?))
        }
        "preview" => {
            ensure!(!w.demo, "Use um cofre real para ler arquivos.");
            transfer::preview(slug, field(data, "file")?)
        }
        "import" => import(store, w, data).await,
        "doctor" | "export" => {
            ensure!(
                !w.demo || action == "doctor",
                "Use um cofre real para exportar dados."
            );
            let p = project(store, w, data)?;
            let provider = Provider::new(w).await?;
            let versions = versions_for(&p, provider.list().await?);
            if action == "doctor" {
                return Ok(report(&p, &versions));
            }
            let values = resolve_values(&provider, &p, &versions).await?;
            ensure!(
                store.project(slug, &p.project, &p.env)?.revision == p.revision,
                "O projeto mudou. Confira os vínculos antes de exportar."
            );
            transfer::export(&p, field(data, "file")?, &values)?;
            Ok(json!({"count":values.len()}))
        }
        "review" | "approve" => review_command(store, w, data, action == "approve"),
        "revoke" => {
            let p = project(store, w, data)?;
            let cmd = argv(data)?;
            store.revoke(&p, &cmd)?;
            Ok(json!({"ok":true}))
        }
        "run" => run(store, w, data).await,
        "propose" | "proposalStatus" | "pendingRequests" | "requestReview" | "rejectRequest"
        | "previewRequest" | "approveRequest" | "previewBatch" | "approveBatch" => {
            requests::handle(store, w, action, data, secret).await
        }
        "request" => {
            let _p = project(store, w, data)?;
            ensure!(
                dotenv::valid_name(field(data, "name")?),
                "Nome de variável inválido."
            );
            Ok(json!({"ok":true}))
        }
        "audit" => Ok(json!(store.audit(slug)?)),
        _ => bail!("Ação desconhecida."),
    }
}

// Logging is deliberately allowlisted. In particular never persist a raw
// payload, command output, secret, file contents or a provider error.
fn audit_target(action: &str, w: &Workspace, data: &Value) -> Option<String> {
    match action {
        "addWorkspace" | "compare" | "backupLocal" | "recoverLocal" => Some(w.workspace.clone()),
        "history" | "save" | "restore" | "rotationPolicy" | "rotationRun" => {
            let path = field(data, "path").ok()?;
            check_path(w, path).ok()?;
            Some(path.into())
        }
        "bind" | "import" | "export" | "approve" | "revoke" | "run" | "request" | "doctor" => {
            let project = identifier(data, "project").ok()?;
            let env = identifier(data, "env").ok()?;
            if action == "request" {
                let name = field(data, "name").ok()?;
                return dotenv::valid_name(name).then(|| format!("{project}/{env}/{name}"));
            }
            Some(format!("{project}/{env}"))
        }
        _ => None,
    }
}

pub async fn dispatch(action: &str, data: Value) -> Result<Value> {
    dispatch_at(&data_dir()?, action, data).await
}

// 0.1 permitted any AWS alias, including "local". Never reinterpret a
// configured account or turn an offline default into an implicit AWS call.
fn ensure_local(store: &mut Store) -> Result<Vec<Workspace>> {
    let mut spaces = store.workspaces()?;
    if !spaces.iter().any(|s| s.local) {
        let mut slug = "local".to_owned();
        for n in 2.. {
            if !spaces.iter().any(|s| s.workspace == slug) {
                break;
            }
            slug = format!("local-{n}");
        }
        let w = Workspace::offline(slug);
        store.add(&w)?;
        spaces.push(w);
    }
    spaces.sort_by_key(|s| !s.local);
    ensure!(
        spaces.iter().filter(|s| s.local).count() == 1
            && spaces[0] == Workspace::offline(spaces[0].workspace.clone()),
        "Catálogo local inconsistente."
    );
    Ok(spaces)
}

async fn dispatch_at(home: &Path, action: &str, mut data: Value) -> Result<Value> {
    let secret = Zeroizing::new(match data.get_mut("value").map(Value::take) {
        Some(Value::String(value)) => value,
        _ => String::new(),
    });
    let phrase = Zeroizing::new(match data.get_mut("passphrase").map(Value::take) {
        Some(Value::String(value)) => value,
        _ => String::new(),
    });
    let mut store = Store::open(home)?;
    let spaces = ensure_local(&mut store)?;
    if action == "workspaces" {
        return Ok(json!(spaces));
    }
    let w = if action == "addWorkspace" {
        ensure!(
            data["workspace"] != spaces[0].workspace && data["local"] != true,
            "Esse nome pertence ao cofre local."
        );
        proposed_workspace(&data)?
    } else {
        store.workspace(identifier(&data, "workspace")?)?
    };
    let target = audit_target(action, &w, &data);
    let outcome = if matches!(action, "rotationList" | "rotationPolicy" | "rotationRun") {
        ensure!(w.local && !w.demo, "Escolha o cofre local.");
        let dir = home.to_owned();
        let action = action.to_owned();
        tokio::task::spawn_blocking(move || rotation::handle(&dir, &action, &data))
            .await
            .context("A operação no cofre foi interrompida.")?
    } else if matches!(action, "backupLocal" | "recoverLocal") {
        ensure!(
            w.local,
            "A recuperação e o backup são exclusivos do cofre local."
        );
        let file = std::path::PathBuf::from(field(&data, "file")?);
        let dir = home.to_owned();
        let backup = action == "backupLocal";
        tokio::task::spawn_blocking(move || {
            access::validate_passphrase(&phrase, "", false)?;
            let vault = local::Vault::open(&dir)?;
            let count = if backup {
                vault.backup(&file, &phrase)?
            } else {
                vault.recover(&file, &phrase)?
            };
            Ok(json!({"count":count}))
        })
        .await
        .context("A operação no cofre foi interrompida.")?
    } else {
        execute(&mut store, &w, action, &data, secret).await
    };
    if let Some(target) = target {
        let ok = outcome
            .as_ref()
            .is_ok_and(|v| v.get("code").and_then(Value::as_i64).unwrap_or_default() == 0);
        store
            .record(&w.workspace, action, &target, ok)
            .context("Não consegui salvar a auditoria. Confira o estado antes de repetir.")?;
    }
    outcome
}

/// Only call after authorizing disclosure in a trusted native interaction.
pub async fn read_secret(workspace: &str, path: &str) -> Result<Zeroizing<String>> {
    let store = Store::open(&data_dir()?)?;
    let w = store.workspace(workspace)?;
    check_path(&w, path)?;
    let result = async { Provider::new(&w).await?.read(path, None).await }.await;
    store.record(workspace, "read", path, result.is_ok())?;
    result
}
