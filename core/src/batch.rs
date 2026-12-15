//! Native-only review of existing requests. MCP never sees these previews.
//! A preview stores only the offered destinations and the checked request.
//! The file digest is pinned by transfer, never returned to the webview.
use super::*;
use crate::{runtime::Channel, store::Versions};
use std::{
    collections::{BTreeSet, HashMap},
    fs,
    path::PathBuf,
    sync::{LazyLock, Mutex},
    time::{Duration, Instant},
};
use uuid::Uuid;

const MAX_ITEMS: usize = 20;
const MAX_PINS: usize = 64;
const TTL: Duration = Duration::from_secs(15 * 60);

struct Pin {
    at: Instant,
    nonce: String,
    request: Request,
    file: Option<String>,
    offered: Bindings,
    versions: Versions,
}

static PINS: LazyLock<Mutex<HashMap<String, Pin>>> = LazyLock::new(Default::default);

fn pins() -> Result<std::sync::MutexGuard<'static, HashMap<String, Pin>>> {
    let mut pins = PINS.lock().map_err(|_| anyhow::anyhow!(INVALID))?;
    pins.retain(|_, p| p.at.elapsed() < TTL);
    Ok(pins)
}

fn second_factor(name: &str) -> bool {
    let key = name.to_ascii_uppercase().replace(['-', '.', '/'], "_");
    [
        "TOTP",
        "HOTP",
        "MFA",
        "YUBIKEY",
        "RECOVERY_CODE",
        "BACKUP_CODE",
        "SECOND_FACTOR",
        "TWO_FACTOR",
        "ONE_TIME_PASSWORD",
    ]
    .iter()
    .any(|s| key.contains(s))
        || key.split('_').any(|s| matches!(s, "2FA" | "OTP"))
}

fn blocked(name: &str) -> bool {
    if second_factor(name) {
        return true;
    }
    // Keep the same control-variable denylist as unattended execution.
    let project = Project {
        bindings: [(name.to_owned(), String::new())].into(),
        ..Default::default()
    };
    Channel::Agent.validate(&project).is_err()
}

fn public(name: &str) -> bool {
    let key = name.to_ascii_uppercase();
    [
        "VITE_",
        "NEXT_PUBLIC_",
        "PUBLIC_",
        "REACT_APP_",
        "EXPO_PUBLIC_",
        "NUXT_PUBLIC_",
        "GATSBY_",
    ]
    .iter()
    .any(|prefix| key.starts_with(prefix))
        || ["PUBLIC", "PUBLISHABLE", "ANON", "SAMPLE", "EXAMPLE"]
            .iter()
            .any(|s| key.split('_').any(|part| part == *s))
}

fn suggest(name: &str, value: &str) -> bool {
    if public(name) || value.trim().is_empty() {
        return false;
    }
    let key = name.to_ascii_uppercase();
    if key.ends_with("_URL") || key.ends_with("_DSN") {
        // Ignore query strings and paths containing '@'. Only suggest URLs
        // whose authority includes a nonempty password.
        return value
            .split_once("://")
            .and_then(|(_, rest)| rest.split(['/', '?', '#']).next())
            .and_then(|host| host.rsplit_once('@'))
            .and_then(|(credentials, _)| credentials.split_once(':'))
            .is_some_and(|(_, password)| !password.is_empty());
    }
    [
        "API_KEY",
        "PRIVATE_KEY",
        "SECRET",
        "SECRET_KEY",
        "ACCESS_KEY",
        "SECRET_ACCESS_KEY",
        "SIGNING_KEY",
        "ENCRYPTION_KEY",
        "ENCRYPTION_KEYS",
        "TOKEN",
        "PASSWORD",
        "PASSWD",
        "OPENAI_KEY",
        "AWS_BEARER_TOKEN_BEDROCK",
    ]
    .iter()
    .any(|suffix| key == *suffix || key.strip_suffix(suffix).is_some_and(|k| k.ends_with('_')))
}

