//! Trusted launcher configuration for a single local MCP process. No
//! project file, environment variable or incoming protocol field selects a root.
use crate::{
    check_bindings, data_dir, ensure_local, identifier, requests, runtime, store, Project, Store,
    Workspace,
};
use anyhow::{ensure, Context, Result};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    fs,
    io::Read,
    path::{Component, Path, PathBuf},
};

const INVALID: &str = "Mapa de projetos inválido ou inseguro.";
const LIMIT: u64 = 1024 * 1024;

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Entry {
    dir: String,
    project: String,
    #[serde(default)]
    exact: bool,
}

fn read_map(path: &Path) -> Result<Vec<Entry>> {
    ensure!(
        path.is_absolute() && path.canonicalize()?.as_os_str() == path.as_os_str(),
        INVALID
    );
    let before = fs::symlink_metadata(path)?;
    store::check_file(&before)?;
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let file = options.open(path)?;
    let md = file.metadata()?;
    store::check_file(&md)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        ensure!(
            md.mode() & 0o7777 == 0o600 && md.dev() == before.dev() && md.ino() == before.ino(),
            INVALID
        );
    }
    let mut bytes = Vec::new();
    file.take(LIMIT + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= LIMIT, INVALID);
    Ok(serde_json::from_slice(&bytes)?)
}

fn available(path: &Path, cwd: Option<&Path>) -> Result<Vec<Entry>> {
    let entries = read_map(path)?;
    let mut dirs = HashSet::new();
    let mut projects = HashSet::new();
    for e in &entries {
        identifier(&json!({"project":e.project}), "project")?;
        let root = Path::new(&e.dir);
        ensure!(
            dirs.insert(&e.dir)
                && projects.insert(&e.project)
                && root.is_absolute()
                && root.parent().is_some()
                && !e.dir.chars().any(char::is_control)
                && !root.components().any(|c| c == Component::ParentDir)
                && root.components().collect::<PathBuf>().as_os_str() == root.as_os_str(),
            INVALID
        );
        match fs::symlink_metadata(root) {
            Ok(_) => ensure!(runtime::directory(&e.dir, false)? == e.dir, INVALID),
            // Removing a different checkout must not disable the entire map.
            // Never ignore an unavailable matching entry and select a parent.
            Err(e)
                if e.kind() == std::io::ErrorKind::NotFound
                    && cwd.is_none_or(|dir| !dir.starts_with(root)) =>
            {
                continue;
            }
            Err(e) => return Err(e.into()),
        }
    }
    Ok(entries)
}

fn select(path: &Path, cwd: &Path) -> Result<Option<Entry>> {
    Ok(available(path, Some(cwd))?
        .into_iter()
        .filter(|e| cwd.starts_with(&e.dir))
        .max_by_key(|e| e.dir.len())
        // Apply exact after selecting the deepest root. A non-matching
        // descendant must not fall back to a less specific ancestor.
        .filter(|e| !e.exact || cwd == Path::new(&e.dir)))
}

/// Bound at process startup. Only this module can create a draft project.
/// Its identity is never accepted as a tool argument.
pub struct MappedProject {
    workspace: Workspace,
    snapshot: Project,
    directory_id: String,
}

impl MappedProject {
    pub fn resolve(path: &Path) -> Result<Option<Self>> {
        let cwd = std::env::current_dir()?.canonicalize()?;
        let Some(entry) = select(path, &cwd)? else {
            // No match: never open or initialize the catalogue.
            return Ok(None);
        };
        Self::bind_entry(entry).map(Some)
    }

    /// The trusted local picker is invoked once per proposal. The catalogue
    /// stays closed until the owner selects a root from the validated map.
    pub fn choose(
        path: &Path,
        picker: impl FnOnce(&[(&str, &str)]) -> Option<String>,
    ) -> Result<Self> {
        let entries = available(path, None)?;
        let choices: Vec<_> = entries
            .iter()
            .filter(|e| Path::new(&e.dir).is_dir())
            .map(|e| Ok((e, runtime::directory_id(&e.dir)?)))
            .collect::<Result<_>>()?;
        ensure!(!choices.is_empty(), INVALID);
        let labels: Vec<_> = choices
            .iter()
            .map(|(e, _)| (e.project.as_str(), e.dir.as_str()))
            .collect();
        let selected = picker(&labels).context(INVALID)?;
        let (entry, identity) = choices
            .into_iter()
            .find(|(e, _)| e.project == selected)
            .context(INVALID)?;
        let confirmed = available(path, None)?
            .into_iter()
            .find(|e| e == entry)
            .context(INVALID)?;
        let result = Self::bind_entry(confirmed)?;
        ensure!(result.directory_id == identity, INVALID);
        Ok(result)
    }

    pub fn validate_map(path: &Path) -> Result<()> {
        available(path, None).map(|_| ())
    }

    fn bind_entry(entry: Entry) -> Result<Self> {
        let mut store = Store::open(&data_dir()?)?;
        let workspace = ensure_local(&mut store)?.remove(0);
        Self::new(&store, workspace, entry)
    }

    fn new(store: &Store, workspace: Workspace, entry: Entry) -> Result<Self> {
        ensure!(workspace.local && !workspace.demo, INVALID);
        let snapshot = store.mapped_project(&workspace.workspace, &entry.project, &entry.dir)?;
        check_bindings(&workspace, &snapshot.bindings)?;
        runtime::check_dir(&snapshot)?;
        let directory_id = runtime::directory_id(&snapshot.dir)?;
        Ok(Self {
            workspace,
            snapshot,
            directory_id,
        })
    }

    pub fn workspace(&self) -> &str {
        &self.workspace.workspace
    }
    pub fn prefix(&self) -> &str {
        &self.workspace.prefix
    }
    pub fn project(&self) -> &str {
        &self.snapshot.project
    }
    pub fn revision(&self) -> &str {
        &self.snapshot.revision
    }
    pub fn registered(&self) -> bool {
        !self.snapshot.revision.starts_with("new:")
    }

    pub fn verify(&self) -> Result<()> {
        runtime::check_dir(&self.snapshot)?;
        ensure!(
            runtime::directory_id(&self.snapshot.dir)? == self.directory_id,
            INVALID
        );
        Ok(())
    }

    fn open(&self) -> Result<Store> {
        self.verify()?;
        let mut store = Store::open(&data_dir()?)?;
        ensure!(ensure_local(&mut store)?[0] == self.workspace, INVALID);
        Ok(store)
    }

    pub fn propose(
        &self,
        kind: &str,
        name: Option<&str>,
        reference: Option<&str>,
    ) -> Result<Value> {
        let mut store = self.open()?;
        let mut data = json!({"kind":kind});
        if let Some(name) = name {
            data["name"] = json!(name);
        }
        if let Some(path) = reference {
            data["reference"] = json!(path);
        }
        requests::propose_for(
            &mut store,
            &self.workspace,
            &self.snapshot,
            &data,
            Some(&self.directory_id),
        )
    }

    pub fn status(&self, id: &str) -> Result<Value> {
        self.open()?.receipt_at(
            self.workspace(),
            self.project(),
            "dev",
            id,
            Some((&self.snapshot.dir, &self.directory_id)),
        )
    }
}
