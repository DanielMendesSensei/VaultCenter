//! The control-plane credential is sealed separately from application
//! versions. It never enters exports, project bindings, the renderer or MCP.
use super::*;
use std::fs::{File, OpenOptions};

#[async_trait::async_trait]
pub(super) trait Issuer: Sync {
    async fn inspect(&self, id: &str) -> Result<()>;
    async fn issue(
        &self,
        name: &str,
        scopes: &[String],
        expiry: i64,
    ) -> Result<(String, Zeroizing<String>)>;
    async fn probe(&self, key: &str) -> Result<()>;
    async fn revoke(&self, id: &str) -> Result<()>;
}
#[async_trait::async_trait]
impl Issuer for openai::OpenAI {
    async fn inspect(&self, id: &str) -> Result<()> {
        self.inspect(id).await
    }
    async fn issue(
        &self,
        name: &str,
        scopes: &[String],
        expiry: i64,
    ) -> Result<(String, Zeroizing<String>)> {
        self.create(name, scopes, expiry).await
    }
    async fn probe(&self, key: &str) -> Result<()> {
        self.validate(key).await
    }
    async fn revoke(&self, id: &str) -> Result<()> {
        self.revoke(id).await
    }
}

pub struct Enrollment {
    pub alias: String,
    pub project: String,
    pub service_account: String,
    pub scopes: Vec<String>,
    pub interval_days: i64,
    pub lifetime_days: i64,
    pub warning_days: i64,
}

fn destination(alias: &str) -> Result<String> {
    ensure!(
        (1..=48).contains(&alias.len())
            && alias
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_')),
        BAD
    );
    Ok(format!("{MANAGED}{alias}"))
}
impl Enrollment {
    pub fn path(&self) -> Result<String> {
        let id = |id: &str, prefix: &str| {
            id.starts_with(prefix)
                && id.len() > prefix.len()
                && id.len() <= 100
                && id
                    .bytes()
                    .all(|x| x.is_ascii_alphanumeric() || matches!(x, b'_' | b'-'))
        };
        ensure!(
            id(&self.project, "proj_") && id(&self.service_account, "svc_acct_"),
            BAD
        );
        ensure!(
            (1..=364).contains(&self.interval_days)
                && (self.interval_days + 1..=365).contains(&self.lifetime_days)
                && (0..self.interval_days).contains(&self.warning_days),
            BAD
        );
        ensure!(
            (1..=24).contains(&self.scopes.len())
                && self.scopes.iter().any(|s| s == "api.model.read")
                && self.scopes.iter().all(|s| (3..=80).contains(&s.len())
                    && s.contains('.')
                    && s.split('.').all(|part| !part.is_empty()
                        && part
                            .bytes()
                            .all(|x| x.is_ascii_alphanumeric() || matches!(x, b'_' | b'-')))),
            BAD
        );
        destination(&self.alias)
    }
}

// An OS advisory lock coordinates desktop, timer and CLI. Never hold a
// SQLite transaction over a network call. Persist uncertain issuance before POST.
pub(super) fn exclusive(dir: &Path) -> Result<File> {
    let lock = lockfile(dir, "rotation.lock")?;
    lock.try_lock()
        .map_err(|_| anyhow!("Já existe uma rotação em andamento."))?;
    Ok(lock)
}

// A separate short-lived lock excludes changes to managed bindings and
// receipts from the final readiness check through the remote deletion.
pub(super) fn cutover(dir: &Path) -> Result<File> {
    let lock = lockfile(dir, "cutover.lock")?;
    lock.try_lock().map_err(|_| anyhow!(BLOCKED))?;
    Ok(lock)
}

pub(crate) fn write_guard(db: &Connection, projects: &[&Project]) -> Result<Option<File>> {
    if !projects
        .iter()
        .any(|p| p.bindings.values().any(|path| reserved(path)))
    {
        return Ok(None);
    }
    let dir = Path::new(db.path().context(BAD)?).parent().context(BAD)?;
    let lock = lockfile(dir, "cutover.lock")?;
    lock.try_lock_shared().map_err(|_| anyhow!(BLOCKED))?;
    Ok(Some(lock))
}

fn lockfile(dir: &Path, name: &str) -> Result<File> {
    let mut opts = OpenOptions::new();
    opts.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let lock = opts.open(dir.join(name))?;
    crate::store::check_file(&lock.metadata()?)?;
    Ok(lock)
}

