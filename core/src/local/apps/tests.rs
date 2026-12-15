use super::*;
use crate::{ensure_local, local::unseal};
use std::os::unix::fs::{symlink, PermissionsExt};
use tempfile::TempDir;

fn home() -> Result<TempDir> {
    let dir = tempfile::tempdir()?;
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700))?;
    Ok(dir)
}

fn profile(root: &Path) -> Profile {
    Profile {
        id: "editor-check".into(),
        project: "editor".into(),
        dir: root.join("project").to_string_lossy().into(),
        source: ".env".into(),
        script: root
            .join(".local/lib/vaultcenter/consumers/example.py")
            .to_string_lossy()
            .into(),
        args: vec!["check".into()],
        files: vec![root.join("dependency").to_string_lossy().into()],
        forward: false,
        check: true,
        names: vec![],
    }
}

fn project(s: &Profile) -> Project {
    Project {
        project: s.project.clone(),
        env: "dev".into(),
        dir: s.dir.clone(),
        bindings: Bindings::from([("MODEL_KEY".into(), "/local/example/model".into())]),
        ..Default::default()
    }
}

fn grant(root: &Path) -> Grant {
    let s = profile(root);
    Grant {
        pinned: Pinned {
            home: root.to_owned(),
            revision: "synthetic-revision".into(),
            directory_id: "synthetic-dir".into(),
            bindings: project(&s).bindings,
            profile: s,
            hashes: BTreeMap::new(),
        },
        expires: Some(1_900_000_000),
    }
}

#[test]
fn envelope_authenticates_vault_id_profile_id_and_ciphertext() -> Result<()> {
    let dir = home()?;
    let mut v = Vault::for_test(dir.path())?;
    let g = grant(dir.path());
    let id = &g.pinned.profile.id;
    let body = serde_json::to_vec(&g)?;
    let blob = seal(&v.key, &aad(&v, id), &body)?;
    let decoded = decode(&v, id, &blob)?;
    assert!(decoded.pinned == g.pinned && decoded.expires == g.expires);
    assert!(decode(&v, "other", &blob).is_err());
    // Even an authentic envelope must agree with the identity inside it.
    let mismatched = seal(&v.key, &aad(&v, "other"), &body)?;
    assert!(decode(&v, "other", &mismatched).is_err());
    for index in [0, 24, blob.len() - 1] {
        let mut changed = blob.clone();
        changed[index] ^= 1;
        assert!(decode(&v, id, &changed).is_err());
    }
    for len in [0, 39, blob.len() - 1] {
        assert!(decode(&v, id, &blob[..len]).is_err());
    }
    v.id.push('x');
    assert!(decode(&v, id, &blob).is_err());
    Ok(())
}

#[test]
fn application_envelopes_have_a_separate_bounded_size() -> Result<()> {
    let dir = home()?;
    let v = Vault::for_test(dir.path())?;
    let mut g = grant(dir.path());
    for index in 0..48 {
        g.pinned.hashes.insert(
            format!("/synthetic/long-directory/adapter-dependency-{index}"),
            "0".repeat(64),
        );
    }
    let id = &g.pinned.profile.id;
    let metadata = aad(&v, id);
    let mut body = serde_json::to_vec(&g)?;
    assert!(body.len() > 4096 && body.len() < MAX_GRANT);
    let ordinary = seal(&v.key, &metadata, &body[..4096])?;
    assert!(unseal(&v.key, &metadata, &ordinary).is_ok());
    let oversized = seal(&v.key, &metadata, &body[..4097])?;
    assert!(unseal(&v.key, &metadata, &oversized).is_err());
    let blob = seal(&v.key, &metadata, &body)?;
    assert!(unseal(&v.key, &metadata, &blob).is_err());
    assert!(decode(&v, id, &blob)?.pinned == g.pinned);
    // Whitespace keeps JSON valid so an oversized body fails on size alone.
    body.resize(MAX_GRANT, b' ');
    assert!(decode(&v, id, &seal(&v.key, &metadata, &body)?).is_ok());
    body.push(b' ');
    assert!(decode(&v, id, &seal(&v.key, &metadata, &body)?).is_err());
    Ok(())
}

