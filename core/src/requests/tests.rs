use super::*;
use crate::{ensure_local, runtime::Target};
use std::fs;
use tempfile::TempDir;

const FAKE: &str = "synthetic-request-value-e14";
const GENERATED: &str = "/local/editor/dev/jwt_secret";
const SAVED: &str = "/local/editor/dev/model_key";

struct Fixture {
    home: TempDir,
    db: Store,
    w: Workspace,
    p: Project,
    provider: Provider,
}

impl Fixture {
    fn new() -> Result<Self> {
        let mut builder = tempfile::Builder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            builder.permissions(fs::Permissions::from_mode(0o700));
        }
        let home = builder.tempdir()?;
        let dir = home.path().join("project");
        fs::create_dir(&dir)?;
        let mut db = Store::open(home.path())?;
        let w = ensure_local(&mut db)?.remove(0);
        let p = db.bind(
            "local",
            &Project {
                project: "editor".into(),
                env: "dev".into(),
                dir: dir.canonicalize()?.to_str().unwrap().into(),
                ..Default::default()
            },
            false,
        )?;
        let provider = Provider::test_local(home.path())?;
        Ok(Self {
            home,
            db,
            w,
            p,
            provider,
        })
    }

    fn request(&mut self, kind: &str, name: Option<&str>) -> Result<Request> {
        let mut d = json!({"workspace":"local","project":"editor","env":"dev","revision":self.p.revision,"kind":kind});
        if let Some(name) = name {
            d["name"] = json!(name);
        }
        let r = propose(&mut self.db, &self.w, &d)?;
        self.db.pending("local", field(&r, "id")?)
    }
    fn current(&self, req: &Request) -> Result<Request> {
        self.db.pending("local", &req.id)
    }
    fn receipt(&self, req: &Request) -> Result<Value> {
        self.db.receipt("local", "editor", "dev", &req.id)
    }
    async fn apply(&mut self, req: &Request, data: Value, value: &str) -> Result<Value> {
        let r = approve(
            &mut self.db,
            &self.w,
            req,
            &self.p,
            &data,
            Zeroizing::new(value.into()),
            &self.provider,
        )
        .await?;
        self.p = self.db.project("local", "editor", "dev")?;
        Ok(r)
    }
}

