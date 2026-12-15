use super::*;
use std::fs;
use tempfile::TempDir;

fn tempdir() -> std::io::Result<TempDir> {
    let mut builder = tempfile::Builder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(fs::Permissions::from_mode(0o700));
    }
    builder.tempdir()
}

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
    let target = runtime::Target::demo();
    db.approve("demo", &p, &cmd, &target, 60)?;
    assert!(db
        .approved("demo", &p, &["program".into(), "prod".into()])
        .is_err());
    assert!(db.project("demo", "example", "production").is_err());
    let mut same = db.bind("demo", &p, false)?;
    assert_eq!(db.approved("demo", &same, &cmd)?.target, target);
    same.bindings.insert("SECOND".into(), "/demo/y".into());
    let changed = db.bind("demo", &same, false)?;
    assert!(db.approved("demo", &changed, &cmd).is_err());
    assert!(db.approved("demo", &p, &cmd).is_err());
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
    if std::env::var("VAULTCENTER_TEST_CHILD").as_deref() == Ok("timeout") {
        std::thread::sleep(std::time::Duration::from_secs(30));
    }
    if std::env::var("VAULTCENTER_TEST_CHILD").as_deref() == Ok("agent") {
        for name in [
            "HOME",
            "USER",
            "VAULTCENTER_HOME",
            "AWS_PROFILE",
            "DBUS_SESSION_BUS_ADDRESS",
            "CARGO_MANIFEST_DIR",
        ] {
            assert!(std::env::var_os(name).is_none(), "leaked {name}");
        }
        #[cfg(unix)]
        assert_eq!(std::env::var("PATH").unwrap(), "/usr/bin:/bin");
        fs::File::create_new("agent-proof").unwrap();
    }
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
    let exe = runtime::prepare(&p, &cmd, false)?;
    let env = dotenv::Values::from([(
        "VAULTCENTER_TEST_CHILD".into(),
        Zeroizing::new("fixture".into()),
    )]);
    let mut different = runtime::prepare(&p, &cmd, false)?;
    different.target.executable = "different".into();
    assert!(runtime::spawn(&p, &cmd, different, &env, runtime::Channel::Quiet).is_err());
    let mut child = runtime::spawn(&p, &cmd, exe, &env, runtime::Channel::Quiet)?;
    assert!(child.stdout.is_none() && child.stderr.is_none() && child.stdin.is_none());
    assert!(child.wait().await?.success());
    assert!(tmp.path().join("proof").is_file());
    Ok(())
}

#[cfg(unix)]
#[test]
fn restored_catalog_must_be_private_including_sidecars() -> Result<()> {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let tmp = tempdir()?;
    let dir = tmp.path();
    let path = dir.join("vaultcenter.sqlite3");
    drop(Store::open(dir)?);
    assert_eq!(fs::metadata(&path)?.permissions().mode() & 0o777, 0o600);
    fs::set_permissions(dir, fs::Permissions::from_mode(0o755))?;
    assert!(Store::open(dir).is_err());
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644))?;
    assert!(Store::open(dir).is_err());
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    let link = dir.join("alias");
    fs::hard_link(&path, &link)?;
    assert!(Store::open(dir).is_err());
    fs::remove_file(link)?;
    for suffix in ["-journal", "-wal", "-shm"] {
        let other = dir.join(format!("vaultcenter.sqlite3{suffix}"));
        symlink(&path, &other)?;
        assert!(Store::open(dir).is_err());
        fs::remove_file(&other)?;
        fs::write(&other, "synthetic")?;
        fs::set_permissions(&other, fs::Permissions::from_mode(0o640))?;
        assert!(Store::open(dir).is_err());
        fs::remove_file(other)?;
    }
    assert!(store::private_connection(dir, "../outside").is_err());
    drop(Store::open(dir)?);
    Ok(())
}

