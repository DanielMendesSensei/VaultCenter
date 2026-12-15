//! This catalogue only stores references, approvals, and non-secret events.
//! A revision fences delayed results: a running task may outlive a rebind.
use crate::{provider::Workspace, runtime::Target};
use anyhow::{bail, ensure, Context, Result};
use rusqlite::{params, Connection, OpenFlags, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::Duration,
};
use uuid::Uuid;

mod inbox;
pub(crate) use inbox::Request;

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
    #[serde(rename = "grantExpiries")]
    pub grant_expiries: Vec<i64>,
    pub revision: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Grant {
    pub target: Target,
    // Reapproval during an in-flight request must not resurrect its old grant.
    id: String,
}

pub struct Store {
    pub(crate) conn: Connection,
}

fn data_dir_path() -> Result<PathBuf> {
    let dir = match std::env::var_os("VAULTCENTER_HOME") {
        Some(p) => PathBuf::from(p),
        None => directories::ProjectDirs::from("", "", "VaultCenter")
            .context("Não foi possível determinar a pasta de dados.")?
            .data_local_dir()
            .to_owned(),
    };
    ensure!(dir.is_absolute(), "VAULTCENTER_HOME precisa ser absoluto.");
    Ok(dir)
}

#[cfg(target_os = "linux")]
pub(crate) fn existing_data_dir() -> Result<PathBuf> {
    let dir = data_dir_path()?;
    check_directory(&dir)?;
    ensure!(dir.canonicalize()? == dir, "Pasta de dados inválida.");
    Ok(dir)
}

pub fn data_dir() -> Result<PathBuf> {
    let dir = data_dir_path()?;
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
    check_directory(&dir)?;
    Ok(dir)
}

pub(crate) fn check_directory(dir: &Path) -> Result<()> {
    let md = fs::symlink_metadata(dir)?;
    ensure!(md.is_dir(), "A pasta do VaultCenter não pode ser um link.");
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        // SAFETY: geteuid takes no arguments and cannot fail.
        ensure!(
            md.uid() == unsafe { libc::geteuid() } && md.mode() & 0o077 == 0,
            "Pasta de dados insegura. Confira o proprietário e restrinja a pasta a 0700."
        );
    }
    Ok(())
}

pub(crate) fn check_file(md: &fs::Metadata) -> Result<()> {
    ensure!(md.is_file(), "Arquivo privado inválido. Não use links.");
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        // SAFETY: geteuid takes no arguments and cannot fail.
        ensure!(
            md.uid() == unsafe { libc::geteuid() } && md.mode() & 0o077 == 0 && md.nlink() == 1,
            "Arquivo inseguro. Use uma cópia própria, sem links e com permissão 0600."
        );
    }
    Ok(())
}

/// Validate restored databases and SQLite's recovery files before SQLite can
/// read them. Never silently chmod a third party's file, link or backup.
pub(crate) fn private_connection(dir: &Path, name: &str) -> Result<Connection> {
    checked_connection(dir, name, true)
}

#[cfg(target_os = "linux")]
pub(crate) fn existing_connection(dir: &Path, name: &str) -> Result<Connection> {
    checked_connection(dir, name, false)
}

