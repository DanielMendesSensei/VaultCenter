//! Linux-only, locally reviewed application adapters. The agent command grants
//! are deliberately independent. A descriptor contains no secret values.
use super::{seal, unseal_bounded, Vault};
const MAX_GRANT: usize = 256 * 1024;
use crate::{
    access, data_dir, runtime,
    store::{Bindings, Project, Store},
    transfer,
};
use anyhow::{ensure, Context, Result};
use rusqlite::{params, TransactionBehavior};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs, io,
    os::unix::{fs::MetadataExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Profile {
    id: String,
    project: String,
    dir: String,
    source: String,
    script: String,
    args: Vec<String>,
    files: Vec<String>,
    forward: bool,
    check: bool,
    #[serde(default)]
    names: Vec<String>,
}

#[derive(Serialize, Deserialize, PartialEq, Eq)]
struct Pinned {
    profile: Profile,
    home: PathBuf,
    revision: String,
    directory_id: String,
    bindings: Bindings,
    hashes: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize)]
struct Grant {
    pinned: Pinned,
    expires: Option<u64>,
}

fn now() -> Result<u64> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}

fn private_file(path: &Path, private: bool) -> Result<()> {
    let m = path.symlink_metadata()?;
    ensure!(
        path.is_absolute()
            && path.canonicalize()? == path
            && m.is_file()
            && (m.uid() == unsafe { libc::geteuid() } || (!private && m.uid() == 0))
            && m.mode() & (if private { 0o077 } else { 0o022 }) == 0,
        "Arquivo não confiável. Confira caminho, dono e permissões."
    );
    Ok(())
}

fn valid_id(s: &str) -> bool {
    token(s) && !s.starts_with('-')
}