#[test]
fn scoped_grants_expire_and_reapproval_does_not_resume_old_runs() -> Result<()> {
    let tmp = tempdir()?;
    let mut db = Store::open(tmp.path())?;
    db.add(&demo())?;
    let p = db.project("demo", "capas", "dev")?;
    let cmd = &p.commands[0];
    let grant = db.approved("demo", &p, cmd)?;
    assert!(db.approved("other", &p, cmd).is_err());
    for ttl in [0, 1441] {
        assert!(db.approve("demo", &p, cmd, &grant.target, ttl).is_err());
    }
    let mut wrong = p.clone();
    wrong.bindings.clear();
    assert!(db.approved("demo", &wrong, cmd).is_err());
    assert!(db.approve("demo", &wrong, cmd, &grant.target, 1).is_err());
    db.revoke(&p, cmd)?;
    let expires = db.approve("demo", &p, cmd, &grant.target, 1)?;
    assert_eq!(
        db.project("demo", "capas", "dev")?.grant_expiries,
        [expires]
    );
    assert!(db
        .launch::<()>("demo", &p, cmd, &grant, || panic!("stale grant executed"))
        .is_err());
    let current = db.approved("demo", &p, cmd)?;
    db.launch("demo", &p, cmd, &current, || Ok(()))?;
    let conn = store::private_connection(tmp.path(), "vaultcenter.sqlite3")?;
    conn.execute(
        "UPDATE scoped_grants SET expires=unixepoch() WHERE revision=?",
        [&p.revision],
    )?;
    assert!(db.approved("demo", &p, cmd).is_err());
    assert!(db.project("demo", "capas", "dev")?.commands.is_empty());
    assert!(db
        .launch::<()>("demo", &p, cmd, &current, || panic!(
            "expired grant executed"
        ))
        .is_err());
    Ok(())
}

#[test]
fn upgrade_preserves_active_simulations_only() -> Result<()> {
    let tmp = tempdir()?;
    let dir = tmp.path();
    let mut original = Store::open(dir)?;
    original.add(&demo())?;
    original.add(&Workspace::offline("local".into()))?;
    let mut actual = project_data(dir);
    actual.bindings.clear();
    original.bind("local", &actual, false)?;
    drop(original);
    let conn = store::private_connection(dir, "vaultcenter.sqlite3")?;
    conn.execute_batch(r#"
        PRAGMA user_version=0;
        DROP TABLE scoped_grants;
        CREATE TABLE grants(revision TEXT, argv TEXT, executable TEXT);
        INSERT INTO grants SELECT revision, '["simular"]', 'simular' FROM projects WHERE project != 'capas';
        INSERT INTO grants SELECT revision, '["other"]', '/other' FROM projects;
    "#)?;
    let db = Store::open(dir)?;
    assert!(db.project("demo", "capas", "dev")?.commands.is_empty());
    assert!(db.project("local", "example", "dev")?.commands.is_empty());
    let p = db.project("demo", "transcritor", "dev")?;
    assert_eq!(p.commands, vec![vec!["simular"]]);
    assert_eq!(
        db.approved("demo", &p, &p.commands[0])?.target,
        runtime::Target::demo()
    );
    Ok(())
}

#[test]
fn upgrading_removes_legacy_grants_and_limits_existing_and_new_events() -> Result<()> {
    let tmp = tempdir()?;
    let dir = tmp.path();
    let conn = store::private_connection(dir, "vaultcenter.sqlite3")?;
    conn.execute_batch(
        "CREATE TABLE grants (revision TEXT, argv TEXT, executable TEXT);
         INSERT INTO grants VALUES ('old','[]','legacy');
         CREATE TABLE events(id INTEGER PRIMARY KEY, workspace TEXT NOT NULL, time INTEGER NOT NULL,
             action TEXT NOT NULL, target TEXT NOT NULL, ok INTEGER NOT NULL);
         WITH RECURSIVE n(i) AS (VALUES(1) UNION ALL SELECT i+1 FROM n WHERE i<215)
             INSERT INTO events(workspace,time,action,target,ok) SELECT 'a', i, 'audit', i, 1 FROM n;
         INSERT INTO events(workspace,time,action,target,ok) VALUES('b',1,'audit','keep',1);"
    )?;
    let db = Store::open(dir)?;
    assert!(!conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='grants')",
        [],
        |r| r.get::<_, bool>(0)
    )?);
    assert_eq!(db.audit("a")?[199]["target"], "16");
    db.record("a", "audit", "new", true)?;
    assert_eq!(db.audit("a")?[199]["target"], "17");
    assert_eq!(db.audit("b")?[0]["target"], "keep");
    assert_eq!(
        conn.query_row("SELECT count(*) FROM events", [], |r| r.get::<_, i64>(0))?,
        201
    );
    Ok(())
}