#[test]
fn changed_bindings_revoke_only_grants_on_the_old_revision() -> Result<()> {
    let dir = home()?;
    let mut store = Store::open(dir.path())?;
    ensure_local(&mut store)?;
    let mut item = grant(dir.path()).pinned;
    let mut p = store.bind("local", &project(&item.profile), true)?;
    item.revision.clone_from(&p.revision);
    let mut other = project(&item.profile);
    other.project = "unrelated".into();
    let other = store.bind("local", &other, true)?;
    for (id, revision) in [
        ("editor-check", &p.revision),
        ("editor-run", &p.revision),
        ("unrelated", &other.revision),
    ] {
        store.conn.execute(
            "INSERT INTO local_apps(id,revision,sealed) VALUES(?1,?2,?3)",
            params![id, revision, b"synthetic"],
        )?;
    }
    let unchanged = store.bind("local", &p, true)?;
    assert_eq!(unchanged.revision, p.revision);
    assert_eq!(current(&store.conn, &item)?, p);
    assert!(stored(&store.conn, "editor-run").is_ok());
    p.bindings.insert("MODEL_KEY".into(), "/local/next".into());
    let updated = store.bind("local", &p, true)?;
    assert_ne!(updated.revision, item.revision);
    assert!(current(&store.conn, &item).is_err());
    assert!(stored(&store.conn, "editor-check").is_err());
    assert!(stored(&store.conn, "editor-run").is_err());
    assert!(stored(&store.conn, "unrelated").is_ok());
    Ok(())
}

#[test]
fn reserved_ids_and_out_of_scope_arguments_are_refused() -> Result<()> {
    for id in ["", ".", "..", "--all", "a/b", "x\n", &"x".repeat(129)] {
        assert!(!valid_id(id));
    }
    assert!(valid_id("example-1.dev"));
    let mut s = profile(Path::new("/synthetic"));
    validate_tail(&s, &[])?;
    assert!(validate_tail(&s, &["--extra".into()]).is_err());
    s.check = false;
    s.forward = true;
    validate_tail(&s, &["--port".into(), "9020".into()])?;
    validate_tail(&s, &["x".repeat(32768)])?;
    validate_tail(&s, &vec!["a".into(); 128])?;
    assert!(validate_tail(&s, &["x\0y".into()]).is_err());
    assert!(validate_tail(&s, &["x".repeat(32769)]).is_err());
    assert!(validate_tail(&s, &vec!["a".into(); 129]).is_err());
    Ok(())
}