pub(super) fn last_check(dir: &Path, path: &str, version: i64) -> Result<Option<String>> {
    let store = Store::open(dir)?;
    // Also wait for an in-flight write_project transaction to finish committing.
    let _snapshot =
        rusqlite::Transaction::new_unchecked(&store.conn, TransactionBehavior::Immediate)?;
    let all = projects(&store)?;
    let mut matched = false;
    for p in &all {
        let vars: Vec<_> = p
            .bindings
            .iter()
            .filter(|(_, b)| b.as_str() == path)
            .collect();
        if vars.is_empty() {
            continue;
        }
        matched = true;
        let receipt: Option<String> = store
            .conn
            .query_row(
                "SELECT versions FROM rotation_checks WHERE revision=?",
                [&p.revision],
                |r| r.get(0),
            )
            .optional()?;
        let Some(receipt) = receipt else {
            return Ok(None);
        };
        let observed: crate::Versions = serde_json::from_str(&receipt)?;
        if !vars.iter().all(|(name, _)| {
            observed.get(*name) == Some(&version) && p.versions.get(*name) == Some(&version)
        }) {
            return Ok(None);
        }
    }
    Ok(matched.then(|| consumers(&all, path)))
}

pub(super) fn reserve(
    v: &Vault,
    path: &str,
    r: &mut Rule,
    ts: i64,
    admin: Option<&str>,
) -> Result<()> {
    let mut db = v.conn()?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if let Some(admin) = admin {
        ensure!(
            !tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM secrets WHERE path=?)",
                [path],
                |q| q.get::<_, bool>(0)
            )? && rule(&tx, v, path)?.is_none(),
            "A referência já existe. Use outro nome."
        );
        ensure!(!admin.is_empty() && admin.len() <= MAX_VALUE, BAD);
        let blob = seal(&v.key, aad(v, path, "admin").as_bytes(), admin.as_bytes())?;
        tx.execute(
            "INSERT INTO rotation_admin VALUES(?,?)",
            params![path, blob],
        )?;
        event(&tx, path, ts, "enabled", true, 0, 0)?;
    } else {
        ensure!(latest(&tx, path)?.version == r.version, STALE);
        let persisted = rule(&tx, v, path)?.context(BAD)?;
        ensure!(
            persisted.enabled
                && persisted.version == r.version
                && !persisted.managed.context(BAD)?.busy,
            STALE
        );
    }
    r.managed.as_mut().context(BAD)?.busy = true;
    save(&tx, v, path, r)?;
    event(&tx, path, ts, "pending", true, r.version, r.version)?;
    tx.commit()?;
    Ok(())
}

fn finish(
    v: &Vault,
    path: &str,
    r: &mut Rule,
    ts: i64,
    candidate: Option<(String, &str)>,
) -> Result<()> {
    let mut db = v.conn()?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let old = r.version;
    let remote = r.managed.as_mut().context(BAD)?;
    ensure!(
        remote.busy
            && rule(&tx, v, path)?.is_some_and(|p| p.version == old
                && p.enabled
                && p.managed.is_some_and(|m| m.busy)),
        STALE
    );
    if old > 0 {
        ensure!(latest(&tx, path)?.version == old, STALE);
    }
    if let Some((id, value)) = candidate {
        ensure!(id != remote.current && remote.previous.is_none(), BAD);
        r.version = verified_insert(v, &tx, path, old, ts, value)?;
        if old > 0 {
            remote.previous = Some(std::mem::take(&mut remote.current));
        }
        remote.current = id;
        event(&tx, path, ts, "verified", true, old, r.version)?;
        event(&tx, path, ts, "rotated", true, old, r.version)?;
        if old > 0 {
            event(&tx, path, ts, "pending", true, old, r.version)?;
        }
    } else {
        remote.previous.take().context(BAD)?;
        event(&tx, path, ts, "revoked", true, old - 1, old)?;
    }
    remote.busy = false;
    save(&tx, v, path, r)?;
    tx.commit()?;
    Ok(())
}

pub(super) async fn issue(
    v: &Vault,
    path: &str,
    r: &mut Rule,
    issuer: &dyn Issuer,
    ts: i64,
) -> Result<()> {
    let remote = r.managed.as_ref().context(BAD)?;
    ensure!(remote.busy && remote.previous.is_none(), BLOCKED);
    let expires = ts + remote.lifetime * DAY;
    let label = format!(
        "VaultCenter-{}-v{}",
        path.rsplit('/').next().context(BAD)?,
        r.version + 1
    );
    let (id, key) = issuer.issue(&label, &remote.scopes, expires).await?;
    ensure!(id != remote.current && !id.is_empty(), BAD);
    issuer.inspect(&id).await?;
    issuer.probe(&key).await?;
    r.expires = Some(expires);
    finish(v, path, r, ts, Some((id, &key)))
}