fn token(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && !matches!(s, "." | "..")
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

fn pin(store: &Store, s: Profile) -> Result<Pinned> {
    ensure!(
        valid_id(&s.id)
            && token(&s.project)
            && token(&s.source)
            && (s.source == ".env" || s.source.starts_with(".env.") || s.source.ends_with(".env"))
            && s.args.len() <= 16
            && s.args.iter().all(|a| token(a))
            && s.files.len() <= 64
            && !(s.check && s.forward),
        "Perfil inválido. Use somente argumentos fixos sem valores sensíveis."
    );
    let w = store.workspace("local")?;
    ensure!(w.local && !w.demo, "Somente o cofre local é compatível.");
    let p = store.project("local", &s.project, "dev")?;
    ensure!(
        p.dir == s.dir && !p.bindings.is_empty(),
        "Revise a pasta e os vínculos."
    );
    runtime::check_dir(&p)?;
    runtime::Channel::Agent.validate(&p)?;
    crate::check_bindings(&w, &p.bindings)?;
    ensure!(
        s.names.iter().all(|n| p.bindings.contains_key(n)),
        "Variável fora do projeto."
    );
    for k in p.bindings.keys() {
        ensure!(
            k == &k.to_ascii_uppercase()
                && ![
                    "PYTHON",
                    "GCONV_",
                    "LC_",
                    "VC_",
                    "VAULTCENTER_",
                    "XDG_",
                    "DBUS_",
                    "BASH_",
                    "NODE_",
                    "GLIBC_",
                    "MALLOC_"
                ]
                .iter()
                .any(|a| k.starts_with(a))
                && [
                    "_KEY",
                    "_KEYS",
                    "_TOKEN",
                    "_PASSWORD",
                    "_SECRET",
                    "_DSN",
                    "_SECRET_KEY",
                    "_TOKEN_BEDROCK",
                    "_ACCESS_KEY_ID",
                    "_CLIENT_ID",
                    "DATABASE_URL"
                ]
                .iter()
                .any(|a| k.ends_with(a)),
            "Um vínculo não é uma variável de credencial permitida."
        );
    }
    let home = directories::BaseDirs::new()
        .context("Pasta pessoal indisponível.")?
        .home_dir()
        .to_owned();
    let script = Path::new(&s.script);
    ensure!(
        script.parent() == Some(home.join(".local/lib/vaultcenter/consumers").as_path())
            && script.extension().is_some_and(|x| x == "py"),
        "Adaptador fora da pasta privada."
    );
    private_file(script, true)?;
    let python = fs::canonicalize("/usr/bin/python3")?;
    let mut hashes = BTreeMap::new();
    for path in [script, &python]
        .into_iter()
        .chain(s.files.iter().map(Path::new))
    {
        private_file(path, false)?;
        let mut h = Sha256::new();
        io::copy(&mut fs::File::open(path)?, &mut h)?;
        hashes.insert(
            path.to_str().context("Caminho inválido.")?.to_string(),
            format!("{:x}", h.finalize()),
        );
    }
    Ok(Pinned {
        profile: s,
        home,
        revision: p.revision,
        directory_id: runtime::directory_id(&p.dir)?,
        bindings: p.bindings,
        hashes,
    })
}

pub struct Review(Vec<Pinned>, Bindings);

pub fn review(plan: &Path, checks_only: bool) -> Result<Review> {
    private_file(plan, true)?;
    ensure!(plan.metadata()?.len() <= 256 * 1024, "Plano grande demais.");
    let profiles: Vec<Profile> =
        serde_json::from_slice(&fs::read(plan)?).context("Plano inválido.")?;
    let store = Store::open(&data_dir()?)?;
    let mut ids = BTreeSet::new();
    let mut items = Vec::new();
    for s in profiles.into_iter().filter(|s| !checks_only || s.check) {
        ensure!(ids.insert(s.id.clone()), "Perfil duplicado.");
        let pinned = pin(&store, s)?;
        items.push(pinned);
    }
    ensure!(
        (1..=128).contains(&items.len()),
        "Informe de 1 a 128 perfis."
    );
    Ok(Review(items, Bindings::new()))
}

impl Review {
    /// Add identifiers only on a locally reviewed, single-project migration.
    /// The import never aliases an identifier to an existing credential.
    pub fn include_identifiers(&mut self, names: &[&str]) -> Result<()> {
        let first = &self.0[0];
        let s = &first.profile;
        ensure!(
            !names.is_empty()
                && self.1.is_empty()
                && self.0.iter().all(|p| p.profile.project == s.project
                    && p.profile.dir == s.dir
                    && p.profile.source == s.source
                    && p.revision == first.revision),
            "Escolha um único projeto e arquivo para acrescentar identificadores."
        );
        let mut extra = Bindings::new();
        for &name in names {
            ensure!(
                crate::dotenv::valid_name(name)
                    && name == name.to_ascii_uppercase()
                    && (name.ends_with("_ACCESS_KEY_ID") || name.ends_with("_CLIENT_ID"))
                    && ![
                        "PYTHON",
                        "GCONV_",
                        "LC_",
                        "VC_",
                        "VAULTCENTER_",
                        "XDG_",
                        "DBUS_",
                        "BASH_",
                        "NODE_",
                        "GLIBC_",
                        "MALLOC_",
                        "LD_",
                        "DYLD_"
                    ]
                    .iter()
                    .any(|p| name.starts_with(p)),
                "Nome de identificador inválido."
            );
            let path = format!("/local/{}/dev/{}", s.project, name.to_ascii_lowercase());
            ensure!(
                !first.bindings.contains_key(name)
                    && !first.bindings.values().any(|v| v == &path)
                    && extra.insert(name.to_string(), path).is_none(),
                "Identificador já vinculado ou repetido."
            );
        }
        let root = Path::new(&s.dir);
        let source = root.join(&s.source);
        private_file(&source, true)?;
        let (_, values) = transfer::preview_in(
            "local",
            source.to_str().context("Arquivo inválido.")?,
            Some(root),
        )?;
        ensure!(
            extra
                .keys()
                .all(|k| values.get(k).is_some_and(|v| !v.is_empty())),
            "Identificador ausente."
        );
        self.1 = extra;
        Ok(())
    }

    pub fn describe(&self, details: bool) {
        if !self.1.is_empty() {
            println!("Importar de {:?} em referências separadas. A nova revisão substitui as autorizações anteriores deste projeto.", self.0[0].profile.source);
            for (k, v) in &self.1 {
                println!("  {k} → {v}");
            }
        }
        let mut last = "";
        for item in &self.0 {
            let s = &item.profile;
            if last != s.project {
                println!(
                    "\n{} • dev • {:?} • {} vínculos",
                    s.project,
                    s.dir,
                    item.bindings.len() + self.1.len()
                );
                println!(
                    "  {}",
                    item.bindings
                        .keys()
                        .chain(self.1.keys())
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                last = &s.project;
            }
            println!(
                "  {} → {:?} {}{}",
                s.id,
                Path::new(&s.script).file_name().unwrap_or_default(),
                s.args.join(" "),
                if s.forward {
                    " [aceita argumentos]"
                } else if s.check {
                    " [teste silencioso]"
                } else {
                    ""
                }
            );
            if !s.names.is_empty() {
                println!("    Somente {}", s.names.join(", "));
            }
            if details {
                println!(
                    "  Arquivos fixados (SHA-256) e referências\n  {:?}\n  {:?}",
                    item.hashes, item.bindings
                );
            }
        }
    }
}

fn aad(v: &Vault, id: &str) -> Vec<u8> {
    format!("application/1/{}/{}", v.id, id).into_bytes()
}

fn current(tx: &rusqlite::Connection, item: &Pinned) -> Result<Project> {
    let s = &item.profile;
    let p =
        Store::read_project(tx, "local", &s.project, "dev")?.context("Projeto indisponível.")?;
    ensure!(
        p.dir == s.dir && p.revision == item.revision && p.bindings == item.bindings,
        "O projeto mudou. Revise novamente."
    );
    Ok(p)
}

pub fn approve(review: Review, password: &str, until_revoked: bool, compare: bool) -> Result<()> {
    ensure!(
        !compare || review.1.is_empty(),
        "Use a comparação inicial e a importação complementar em revisões separadas."
    );
    access::authenticate(&access::password_file()?, password, false)?;
    let dir = data_dir()?;
    let mut store = Store::open(&dir)?;
    let vault = Vault::open(&dir)?;
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    let expires = if until_revoked {
        None
    } else {
        Some(now()? + 86400)
    };
    for item in review.0 {
        let s = &item.profile;
        ensure!(
            pin(&store, s.clone())? == item,
            "O plano mudou durante a revisão."
        );
        if compare && seen.insert((s.project.clone(), s.source.clone())) {
            let root = Path::new(&s.dir);
            let source = root.join(&s.source);
            private_file(&source, true)?;
            let (_, values) = transfer::preview_in(
                "local",
                source.to_str().context("Arquivo inválido.")?,
                Some(root),
            )?;
            for (name, path) in &item.bindings {
                let value = vault.read(path, None)?;
                ensure!(
                    !value.is_empty() && values.get(name) == Some(&value),
                    "A origem diverge do cofre em {}. Nenhum perfil ativado.",
                    s.project
                );
            }
        }
        rows.push(item);
    }
    let workspace = store.workspace("local")?;
    let tx = store
        .conn
        .transaction_with_behavior(TransactionBehavior::Immediate)?;
    if !review.1.is_empty() {
        for item in &rows {
            current(&tx, item)?;
        }
        let mut p = current(&tx, &rows[0])?;
        let src = Path::new(&p.dir).join(&rows[0].profile.source);
        private_file(&src, true)?;
        let values = transfer::selected(
            "local",
            src.to_str().context("Arquivo inválido.")?,
            &p.dir,
            &review.1,
        )?;
        p.bindings.extend(review.1);
        crate::check_bindings(&workspace, &p.bindings)?;
        runtime::Channel::Agent.validate(&p)?;
        let bound = Store::bind_in(&tx, "local", &p, true)?;
        vault.import(&values, &BTreeSet::new())?;
        for (path, value) in &values {
            ensure!(
                vault.read(path, None)? == *value,
                "O identificador gravado diverge da origem."
            );
        }
        for item in &mut rows {
            item.revision.clone_from(&bound.revision);
            item.bindings.clone_from(&bound.bindings);
        }
        Store::record_in(&tx, "local", "importLocal", &p.project, true)?;
    }
    for item in rows {
        let g = Grant {
            pinned: item,
            expires,
        };
        let serialized = serde_json::to_vec(&g)?;
        ensure!(serialized.len() <= MAX_GRANT, "Perfil grande demais.");
        let blob = seal(&vault.key, &aad(&vault, &g.pinned.profile.id), &serialized)?;
        current(&tx, &g.pinned)?;
        let id = &g.pinned.profile.id;
        tx.execute(
            "INSERT OR REPLACE INTO local_apps VALUES(?1,?2,?3)",
            params![id, g.pinned.revision, blob],
        )?;
        Store::record_in(&tx, "local", "appApprove", id, true)?;
    }
    tx.commit()?;
    Ok(())
}

pub fn revoke(id: &str, password: &str) -> Result<()> {
    access::authenticate(&access::password_file()?, password, false)?;
    ensure!(token(id), "Identificador inválido.");
    let mut store = Store::open(&data_dir()?)?;
    let tx = store
        .conn
        .transaction_with_behavior(TransactionBehavior::Immediate)?;
    ensure!(
        tx.execute("DELETE FROM local_apps WHERE id=?1 OR ?1='--all'", [id])? > 0,
        "Nenhuma autorização correspondente."
    );
    Store::record_in(&tx, "local", "appRevoke", id, true)?;
    tx.commit()?;
    Ok(())
}

fn stored(db: &rusqlite::Connection, id: &str) -> Result<Vec<u8>> {
    db.query_row("SELECT sealed FROM local_apps WHERE id=?1", [id], |r| {
        r.get(0)
    })
    .context("Perfil sem autorização. Revise o plano local com vaultcenter-app.")
}

fn decode(v: &Vault, id: &str, blob: &[u8]) -> Result<Grant> {
    let g: Grant = serde_json::from_slice(&unseal_bounded(&v.key, &aad(v, id), blob, MAX_GRANT)?)?;
    ensure!(g.pinned.profile.id == id, "A autorização não confere.");
    Ok(g)
}

pub fn status() -> Result<()> {
    let dir = data_dir()?;
    let store = Store::open(&dir)?;
    let vault = Vault::open(&dir)?;
    let mut st = store
        .conn
        .prepare("SELECT id,sealed FROM local_apps ORDER BY id")?;
    let mut rows = st.query([])?;
    while let Some(r) = rows.next()? {
        let id: String = r.get(0)?;
        let g = decode(&vault, &id, &r.get::<_, Vec<u8>>(1)?)?;
        let valid = g.expires.is_none_or(|e| e > now().unwrap_or(u64::MAX))
            && pin(&store, g.pinned.profile.clone()).is_ok_and(|p| p == g.pinned);
        println!(
            "{} {} {} {}",
            id,
            g.pinned.profile.project,
            if valid { "ok" } else { "revisar" },
            g.expires.map_or("revogável".into(), |e| e.to_string())
        );
    }
    Ok(())
}

fn validate_tail(s: &Profile, args: &[String]) -> Result<()> {
    ensure!(
        (s.forward || args.is_empty())
            && args.len() <= 128
            && args.iter().all(|a| a.len() <= 32768 && !a.contains('\0')),
        "Argumentos fora do perfil aprovado."
    );
    Ok(())
}

pub fn run(id: &str, args: &[String]) -> Result<i32> {
    ensure!(valid_id(id), "Identificador de perfil inválido.");
    let dir = data_dir()?;
    let mut store = Store::open(&dir)?;
    let vault = Vault::open(&dir)?;
    let blob = stored(&store.conn, id)?;
    let g = decode(&vault, id, &blob)?;
    let item = &g.pinned;
    let s = &item.profile;
    validate_tail(s, args)?;
    ensure!(
        g.expires.is_none_or(|e| e > now().unwrap_or(u64::MAX)),
        "Autorização expirada."
    );
    ensure!(
        pin(&store, s.clone())? == *item,
        "Programa, pasta ou vínculos mudaram. Revise a autorização."
    );
    let mut cmd = Command::new(fs::canonicalize("/usr/bin/python3")?);
    cmd.args(["-I", "-B", &s.script])
        .args(&s.args)
        .args(args)
        .current_dir(&s.dir)
        .env_clear();
    cmd.env("HOME", &item.home)
        .env("LANG", "C.UTF-8")
        .env("PATH", "/usr/bin:/bin")
        .env("VAULTCENTER_APP_ID", id)
        .env("VC_CALLER_CWD", env::current_dir()?);
    if let Some(user) = item.home.file_name() {
        cmd.env("USER", user);
    }
    for name in ["TERM", "COLORTERM"] {
        if let Some(val) = env::var_os(name) {
            cmd.env(name, val);
        }
    }
    let runtime = format!("/run/user/{}", unsafe { libc::geteuid() });
    cmd.env("XDG_RUNTIME_DIR", &runtime).env(
        "DBUS_SESSION_BUS_ADDRESS",
        format!("unix:path={runtime}/bus"),
    );
    let p = current(&store.conn, item)?;
    let versions = crate::versions_for(&p, vault.list(None)?);
    for (name, path) in &item.bindings {
        if !s.names.is_empty() && !s.names.contains(name) {
            continue;
        }
        let value = vault.read(
            path,
            Some(*versions.get(name).context("Referência ausente.")?),
        )?;
        ensure!(!value.is_empty(), "Credencial vazia.");
        cmd.env(name, value.as_str());
    }
    if s.check {
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
    }
    // No inherited core files. exec replaces the launcher so signals, stdio
    // and service supervision keep their normal semantics.
    let limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    ensure!(
        unsafe { libc::setrlimit(libc::RLIMIT_CORE, &limit) } == 0,
        "Falha ao desativar core dumps."
    );
    let tx = store
        .conn
        .transaction_with_behavior(TransactionBehavior::Immediate)?;
    current(&tx, item)?;
    ensure!(
        stored(&tx, id)? == blob && g.expires.is_none_or(|e| e > now().unwrap_or(u64::MAX)),
        "Autorização alterada."
    );
    if s.check {
        let mut child = cmd.spawn().context("Falha ao iniciar teste.")?;
        tx.commit()?;
        let status = child.wait()?;
        store.record("local", "appCheck", id, status.success())?;
        if status.success() && s.names.is_empty() {
            store.launched(&p, &versions)?;
        }
        if s.names.is_empty() {
            store.checked_use(&p, &versions, status.success())?;
        }
        Ok(status.code().unwrap_or(1))
    } else {
        Store::record_in(&tx, "local", "appDispatch", id, true)?;
        tx.commit()?;
        Err(cmd.exec().into())
    }
}

#[cfg(test)]
mod tests;
