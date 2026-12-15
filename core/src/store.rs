//! This catalogue only stores references, approvals, and non-secret events.
//! A revision fences delayed results: a running task may outlive a rebind.
use crate::provider::Workspace;
use anyhow::{bail, ensure, Context, Result};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::Duration,
};
use uuid::Uuid;

pub type Bindings = BTreeMap<String, String>;
pub type Versions = BTreeMap<String, i64>;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Project {
    pub project: String,
    pub env: String,
    pub dir: String,
    pub bindings: Bindings,
    pub versions: Versions,
    pub commands: Vec<Vec<String>>,
    #[serde(skip)]
    pub revision: String,
}

pub struct Store {
    conn: Connection,
}

pub fn data_dir() -> Result<PathBuf> {
    let dir = match std::env::var_os("VAULTCENTER_HOME") {
        Some(p) => PathBuf::from(p),
        None => directories::ProjectDirs::from("", "", "VaultCenter")
            .context("Não foi possível determinar a pasta de dados.")?
            .data_local_dir()
            .to_owned(),
    };
    ensure!(dir.is_absolute(), "VAULTCENTER_HOME precisa ser absoluto.");
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder
        .create(&dir)
        .context("Não foi possível criar a pasta privada.")?;
    let md = fs::symlink_metadata(&dir)?;
    ensure!(md.is_dir(), "A pasta do VaultCenter não pode ser um link.");
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        // SAFETY: geteuid takes no arguments and cannot fail.
        ensure!(
            md.uid() == unsafe { libc::geteuid() } && md.mode() & 0o022 == 0,
            "Pasta de dados insegura. Use uma pasta própria sem escrita por terceiros."
        );
    }
    Ok(dir)
}

