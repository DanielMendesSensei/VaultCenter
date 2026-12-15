//! Only pre-approved, authenticated policies can be run in the background.
//! Bound to one vault, path, version and (for internal keys) set of consumers.
use super::*;
mod managed;
mod openai;
#[cfg(test)]
mod tests;
use crate::{
    field, number,
    store::{Project, Store},
};
pub(crate) use managed::write_guard;
pub use managed::{disable_openai, enroll_openai, Enrollment};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

const DAY: i64 = 86400;
const BAD: &str = "Política inválida. Revise a chave e os prazos.";
const STALE: &str = "A versão mudou. Atualize a lista antes de confirmar novamente.";
const MANAGED: &str = "/local/managed/openai/";
const BLOCKED: &str = "Rotação suspensa. Revise os vínculos e a versão atual.";
const RESERVED: &str = "Esta chave é gerenciada pelo terminal.";
pub(crate) fn reserved(path: &str) -> bool {
    path.starts_with(MANAGED)
}

fn now() -> Result<i64> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_secs()
        .try_into()?)
}

fn schema(db: &Connection) -> Result<()> {
    db.execute_batch("CREATE TABLE IF NOT EXISTS rotation_rules(path TEXT PRIMARY KEY, sealed BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS rotation_events(id INTEGER PRIMARY KEY, path TEXT NOT NULL, at INTEGER NOT NULL,
        action TEXT NOT NULL, ok INTEGER NOT NULL, old INTEGER NOT NULL, new INTEGER NOT NULL);
        CREATE INDEX IF NOT EXISTS rotation_history ON rotation_events(path,id);
        CREATE TABLE IF NOT EXISTS rotation_admin(path TEXT PRIMARY KEY, sealed BLOB NOT NULL);")?;
    Ok(())
}

#[derive(Serialize, Deserialize, Clone)]
struct Rule {
    mode: String,
    days: i64,
    warn: i64,
    expires: Option<i64>,
    enabled: bool,
    version: i64,
    consumers: String,
    managed: Option<Managed>,
}

#[derive(Serialize, Deserialize, Clone)]
struct Managed {
    project: String,
    account: String,
    scopes: Vec<String>,
    lifetime: i64,
    current: String,
    previous: Option<String>,
    busy: bool,
}

impl Default for Rule {
    fn default() -> Self {
        Self {
            mode: "remind".into(),
            days: 90,
            warn: 7,
            expires: None,
            enabled: false,
            version: 0,
            consumers: String::new(),
            managed: None,
        }
    }
}

fn eligible(path: &str) -> bool {
    matches!(
        path.rsplit('/')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str(),
        "internal_service_token"
            | "internal_token"
            | "internal_shared_secret"
            | "local_service_token"
            | "landing_bff_service_token"
    )
}

fn consumers(projects: &[Project], path: &str) -> String {
    let mut bindings: Vec<_> = projects
        .iter()
        .flat_map(|p| {
            p.bindings
                .iter()
                .filter(move |(_, v)| v.as_str() == path)
                .map(move |(name, _)| (&p.project, &p.env, &p.revision, name))
        })
        .collect();
    bindings.sort();
    format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&bindings).expect("string tuples"))
    )
}

fn aad(v: &Vault, path: &str, kind: &str) -> String {
    format!("rotation:1|{}|{kind}|{path}", v.id)
}
fn rule(db: &Connection, v: &Vault, path: &str) -> Result<Option<Rule>> {
    let blob: Option<Vec<u8>> = db
        .query_row(
            "SELECT sealed FROM rotation_rules WHERE path=?",
            [path],
            |r| r.get(0),
        )
        .optional()?;
    blob.map(|b| {
        let clear = unseal(&v.key, aad(v, path, "policy").as_bytes(), &b)?;
        serde_json::from_slice::<Rule>(&clear).context(BAD)
    })
    .transpose()
}

fn save(db: &Connection, v: &Vault, path: &str, r: &Rule) -> Result<()> {
    let payload = Zeroizing::new(serde_json::to_vec(r)?);
    ensure!(payload.len() <= MAX_VALUE, BAD);
    let blob = seal(&v.key, aad(v, path, "policy").as_bytes(), &payload)?;
    db.execute(
        "INSERT OR REPLACE INTO rotation_rules(path,sealed) VALUES(?1,?2)",
        params![path, blob],
    )?;
    Ok(())
}

