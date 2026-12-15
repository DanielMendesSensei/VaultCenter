use super::*;
use managed::{advance_verified, issue, last_check, reserve, Issuer, Step};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};

const INTERNAL: &str = "/local/dev/internal_service_token";
const REMOTE: &str = "/local/managed/openai/example";
const SENTINEL: &str = "synthetic-control-credential";
fn vault() -> Result<(tempfile::TempDir, Vault)> {
    let d = tempfile::Builder::new().prefix("vc-rotation").tempdir()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(d.path(), std::fs::Permissions::from_mode(0o700))?;
    }
    let v = Vault::for_test(d.path())?;
    schema(&*v.conn()?)?;
    Ok((d, v))
}
fn request(path: &str) -> Value {
    json!({"path":path,"version":1,"mode":"generate","enabled":true,"intervalDays":5,"warnDays":2,"expiresAt":null,"consumers":[]})
}

#[test]
fn generation_requires_the_exact_reviewed_consumers() -> Result<()> {
    let (_d, v) = vault()?;
    v.put(INTERNAL, "synthetic", 0)?;
    let ts = now()?;
    let p = Project {
        project: "service".into(),
        env: "dev".into(),
        revision: "rev1".into(),
        bindings: [("TOKEN".into(), INTERNAL.into())].into(),
        ..Default::default()
    };
    let links = std::slice::from_ref(&p);
    let mut data = request(INTERNAL);
    assert!(configure(&v, &data, links, ts).is_err());
    data["consumers"] = json!([["service", "dev", "stale", "TOKEN"]]);
    assert!(configure(&v, &data, links, ts).is_err());
    data["consumers"] = json!([["service", "dev", "rev1", "TOKEN"]]);
    configure(&v, &data, links, ts)?;
    assert!(rotate(&v, INTERNAL, Some(1), ts, &[]).is_err());
    assert!(rotate(&v, INTERNAL, Some(1), ts, links)?);
    Ok(())
}

#[tokio::test]
async fn scheduler_rotates_once_and_reports_orphan_reservations_without_network() -> Result<()> {
    let (dir, v) = vault()?;
    let d = dir.path();
    crate::ensure_local(&mut Store::open(d)?)?;
    let lock = managed::exclusive(d)?;
    assert!(managed::exclusive(d).is_err());
    drop(lock);
    assert!(!active(d)?);
    v.put(INTERNAL, "synthetic", 0)?;
    let ts = v.list(None)?[0].updated;
    configure(&v, &request(INTERNAL), &[], ts)?;
    assert!(active(d)?);
    assert_eq!(process(d, &v, ts + 3 * DAY).await?.alerts, 1);
    assert_eq!(process(d, &v, ts + 5 * DAY).await?.changed, 1);
    assert_eq!(process(d, &v, ts + 5 * DAY).await?.changed, 0);
    setup_remote(&v, ts)?;
    let summary = process(d, &v, ts + 5 * DAY).await?;
    assert_eq!(
        (summary.failed, summary.changed, summary.revoked),
        (1, 0, 0)
    );
    Ok(())
}

#[tokio::test]
async fn recovery_restores_application_values_without_policies_or_admin_rights() -> Result<()> {
    let (dir, v) = vault()?;
    let ts = now()?;
    let mut r = setup_remote(&v, ts)?;
    issue(&v, REMOTE, &mut r, &Mock::default(), ts).await?;
    let backup = dir.path().join("sample.vcbackup");
    let phrase = "synthetic independent recovery phrase";
    v.backup(&backup, phrase)?;
    let (second, recovered) = vault()?;
    assert_eq!(recovered.recover(&backup, phrase)?, 1);
    assert_eq!(recovered.read(REMOTE, None)?.as_str(), "synthetic-issued-1");
    assert!(!active(second.path())?);
    assert_eq!(list(&recovered, ts, &[])?[0]["status"], "blocked");
    assert_eq!(
        recovered
            .conn()?
            .query_row("SELECT count(*) FROM rotation_admin", [], |row| row
                .get::<_, i64>(0))?,
        0
    );
    Ok(())
}