#[test]
fn pin_detects_script_dependencies_directory_swaps_and_invalid_profiles() -> Result<()> {
    // Resolve HOME only in an isolated child. Never change the test runner's
    // environment, load an installed adapter, execute a script or open a keyring.
    const CHILD: &str = "VAULTCENTER_TEST_PRIVATE_APPS";
    const NAME: &str =
        "local::apps::tests::pin_detects_script_dependencies_directory_swaps_and_invalid_profiles";
    if env::var_os(CHILD).is_none() {
        let dir = home()?;
        let root = dir.path().canonicalize()?;
        let status = Command::new(env::current_exe()?)
            .args(["--exact", NAME])
            .env_clear()
            .env(CHILD, &root)
            .env("HOME", &root)
            .env("VAULTCENTER_HOME", root.join("data"))
            .current_dir(&root)
            .status()?;
        assert!(status.success() && root.join("tested").is_file());
        return Ok(());
    }
    let root = env::current_dir()?;
    assert_eq!(env::var_os(CHILD).unwrap(), root.as_os_str());
    assert_eq!(env::var_os("HOME").unwrap(), root.as_os_str());
    assert_eq!(data_dir()?, root.join("data"));
    let s = profile(&root);
    fs::create_dir(&s.dir)?;
    let script = Path::new(&s.script);
    fs::create_dir_all(script.parent().unwrap())?;
    fs::write(script, b"# mock")?;
    fs::set_permissions(script, fs::Permissions::from_mode(0o600))?;
    fs::write(&s.files[0], b"original")?;
    let mut store = Store::open(&data_dir()?)?;
    ensure_local(&mut store)?;
    store.bind("local", &project(&s), true)?;
    let original = pin(&store, s.clone())?;
    assert!(pin(&store, s.clone())? == original);
    let mut changed = s.clone();
    changed.names.push("UNKNOWN_KEY".into());
    assert!(pin(&store, changed).is_err());
    let mut changed = s.clone();
    changed.names.push("MODEL_KEY".into());
    assert!(pin(&store, changed)? != original);
    let plan = root.join("plan.json");
    fs::write(&plan, serde_json::to_vec(&[&s, &s])?)?;
    fs::set_permissions(&plan, fs::Permissions::from_mode(0o600))?;
    assert!(review(&plan, false).is_err());
    let mut run = s.clone();
    run.id = "editor-run".into();
    run.check = false;
    fs::write(&plan, serde_json::to_vec(&[&run, &s])?)?;
    let checks = review(&plan, true)?;
    assert!(checks.0.len() == 1 && checks.0[0] == original);
    assert_eq!(review(&plan, false)?.0.len(), 2);
    let source = Path::new(&s.dir).join(".env");
    fs::write(
        &source,
        b"EXAMPLE_CLIENT_ID=fixture\nAWS_ACCESS_KEY_ID=fixture\n",
    )?;
    fs::set_permissions(&source, fs::Permissions::from_mode(0o600))?;
    for bad in [
        "MISSING_CLIENT_ID",
        "MODEL_KEY",
        "LD_TRICK_CLIENT_ID",
        "OTHER=VALUE",
    ] {
        assert!(review(&plan, false)?.include_identifiers(&[bad]).is_err());
    }
    let mut migration = review(&plan, false)?;
    migration.include_identifiers(&["EXAMPLE_CLIENT_ID", "AWS_ACCESS_KEY_ID"])?;
    assert_eq!(migration.1.len(), 2);
    assert_ne!(
        migration.1["EXAMPLE_CLIENT_ID"],
        migration.1["AWS_ACCESS_KEY_ID"]
    );
    assert!(migration
        .include_identifiers(&["EXAMPLE_CLIENT_ID"])
        .is_err());
    fs::write(
        &source,
        b"EXAMPLE_CLIENT_ID=changed\nAWS_ACCESS_KEY_ID=fixture\n",
    )?;
    assert!(transfer::selected("local", source.to_str().unwrap(), &s.dir, &migration.1).is_err());
    assert!(pin(&store, s.clone())? == original);
    fs::set_permissions(&plan, fs::Permissions::from_mode(0o644))?;
    assert!(review(&plan, false).is_err());
    fs::write(script, b"# changed")?;
    assert!(pin(&store, s.clone())? != original);
    fs::write(script, b"# mock")?;
    fs::write(&s.files[0], b"changed")?;
    assert!(pin(&store, s.clone())? != original);
    fs::write(&s.files[0], b"original")?;
    assert!(pin(&store, s.clone())? == original);
    fs::rename(&s.dir, root.join("old"))?;
    fs::create_dir(&s.dir)?;
    assert!(pin(&store, s.clone())? != original);
    let mut changed = s.clone();
    changed.forward = true;
    assert!(pin(&store, changed).is_err());
    for source in ["../.env", "arbitrary.txt", "/tmp/.env"] {
        let mut changed = s.clone();
        changed.source = source.into();
        assert!(pin(&store, changed).is_err());
    }
    let mut changed = s.clone();
    changed.id = "--all".into();
    assert!(pin(&store, changed).is_err());
    let mut changed = s.clone();
    changed.args.push("KEY=synthetic".into());
    assert!(pin(&store, changed).is_err());
    fs::set_permissions(script, fs::Permissions::from_mode(0o644))?;
    assert!(pin(&store, s.clone()).is_err());
    fs::set_permissions(script, fs::Permissions::from_mode(0o600))?;
    fs::rename(script, root.join("real.py"))?;
    symlink(root.join("real.py"), script)?;
    assert!(pin(&store, s).is_err());
    fs::write(root.join("tested"), b"ok")?;
    Ok(())
}
