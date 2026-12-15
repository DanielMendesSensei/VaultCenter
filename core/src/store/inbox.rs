//! The inbox stores typed metadata only. A claim reserves a project while
//! the provider works, without holding a SQLite writer across network calls.
use super::*;
use crate::runtime;
use std::collections::BTreeSet;

const UNAVAILABLE: &str = "Pedido indisponível. Atualize a lista de pedidos da IA.";

pub(super) fn install(db: &Connection) -> Result<()> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS agent_requests (
           id TEXT PRIMARY KEY, workspace TEXT NOT NULL REFERENCES workspaces(slug),
           project TEXT NOT NULL, env TEXT NOT NULL, revision TEXT NOT NULL,
           dir TEXT NOT NULL, directory_id TEXT NOT NULL,
           kind TEXT NOT NULL CHECK(kind IN ('generate','save','bind','import')),
           name TEXT, reference TEXT, created INTEGER NOT NULL, expires INTEGER NOT NULL,
           status TEXT NOT NULL CHECK(status IN
             ('pending','processing','approved','rejected','expired','stale','failed')),
           receipt TEXT);
         CREATE INDEX IF NOT EXISTS agent_inbox ON agent_requests(workspace,status,created);
         CREATE UNIQUE INDEX IF NOT EXISTS agent_claim ON agent_requests(revision)
           WHERE status='processing';",
    )?;
    Ok(())
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub(crate) struct Request {
    pub id: String,
    pub workspace: String,
    pub project: String,
    pub env: String,
    pub revision: String,
    pub dir: String,
    #[serde(skip)]
    pub directory_id: String,
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    pub created: i64,
    pub expires: i64,
}

impl Request {
    fn row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            workspace: row.get("workspace")?,
            project: row.get("project")?,
            env: row.get("env")?,
            revision: row.get("revision")?,
            dir: row.get("dir")?,
            directory_id: row.get("directory_id")?,
            kind: row.get("kind")?,
            name: row.get("name")?,
            reference: row.get("reference")?,
            created: row.get("created")?,
            expires: row.get("expires")?,
        })
    }
    pub fn verify_dir(&self, p: &Project) -> Result<()> {
        runtime::check_dir(p)?;
        ensure!(
            self.revision == p.revision
                && self.dir == p.dir
                && self.directory_id == runtime::directory_id(&p.dir)?,
            "O projeto ou a pasta mudou. Solicite um novo pedido."
        );
        Ok(())
    }
}

fn maintain(db: &Connection, slug: &str) -> Result<()> {
    // Never retry a possibly committed write after a crash or network timeout.
    db.execute(
        "UPDATE agent_requests SET status='failed',receipt=NULL
        WHERE workspace=?1 AND status='processing' AND expires+1800<=unixepoch()",
        [slug],
    )?;
    db.execute(
        "UPDATE agent_requests SET status='expired'
        WHERE workspace=?1 AND status='pending' AND expires<=unixepoch()",
        [slug],
    )?;
    db.execute(
        "UPDATE agent_requests SET status='stale' WHERE workspace=?1 AND status='pending'
        AND NOT EXISTS(SELECT 1 FROM projects p WHERE p.revision=agent_requests.revision
          AND p.workspace=agent_requests.workspace AND p.project=agent_requests.project
          AND p.env=agent_requests.env AND p.dir=agent_requests.dir)",
        [slug],
    )?;
    db.execute(
        "DELETE FROM agent_requests WHERE workspace=?1 AND created<=unixepoch()-86400",
        [slug],
    )?;
    Ok(())
}

// Distinct AWS profiles and prefixes can name the same backing parameters.
fn same_store(db: &Connection, slug: &str) -> Result<String> {
    Ok(db.query_row(
        "SELECT json_group_array(other.slug) FROM workspaces current JOIN workspaces other
          ON json_extract(current.config,'$.account')=json_extract(other.config,'$.account')
         AND json_extract(current.config,'$.region')=json_extract(other.config,'$.region')
         AND json_extract(current.config,'$.demo')=json_extract(other.config,'$.demo')
         WHERE current.slug=?1",
        [slug],
        |row| row.get(0),
    )?)
}