fn checked_connection(dir: &Path, name: &str, create: bool) -> Result<Connection> {
    ensure!(
        Path::new(name).file_name() == Some(name.as_ref()),
        "Nome de banco inválido."
    );
    check_directory(dir)?;
    let dir = dir.canonicalize()?;
    check_directory(&dir)?;
    for suffix in ["", "-journal", "-wal", "-shm"] {
        match fs::symlink_metadata(dir.join(format!("{name}{suffix}"))) {
            Ok(md) => check_file(&md)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
    }
    let path = dir.join(name);
    let mut options = fs::OpenOptions::new();
    // Only create an absent file. Opening and then closing a second handle
    // to a live SQLite file can release this process's POSIX record locks.
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let md = if create {
        match options.open(&path) {
            Ok(file) => file.metadata()?,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => fs::symlink_metadata(&path)?,
            Err(e) => return Err(e).context("Não consegui abrir o banco local."),
        }
    } else {
        fs::symlink_metadata(&path)?
    };
    check_file(&md)?;
    let mode = if create {
        OpenFlags::SQLITE_OPEN_READ_WRITE
    } else {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    };
    let conn = Connection::open_with_flags(&path, mode | OpenFlags::SQLITE_OPEN_NOFOLLOW)?;
    let current = fs::symlink_metadata(&path)?;
    check_file(&current)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        ensure!(
            current.dev() == md.dev() && current.ino() == md.ino(),
            "Banco alterado durante a abertura."
        );
    }
    conn.busy_timeout(Duration::from_secs(5))?;
    conn.execute_batch(
        "PRAGMA foreign_keys = ON; PRAGMA trusted_schema = OFF; PRAGMA secure_delete = ON;",
    )?;
    Ok(conn)
}