pub async fn enroll_openai(
    e: Enrollment,
    password: &str,
    admin: Zeroizing<String>,
) -> Result<String> {
    let path = e.path()?;
    crate::access::authenticate(&crate::access::password_file()?, password, false)?;
    let dir = crate::data_dir()?;
    let _lock = exclusive(&dir)?;
    let v = Vault::open(&dir)?;
    schema(&*v.conn()?)?;
    let issuer = openai::OpenAI::new(admin.clone(), &e.project, &e.service_account)?;
    let mut r = Rule {
        mode: "remind".into(),
        days: e.interval_days,
        warn: e.warning_days,
        version: 0,
        enabled: true,
        expires: None,
        consumers: String::new(),
        managed: Some(Managed {
            project: e.project,
            account: e.service_account,
            scopes: e.scopes,
            lifetime: e.lifetime_days,
            current: String::new(),
            previous: None,
            busy: false,
        }),
    };
    let ts = now()?;
    reserve(&v, &path, &mut r, ts, Some(&admin))?;
    drop(admin);
    if issue(&v, &path, &mut r, &issuer, ts).await.is_err() {
        event(&*v.conn()?, &path, ts, "failed", false, 0, 0)?;
        anyhow::bail!("Emissão não confirmada. Automação suspensa. Confira o provedor antes de desativar a autorização.");
    }
    Ok(path)
}

/// Removal never calls a provider, nor removes any application version.
pub fn disable_openai(alias: &str, password: &str) -> Result<()> {
    let path = destination(alias)?;
    crate::access::authenticate(&crate::access::password_file()?, password, false)?;
    let dir = crate::data_dir()?;
    let _lock = exclusive(&dir)?;
    let v = Vault::open(&dir)?;
    let mut db = v.conn()?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let mut r = rule(&tx, &v, &path)?.context(BAD)?;
    ensure!(r.managed.is_some(), BAD);
    tx.execute("DELETE FROM rotation_admin WHERE path=?", [&path])?;
    if r.version == 0 {
        tx.execute("DELETE FROM rotation_rules WHERE path=?", [&path])?;
    } else {
        r.enabled = false;
        save(&tx, &v, &path, &r)?;
    }
    event(&tx, &path, now()?, "disabled", true, r.version, r.version)?;
    tx.commit()?;
    Ok(())
}

fn client(v: &Vault, path: &str, m: &Managed) -> Result<openai::OpenAI> {
    let blob: Vec<u8> = v.conn()?.query_row(
        "SELECT sealed FROM rotation_admin WHERE path=?",
        [path],
        |q| q.get(0),
    )?;
    let mut clear = unseal(&v.key, aad(v, path, "admin").as_bytes(), &blob)?;
    let admin = Zeroizing::new(
        String::from_utf8(std::mem::take(&mut *clear)).map_err(|_| anyhow!(DAMAGED))?,
    );
    openai::OpenAI::new(admin, &m.project, &m.account)
}

pub(super) async fn advance(
    dir: &Path,
    v: &Vault,
    meta: &Meta,
    mut r: Rule,
    ts: i64,
) -> Result<Step> {
    let path = meta.path.as_str();
    let remote = r.managed.as_ref().context(BAD)?;
    ensure!(
        reserved(path) && r.version == meta.version && !remote.busy && r.enabled,
        BLOCKED
    );
    if remote.previous.is_none() && ts < r.due(meta) {
        return Ok(Step::Idle);
    }
    let Some(snapshot) = last_check(dir, path, r.version)? else {
        return Ok(Step::Pending);
    };
    let issuer = client(v, path, remote)?;
    advance_verified(dir, v, meta, &mut r, &issuer, ts, snapshot).await
}

pub(super) enum Step {
    Idle,
    Pending,
    Changed,
    Revoked,
}

pub(super) async fn advance_verified(
    dir: &Path,
    v: &Vault,
    meta: &Meta,
    r: &mut Rule,
    issuer: &dyn Issuer,
    ts: i64,
    snapshot: String,
) -> Result<Step> {
    let path = meta.path.as_str();
    let remote = r.managed.as_ref().context(BAD)?;
    // Authenticate the local version before contacting the provider, including
    // when the next operation is issuance rather than retirement.
    let key = v.read(path, Some(r.version))?;
    issuer.inspect(&remote.current).await?;
    if let Some(previous) = remote.previous.clone() {
        ensure!(
            previous != remote.current
                && snapshot == r.consumers
                && r.expires.is_some_and(|end| end > ts),
            BLOCKED
        );
        issuer.probe(&key).await?;
        drop(key);
        let _cutover = cutover(dir)?;
        ensure!(
            last_check(dir, path, r.version)?.as_ref() == Some(&snapshot),
            BLOCKED
        );
        reserve(v, path, r, ts, None)?;
        issuer.revoke(&previous).await?;
        finish(v, path, r, ts, None)?;
        Ok(Step::Revoked)
    } else {
        drop(key);
        ensure!(
            last_check(dir, path, r.version)?.as_ref() == Some(&snapshot),
            BLOCKED
        );
        r.consumers = snapshot;
        reserve(v, path, r, ts, None)?;
        issue(v, path, r, issuer, ts).await?;
        Ok(Step::Changed)
    }
}