#[tokio::test]
async fn first_approval_creates_only_the_reviewed_local_project_and_its_bindings() -> Result<()> {
    let mut f = Fixture::new()?;
    let dir = f.home.path().join("new-app");
    fs::create_dir(&dir)?;
    let dir = dir.canonicalize()?.to_str().unwrap().to_owned();
    let pin = crate::runtime::directory_id(&dir)?;
    let draft = f.db.mapped_project("local", "app", &dir)?;
    let generate = json!({"kind":"generate","name":"TOKEN"});
    let request = propose_for(&mut f.db, &f.w, &draft, &generate, Some(&pin))?;
    let another = propose_for(
        &mut f.db,
        &f.w,
        &draft,
        &json!({"kind":"save","name":"SECOND"}),
        Some(&pin),
    )?;
    let req = f.db.pending("local", field(&request, "id")?)?;
    let sibling = f.db.pending("local", field(&another, "id")?)?;
    let review = decision(
        &mut f.db,
        &f.w,
        "requestReview",
        &json!({"id":req.id}),
        Zeroizing::default(),
    )
    .await?;
    let pending = handle(
        &mut f.db,
        &f.w,
        "pendingRequests",
        &json!({}),
        Zeroizing::default(),
    )
    .await?;
    assert_eq!(pending[0], review);
    assert_eq!(review["newProject"], true);
    assert_eq!(review["dir"], dir);
    assert_eq!(review["project"], "app");
    assert_eq!(review["env"], "dev");
    assert_eq!(review["defaultPath"], "/local/app/dev/token");
    let mut modified = review.clone();
    modified["newProject"] = json!(false);
    assert!(decision(
        &mut f.db,
        &f.w,
        "approveRequest",
        &json!({"id":req.id,"review":modified}),
        Zeroizing::default()
    )
    .await
    .is_err());
    assert!(f.db.project("local", "app", "dev").is_err());
    assert!(f.provider.list().await?.is_empty());
    let project = f.db.request_project(&req)?;
    let input = json!({"bindings":{"TOKEN":review["defaultPath"]}});
    let approved = approve(
        &mut f.db,
        &f.w,
        &req,
        &project,
        &input,
        Zeroizing::default(),
        &f.provider,
    )
    .await?;
    assert_eq!(approved["status"], "approved");
    let registered = f.db.mapped_project("local", "app", &dir)?;
    assert_eq!(registered.dir, dir);
    assert_eq!(json!(registered.bindings), input["bindings"]);
    assert!(registered.commands.is_empty());
    assert_ne!(registered.revision, draft.revision);
    // The old process can poll its exact receipt but cannot submit more work.
    assert_eq!(
        f.db.receipt_at("local", "app", "dev", &req.id, Some((&dir, &pin)))?,
        approved
    );
    assert!(f
        .db
        .receipt_at("local", "app", "dev", &req.id, Some((&dir, "other-id")))
        .is_err());
    assert!(propose_for(&mut f.db, &f.w, &draft, &generate, Some(&pin)).is_err());
    assert!(f.db.claim(&sibling, &Bindings::new()).is_err());
    let updated = f.current(&sibling)?;
    assert_eq!(updated.revision, registered.revision);
    assert!(view(&updated, &f.w)?.get("newProject").is_none());
    assert!(f.db.mapped_project("local", "app", &f.p.dir).is_err());
    assert!(f.db.mapped_project("local", "other", &dir).is_err());
    Ok(())
}

#[test]
fn first_use_is_cancelled_by_rejection_directory_swap_or_manual_registration() -> Result<()> {
    let mut f = Fixture::new()?;
    let dir = f.home.path().join("new-app");
    fs::create_dir(&dir)?;
    let dir = dir.canonicalize()?.to_str().unwrap().to_owned();
    let pin = crate::runtime::directory_id(&dir)?;
    let draft = f.db.mapped_project("local", "app", &dir)?;
    let input = json!({"kind":"import"});
    let first = propose_for(&mut f.db, &f.w, &draft, &input, Some(&pin))?;
    f.db.reject("local", field(&first, "id")?)?;
    assert!(f.db.project("local", "app", "dev").is_err());
    let second = propose_for(&mut f.db, &f.w, &draft, &input, Some(&pin))?;
    let id = field(&second, "id")?;
    let request = f.db.pending("local", id)?;
    fs::rename(&dir, f.home.path().join("original"))?;
    fs::create_dir(&dir)?;
    assert!(f.db.request_project(&request).is_err());
    assert!(propose_for(&mut f.db, &f.w, &draft, &input, Some(&pin)).is_err());
    assert!(f.db.claim(&request, &Bindings::new()).is_err());
    f.db.bind(
        "local",
        &Project {
            revision: String::new(),
            ..draft
        },
        true,
    )?;
    assert_eq!(f.db.receipt("local", "app", "dev", id)?["status"], "stale");
    Ok(())
}