impl Store {
    pub fn open(dir: &Path) -> Result<Self> {
        let mut conn = private_connection(dir, "vaultcenter.sqlite3")?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS workspaces (
                slug TEXT PRIMARY KEY, config TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS projects (
                workspace TEXT NOT NULL REFERENCES workspaces(slug),
                project TEXT NOT NULL, env TEXT NOT NULL, dir TEXT NOT NULL,
                bindings TEXT NOT NULL, versions TEXT NOT NULL, revision TEXT NOT NULL UNIQUE,
                PRIMARY KEY(workspace, project, env));
             CREATE TABLE IF NOT EXISTS scoped_grants (
                revision TEXT NOT NULL REFERENCES projects(revision) ON DELETE CASCADE,
                argv TEXT NOT NULL, executable TEXT NOT NULL,
                digest TEXT NOT NULL, directory_id TEXT NOT NULL, scope TEXT NOT NULL,
                expires INTEGER NOT NULL, grant_id TEXT NOT NULL,
                PRIMARY KEY(revision, argv));
             CREATE TABLE IF NOT EXISTS local_apps (
                id TEXT PRIMARY KEY,
                revision TEXT NOT NULL REFERENCES projects(revision) ON DELETE CASCADE,
                sealed BLOB NOT NULL);
             CREATE TABLE IF NOT EXISTS rotation_checks(
                revision TEXT PRIMARY KEY REFERENCES projects(revision) ON DELETE CASCADE,
                versions TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS events (
                id INTEGER PRIMARY KEY, workspace TEXT NOT NULL, time INTEGER NOT NULL,
                action TEXT NOT NULL, target TEXT NOT NULL, ok INTEGER NOT NULL);
             CREATE INDEX IF NOT EXISTS events_workspace ON events(workspace, id);",
        )?;
        // 0.1 approvals had neither a fingerprint nor a deadline. Never
        // reauthorize a program on the user's behalf during an upgrade.
        if conn.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))? == 0 {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            // Preserve only simulation grants that were still active. An
            // explicitly revoked demo grant must not come back on upgrade.
            if tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='grants')",
                [],
                |r| r.get::<_, bool>(0),
            )? {
                for id in ["capas", "transcritor"] {
                    if let Some(p) = Self::read_project(&tx, "demo", id, "dev")? {
                        let simulated = tx.query_row(
                            "SELECT EXISTS(SELECT 1 FROM grants WHERE revision=?1 AND argv=?2 AND executable='simular')",
                            params![p.revision,r#"["simular"]"#], |r| r.get::<_,bool>(0))?;
                        if simulated {
                            Self::insert_grant(
                                &tx,
                                "demo",
                                &p,
                                &["simular".into()],
                                &Target::demo(),
                                1440,
                            )?;
                        }
                    }
                }
            }
            tx.execute_batch(
                "DROP TABLE IF EXISTS grants;
                 DELETE FROM events WHERE id IN (
                    SELECT id FROM (SELECT id, row_number() OVER (
                      PARTITION BY workspace ORDER BY id DESC
                    ) AS position FROM events) WHERE position > 200);
                 PRAGMA user_version = 1;",
            )?;
            tx.commit()?;
        }
        inbox::install(&conn)?;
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
                let p = Self::read_project(&tx, "demo", id, "dev")?
                    .context("Projeto de demonstração indisponível.")?;
                Self::insert_grant(&tx, "demo", &p, &["simular".into()], &Target::demo(), 1440)?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub(crate) fn read_project(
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
        let mut stmt = conn.prepare("SELECT argv, expires FROM scoped_grants WHERE revision=? AND expires > unixepoch() ORDER BY argv")?;
        let mut rows = stmt.query([&revision])?;
        let mut commands = Vec::new();
        let mut grant_expiries = Vec::new();
        while let Some(row) = rows.next()? {
            commands.push(serde_json::from_str(&row.get::<_, String>(0)?)?);
            grant_expiries.push(row.get(1)?);
        }
        Ok(Some(Project {
            project: project.to_owned(),
            env: env.to_owned(),
            dir,
            revision,
            commands,
            grant_expiries,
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
        let bound = Self::bind_in(&tx, slug, p, check_revision)?;
        tx.commit()?;
        Ok(bound)
    }

    pub(crate) fn bind_in(
        tx: &Connection,
        slug: &str,
        p: &Project,
        check_revision: bool,
    ) -> Result<Project> {
        inbox::ensure_idle(tx, slug, p)?;
        Self::write_project(tx, slug, p, check_revision)
    }

    fn write_project(
        tx: &Connection,
        slug: &str,
        p: &Project,
        check_revision: bool,
    ) -> Result<Project> {
        let old = Self::read_project(tx, slug, &p.project, &p.env)?;
        let _guard = crate::rotation::write_guard(tx, &[p, old.as_ref().unwrap_or(p)])?;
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
        Self::read_project(tx, slug, &p.project, &p.env)?.context("Projeto indisponível.")
    }

    fn scope(slug: &str, p: &Project) -> Result<String> {
        Ok(serde_json::to_string(&(
            slug,
            &p.project,
            &p.env,
            &p.dir,
            &p.bindings,
        ))?)
    }

    fn insert_grant(
        conn: &Connection,
        slug: &str,
        p: &Project,
        cmd: &[String],
        target: &Target,
        ttl: i64,
    ) -> Result<i64> {
        ensure!(
            (1..=1440).contains(&ttl),
            "A autorização deve durar de 1 a 1440 minutos."
        );
        Ok(conn.query_row(
            "INSERT OR REPLACE INTO scoped_grants
             (revision,argv,executable,digest,directory_id,scope,expires,grant_id)
             VALUES (?1,?2,?3,?4,?5,?6,unixepoch()+60*?7,?8) RETURNING expires",
            params![
                p.revision,
                serde_json::to_string(cmd)?,
                target.executable,
                target.digest,
                target.directory_id,
                Self::scope(slug, p)?,
                ttl,
                Uuid::new_v4().to_string()
            ],
            |row| row.get(0),
        )?)
    }

    pub fn approve(
        &mut self,
        slug: &str,
        p: &Project,
        cmd: &[String],
        target: &Target,
        ttl: i64,
    ) -> Result<i64> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let current = Self::read_project(&tx, slug, &p.project, &p.env)?
            .context("Projeto não cadastrado.")?;
        ensure!(
            p.revision == current.revision && Self::scope(slug, p)? == Self::scope(slug, &current)?,
            "O projeto mudou. Revise a autorização."
        );
        let expires = Self::insert_grant(&tx, slug, p, cmd, target, ttl)?;
        tx.commit()?;
        Ok(expires)
    }

    pub fn revoke(&self, p: &Project, cmd: &[String]) -> Result<()> {
        self.conn.execute(
            "DELETE FROM scoped_grants WHERE revision=?1 AND argv=?2",
            params![p.revision, serde_json::to_string(cmd)?],
        )?;
        Ok(())
    }

    fn grant(conn: &Connection, slug: &str, p: &Project, cmd: &[String]) -> Result<Grant> {
        conn.query_row(
            "SELECT executable,digest,directory_id,grant_id FROM scoped_grants
                 WHERE revision=?1 AND argv=?2 AND scope=?3 AND expires > unixepoch()",
            params![
                p.revision,
                serde_json::to_string(cmd)?,
                Self::scope(slug, p)?
            ],
            |r| {
                Ok(Grant {
                    target: Target {
                        executable: r.get(0)?,
                        digest: r.get(1)?,
                        directory_id: r.get(2)?,
                    },
                    id: r.get(3)?,
                })
            },
        )
        .optional()?
        .context("Comando sem aprovação válida para este projeto e ambiente.")
    }

    pub fn approved(&self, slug: &str, p: &Project, cmd: &[String]) -> Result<Grant> {
        Self::grant(&self.conn, slug, p, cmd)
    }

    /// Serialize the final grant check and spawn against revocation/rebinding.
    /// Network requests, executable hashing and the child wait stay outside.
    pub fn launch<T>(
        &mut self,
        slug: &str,
        p: &Project,
        cmd: &[String],
        grant: &Grant,
        spawn: impl FnOnce() -> Result<T>,
    ) -> Result<T> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        ensure!(
            Self::grant(&tx, slug, p, cmd)? == *grant,
            "A aprovação mudou. Revise a autorização."
        );
        let child = spawn()?;
        tx.commit()?;
        Ok(child)
    }

    /// A launch is not a successful workload check. A failed run invalidates
    /// a matching receipt. Never attribute a late result to a newer binding.
    pub(crate) fn checked_use(
        &self,
        p: &Project,
        versions: &Versions,
        success: bool,
    ) -> Result<()> {
        if !p
            .bindings
            .values()
            .any(|path| crate::rotation::reserved(path))
        {
            return Ok(());
        }
        let _guard = crate::rotation::write_guard(&self.conn, &[p])?;
        let snapshot = serde_json::to_string(versions)?;
        if success {
            self.conn.execute(
                "INSERT OR REPLACE INTO rotation_checks(revision,versions)
                SELECT revision,?2 FROM projects WHERE revision=?1 AND versions=?2",
                params![p.revision, snapshot],
            )?;
        } else {
            self.conn.execute(
                "DELETE FROM rotation_checks WHERE revision=?1 AND versions=?2",
                params![p.revision, snapshot],
            )?;
        }
        Ok(())
    }

    pub fn launched(&self, p: &Project, versions: &Versions) -> Result<()> {
        let _guard = crate::rotation::write_guard(&self.conn, &[p])?;
        self.conn.execute(
            "UPDATE projects SET versions=?1 WHERE revision=?2",
            params![serde_json::to_string(versions)?, p.revision],
        )?;
        Ok(())
    }

    pub fn record(&self, slug: &str, action: &str, target: &str, ok: bool) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        Self::record_in(&tx, slug, action, target, ok)?;
        tx.commit()?;
        Ok(())
    }

    pub(crate) fn record_in(
        tx: &Connection,
        slug: &str,
        action: &str,
        target: &str,
        ok: bool,
    ) -> Result<()> {
        tx.execute(
            "INSERT INTO events(workspace,time,action,target,ok) VALUES (?1,unixepoch(),?2,?3,?4)",
            params![slug, action, target, ok],
        )?;
        tx.execute(
            "DELETE FROM events WHERE workspace=?1 AND id <=
                (SELECT id FROM events WHERE workspace=?1 ORDER BY id DESC LIMIT 1 OFFSET 200)",
            [slug],
        )?;
        tx.execute("DELETE FROM scoped_grants WHERE expires <= unixepoch()", [])?;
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