pub(super) fn ensure_idle(db: &Connection, slug: &str, p: &Project) -> Result<()> {
    maintain(db, slug)?;
    ensure!(
        !db.query_row(
            "SELECT EXISTS(SELECT 1 FROM agent_requests a WHERE status='processing'
             AND expires+1800>unixepoch() AND ((workspace=?1 AND project=?2 AND env=?3)
             OR (workspace IN (SELECT value FROM json_each(?4)) AND EXISTS (
                SELECT 1 FROM json_each(a.receipt) r JOIN json_each(?5) b ON b.value=r.value))))",
            params![
                slug,
                p.project,
                p.env,
                same_store(db, slug)?,
                serde_json::to_string(&p.bindings)?
            ],
            |row| row.get::<_, bool>(0)
        )?,
        "Uma aprovação está em andamento. Aguarde e atualize o projeto."
    );
    Ok(())
}

fn pending(db: &Connection, slug: &str, id: &str) -> Result<Request> {
    db.query_row(
        "SELECT * FROM agent_requests WHERE workspace=?1 AND id=?2
        AND status='pending' AND expires>unixepoch()",
        params![slug, id],
        Request::row,
    )
    .optional()?
    .context(UNAVAILABLE)
}

impl Store {
    pub fn enqueue(
        &mut self,
        slug: &str,
        p: &Project,
        kind: &str,
        name: Option<&str>,
        reference: Option<&str>,
    ) -> Result<Value> {
        runtime::check_dir(p)?;
        let directory_id = runtime::directory_id(&p.dir)?;
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        maintain(&tx, slug)?;
        ensure!(
            Self::read_project(&tx, slug, &p.project, &p.env)?
                .is_some_and(|v| v.revision == p.revision && v.dir == p.dir),
            "O projeto mudou. Reconecte o MCP."
        );
        let duplicate = tx
            .query_row(
                "SELECT id FROM agent_requests WHERE workspace=?1
          AND revision=?2 AND directory_id=?3 AND kind=?4 AND name IS ?5 AND reference IS ?6
          AND status IN ('pending','processing') LIMIT 1",
                params![slug, p.revision, directory_id, kind, name, reference],
                |r| r.get::<_, String>(0),
            )
            .optional()?;
        let id = if let Some(id) = duplicate {
            id
        } else {
            let count: i64 = tx.query_row(
                "SELECT count(*) FROM agent_requests WHERE workspace=?1
                AND status IN ('pending','processing')",
                [slug],
                |r| r.get(0),
            )?;
            ensure!(count < 50, "Há 50 pedidos em aberto. Revise a fila.");
            let id = Uuid::new_v4().to_string();
            tx.execute("INSERT INTO agent_requests
              (id,workspace,project,env,revision,dir,directory_id,kind,name,reference,created,expires,status)
              VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,unixepoch(),unixepoch()+900,'pending')",
              params![id,slug,p.project,p.env,p.revision,p.dir,directory_id,kind,name,reference])?;
            let target = format!("{}/{}/{} · {}", p.project, p.env, kind, id);
            Self::record_in(&tx, slug, "propose", &target, true)?;
            id
        };
        tx.commit()?;
        self.receipt(slug, &p.project, &p.env, &id)
    }

    pub fn receipt(&self, slug: &str, project: &str, env: &str, id: &str) -> Result<Value> {
        maintain(&self.conn, slug)?;
        let (status,expires,receipt) = self.conn.query_row(
            "SELECT status,expires,receipt FROM agent_requests WHERE workspace=?1 AND project=?2
                AND env=?3 AND id=?4",params![slug,project,env,id],|r| Ok((
                    r.get::<_,String>(0)?,r.get::<_,i64>(1)?,r.get::<_,Option<String>>(2)?)))
            .optional()?.context(UNAVAILABLE)?;
        let mut out = json!({"id":id,"status":status,"expires":expires});
        if status == "approved" {
            let bindings: Bindings = serde_json::from_str(&receipt.context(UNAVAILABLE)?)?;
            crate::check_bindings(&self.workspace(slug)?, &bindings)?;
            out["bindings"] = json!(bindings);
        }
        Ok(out)
    }

    pub fn inbox(&self, slug: &str) -> Result<Vec<Request>> {
        maintain(&self.conn, slug)?;
        let mut stmt = self.conn.prepare(
            "SELECT * FROM agent_requests WHERE workspace=?1
            AND status='pending' AND expires>unixepoch() ORDER BY created,rowid LIMIT 50",
        )?;
        let rows = stmt.query_map([slug], Request::row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn pending(&self, slug: &str, id: &str) -> Result<Request> {
        maintain(&self.conn, slug)?;
        pending(&self.conn, slug, id)
    }

    pub fn reject(&self, slug: &str, id: &str) -> Result<Value> {
        let item = self.pending(slug, id)?;
        ensure!(
            self.conn.execute(
                "UPDATE agent_requests SET status='rejected'
            WHERE workspace=?1 AND id=?2 AND status='pending' AND expires>unixepoch()",
                params![slug, id]
            )? == 1,
            UNAVAILABLE
        );
        self.receipt(slug, &item.project, &item.env, id)
    }

    pub fn claim(&mut self, req: &Request, additions: &Bindings) -> Result<BTreeSet<String>> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut p = Self::read_project(&tx, &req.workspace, &req.project, &req.env)?
            .context(UNAVAILABLE)?;
        p.bindings.extend(additions.clone());
        ensure_idle(&tx, &req.workspace, &p)?;
        ensure!(pending(&tx, &req.workspace, &req.id)? == *req, UNAVAILABLE);
        req.verify_dir(&p)?;
        let selected = serde_json::to_string(additions)?;
        // Creating a missing path could silently enable previously authorized
        // programs in another project. Imports may only reuse such paths.
        let reserved = {
            let mut stmt = tx.prepare(
                "SELECT DISTINCT b.value FROM projects p, json_each(p.bindings) b
                WHERE p.workspace IN (SELECT value FROM json_each(?1))
                AND b.value IN (SELECT value FROM json_each(?2))",
            )?;
            let rows = stmt
                .query_map(params![same_store(&tx, &req.workspace)?, selected], |r| {
                    r.get(0)
                })?;
            rows.collect::<rusqlite::Result<BTreeSet<String>>>()?
        };
        ensure!(
            !matches!(req.kind.as_str(), "generate" | "save") || reserved.is_empty(),
            "Esse caminho já está vinculado. Revise os projetos antes de criar a chave."
        );
        ensure!(
            tx.execute(
                "UPDATE agent_requests SET status='processing',receipt=?2
            WHERE id=?1 AND status='pending' AND expires>unixepoch()",
                params![req.id, selected]
            )? == 1,
            UNAVAILABLE
        );
        tx.commit()?;
        Ok(reserved)
    }

    pub fn fail_request(&self, req: &Request) -> Result<()> {
        self.conn.execute(
            "UPDATE agent_requests SET status='failed',receipt=NULL
            WHERE id=?1 AND status='processing'",
            [&req.id],
        )?;
        Ok(())
    }

    pub fn finish(&mut self, req: &Request, additions: &Bindings) -> Result<Value> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut p = Self::read_project(&tx, &req.workspace, &req.project, &req.env)?
            .context(UNAVAILABLE)?;
        req.verify_dir(&p)?;
        for (name, path) in additions {
            ensure!(
                p.bindings.get(name).is_none_or(|old| old == path),
                "Este nome já está vinculado."
            );
            p.bindings.insert(name.clone(), path.clone());
        }
        let bound = Self::write_project(&tx, &req.workspace, &p, true)?;
        ensure!(
            tx.execute(
                "UPDATE agent_requests SET status='approved'
           WHERE receipt=?1 AND id=?2 AND status='processing' AND revision=?3",
                params![serde_json::to_string(additions)?, req.id, req.revision]
            )? == 1,
            UNAVAILABLE
        );
        // Only our own additive edits can keep sibling requests in the inbox.
        // A manual rebind always invalidates them. Re-review before each claim.
        tx.execute(
            "UPDATE agent_requests SET revision=?1
            WHERE revision=?2 AND status='pending' AND directory_id=?3
            AND (name IS NULL OR NOT EXISTS (
                SELECT 1 FROM json_each(?4) WHERE key=agent_requests.name COLLATE NOCASE))",
            params![
                bound.revision,
                req.revision,
                req.directory_id,
                serde_json::to_string(additions)?
            ],
        )?;
        tx.commit()?;
        self.receipt(&req.workspace, &req.project, &req.env, &req.id)
    }
}
