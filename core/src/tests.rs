use super::*;
use std::fs;
use tempfile::tempdir;

fn demo() -> Workspace {
    proposed_workspace(&json!({"workspace":"demo","demo":true})).unwrap()
}

fn project_data(dir: &Path) -> Project {
    Project {
        dir: dir.canonicalize().unwrap().to_str().unwrap().to_owned(),
        project: "example".into(),
        env: "dev".into(),
        bindings: Bindings::from([("FIRST".into(), "/demo/example".into())]),
        ..Default::default()
    }
}

#[test]
fn allowed_prefix_is_a_whole_path_and_env_names_are_unambiguous() {
    for path in [
        "/demo-x/key",
        "/Demo/key",
        "demo/path",
        "/demo/",
        "/demo/../x",
        "/demo/key:3",
        "/demo/x/",
    ] {
        assert!(check_path(&demo(), path).is_err(), "{path}");
    }
    assert!(check_path(&demo(), "/demo/shared/key").is_ok());
    for name in ["1BAD", "A=B", "WITH SPACE", "A\0B", ""] {
        assert!(
            check_bindings(&demo(), &Bindings::from([(name.into(), "/demo/ok".into())])).is_err()
        );
    }
    let aliases = Bindings::from([
        ("foo".into(), "/demo/x".into()),
        ("FOO".into(), "/demo/y".into()),
    ]);
    assert!(check_bindings(&demo(), &aliases).is_err());
}

#[test]
fn workspace_configuration_cannot_be_replaced() -> Result<()> {
    let tmp = tempdir()?;
    let mut db = Store::open(tmp.path())?;
    let mut w = demo();
    db.add(&w)?;
    db.add(&w)?;
    w.region = "us-west-2".into();
    assert!(db.add(&w).is_err());
    assert_eq!(db.workspace("demo")?, demo());
    assert_eq!(db.projects("demo")?.len(), 2);
    assert!(db.workspace("unknown").is_err());
    assert!(proposed_workspace(&json!({"demo":true,"workspace":"private"})).is_err());
    assert!(proposed_workspace(&json!({"demo":false,"workspace":"demo"})).is_err());
    Ok(())
}

#[test]
fn approvals_are_exact_and_cascade_on_rebind() -> Result<()> {
    let tmp = tempdir()?;
    let mut db = Store::open(tmp.path())?;
    db.add(&demo())?;
    let cmd = vec!["program".to_string(), "dev".to_string()];
    let p = db.bind("demo", &project_data(tmp.path()), false)?;
    db.approve(&p, &cmd, "/tmp/fake-program")?;
    assert!(db.approved(&p, &["program".into(), "prod".into()]).is_err());
    assert!(db.project("demo", "example", "production").is_err());
    let mut same = db.bind("demo", &p, false)?;
    assert_eq!(db.approved(&same, &cmd)?, "/tmp/fake-program");
    same.bindings.insert("SECOND".into(), "/demo/y".into());
    let changed = db.bind("demo", &same, false)?;
    assert!(db.approved(&changed, &cmd).is_err());
    assert!(db.approved(&p, &cmd).is_err());
    db.launched(&p, &Versions::from([("FIRST".into(), 123)]))?;
    assert!(db.project("demo", "example", "dev")?.versions.is_empty());
    assert!(db.bind("demo", &p, true).is_err());
    Ok(())
}

#[test]
fn preview_is_redacted_scoped_and_checks_file_changes() -> Result<()> {
    let tmp = tempdir()?;
    let path = tmp.path().join(".env.local");
    let file = path.to_str().unwrap();
    let dir = tmp.path().canonicalize()?;
    let dir = dir.to_str().unwrap();
    fs::write(
        file,
        "FIRST=fake-private-fixture\nSECOND=fake-private-fixture\n",
    )?;
    let result = transfer::preview("a", file)?;
    assert!(!result.to_string().contains("fake-private-fixture"));
    assert_eq!(result[1]["duplicateOf"], "FIRST");
    let selected = Bindings::from([
        ("FIRST".into(), "/a/shared".into()),
        ("SECOND".into(), "/a/shared".into()),
    ]);
    assert!(transfer::selected("b", file, dir, &selected).is_err());
    assert_eq!(transfer::selected("a", file, dir, &selected)?.len(), 1);
    assert!(transfer::selected("a", file, dir, &selected).is_err());
    transfer::preview("a", file)?;
    fs::write(file, "FIRST=one\nSECOND=two")?;
    assert!(transfer::selected("a", file, dir, &selected).is_err());
    transfer::preview("a", file)?;
    assert!(transfer::selected("a", file, dir, &selected).is_err());
    Ok(())
}