fn event(
    db: &Connection,
    path: &str,
    ts: i64,
    action: &str,
    ok: bool,
    old: i64,
    new: i64,
) -> Result<()> {
    db.execute(
        "INSERT INTO rotation_events(path,at,action,ok,old,new) VALUES(?,?,?,?,?,?)",
        params![path, ts, action, ok, old, new],
    )?;
    Ok(())
}
fn history(db: &Connection, path: &str) -> Result<Vec<Value>> {
    let mut q = db.prepare(
        "SELECT at,action,ok,old,new FROM rotation_events WHERE path=? ORDER BY id DESC LIMIT 50",
    )?;
    let items = q
        .query_map([path], |r| {
            Ok(
                json!({"time":r.get::<_,i64>(0)?,"action":r.get::<_,String>(1)?,
      "ok":r.get::<_,bool>(2)?,"fromVersion":r.get::<_,i64>(3)?,"toVersion":r.get::<_,i64>(4)?}),
            )
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(items)
}

fn latest(db: &Connection, path: &str) -> Result<Meta> {
    ensure!(authorized("/local/", path), BAD);
    db.query_row(
        "SELECT version,updated FROM secrets WHERE path=? ORDER BY version DESC LIMIT 1",
        [path],
        |r| {
            Ok(Meta {
                path: path.to_owned(),
                version: r.get(0)?,
                updated: r.get(1)?,
            })
        },
    )
    .optional()?
    .context(STALE)
}

impl Rule {
    fn due(&self, m: &Meta) -> i64 {
        let age = m.updated.saturating_add(self.days * DAY);
        self.expires
            .filter(|_| self.version == m.version)
            .map_or(age, |exp| exp.min(age))
    }
    fn blocked(&self, m: &Meta, projects: &[Project]) -> bool {
        if let Some(remote) = &self.managed {
            return !self.enabled
                || self.version != m.version
                || remote.busy
                || (remote.previous.is_some() && self.consumers != consumers(projects, &m.path));
        }
        self.enabled
            && self.mode == "generate"
            && (self.version != m.version
                || !eligible(&m.path)
                || self.consumers != consumers(projects, &m.path))
    }
    fn status(&self, m: &Meta, ts: i64, projects: &[Project]) -> &'static str {
        if self.blocked(m, projects) {
            return "blocked";
        }
        if self.version == m.version && self.expires.is_some_and(|date| date <= ts) {
            return "expired";
        }
        let due = self.due(m);
        if ts >= due {
            "due"
        } else if ts.saturating_add(self.warn * DAY) >= due {
            "soon"
        } else {
            "ok"
        }
    }
}

fn list(v: &Vault, ts: i64, projects: &[Project]) -> Result<Value> {
    let metas = v.list(None)?;
    let db = v.conn()?;
    let mut rows = Vec::with_capacity(metas.len());
    for m in metas {
        let path = &m.path;
        let r = rule(&db, v, path)?.unwrap_or_default();
        let managed = reserved(path);
        let events = history(&db, path)?;
        let mut status = r.status(&m, ts, projects);
        if (managed && r.managed.is_none())
            || events
                .first()
                .is_some_and(|e| e["ok"] == false && e["fromVersion"] == m.version)
        {
            status = "blocked";
        }
        rows.push(json!({"path":path,"version":m.version,"updated":m.updated,"mode":r.mode,
            "enabled":r.enabled,"intervalDays":r.days,"warnDays":r.warn,"expiresAt":r.expires.filter(|_|r.version==m.version),
            "dueAt":r.due(&m),"status":status,"canGenerate":eligible(path) && !managed,
            "provider":if managed{Some("openai")}else{None},"pendingRevocation":r.managed.is_some_and(|x|x.previous.is_some()),
            "events":events}));
    }
    Ok(json!(rows))
}

fn configure(v: &Vault, data: &Value, projects: &[Project], ts: i64) -> Result<Value> {
    let path = field(data, "path")?;
    ensure!(!reserved(path), RESERVED);
    let version = number(data, "version", 1)?;
    let enabled = data["enabled"].as_bool().context(BAD)?;
    let mode = field(data, "mode")?;
    ensure!(
        mode == "remind" || (mode == "generate" && eligible(path)),
        BAD
    );
    let current = consumers(projects, path);
    if enabled && mode == "generate" {
        let mut approved: Vec<[String; 4]> =
            serde_json::from_value(data["consumers"].clone()).map_err(|_| anyhow!(BLOCKED))?;
        approved.sort();
        ensure!(
            format!("{:x}", Sha256::digest(serde_json::to_vec(&approved)?)) == current,
            BLOCKED
        );
    }
    let days = number(data, "intervalDays", 1)?;
    let warn = number(data, "warnDays", 0)?;
    ensure!(days <= 365 && warn < days, BAD);
    let expires = if data["expiresAt"].is_null() || !enabled {
        None
    } else {
        let date = number(data, "expiresAt", 1)?;
        ensure!(
            mode == "remind" && date > ts && date <= ts + 3660 * DAY,
            BAD
        );
        Some(date)
    };
    let mut db = v.conn()?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    ensure!(latest(&tx, path)?.version == version, STALE);
    let was_enabled = rule(&tx, v, path)?.is_some_and(|r| r.enabled);
    let r = Rule {
        mode: mode.into(),
        days,
        warn,
        expires,
        enabled,
        version,
        consumers: current,
        managed: None,
    };
    save(&tx, v, path, &r)?;
    let action = if !enabled {
        "disabled"
    } else if was_enabled {
        "updated"
    } else {
        "enabled"
    };
    event(&tx, path, ts, action, true, version, version)?;
    tx.commit()?;
    Ok(json!({"ok":true}))
}

// Commit only after authenticating the current version, writing the candidate
// and reading it back in the very same SQLite transaction.
fn verified_insert(
    v: &Vault,
    db: &Connection,
    path: &str,
    old: i64,
    ts: i64,
    candidate: &str,
) -> Result<i64> {
    if old > 0 {
        ensure!(v.read_from(db, path, Some(old))?.as_str() != candidate, BAD);
    }
    let next = old.checked_add(1).context(DAMAGED)?;
    v.insert(db, path, next, ts, candidate.as_bytes())?;
    ensure!(
        v.read_from(db, path, Some(next))?.as_str() == candidate,
        DAMAGED
    );
    Ok(next)
}

fn rotate(
    v: &Vault,
    path: &str,
    expected: Option<i64>,
    ts: i64,
    projects: &[Project],
) -> Result<bool> {
    ensure!(!reserved(path) && eligible(path), BAD);
    let mut db = v.conn()?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let m = latest(&tx, path)?;
    ensure!(expected.is_none_or(|ver| ver == m.version), STALE);
    let mut r = rule(&tx, v, path)?.context(BAD)?;
    ensure!(
        r.enabled && r.mode == "generate" && r.managed.is_none(),
        BAD
    );
    if r.blocked(&m, projects) {
        if !history(&tx, path)?
            .first()
            .is_some_and(|e| e["action"] == "blocked")
        {
            event(&tx, path, ts, "blocked", false, m.version, m.version)?;
        }
        tx.commit()?;
        anyhow::bail!(BLOCKED)
    }
    if expected.is_none() && ts < r.due(&m) {
        return Ok(false);
    }
    use std::fmt::Write;
    let bytes = Zeroizing::new(random::<32>()?);
    let mut candidate = Zeroizing::new(String::with_capacity(64));
    for b in bytes.iter() {
        write!(&mut *candidate, "{b:02x}")?;
    }
    let next = match verified_insert(v, &tx, path, m.version, ts, &candidate) {
        Ok(n) => n,
        Err(e) => {
            tx.rollback()?;
            event(&db, path, ts, "failed", false, m.version, m.version)?;
            return Err(e);
        }
    };
    r.version = next;
    save(&tx, v, path, &r)?;
    event(&tx, path, ts, "rotated", true, m.version, next)?;
    tx.commit()?;
    Ok(true)
}

pub(crate) fn handle(dir: &Path, action: &str, data: &Value) -> Result<Value> {
    let v = Vault::open(dir)?;
    schema(&*v.conn()?)?;
    let ts = now()?;
    with_bindings(dir, |projects| match action {
        "rotationList" => list(&v, ts, projects),
        "rotationPolicy" => configure(&v, data, projects, ts),
        "rotationRun" => Ok(
            json!({"ok":rotate(&v,field(data,"path")?,Some(number(data,"version",1)?),ts,projects)?}),
        ),
        _ => anyhow::bail!(BAD),
    })
}

// Keep the catalogue snapshot stable through the local write. Never hold this
// transaction while waiting for the keyring, a user, a program or the network.
fn with_bindings<T>(dir: &Path, op: impl FnOnce(&[Project]) -> Result<T>) -> Result<T> {
    let store = Store::open(dir)?;
    let tx = rusqlite::Transaction::new_unchecked(&store.conn, TransactionBehavior::Immediate)?;
    let bindings = projects(&store)?;
    let result = op(&bindings)?;
    tx.commit()?;
    Ok(result)
}

fn projects(store: &Store) -> Result<Vec<Project>> {
    let spaces = store.workspaces()?;
    let local = spaces.iter().find(|w| w.local).context(BAD)?;
    ensure!(
        *local == crate::provider::Workspace::offline(local.workspace.clone()),
        BAD
    );
    store.projects(&local.workspace)
}

fn active(dir: &Path) -> Result<bool> {
    if !dir.join(DB).is_file() {
        return Ok(false);
    }
    let db = private_connection(dir, DB)?;
    let exists: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='rotation_rules')",
        [],
        |r| r.get(0),
    )?;
    Ok(exists
        && db.query_row("SELECT EXISTS(SELECT 1 FROM rotation_rules)", [], |r| {
            r.get(0)
        })?)
}