#[test]
fn opt_in_due_clock_version_fence_and_disable() -> Result<()> {
    let (_dir, v) = vault()?;
    v.put(INTERNAL, "synthetic-original", 0)?;
    let m = v.list(None)?[0].clone();
    let ts = m.updated;
    assert_eq!(list(&v, ts + 91 * DAY, &[])?[0]["status"], "due");
    assert!(rotate(&v, INTERNAL, None, ts + 200 * DAY, &[]).is_err());
    let mut input = request(INTERNAL);
    configure(&v, &input, &[], ts)?;
    assert_eq!(list(&v, ts + 3 * DAY, &[])?[0]["status"], "soon");
    assert!(!rotate(&v, INTERNAL, None, ts + 5 * DAY - 1, &[])?);
    assert!(rotate(&v, INTERNAL, None, ts + 5 * DAY, &[])?);
    assert!(!rotate(&v, INTERNAL, None, ts + 5 * DAY, &[])?);
    assert!(rotate(&v, INTERNAL, Some(1), ts + 5 * DAY, &[]).is_err());
    let secret = v.read(INTERNAL, None)?;
    assert!(secret.len() == 64 && secret.bytes().all(|c| c.is_ascii_hexdigit()));
    let rows = list(&v, ts + 5 * DAY, &[])?;
    assert_eq!(rows[0]["events"][0]["action"], "rotated");
    assert_eq!(rows[0]["events"][0]["toVersion"], 2);
    assert!(!rows.to_string().contains(secret.as_str()));
    assert!(configure(&v, &input, &[], ts).is_err());
    v.put(INTERNAL, "owner-replaced", 2)?;
    assert!(rotate(&v, INTERNAL, None, ts + 30 * DAY, &[]).is_err());
    assert_eq!(list(&v, ts, &[])?[0]["status"], "blocked");
    input["enabled"] = json!(false);
    input["version"] = json!(3);
    configure(&v, &input, &[], ts)?;
    assert!(rotate(&v, INTERNAL, None, ts + 40 * DAY, &[]).is_err());
    assert_eq!(v.list(None)?[0].version, 3);
    Ok(())
}

#[test]
fn explicit_expiry_is_version_specific_and_sensitive_kinds_are_never_randomized() -> Result<()> {
    let (_dir, v) = vault()?;
    for key in [
        "openai_api_key",
        "stripe_webhook_secret",
        "jwt_secret",
        "encryption_key",
        "password",
        "aws_secret_access_key",
        "unknown",
    ] {
        assert!(!eligible(&format!("/local/{key}")));
    }
    let path = "/local/dev/openai_api_key";
    v.put(path, "example", 0)?;
    let ts = now()?;
    let mut data = request(path);
    assert!(configure(&v, &data, &[], ts).is_err());
    data["mode"] = json!("remind");
    for (d, w) in [(0, 0), (366, 1), (7, 7), (2, -1)] {
        data["intervalDays"] = json!(d);
        data["warnDays"] = json!(w);
        assert!(configure(&v, &data, &[], ts).is_err());
    }
    data["intervalDays"] = json!(30);
    data["warnDays"] = json!(2);
    data["expiresAt"] = json!(ts - 1);
    assert!(configure(&v, &data, &[], ts).is_err());
    data["expiresAt"] = json!(ts + 3 * DAY);
    configure(&v, &data, &[], ts)?;
    assert_eq!(list(&v, ts + DAY, &[])?[0]["status"], "soon");
    assert_eq!(list(&v, ts + 3 * DAY, &[])?[0]["status"], "expired");
    v.put(path, "example2", 1)?;
    assert!(list(&v, ts + 3 * DAY, &[])?[0]["expiresAt"].is_null());
    assert!(v.put(REMOTE, "no", 0).is_err());
    Ok(())
}

#[test]
fn tampered_policy_damaged_secret_or_changed_consumers_fail_closed() -> Result<()> {
    let (_dir, v) = vault()?;
    v.put(INTERNAL, "example", 0)?;
    let ts = now()?;
    configure(&v, &request(INTERNAL), &[], ts)?;
    let changed = Project {
        bindings: [("TOKEN".into(), INTERNAL.into())].into(),
        ..Default::default()
    };
    assert!(rotate(&v, INTERNAL, Some(1), ts, &[changed]).is_err());
    v.conn()?
        .execute("UPDATE secrets SET sealed=zeroblob(47)", [])?;
    assert!(rotate(&v, INTERNAL, Some(1), ts, &[]).is_err());
    assert_eq!(v.list(None)?[0].version, 1);
    v.conn()?
        .execute("UPDATE rotation_rules SET sealed=zeroblob(47)", [])?;
    assert!(list(&v, ts, &[]).is_err());
    assert!(rotate(&v, INTERNAL, Some(1), ts, &[]).is_err());
    Ok(())
}