#[tokio::test]
async fn approved_operations_share_references_without_sharing_values_or_grants() -> Result<()> {
    let mut f = Fixture::new()?;
    let cmd = vec!["example".to_string()];
    f.db.approve("local", &f.p, &cmd, &Target::demo(), 30)?;
    let generated = f.request("generate", Some("JWT_SECRET"))?;
    let save = f.request("save", Some("MODEL_KEY"))?;
    let alias = f.request("bind", Some("ALIAS"))?;
    let conflicting = f.request("bind", Some("JWT_SECRET"))?;
    assert!(f.provider.list().await?.is_empty());
    let input = json!({"bindings":{"JWT_SECRET":GENERATED}});
    assert!(f
        .apply(&generated, input.clone(), "injected")
        .await
        .is_err());
    assert!(f
        .apply(&generated, json!({"bindings":{"JWT_SECRET":SAVED}}), "")
        .await
        .is_err());
    let first = f.apply(&generated, input.clone(), "").await?;
    assert_eq!(first["status"], "approved");
    assert_eq!(first["bindings"], input["bindings"]);
    assert!(f.p.commands.is_empty());
    assert_eq!(f.receipt(&conflicting)?["status"], "stale");
    let value = f.provider.read(GENERATED, None).await?;
    assert!(value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit()));
    assert_ne!(*generate()?, *value);
    assert!(!first.to_string().contains(value.as_str()));
    assert!(f.apply(&generated, input, "").await.is_err());
    assert_eq!(f.provider.history(GENERATED).await?.len(), 1);
    assert!(f.db.claim(&save, &Bindings::new()).is_err());
    let save = f.current(&save)?;
    let saved = f
        .apply(&save, json!({"bindings":{"MODEL_KEY":SAVED}}), FAKE)
        .await?;
    assert_eq!(f.provider.read(SAVED, None).await?.as_str(), FAKE);
    assert!(!saved.to_string().contains(FAKE));
    let alias = f.current(&alias)?;
    assert!(f
        .apply(&alias, json!({"bindings":{"ALIAS":"/local/missing"}}), "")
        .await
        .is_err());
    let receipt = f
        .apply(&alias, json!({"bindings":{"ALIAS":SAVED}}), "")
        .await?;
    assert_eq!(receipt["bindings"], json!({"ALIAS":SAVED}));
    assert_eq!(f.p.bindings.len(), 3);
    assert_eq!(f.provider.list().await?.len(), 2);
    assert_eq!(f.receipt(&generated)?, first);
    assert!(f.db.inbox("local")?.is_empty());
    for file in ["vaultcenter.sqlite3", "local.sqlite3"] {
        let bytes = fs::read(f.home.path().join(file))?;
        let text = String::from_utf8_lossy(&bytes);
        assert!(!text.contains(FAKE) && !text.contains(value.as_str()));
    }
    Ok(())
}

#[tokio::test]
async fn import_preview_is_private_pinned_and_only_the_selected_aliases_are_bound() -> Result<()> {
    let mut f = Fixture::new()?;
    let import = f.request("import", None)?;
    f.provider.put(SAVED, FAKE, 0).await?;
    let outside = f.home.path().join(".env");
    fs::write(&outside, "EXTERNAL=outside")?;
    assert!(preview(
        &import,
        &f.p,
        &f.w,
        outside.to_str().unwrap(),
        Some(&f.provider)
    )
    .await
    .is_err());
    let file = Path::new(&f.p.dir).join(".env.dev");
    let file = file.to_str().unwrap();
    let synthetic = format!("COPY={FAKE}\nALIAS={FAKE}\nOTHER=synthetic-unselected");
    fs::write(file, &synthetic)?;
    let preview_now = || preview(&import, &f.p, &f.w, file, Some(&f.provider));
    let rows = preview_now().await?;
    assert_eq!(rows[0]["matchPath"], SAVED);
    assert_eq!(rows[1]["duplicateOf"], "ALIAS");
    assert!(!rows.to_string().contains(FAKE));
    assert!(!f.receipt(&import)?.to_string().contains("COPY"));
    let data = json!({"file":file,"bindings":{"ALIAS":SAVED,"COPY":SAVED}});
    fs::write(file, "ALIAS=changed\nCOPY=changed")?;
    assert!(f.apply(&import, data.clone(), "").await.is_err());
    assert!(f.p.bindings.is_empty());
    fs::write(file, &synthetic)?;
    transfer::preview("local", file)?;
    assert!(f.apply(&import, data.clone(), "").await.is_err());
    preview(&import, &f.p, &f.w, file, Some(&f.provider)).await?;
    let receipt = f.apply(&import, data.clone(), "").await?;
    assert_eq!(receipt["bindings"], data["bindings"]);
    for hidden in [file, FAKE, "OTHER", "matchPath", "duplicateOf"] {
        assert!(!receipt.to_string().contains(hidden));
    }
    assert_eq!(f.provider.list().await?.len(), 1);
    assert_eq!(f.provider.history(SAVED).await?.len(), 1);
    assert_eq!(fs::read_to_string(file)?, synthetic);
    Ok(())
}