#[derive(Default, Serialize)]
pub struct Summary {
    pub changed: usize,
    pub failed: usize,
    pub alerts: usize,
    pub pending: usize,
    pub revoked: usize,
}

pub async fn tick() -> Result<Summary> {
    let dir = crate::data_dir()?;
    if !active(&dir)? {
        return Ok(Summary::default());
    }
    let _lock = managed::exclusive(&dir)?;
    let v = Vault::open(&dir)?;
    process(&dir, &v, now()?).await
}

async fn process(dir: &Path, v: &Vault, ts: i64) -> Result<Summary> {
    // An interrupted first POST has a durable reservation but no application
    // version. Signal it even after a restart, never issue the request again.
    let orphaned = v.conn()?.query_row(
        "SELECT count(*) FROM rotation_rules r WHERE NOT EXISTS (SELECT 1 FROM secrets s WHERE s.path=r.path)",
        [],|row|row.get::<_,i64>(0))?;
    let mut result = Summary {
        failed: orphaned.try_into()?,
        ..Default::default()
    };
    let bindings = projects(&Store::open(dir)?)?;
    for m in v.list(None)? {
        let path = &m.path;
        let Some(r) = rule(&*v.conn()?, v, path)? else {
            continue;
        };
        if !r.enabled {
            continue;
        }
        if r.status(&m, ts, &bindings) != "ok" {
            result.alerts += 1;
        }
        if r.managed.is_some() {
            match managed::advance(dir, v, &m, r, ts).await {
                Ok(managed::Step::Idle) => (),
                Ok(managed::Step::Changed) => result.changed += 1,
                Ok(managed::Step::Revoked) => result.revoked += 1,
                Ok(managed::Step::Pending) => result.pending += 1,
                Err(_) => {
                    result.failed += 1;
                    let db = v.conn()?;
                    if !history(&db, path)?
                        .first()
                        .is_some_and(|e| e["action"] == "failed")
                    {
                        event(&db, path, ts, "failed", false, m.version, m.version)?;
                    }
                }
            }
            continue;
        }
        if r.mode == "generate" {
            if !r.blocked(&m, &bindings) && ts < r.due(&m) {
                continue;
            }
            match with_bindings(dir, |current| rotate(v, path, None, ts, current)) {
                Ok(true) => result.changed += 1,
                Ok(false) => (),
                Err(_) => result.failed += 1,
            }
        }
    }
    Ok(result)
}