#[derive(Default)]
struct Mock {
    posts: AtomicUsize,
    invalid: AtomicBool,
    deleted: Mutex<Vec<String>>,
}
#[async_trait::async_trait]
impl Issuer for Mock {
    async fn inspect(&self, id: &str) -> Result<()> {
        ensure!(id.starts_with("key_"), BAD);
        Ok(())
    }
    async fn issue(&self, _: &str, _: &[String], _: i64) -> Result<(String, Zeroizing<String>)> {
        let n = self.posts.fetch_add(1, SeqCst) + 1;
        Ok((
            format!("key_{n}"),
            Zeroizing::new(format!("synthetic-issued-{n}")),
        ))
    }
    async fn probe(&self, _: &str) -> Result<()> {
        ensure!(!self.invalid.load(SeqCst), BAD);
        Ok(())
    }
    async fn revoke(&self, id: &str) -> Result<()> {
        self.deleted.lock().unwrap().push(id.into());
        Ok(())
    }
}
fn setup_remote(v: &Vault, ts: i64) -> Result<Rule> {
    let mut r = Rule {
        days: 2,
        warn: 1,
        enabled: true,
        managed: Some(Managed {
            project: "proj_example".into(),
            account: "svc_acct_test".into(),
            scopes: vec!["api.model.read".into()],
            lifetime: 4,
            current: String::new(),
            previous: None,
            busy: false,
        }),
        ..Default::default()
    };
    reserve(v, REMOTE, &mut r, ts, Some(SENTINEL))?;
    Ok(r)
}
fn checked(s: &Store, p: &Project, ver: i64, ok: bool) -> Result<()> {
    let versions = [("KEY".into(), ver)].into();
    s.launched(p, &versions)?;
    s.checked_use(p, &versions, ok)
}
#[tokio::test]
async fn never_revoke_before_all_consumers_succeed_and_new_key_is_verified() -> Result<()> {
    let (dir, v) = vault()?;
    let d = dir.path();
    let mut s = Store::open(d)?;
    crate::ensure_local(&mut s)?;
    let ts = now()?;
    let mut r = setup_remote(&v, ts)?;
    let api = Mock::default();
    issue(&v, REMOTE, &mut r, &api, ts).await?;
    assert!(last_check(d, REMOTE, 1)?.is_none());
    let mut linked = Vec::new();
    for project in ["one", "two"] {
        let p = Project {
            project: project.into(),
            env: "dev".into(),
            dir: d.display().to_string(),
            bindings: [("KEY".into(), REMOTE.into())].into(),
            ..Default::default()
        };
        linked.push(s.bind("local", &p, false)?);
        checked(&s, linked.last().unwrap(), 1, true)?;
    }
    let snapshot = last_check(d, REMOTE, 1)?.unwrap();
    let m = v.list(None)?[0].clone();
    assert!(matches!(
        advance_verified(d, &v, &m, &mut r, &api, ts + 2 * DAY, snapshot).await?,
        Step::Changed
    ));
    let m = v.list(None)?[0].clone();
    assert_eq!(m.version, 2);
    assert!(matches!(
        managed::advance(d, &v, &m, r.clone(), ts + 2 * DAY).await?,
        Step::Pending
    ));
    checked(&s, &linked[0], 2, true)?;
    checked(&s, &linked[1], 2, false)?;
    assert!(last_check(d, REMOTE, 2)?.is_none());
    assert!(api.deleted.lock().unwrap().is_empty());
    checked(&s, &linked[1], 2, true)?;
    let snapshot = last_check(d, REMOTE, 2)?.unwrap();
    {
        let _guard = managed::cutover(d)?;
        assert!(checked(&s, &linked[0], 2, false).is_err());
        let mut removed = linked[1].clone();
        removed.bindings.clear();
        assert!(s.bind("local", &removed, true).is_err());
        assert!(last_check(d, REMOTE, 2)?.is_some());
    }
    api.invalid.store(true, SeqCst);
    assert!(
        advance_verified(d, &v, &m, &mut r, &api, ts + 2 * DAY, snapshot.clone())
            .await
            .is_err()
    );
    assert!(api.deleted.lock().unwrap().is_empty());
    api.invalid.store(false, SeqCst);
    assert!(
        advance_verified(d, &v, &m, &mut r, &api, ts + 6 * DAY, snapshot.clone())
            .await
            .is_err()
    );
    assert!(api.deleted.lock().unwrap().is_empty());
    assert!(matches!(
        advance_verified(d, &v, &m, &mut r, &api, ts + 2 * DAY, snapshot).await?,
        Step::Revoked
    ));
    assert_eq!(*api.deleted.lock().unwrap(), vec!["key_1"]);
    assert_eq!(api.posts.load(SeqCst), 2);
    let public = list(&v, ts + 2 * DAY, &[])?.to_string();
    for marker in [SENTINEL, "synthetic-issued-", "svc_acct_test"] {
        assert!(!public.contains(marker));
        assert!(!std::fs::read(d.join(DB))?
            .windows(marker.len())
            .any(|x| x == marker.as_bytes()));
    }
    Ok(())
}

#[tokio::test]
async fn uncertain_issue_blocks_retries_and_preserves_last_good_version() -> Result<()> {
    let (_d, v) = vault()?;
    let ts = now()?;
    let api = Mock::default();
    let mut r = setup_remote(&v, ts)?;
    issue(&v, REMOTE, &mut r, &api, ts).await?;
    reserve(&v, REMOTE, &mut r, ts + 2 * DAY, None)?;
    api.invalid.store(true, SeqCst);
    assert!(issue(&v, REMOTE, &mut r, &api, ts + 2 * DAY).await.is_err());
    assert!(reserve(&v, REMOTE, &mut r, ts + 2 * DAY, None).is_err());
    assert_eq!(v.list(None)?[0].version, 1);
    assert_eq!(list(&v, ts, &[])?[0]["status"], "blocked");
    assert!(api.deleted.lock().unwrap().is_empty());
    Ok(())
}