impl Store {
    pub fn open(dir: &Path) -> Result<Self> {
        let path = dir.join("vaultcenter.sqlite3");
        let mut options = fs::OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options
                .mode(0o600)
                .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
        }
        if let Ok(meta) = fs::symlink_metadata(&path) {
            ensure!(meta.is_file(), "Arquivo de catálogo inválido.");
        }
        let file = options
            .open(&path)
            .context("Não consegui abrir o catálogo local.")?;
        ensure!(file.metadata()?.is_file(), "Arquivo de catálogo inválido.");
        let conn = Connection::open(path)?;
        conn.busy_timeout(Duration::from_secs(5))?;
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA trusted_schema = OFF;
             CREATE TABLE IF NOT EXISTS workspaces (
                slug TEXT PRIMARY KEY, config TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS projects (
                workspace TEXT NOT NULL REFERENCES workspaces(slug),
                project TEXT NOT NULL, env TEXT NOT NULL, dir TEXT NOT NULL,
                bindings TEXT NOT NULL, versions TEXT NOT NULL, revision TEXT NOT NULL UNIQUE,
                PRIMARY KEY(workspace, project, env));
             CREATE TABLE IF NOT EXISTS grants (
                revision TEXT NOT NULL REFERENCES projects(revision) ON DELETE CASCADE,
                argv TEXT NOT NULL, executable TEXT NOT NULL,
                PRIMARY KEY(revision, argv));
             CREATE TABLE IF NOT EXISTS events (
                id INTEGER PRIMARY KEY, workspace TEXT NOT NULL, time INTEGER NOT NULL,
                action TEXT NOT NULL, target TEXT NOT NULL, ok INTEGER NOT NULL);
             CREATE INDEX IF NOT EXISTS events_workspace ON events(workspace, id);",
        )?;
        Ok(Self { conn })
    }

    pub fn workspaces(&self) -> Result<Vec<Workspace>> {
        let mut stmt = self
            .conn
            .prepare("SELECT config FROM workspaces ORDER BY slug")?;
        let mut out = Vec::new();
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            out.push(serde_json::from_str(&row.get::<_, String>(0)?)?);
        }
        Ok(out)
    }

    pub fn workspace(&self, slug: &str) -> Result<Workspace> {
        let config: String = self
            .conn
            .query_row(
                "SELECT config FROM workspaces WHERE slug = ?",
                [slug],
                |r| r.get(0),
            )
            .optional()?
            .context("Conta não cadastrada. Conecte a conta primeiro.")?;
        let w: Workspace = serde_json::from_str(&config)?;
        ensure!(
            w.workspace == slug && w.demo == (slug == "demo"),
            "Conta local inconsistente."
        );
        Ok(w)
    }

    pub fn add(&mut self, w: &Workspace) -> Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let config = serde_json::to_string(w)?;
        if tx.execute(
            "INSERT OR IGNORE INTO workspaces VALUES (?1,?2)",
            params![w.workspace, config],
        )? == 0
        {
            let original: String = tx.query_row(
                "SELECT config FROM workspaces WHERE slug = ?",
                [&w.workspace],
                |r| r.get(0),
            )?;
            ensure!(
                original == config,
                "Já existe outra conta com este nome. Escolha outro identificador."
            );
        } else if w.demo {
            for (id, variable) in [
                ("transcritor", "OPENAI_API_KEY"),
                ("capas", "IMAGE_PROVIDER_KEY"),
            ] {
                let rev = Uuid::new_v4().to_string();
                tx.execute(
                    "INSERT INTO projects VALUES ('demo',?1,'dev',?2,?3,?4,?5)",
                    params![
                        id,
                        format!("/demo/{id}"),
                        json!({(variable):"/demo/shared/openai"}).to_string(),
                        json!({(variable):1}).to_string(),
                        rev
                    ],
                )?;
                tx.execute(
                    "INSERT INTO grants VALUES (?1,?2,'simular')",
                    params![rev, r#"["simular"]"#],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    fn read_project(
        conn: &Connection,
        slug: &str,
        project: &str,
        env: &str,
    ) -> Result<Option<Project>> {
        let row = conn.query_row(
            "SELECT dir,bindings,versions,revision FROM projects WHERE workspace=?1 AND project=?2 AND env=?3",
            params![slug,project,env],
            |row| Ok((row.get::<_,String>(0)?,row.get::<_,String>(1)?,row.get::<_,String>(2)?,row.get::<_,String>(3)?))
        ).optional()?;
        let Some((dir, bindings, versions, revision)) = row else {
            return Ok(None);
        };
        let mut stmt = conn.prepare("SELECT argv FROM grants WHERE revision=? ORDER BY argv")?;
        let mut rows = stmt.query([&revision])?;
        let mut commands = Vec::new();
        while let Some(row) = rows.next()? {
            commands.push(serde_json::from_str(&row.get::<_, String>(0)?)?);
        }
        Ok(Some(Project {
            project: project.to_owned(),
            env: env.to_owned(),
            dir,
            revision,
            commands,
            bindings: serde_json::from_str(&bindings)?,
            versions: serde_json::from_str(&versions)?,
        }))
    }

    pub fn projects(&self, slug: &str) -> Result<Vec<Project>> {
        let mut stmt = self
            .conn
            .prepare("SELECT project,env FROM projects WHERE workspace=? ORDER BY project,env")?;
        let mut rows = stmt.query([slug])?;
        let mut result = Vec::new();
        while let Some(row) = rows.next()? {
            if let Some(p) = Self::read_project(
                &self.conn,
                slug,
                &row.get::<_, String>(0)?,
                &row.get::<_, String>(1)?,
            )? {
                result.push(p);
            }
        }
        Ok(result)
    }

    pub fn project(&self, slug: &str, project: &str, env: &str) -> Result<Project> {
        Self::read_project(&self.conn, slug, project, env)?
            .context("Projeto ou ambiente não cadastrado nesta conta.")
    }

    pub fn plan_import(&self, slug: &str, p: &mut Project) -> Result<()> {
        if let Some(old) = Self::read_project(&self.conn, slug, &p.project, &p.env)? {
            ensure!(
                p.dir == old.dir,
                "O projeto já usa outra pasta. Revise o vínculo."
            );
            p.revision = old.revision;
            for (name, path) in old.bindings {
                if p.bindings.get(&name).is_some_and(|new| *new != path) {
                    bail!("Importação não troca vínculos existentes. Revise o projeto primeiro.");
                }
                p.bindings.insert(name, path);
            }
        }
        Ok(())
    }

    pub fn bind(&mut self, slug: &str, p: &Project, check_revision: bool) -> Result<Project> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let old = Self::read_project(&tx, slug, &p.project, &p.env)?;
        if check_revision {
            ensure!(old.as_ref().map(|v| v.revision.as_str()).unwrap_or_default() == p.revision,
                "O projeto mudou durante a importação. Revise os parâmetros criados e repita a prévia.");
        }
        if let Some(existing) = old {
            if existing.bindings == p.bindings && existing.dir == p.dir {
                return Ok(existing);
            }
            // Cascading deletion invalidates every grant for the old snapshot.
            tx.execute(
                "DELETE FROM projects WHERE revision=?",
                [&existing.revision],
            )?;
        }
        let revision = Uuid::new_v4().to_string();
        tx.execute(
            "INSERT INTO projects VALUES (?1,?2,?3,?4,?5,'{}',?6)",
            params![
                slug,
                p.project,
                p.env,
                p.dir,
                serde_json::to_string(&p.bindings)?,
                revision
            ],
        )?;
        tx.commit()?;
        self.project(slug, &p.project, &p.env)
    }

    pub fn approve(&self, p: &Project, cmd: &[String], executable: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO grants VALUES (?1,?2,?3)",
            params![p.revision, serde_json::to_string(cmd)?, executable],
        )?;
        Ok(())
    }

    pub fn revoke(&self, p: &Project, cmd: &[String]) -> Result<()> {
        self.conn.execute(
            "DELETE FROM grants WHERE revision=?1 AND argv=?2",
            params![p.revision, serde_json::to_string(cmd)?],
        )?;
        Ok(())
    }

    pub fn approved(&self, p: &Project, cmd: &[String]) -> Result<String> {
        self.conn
            .query_row(
                "SELECT executable FROM grants WHERE revision=?1 AND argv=?2",
                params![p.revision, serde_json::to_string(cmd)?],
                |r| r.get(0),
            )
            .optional()?
            .context("Comando sem aprovação para este projeto e ambiente.")
    }

    pub fn launched(&self, p: &Project, versions: &Versions) -> Result<()> {
        self.conn.execute(
            "UPDATE projects SET versions=?1 WHERE revision=?2",
            params![serde_json::to_string(versions)?, p.revision],
        )?;
        Ok(())
    }

    pub fn record(&self, slug: &str, action: &str, target: &str, ok: bool) -> Result<()> {
        self.conn.execute(
            "INSERT INTO events(workspace,time,action,target,ok) VALUES (?1,unixepoch(),?2,?3,?4)",
            params![slug, action, target, ok],
        )?;
        Ok(())
    }

    pub fn audit(&self, slug: &str) -> Result<Vec<Value>> {
        let mut stmt = self.conn.prepare(
            "SELECT time,action,target,ok FROM events WHERE workspace=? ORDER BY id DESC LIMIT 200",
        )?;
        let rows = stmt.query_map([slug], |r| {
            Ok(json!({
                "time":r.get::<_,i64>(0)?, "action":r.get::<_,String>(1)?,
                "target":r.get::<_,String>(2)?, "ok":r.get::<_,bool>(3)?
            }))
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }
}