#[test]
fn export_is_private_never_overwrites_and_stays_in_the_project() -> Result<()> {
    let root = tempdir()?;
    let project = tempdir()?;
    let p = project_data(project.path());
    let values = dotenv::Values::from([("FIRST".into(), Zeroizing::new("fake-value".into()))]);
    let output = project.path().join(".env");
    let file = output.to_str().unwrap();
    assert!(transfer::export(
        &p,
        root.path().join("outside.env").to_str().unwrap(),
        &values
    )
    .is_err());
    assert!(transfer::export(
        &p,
        project.path().join("settings.json").to_str().unwrap(),
        &values
    )
    .is_err());
    transfer::export(&p, file, &values)?;
    assert!(transfer::export(&p, file, &values).is_err());
    assert_eq!(dotenv::parse(&fs::read_to_string(file)?).unwrap(), values);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{symlink, PermissionsExt};
        assert_eq!(fs::metadata(file)?.permissions().mode() & 0o777, 0o600);
        let link = project.path().join(".env.link");
        symlink(file, &link)?;
        assert!(transfer::preview("a", link.to_str().unwrap()).is_err());
        assert!(transfer::export(&p, link.to_str().unwrap(), &values).is_err());
    }
    Ok(())
}

#[test]
fn doctor_compares_only_observed_versions() {
    let mut p = Project::default();
    p.bindings.insert("A".into(), "/demo/a".into());
    p.bindings.insert("B".into(), "/demo/b".into());
    p.versions.insert("A".into(), 2);
    let diagnosis = report(&p, &Versions::from([("A".into(), 3)]));
    assert_eq!(
        diagnosis,
        json!({"ok":false,"missing":["B"],"outdated":["A"]})
    );
}

#[tokio::test]
async fn demo_rejects_file_system_and_command_escalation() -> Result<()> {
    let home = tempdir()?;
    let root = home.path();
    dispatch_at(
        root,
        "addWorkspace",
        json!({"workspace":"demo","demo":true}),
    )
    .await?;
    let payload = json!({"workspace":"demo","env":"dev","project":"capas","file":"/missing/.env","command":["other"],"value":"never-store-fixture"});
    for action in [
        "run", "export", "read", "reveal", "get", "import", "preview",
    ] {
        assert!(
            dispatch_at(root, action, payload.clone()).await.is_err(),
            "{action}"
        );
    }
    let events = dispatch_at(root, "audit", payload).await?;
    assert!(!events.to_string().contains("never-store-fixture"));
    let db = fs::read(root.join("vaultcenter.sqlite3"))?;
    assert!(!String::from_utf8_lossy(&db).contains("never-store-fixture"));
    Ok(())
}

#[test]
fn futures_can_be_dispatched_from_a_tauri_worker() {
    fn send<T: Send>(_: T) {}
    send(dispatch("workspaces", json!({})));
    send(read_secret("demo", "/demo/key"));
}

#[test]
fn fixture_child_process() {
    // Also invoked as a separate test binary with --exact and an isolated env.
    if std::env::var("VAULTCENTER_TEST_CHILD").as_deref() == Ok("fixture") {
        for name in [
            "VAULTCENTER_HOME",
            "AWS_PROFILE",
            "RUSTUP_HOME",
            "CARGO_MANIFEST_DIR",
            "PWD",
        ] {
            assert!(std::env::var_os(name).is_none(), "leaked {name}");
        }
        fs::File::create_new("proof").unwrap();
    }
}

#[tokio::test]
async fn real_child_sees_only_the_allowlisted_environment_and_its_project() -> Result<()> {
    let tmp = tempdir()?;
    let p = project_data(tmp.path());
    let cmd = vec![
        std::env::current_exe()?.to_string_lossy().into_owned(),
        "--exact".into(),
        "tests::fixture_child_process".into(),
    ];
    let exe = runtime::resolve(&p, &cmd, false)?;
    let env = dotenv::Values::from([(
        "VAULTCENTER_TEST_CHILD".into(),
        Zeroizing::new("fixture".into()),
    )]);
    assert!(runtime::spawn(&p, &cmd, "different", &env, true).is_err());
    let mut child = runtime::spawn(&p, &cmd, &exe, &env, true)?;
    assert!(child.stdout.is_none() && child.stderr.is_none() && child.stdin.is_none());
    assert!(child.wait().await?.success());
    assert!(tmp.path().join("proof").is_file());
    Ok(())
}