fn safe_file(path: &Path, root: &Path) -> Result<()> {
    ensure!(
        path.starts_with(root)
            && path.canonicalize()? == path
            && !path
                .to_str()
                .context(INVALID)?
                .chars()
                .any(char::is_control),
        INVALID
    );
    let md = path.symlink_metadata()?;
    ensure!(md.is_file(), INVALID);
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        // SAFETY: geteuid takes no arguments and cannot fail.
        ensure!(
            md.uid() == unsafe { libc::geteuid() } && md.nlink() == 1 && md.mode() & 0o022 == 0,
            INVALID
        );
    }
    Ok(())
}

/// Never recurse, execute a file, or let a client choose a directory.
fn candidates(root: &Path) -> Result<Vec<PathBuf>> {
    let primary = root.join(".env");
    match primary.symlink_metadata() {
        Ok(_) => {
            safe_file(&primary, root)?;
            return Ok(vec![primary]);
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
        Err(e) => return Err(e.into()),
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(root)? {
        let path = entry?.path();
        if !path
            .file_name()
            .and_then(|s| s.to_str())
            .is_some_and(|s| s.ends_with(".env"))
        {
            continue;
        }
        if safe_file(&path, root).is_ok() {
            files.push(path);
            if files.len() > 32 {
                // An oversized directory must go through manual selection.
                return Ok(vec![]);
            }
        }
    }
    files.sort();
    Ok(files)
}

fn preview_item(
    w: &Workspace,
    request: &Request,
    project: &Project,
    item: &Value,
    versions: &Versions,
) -> Result<Value> {
    let mut pin = Pin {
        at: Instant::now(),
        nonce: Uuid::new_v4().to_string(),
        request: request.clone(),
        file: None,
        offered: Bindings::new(),
        versions: Versions::new(),
    };
    let mut out = json!({"id":request.id,"previewId":pin.nonce});
    let mut rows = vec![];
    if request.kind == "bind" {
        let name = request.name.as_deref().context(INVALID)?;
        let path = request.reference.as_deref().context(INVALID)?;
        check_path(w, path)?;
        ensure!(
            !blocked(name) && !public(name) && !second_factor(path) && versions.contains_key(path),
            INVALID
        );
        ensure!(
            !project
                .bindings
                .keys()
                .any(|k| k.eq_ignore_ascii_case(name)),
            INVALID
        );
        pin.offered.insert(name.into(), path.into());
        rows.push(json!({"name":name,"defaultPath":path,"sensitive":true,
            "suggested":true,"blocked":false,"bound":false}));
    } else {
        let root = Path::new(&project.dir);
        let file = if item.get("file").is_some() {
            PathBuf::from(field(item, "file")?)
        } else {
            let mut files = candidates(root)?;
            if files.len() != 1 {
                return Ok(json!({"id":request.id,"rows":[],"needsFile":true,"candidates":files}));
            }
            files.pop().context(INVALID)?
        };
        safe_file(&file, root)?;
        let file = file.to_str().context(INVALID)?;
        let scope = format!("batch:{}", pin.nonce);
        let (metadata, values) = transfer::preview_in(&scope, file, Some(root))?;
        for row in metadata.as_array().context(INVALID)? {
            let name = field(row, "name")?;
            let bound = project
                .bindings
                .keys()
                .find(|k| k.eq_ignore_ascii_case(name));
            let path = bound
                .map(|k| project.bindings[k].clone())
                .unwrap_or_else(|| new_path(w, &project.project, &project.env, name));
            let value = &values[name];
            let denied =
                blocked(name) || value.is_empty() || value.len() > 4096 || value.contains('\0');
            let suggested = !denied && bound.is_none() && suggest(name, value);
            if bound.is_none() && !denied {
                pin.offered.insert(name.into(), path.clone());
            }
            // Never return duplicate hints or compare values to the vault.
            rows.push(
                json!({"name":name,"defaultPath":path,"bound":bound.is_some(),
                "sensitive":row["sensitive"],"suggested":suggested,"blocked":denied}),
            );
        }
        pin.file = Some(file.into());
        out["file"] = json!(file);
    }
    for path in pin.offered.values() {
        if let Some(v) = versions.get(path) {
            pin.versions.insert(path.clone(), *v);
        }
    }
    out["rows"] = Value::Array(rows);
    let mut pins = pins()?;
    if pins.len() >= MAX_PINS {
        let oldest = pins
            .iter()
            .min_by_key(|(_, pin)| pin.at)
            .map(|(k, _)| k.clone())
            .context(INVALID)?;
        pins.remove(&oldest);
    }
    pins.insert(request.id.clone(), pin);
    Ok(out)
}

fn checked_items(
    store: &Store,
    w: &Workspace,
    action: &str,
    data: &Value,
) -> Result<Vec<(Request, Project)>> {
    ensure!(
        w.local && !w.demo && field(data, "workspace")? == w.workspace,
        INVALID
    );
    only(data, &["workspace", "items", "password"])?;
    ensure!(data["password"].is_null(), INVALID);
    let items = data["items"].as_array().context(INVALID)?;
    ensure!((1..=MAX_ITEMS).contains(&items.len()), INVALID);
    let mut names = BTreeSet::new();
    let mut directories = BTreeSet::new();
    let mut checked = Vec::with_capacity(items.len());
    for item in items {
        if action == "previewBatch" {
            only(item, &["id", "file"])?;
        } else {
            ensure!(action == "approveBatch", INVALID);
            only(item, &["id", "file", "bindings", "previewId"])?;
            identifier(item, "previewId")?;
        }
        let req = store.pending(&w.workspace, identifier(item, "id")?)?;
        ensure!(
            req.env == "dev"
                && (req.kind == "import"
                    || (req.kind == "bind"
                        && req.reference.is_some()
                        && item.get("file").is_none())),
            INVALID
        );
        let p = store.request_project(&req)?;
        check_bindings(w, &p.bindings)?;
        ensure!(
            names.insert(p.project.clone()) && directories.insert(p.dir.clone()),
            INVALID
        );
        checked.push((req, p));
    }
    Ok(checked)
}

async fn prepare(
    w: &Workspace,
    req: &Request,
    project: &Project,
    item: &Value,
    provider: &Provider,
    versions: &Versions,
    reserved: &BTreeSet<String>,
) -> Result<Prepared> {
    let nonce = field(item, "previewId")?;
    let pin = {
        let mut pins = pins()?;
        ensure!(pins.get(&req.id).is_some_and(|p| p.nonce == nonce), INVALID);
        pins.remove(&req.id).context(INVALID)?
    };
    ensure!(pin.request == *req && pin.at.elapsed() < TTL, INVALID);
    let bindings = selection(w, project, req, item, "")?;
    for (name, path) in &bindings {
        ensure!(
            pin.offered.get(name) == Some(path) && pin.versions.get(path) == versions.get(path),
            INVALID
        );
    }
    let values = if let Some(file) = pin.file {
        ensure!(field(item, "file")? == file, INVALID);
        safe_file(Path::new(&file), Path::new(&project.dir))?;
        let values = transfer::selected(&format!("batch:{nonce}"), &file, &project.dir, &bindings)?;
        for (path, value) in &values {
            if let Some(version) = versions.get(path) {
                // Only after native confirmation, before the first write.
                ensure!(
                    provider.read(path, Some(*version)).await? == *value,
                    INVALID
                );
            } else {
                ensure!(!reserved.contains(path), INVALID);
            }
        }
        Some(values)
    } else {
        ensure!(req.kind == "bind" && item.get("file").is_none(), INVALID);
        None
    };
    Ok(Prepared {
        binding_version: req
            .reference
            .as_ref()
            .and_then(|p| pin.versions.get(p).copied()),
        bindings,
        values,
        secret: Zeroizing::default(),
    })
}

async fn execute(
    store: &mut Store,
    w: &Workspace,
    action: &str,
    data: &Value,
    provider: &Provider,
    checked: Vec<(Request, Project)>,
) -> Result<Value> {
    let items = data["items"].as_array().context(INVALID)?;
    let versions: Versions = provider
        .list()
        .await?
        .into_iter()
        .map(|m| (m.path, m.version))
        .collect();
    let mut results = Vec::new();
    if action == "previewBatch" {
        for ((req, p), item) in checked.iter().zip(items) {
            // Retrying an ambiguous or failed preview also invalidates the old one.
            pins()?.remove(&req.id);
            let result = preview_item(w, req, p, item, &versions);
            store.record(&w.workspace, action, &req.id, result.is_ok())?;
            results.push(result.unwrap_or_else(|_| {
                json!({"id":req.id,"rows":[],"needsFile":req.kind=="import",
                    "error":if req.kind=="import" {"file_unavailable"} else {"bind_unavailable"}})
            }));
        }
        return Ok(json!({"items":results}));
    }

    // Resolve every conflict we can before claiming any request. The regular
    // durable per-request claim and version checks still guard concurrent edits.
    let reserved: BTreeSet<_> = store
        .projects(&w.workspace)?
        .into_iter()
        .flat_map(|p| p.bindings.into_values())
        .collect();
    let mut ready = Vec::with_capacity(items.len());
    for ((req, p), item) in checked.iter().zip(items) {
        results.push(json!({"id":req.id,"status":"skipped","count":0}));
        ready.push(prepare(w, req, p, item, provider, &versions, &reserved).await);
    }
    if ready.iter().any(Result::is_err) {
        for ((result, attempt), (req, _)) in results.iter_mut().zip(ready).zip(checked) {
            if attempt.is_err() {
                result["status"] = json!("failed");
                store.record(&w.workspace, action, &req.id, false)?;
            }
        }
        return Ok(json!({"results":results}));
    }
    for ((result, attempt), (req, _)) in results.iter_mut().zip(ready).zip(checked) {
        let staged = attempt?;
        let count = staged.bindings.len();
        let ok = commit(store, w, &req, provider, staged).await.is_ok();
        let audit = store.record(&w.workspace, action, &req.id, ok);
        if ok {
            result["status"] = json!("approved");
            result["count"] = json!(count);
        } else {
            result["status"] = json!("failed");
        }
        // Preserve accurate per-item outcomes even if a later write fails.
        if !ok || audit.is_err() {
            break;
        }
    }
    Ok(json!({"results":results}))
}

pub(super) async fn handle(
    store: &mut Store,
    w: &Workspace,
    action: &str,
    data: &Value,
) -> Result<Value> {
    let checked = checked_items(store, w, action, data).map_err(|_| anyhow::anyhow!(INVALID))?;
    let provider = Provider::new(w)
        .await
        .map_err(|_| anyhow::anyhow!(INVALID))?;
    execute(store, w, action, data, &provider, checked)
        .await
        .map_err(|_| anyhow::anyhow!(INVALID))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    const FIRST: &str = "synthetic-ad4-feature";
    const SECOND: &str = "synthetic-b96-tool";
    const REFERENCE: &str = "/local/private/shared/ref";

    struct Sandbox {
        directory: TempDir,
        store: Store,
        space: Workspace,
        provider: Provider,
    }

    impl Sandbox {
        fn new() -> Result<Self> {
            let mut builder = tempfile::Builder::new();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                builder.permissions(fs::Permissions::from_mode(0o700));
            }
            let directory = builder.tempdir()?;
            let mut store = Store::open(directory.path())?;
            let space = crate::ensure_local(&mut store)?.remove(0);
            let provider = Provider::test_local(directory.path())?;
            Ok(Self {
                directory,
                store,
                space,
                provider,
            })
        }
        fn request(&mut self, project: &str, kind: &str) -> Result<Value> {
            let path = self.directory.path().join(project);
            fs::create_dir_all(&path)?;
            let dir = path.canonicalize()?;
            let dir = dir.to_str().unwrap();
            let p = self.store.mapped_project("local", project, dir)?;
            let mut input = json!({"kind":kind});
            if kind == "bind" {
                input["name"] = json!("MODEL_KEY");
                input["reference"] = json!(REFERENCE);
            }
            let r = propose_for(
                &mut self.store,
                &self.space,
                &p,
                &input,
                Some(&crate::runtime::directory_id(dir)?),
            )?;
            Ok(json!({"id":r["id"]}))
        }
        fn write(&self, project: &str, file: &str, data: &str) -> Result<PathBuf> {
            let path = self.directory.path().join(project).join(file);
            fs::write(&path, data)?;
            Ok(path.canonicalize()?)
        }
        async fn run(&mut self, action: &str, items: Value) -> Result<Value> {
            let data = json!({"workspace":"local","items":items});
            let checked = checked_items(&self.store, &self.space, action, &data)?;
            execute(
                &mut self.store,
                &self.space,
                action,
                &data,
                &self.provider,
                checked,
            )
            .await
        }
        async fn preview(&mut self, items: Value) -> Result<Value> {
            Ok(self.run("previewBatch", items).await?["items"].take())
        }
        async fn approve(&mut self, items: Value) -> Result<Value> {
            Ok(self.run("approveBatch", items).await?["results"].take())
        }
    }

    fn pick(preview: &Value, name: &str) -> Value {
        let row = preview["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["name"] == name)
            .unwrap();
        let mut chosen = json!({"id":preview["id"],"previewId":preview["previewId"],"bindings":{(name):row["defaultPath"]}});
        if preview["file"].is_string() {
            chosen["file"] = preview["file"].clone();
        }
        chosen
    }

    #[tokio::test]
    async fn selected_imports_and_an_explicit_link_are_approved_without_raw_receipts() -> Result<()>
    {
        let mut s = Sandbox::new()?;
        let a = s.request("editor", "import")?;
        let b = s.request("bot", "import")?;
        let c = s.request("backend", "bind")?;
        s.provider.put(REFERENCE, FIRST, 0).await?;
        let a_file = s.write(
            "editor",
            ".env",
            &format!("API_KEY={FIRST}\nPUBLIC_TITLE=hello\nOTHER_TOKEN={FIRST}"),
        )?;
        let b_file = s.write("bot", "bot.env", &format!("BOT_TOKEN={SECOND}"))?;
        let info = s.preview(json!([a, b, c])).await?;
        assert_eq!(info[0]["file"], json!(a_file));
        assert_eq!(info[1]["file"], json!(b_file));
        assert_eq!(info[2]["rows"][0]["defaultPath"], REFERENCE);
        for text in [FIRST, SECOND, "hello", "matchPath", "duplicateOf"] {
            assert!(!info.to_string().contains(text));
        }
        assert_eq!(s.provider.list().await?.len(), 1);
        assert!(s.store.projects("local")?.is_empty());
        let chosen = json!([
            pick(&info[0], "API_KEY"),
            pick(&info[1], "BOT_TOKEN"),
            pick(&info[2], "MODEL_KEY")
        ]);
        let result = s.approve(chosen.clone()).await?;
        for row in result.as_array().unwrap() {
            assert_eq!(row["count"], 1);
            assert_eq!(row["status"], "approved");
            assert_eq!(row.as_object().unwrap().len(), 3);
        }
        assert_eq!(s.provider.list().await?.len(), 3);
        assert_eq!(
            *s.provider.read("/local/editor/dev/api_key", None).await?,
            FIRST
        );
        assert_eq!(
            *s.provider.read("/local/bot/dev/bot_token", None).await?,
            SECOND
        );
        assert_eq!(
            s.store.project("local", "backend", "dev")?.bindings["MODEL_KEY"],
            REFERENCE
        );
        assert!(!s
            .store
            .project("local", "editor", "dev")?
            .bindings
            .contains_key("OTHER_TOKEN"));
        assert!(s.approve(chosen).await.is_err());
        for data in [
            result.to_string(),
            json!(s.store.audit("local")?).to_string(),
        ] {
            assert!(!data.contains(FIRST) && !data.contains(SECOND));
        }
        Ok(())
    }

    #[tokio::test]
    async fn changed_second_file_stops_the_entire_batch_before_writing() -> Result<()> {
        let mut s = Sandbox::new()?;
        let a = s.request("a", "import")?;
        let b = s.request("b", "import")?;
        for project in ["a", "b"] {
            s.write(project, ".env", &format!("SECRET={FIRST}"))?;
        }
        let info = s.preview(json!([a, b])).await?;
        let input = json!([pick(&info[0], "SECRET"), pick(&info[1], "SECRET")]);
        s.write("b", ".env", &format!("SECRET={SECOND}"))?;
        let result = s.approve(input.clone()).await?;
        assert_eq!(result[0]["status"], "skipped");
        assert_eq!(result[1]["status"], "failed");
        assert_eq!(s.store.inbox("local")?.len(), 2);
        assert!(s.provider.list().await?.is_empty());
        assert!(s.store.projects("local")?.is_empty());
        s.write("b", ".env", &format!("SECRET={FIRST}"))?;
        let replay = s.approve(input).await?;
        assert!(replay
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["status"] == "failed"));
        Ok(())
    }

    #[tokio::test]
    async fn ambiguous_files_need_a_local_choice_and_cannot_swap_previews() -> Result<()> {
        let mut s = Sandbox::new()?;
        let a = s.request("a", "import")?;
        let b = s.request("b", "import")?;
        let file = s.write("a", "first.env", &format!("API_KEY={FIRST}"))?;
        let other = s.write("a", "second.env", &format!("API_KEY={SECOND}"))?;
        s.write("b", ".env", &format!("API_KEY={FIRST}"))?;
        let info = s.preview(json!([a, b])).await?;
        assert_eq!(info[0]["needsFile"], true);
        assert_eq!(info[0]["candidates"].as_array().unwrap().len(), 2);
        assert_eq!(info[0]["rows"], json!([]));
        let before = s.preview(json!([{"id":a["id"],"file":file}])).await?;
        let after = s.preview(json!([{"id":a["id"],"file":other}])).await?;
        let result = s.approve(json!([pick(&before[0], "API_KEY")])).await?;
        assert_eq!(result[0]["status"], "failed");
        let result = s
            .approve(json!([
                pick(&after[0], "API_KEY"),
                pick(&info[1], "API_KEY")
            ]))
            .await?;
        assert!(result
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["status"] == "approved"));
        assert_eq!(
            *s.provider.read("/local/a/dev/api_key", None).await?,
            SECOND
        );
        Ok(())
    }

    #[tokio::test]
    async fn forged_paths_second_factors_and_control_variables_are_rejected() -> Result<()> {
        let mut s = Sandbox::new()?;
        let a = s.request("a", "import")?;
        s.write("a",".env","KEY=synthetic\nTOTP_SECRET=abcdef\nMFA_TOKEN=123456\nLD_PRELOAD=opaque\nNEXT_PUBLIC_API_KEY=public")?;
        for name in ["KEY", "TOTP_SECRET", "MFA_TOKEN", "LD_PRELOAD"] {
            let info = s.preview(json!([a])).await?;
            assert!(info[0]["rows"]
                .as_array()
                .unwrap()
                .iter()
                .all(|r| r["suggested"] == false));
            let mut chosen = pick(&info[0], name);
            if name == "KEY" {
                chosen["bindings"][name] = json!("/local/other/dev/key");
            }
            assert_eq!(s.approve(json!([chosen])).await?[0]["status"], "failed");
        }
        assert!(s.store.projects("local")?.is_empty());
        assert!(s.provider.list().await?.is_empty());
        Ok(())
    }

    #[tokio::test]
    async fn explicit_bind_requires_a_present_unchanged_reference() -> Result<()> {
        let mut s = Sandbox::new()?;
        let a = s.request("a", "bind")?;
        let missing = s.preview(json!([a])).await?;
        assert_eq!(missing[0]["error"], "bind_unavailable");
        s.provider.put(REFERENCE, FIRST, 0).await?;
        let info = s.preview(json!([a])).await?;
        s.provider.put(REFERENCE, SECOND, 1).await?;
        let chosen = pick(&info[0], "MODEL_KEY");
        assert_eq!(s.approve(json!([chosen])).await?[0]["status"], "failed");
        assert!(s.store.projects("local")?.is_empty());
        Ok(())
    }

    #[tokio::test]
    async fn nonlocal_duplicates_wrong_kinds_and_rejected_items_are_not_reviewed() -> Result<()> {
        let mut s = Sandbox::new()?;
        let a = s.request("a", "import")?;
        let another = s.request("a", "bind")?;
        for bad in [
            json!([]),
            json!([a, a]),
            json!([a, another]),
            json!(vec![a.clone(); MAX_ITEMS + 1]),
            json!([{"id":a["id"],"dir":"/other"}]),
        ] {
            assert!(s.preview(bad).await.is_err());
        }
        let mut clone = s.space.clone();
        clone.local = false;
        let input = json!({"workspace":"local","items":[a]});
        assert!(checked_items(&s.store, &clone, "previewBatch", &input).is_err());
        s.store.reject("local", a["id"].as_str().unwrap())?;
        assert!(s.preview(json!([a])).await.is_err());
        let p = s.store.mapped_project(
            "local",
            "a",
            s.directory
                .path()
                .join("a")
                .canonicalize()?
                .to_str()
                .unwrap(),
        )?;
        let pin = crate::runtime::directory_id(&p.dir)?;
        let wrong = propose_for(
            &mut s.store,
            &s.space,
            &p,
            &json!({"kind":"save","name":"API_KEY"}),
            Some(&pin),
        )?;
        assert!(s.preview(json!([{"id":wrong["id"]}])).await.is_err());
        Ok(())
    }

    #[tokio::test]
    async fn malformed_and_outside_files_cannot_be_loaded() -> Result<()> {
        let mut s = Sandbox::new()?;
        let a = s.request("a", "import")?;
        let outside = s.write("", ".env", "MY_KEY=private")?;
        let invalid = s.write("a", ".env", "BAD=first\nBAD=second")?;
        for file in [outside.clone(), invalid.clone()] {
            let preview = s.preview(json!([{"id":a["id"],"file":file}])).await?;
            assert_eq!(preview[0]["needsFile"], true);
            assert_eq!(preview[0]["rows"], json!([]));
            assert!(preview[0].get("previewId").is_none());
        }
        #[cfg(unix)]
        {
            fs::remove_file(&invalid)?;
            std::os::unix::fs::symlink(&outside, &invalid)?;
            assert_eq!(s.preview(json!([a])).await?[0]["needsFile"], true);
            fs::remove_file(&invalid)?;
            fs::hard_link(&outside, &invalid)?;
            assert_eq!(s.preview(json!([a])).await?[0]["needsFile"], true);
        }
        Ok(())
    }

    #[test]
    fn default_picks_exclude_public_fields_and_urls_without_passwords() {
        for name in [
            "JWT_SECRET",
            "AWS_BEARER_TOKEN_BEDROCK",
            "S3_ACCESS_KEY",
            "PDA_CLIENT_SECRET",
            "VOICE_TOOLS_OPENAI_KEY",
            "SECRET_KEY",
            "SIGNING_KEY",
            "FLOWER_PASSWORD",
            "BOT_TOKEN",
            "SUPPORT_ENCRYPTION_KEYS",
            "AWS_SECRET_ACCESS_KEY",
            "STRIPE_SECRET_KEY",
        ] {
            assert!(suggest(name, FIRST) && !blocked(name), "{name}");
        }
        for name in [
            "NEXT_PUBLIC_JWT_SECRET",
            "VITE_EXTRA_TOKEN",
            "PUBLISHABLE_API_KEY",
            "PUBLIC_ACCESS_KEY",
            "API_KEY_ID",
            "REDIS_HOST",
            "OPENAI_API_BASE",
            "TOKEN_FILE",
            "TOKEN_TTL",
        ] {
            assert!(!suggest(name, FIRST), "{name}");
        }
        for name in [
            "LD_PRELOAD",
            "PYTHONPATH",
            "ESIGNER_TOTP_SECRET",
            "GITHUB_MFA_TOKEN",
            "OTP",
            "TWO_FACTOR_RECOVERY_CODE",
        ] {
            assert!(blocked(name), "{name}");
        }
        assert!(suggest("DATABASE_URL", "postgres://user:pass@localhost/db"));
        assert!(!suggest("DATABASE_URL", "postgres://user@localhost/db"));
        assert!(!suggest(
            "DATABASE_URL",
            "postgres://localhost/db?x=d:bar@example"
        ));
        assert!(!suggest(
            "DATABASE_URL",
            "postgres://localhost:8080/path@host"
        ));
        assert!(!suggest("DATABASE_URL", "postgres://user:@localhost"));
    }
}