#[tokio::test]
async fn collisions_never_overwrite_or_retry_after_claim() -> Result<()> {
    let mut f = Fixture::new()?;
    let req = f.request("save", Some("MODEL_KEY"))?;
    f.provider.put(SAVED, FAKE, 0).await?;
    let input = json!({"bindings":{"MODEL_KEY":SAVED}});
    assert!(f.apply(&req, input.clone(), "another").await.is_err());
    assert_eq!(f.receipt(&req)?["status"], "failed");
    assert!(f.apply(&req, input, "another").await.is_err());
    assert!(f.db.project("local", "editor", "dev")?.bindings.is_empty());
    assert_eq!(f.provider.read(SAVED, None).await?.as_str(), FAKE);
    Ok(())
}

#[tokio::test]
async fn rejection_is_durable_and_owner_review_cannot_be_substituted() -> Result<()> {
    let mut f = Fixture::new()?;
    let req = f.request("save", Some("MODEL_KEY"))?;
    let d = json!({"workspace":"local","id":req.id,"review":{"dir":"/foreign"},"bindings":{"MODEL_KEY":SAVED}});
    assert!(handle(
        &mut f.db,
        &f.w,
        "approveRequest",
        &d,
        Zeroizing::new(FAKE.into())
    )
    .await
    .is_err());
    let deny = json!({"workspace":"local","id":req.id});
    let result = handle(
        &mut f.db,
        &f.w,
        "rejectRequest",
        &deny,
        Zeroizing::default(),
    )
    .await?;
    assert_eq!(result["status"], "rejected");
    assert!(f.db.claim(&req, &Bindings::new()).is_err());
    assert!(f.provider.list().await?.is_empty());
    assert!(!json!(f.db.audit("local")?).to_string().contains(FAKE));
    let db = Store::open(f.home.path())?;
    assert_eq!(db.receipt("local", "editor", "dev", &req.id)?, result);
    assert!(db.receipt("local", "editor", "prod", &req.id).is_err());
    assert!(db.receipt("another", "editor", "dev", &req.id).is_err());
    Ok(())
}

#[test]
fn reservation_is_exclusive_and_manual_rebind_invalidates_pending_requests() -> Result<()> {
    let mut f = Fixture::new()?;
    let first = f.request("save", Some("ONE"))?;
    assert_eq!(f.request("save", Some("ONE"))?, first);
    let second = f.request("generate", Some("TWO"))?;
    let mut another = Store::open(f.home.path())?;
    let reserved = Bindings::from([("ONE".to_string(), "/local/editor/dev/one".to_string())]);
    f.db.claim(&first, &reserved)?;
    let mut parallel = f.p.clone();
    parallel.project = "another".into();
    parallel.bindings = reserved;
    assert!(another.bind("local", &parallel, false).is_err());
    assert!(f.receipt(&first)?.get("bindings").is_none());
    assert!(another.claim(&first, &Bindings::new()).is_err());
    assert!(another.claim(&second, &Bindings::new()).is_err());
    assert!(another.reject("local", &first.id).is_err());
    f.p.bindings.insert("OTHER".into(), SAVED.into());
    assert!(another.bind("local", &f.p, false).is_err());
    f.db.fail_request(&first)?;
    another.bind("local", &f.p, false)?;
    assert_eq!(f.receipt(&second)?["status"], "stale");
    assert!(f.db.claim(&second, &Bindings::new()).is_err());
    assert!(f.request("generate", Some("NAME")).is_err());
    Ok(())
}