#[cfg(unix)]
#[tokio::test]
async fn consent_binds_the_exact_command_executable_revision_and_directory() -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let tmp = tempdir()?;
    let root = tmp.path();
    let dir = root.join("project");
    fs::create_dir(&dir)?;
    let exe = root.join("fixture");
    fs::write(&exe, b"synthetic version one")?;
    fs::set_permissions(&exe, fs::Permissions::from_mode(0o700))?;
    let mut data = json!({
        "workspace":"local","project":"app","env":"dev","dir":dir,
        "bindings":{"FIRST":"/local/first"}, "command":[exe, "argument"]
    });
    let bound = dispatch_at(root, "bind", data.clone()).await?;
    assert!(dispatch_at(root, "review", data.clone()).await.is_err());
    data["revision"] = bound["revision"].clone();
    for (name, value) in [
        ("ttlMinutes", json!(120)),
        ("command", json!([exe, "different"])),
        ("bindings", json!({})),
    ] {
        let mut review = dispatch_at(root, "review", data.clone()).await?;
        review[name] = value;
        assert!(dispatch_at(root, "approve", review).await.is_err());
    }
    let review = dispatch_at(root, "review", data.clone()).await?;
    assert_eq!(review["ttlMinutes"], 60);
    assert_eq!(review["digest"].as_str().unwrap().len(), 64);
    dispatch_at(root, "approve", review.clone()).await?;
    assert!(dispatch_at(root, "approve", review).await.is_err());
    let stale = dispatch_at(root, "review", data.clone()).await?;
    fs::write(&exe, b"synthetic version two")?;
    assert!(dispatch_at(root, "approve", stale).await.is_err());
    // Rejection must happen before any call to the real credential store.
    let db = Store::open(root)?;
    let p = db.project("local", "app", "dev")?;
    let cmd = argv(&data)?;
    let approved = db.approved("local", &p, &cmd)?;
    assert_ne!(approved.target, runtime::prepare(&p, &cmd, false)?.target);
    let stale = dispatch_at(root, "review", data.clone()).await?;
    fs::rename(&dir, root.join("archive"))?;
    fs::create_dir(&dir)?;
    assert!(dispatch_at(root, "approve", stale).await.is_err());
    let stale = dispatch_at(root, "review", data.clone()).await?;
    data["bindings"] = json!({"SECOND":"/local/second"});
    dispatch_at(root, "bind", data.clone()).await?;
    assert!(dispatch_at(root, "approve", stale).await.is_err());
    assert!(dispatch_at(root, "review", data).await.is_err());
    assert!(db.project("local", "app", "dev")?.commands.is_empty());
    Ok(())
}

#[tokio::test]
async fn agent_launch_uses_a_scrubbed_environment_and_has_a_deadline() -> Result<()> {
    let tmp = tempdir()?;
    let mut p = project_data(tmp.path());
    let cmd = vec![
        std::env::current_exe()?.to_string_lossy().into_owned(),
        "--exact".into(),
        "tests::fixture_child_process".into(),
    ];
    let channel = runtime::Channel::Agent;
    for name in ["HOME", "Path", "AWS_PROFILE", "LD_PRELOAD", "NODE_OPTIONS"] {
        p.bindings = Bindings::from([(name.into(), "/demo/fixture".into())]);
        assert!(channel.validate(&p).is_err());
    }
    p.bindings = Bindings::from([("VAULTCENTER_TEST_CHILD".into(), "/demo/fixture".into())]);
    for value in ["agent", "timeout"] {
        let values = dotenv::Values::from([(
            "VAULTCENTER_TEST_CHILD".into(),
            Zeroizing::new(value.into()),
        )]);
        let prepared = runtime::prepare(&p, &cmd, false)?;
        let mut child = runtime::spawn(&p, &cmd, prepared, &values, channel)?;
        assert!(child.stdin.is_none() && child.stdout.is_none() && child.stderr.is_none());
        if value == "agent" {
            assert!(channel.wait(&mut child).await?.success());
            assert!(tmp.path().join("agent-proof").exists());
        } else {
            assert!(
                runtime::wait_bounded(&mut child, std::time::Duration::from_millis(50))
                    .await
                    .is_err()
            );
            assert!(child.try_wait()?.is_some());
        }
    }
    Ok(())
}