#[tokio::test]
async fn creating_a_missing_path_cannot_grant_access_to_an_existing_consumer() -> Result<()> {
    let mut f = Fixture::new()?;
    let mut other = f.p.clone();
    other.project = "consumer".into();
    other.bindings.insert("AGENT".into(), SAVED.into());
    let other = f.db.bind("local", &other, false)?;
    f.db.approve("local", &other, &["task".into()], &Target::demo(), 15)?;
    let req = f.request("generate", Some("MODEL_KEY"))?;
    let mut d = json!({"bindings":{"MODEL_KEY":SAVED}});
    assert!(f.apply(&req, d.clone(), "").await.is_err());
    let import = f.request("import", None)?;
    let file = Path::new(&f.p.dir).join(".env");
    fs::write(&file, format!("MODEL_KEY={FAKE}"))?;
    d["file"] = json!(file);
    preview(
        &import,
        &f.p,
        &f.w,
        file.to_str().unwrap(),
        Some(&f.provider),
    )
    .await?;
    assert!(f.apply(&import, d.clone(), "").await.is_err());
    assert!(f.provider.list().await?.is_empty());
    f.provider.put(SAVED, FAKE, 0).await?;
    let retry = f.request("import", None)?;
    preview(
        &retry,
        &f.p,
        &f.w,
        file.to_str().unwrap(),
        Some(&f.provider),
    )
    .await?;
    assert_eq!(f.apply(&retry, d, "").await?["status"], "approved");
    assert_eq!(f.provider.history(SAVED).await?.len(), 1);
    Ok(())
}

#[test]
fn queue_bounds_expiry_and_interrupted_writes_are_fail_closed() -> Result<()> {
    let mut f = Fixture::new()?;
    let expired = f.request("import", None)?;
    let crashed = f.request("generate", Some("SOME_KEY"))?;
    f.db.claim(&crashed, &Bindings::new())?;
    let db = crate::store::private_connection(f.home.path(), "vaultcenter.sqlite3")?;
    db.execute("UPDATE agent_requests SET expires=unixepoch()-2000", [])?;
    assert_eq!(f.receipt(&expired)?["status"], "expired");
    assert_eq!(f.receipt(&crashed)?["status"], "failed");
    assert!(f.db.claim(&expired, &Bindings::new()).is_err());
    db.execute("UPDATE agent_requests SET created=unixepoch()-86401", [])?;
    assert!(f.receipt(&expired).is_err());
    for i in 0..50 {
        f.request("generate", Some(&format!("ITEM_{i}")))?;
    }
    assert!(f.request("import", None).is_err());
    assert_eq!(f.db.inbox("local")?.len(), 50);
    Ok(())
}

#[test]
fn replacing_the_directory_and_overriding_the_request_are_blocked() -> Result<()> {
    let mut f = Fixture::new()?;
    let mut d = json!({"workspace":"local","project":"editor","env":"dev","revision":f.p.revision,"kind":"bind","name":"KEY","reference":SAVED});
    let r = propose(&mut f.db, &f.w, &d)?;
    let req = f.db.pending("local", field(&r, "id")?)?;
    assert!(selection(&f.w, &f.p, &req, &json!({"bindings":{"KEY":GENERATED}}), "").is_err());
    d["reference"] = json!("/other/shared/path");
    assert!(propose(&mut f.db, &f.w, &d).is_err());
    d["reference"] = json!(SAVED);
    d["value"] = json!(FAKE);
    assert!(propose(&mut f.db, &f.w, &d).is_err());
    fs::rename(&f.p.dir, f.home.path().join("original"))?;
    fs::create_dir(&f.p.dir)?;
    assert!(f.db.claim(&req, &Bindings::new()).is_err());
    Ok(())
}
