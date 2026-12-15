//! The database never contains a plaintext value or its encryption key.
//! A separate random key per installation is kept by the OS credential store.
#[cfg(target_os = "linux")]
pub mod apps;
mod backup;
#[cfg(target_os = "linux")]
pub mod portable;
pub mod rotation;
#[cfg(test)]
mod tests;

use crate::{
    dotenv::Values,
    provider::{authorized, Meta},
    store::private_connection,
};
use anyhow::{anyhow, ensure, Context, Result};
use chacha20poly1305::{
    aead::{Aead, KeyInit, Payload},
    XChaCha20Poly1305, XNonce,
};
use rand_core::{OsRng, RngCore};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use std::{
    path::Path,
    sync::{Mutex, MutexGuard},
};
use uuid::Uuid;
use zeroize::Zeroizing;

const DB: &str = "local.sqlite3";
const SERVICE: &str = "io.github.danielmendessensei.vaultcenter.v1";
const LOCKED: &str = "Chaveiro do sistema indisponível. Desbloqueie o chaveiro da sua sessão e tente novamente. Nenhuma chave foi gravada em texto simples.";
const MISSING: &str = "A chave deste cofre não está no chaveiro do sistema. Confira a sessão original ou recupere um backup em um cofre vazio.";
const DAMAGED: &str = "Não foi possível autenticar os dados do cofre. Confira o chaveiro ou recupere uma cópia protegida.";
const MAX_VALUE: usize = 4096;
type Key = Zeroizing<[u8; 32]>;

fn random<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0; N];
    OsRng
        .try_fill_bytes(&mut bytes)
        .map_err(|_| anyhow!("Gerador seguro indisponível."))?;
    Ok(bytes)
}

trait KeyStore {
    fn load(&self, id: &str, create: bool) -> Result<Key>;
}

struct Native;
impl KeyStore for Native {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    fn load(&self, id: &str, create: bool) -> Result<Key> {
        let entry = keyring::Entry::new(SERVICE, id).map_err(|_| anyhow!(LOCKED))?;
        let mut key = Zeroizing::new([0u8; 32]);
        if create {
            // Never replace a key, including when the backend is temporarily
            // unavailable. Creation only occurs under a DB writer transaction.
            ensure!(
                matches!(entry.get_secret(), Err(keyring::Error::NoEntry)),
                LOCKED
            );
            OsRng
                .try_fill_bytes(key.as_mut())
                .map_err(|_| anyhow!(LOCKED))?;
            entry
                .set_secret(key.as_ref())
                .map_err(|_| anyhow!(LOCKED))?;
        }
        let stored = Zeroizing::new(entry.get_secret().map_err(|err| match err {
            keyring::Error::NoEntry => anyhow!(MISSING),
            _ => anyhow!(LOCKED),
        })?);
        ensure!(
            stored.len() == key.len() && (!create || stored.as_slice() == key.as_slice()),
            DAMAGED
        );
        key.copy_from_slice(&stored);
        Ok(key)
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    fn load(&self, _: &str, _: bool) -> Result<Key> {
        anyhow::bail!("Não há chaveiro compatível nesta plataforma.")
    }
}

pub(crate) struct Vault {
    db: Mutex<Connection>,
    id: String,
    key: Key,
}

fn seal(key: &Key, aad: &[u8], value: &[u8]) -> Result<Vec<u8>> {
    let nonce = random::<24>()?;
    let cipher = XChaCha20Poly1305::new(key.as_ref().into());
    let mut out = nonce.to_vec();
    out.extend(
        cipher
            .encrypt(XNonce::from_slice(&nonce), Payload { msg: value, aad })
            .map_err(|_| anyhow!("Falha ao proteger o valor."))?,
    );
    Ok(out)
}

fn unseal(key: &Key, aad: &[u8], blob: &[u8]) -> Result<Zeroizing<Vec<u8>>> {
    unseal_bounded(key, aad, blob, MAX_VALUE)
}

fn unseal_bounded(key: &Key, aad: &[u8], blob: &[u8], limit: usize) -> Result<Zeroizing<Vec<u8>>> {
    ensure!((40..=limit + 40).contains(&blob.len()), DAMAGED);
    let (nonce, msg) = blob.split_at(24);
    let cipher = XChaCha20Poly1305::new(key.as_ref().into());
    let clear = cipher
        .decrypt(XNonce::from_slice(nonce), Payload { msg, aad })
        .map_err(|_| anyhow!(DAMAGED))?;
    Ok(Zeroizing::new(clear))
}

fn validate(path: &str, value: &[u8]) -> Result<()> {
    ensure!(
        authorized("/local/", path)
            && (1..=MAX_VALUE).contains(&value.len())
            && !value.contains(&0)
            && std::str::from_utf8(value).is_ok(),
        "Chave ou valor local inválido."
    );
    Ok(())
}

impl Vault {
    pub(crate) fn open(dir: &Path) -> Result<Self> {
        Self::with_store(dir, &Native)
    }

    fn existing_identity(db: &Connection, keys: &impl KeyStore) -> Result<Option<(String, Key)>> {
        let row = db
            .query_row(
                "SELECT id,verifier FROM identity WHERE singleton=1",
                [],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?)),
            )
            .optional()?;
        let Some((id, verifier)) = row else {
            return Ok(None);
        };
        ensure!(Uuid::parse_str(&id).is_ok(), DAMAGED);
        let key = keys.load(&id, false)?;
        ensure!(
            unseal(&key, id.as_bytes(), &verifier)?.as_slice() == SERVICE.as_bytes(),
            DAMAGED
        );
        Ok(Some((id, key)))
    }

    fn with_store(dir: &Path, keys: &impl KeyStore) -> Result<Self> {
        let mut db = private_connection(dir, DB)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS identity (
                singleton INTEGER PRIMARY KEY CHECK(singleton = 1), id TEXT NOT NULL, verifier BLOB NOT NULL);
             CREATE TABLE IF NOT EXISTS secrets (
                path TEXT NOT NULL, version INTEGER NOT NULL CHECK(version > 0),
                updated INTEGER NOT NULL, sealed BLOB NOT NULL, PRIMARY KEY(path,version));"
        )?;
        let (id, key) = match Self::existing_identity(&tx, keys)? {
            Some(identity) => identity,
            None => {
                ensure!(
                    !tx.query_row("SELECT EXISTS(SELECT 1 FROM secrets)", [], |r| r
                        .get::<_, bool>(0))?,
                    DAMAGED
                );
                let id = Uuid::new_v4().to_string();
                let key = keys.load(&id, true)?;
                let verifier = seal(&key, id.as_bytes(), SERVICE.as_bytes())?;
                tx.execute(
                    "INSERT INTO identity VALUES(1,?1,?2)",
                    params![id, verifier],
                )?;
                (id, key)
            }
        };
        tx.commit()?;
        Ok(Self {
            db: Mutex::new(db),
            id,
            key,
        })
    }

    fn conn(&self) -> Result<MutexGuard<'_, Connection>> {
        self.db.lock().map_err(|_| anyhow!("Cofre local ocupado."))
    }

    fn aad(&self, path: &str, version: i64, updated: i64) -> String {
        format!("vc1|{}|{path}|{version}|{updated}", self.id)
    }

    pub(crate) fn list(&self, path: Option<&str>) -> Result<Vec<Meta>> {
        let db = self.conn()?;
        let sql = if path.is_some() {
            "SELECT path,version,updated FROM secrets WHERE path=?1 ORDER BY version DESC"
        } else {
            "SELECT path,version,updated FROM secrets s WHERE ?1 IS NULL AND version=(
              SELECT max(version) FROM secrets WHERE path=s.path) ORDER BY path"
        };
        let mut stmt = db.prepare(sql)?;
        let mut rows = stmt.query([path])?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            let meta = Meta {
                path: row.get(0)?,
                version: row.get(1)?,
                updated: row.get(2)?,
            };
            ensure!(
                authorized("/local/", &meta.path) && meta.version > 0,
                DAMAGED
            );
            out.push(meta);
        }
        Ok(out)
    }

    fn decrypt(
        &self,
        path: &str,
        version: i64,
        updated: i64,
        sealed: &[u8],
    ) -> Result<Zeroizing<Vec<u8>>> {
        let value = unseal(
            &self.key,
            self.aad(path, version, updated).as_bytes(),
            sealed,
        )?;
        validate(path, &value)?;
        Ok(value)
    }

    fn read_from(
        &self,
        db: &Connection,
        path: &str,
        version: Option<i64>,
    ) -> Result<Zeroizing<String>> {
        let (version, updated, sealed) = db.query_row(
            "SELECT version,updated,sealed FROM secrets WHERE path=?1 AND (?2 IS NULL OR version=?2)
             ORDER BY version DESC LIMIT 1", params![path, version],
            |r| Ok((r.get(0)?,r.get(1)?,r.get::<_,Vec<u8>>(2)?))).optional()?
            .context("Versão local não encontrada.")?;
        let mut value = self.decrypt(path, version, updated, &sealed)?;
        Ok(Zeroizing::new(
            String::from_utf8(std::mem::take(&mut *value)).map_err(|_| anyhow!(DAMAGED))?,
        ))
    }

    pub(crate) fn read(&self, path: &str, version: Option<i64>) -> Result<Zeroizing<String>> {
        let db = self.conn()?;
        self.read_from(&db, path, version)
    }

    fn insert(
        &self,
        db: &Connection,
        path: &str,
        version: i64,
        updated: i64,
        value: &[u8],
    ) -> Result<()> {
        validate(path, value)?;
        let blob = seal(
            &self.key,
            self.aad(path, version, updated).as_bytes(),
            value,
        )?;
        db.execute(
            "INSERT INTO secrets VALUES(?1,?2,?3,?4)",
            params![path, version, updated, blob],
        )?;
        Ok(())
    }

    pub(crate) fn put(&self, path: &str, value: &str, expected: i64) -> Result<i64> {
        ensure!(
            !rotation::reserved(path),
            "Esta chave é gerenciada pelo terminal."
        );
        let mut db = self.conn()?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let current: i64 = tx.query_row(
            "SELECT coalesce(max(version),0) FROM secrets WHERE path=?1",
            [path],
            |r| r.get(0),
        )?;
        ensure!(
            current == expected,
            "A versão mudou. Atualize a lista antes de confirmar novamente."
        );
        if current > 0 {
            self.read_from(&tx, path, Some(current))?;
        }
        let version = current.checked_add(1).context(DAMAGED)?;
        let now = tx.query_row("SELECT unixepoch()", [], |r| r.get(0))?;
        self.insert(&tx, path, version, now, value.as_bytes())?;
        tx.commit()?;
        Ok(version)
    }

    // Unlike SSM, the local provider can commit all selected values together.
    pub(crate) fn import(
        &self,
        values: &Values,
        must_exist: &std::collections::BTreeSet<String>,
    ) -> Result<usize> {
        let mut db = self.conn()?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let now = tx.query_row("SELECT unixepoch()", [], |r| r.get(0))?;
        let mut created = 0;
        for (path, value) in values {
            let exists: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM secrets WHERE path=?1)",
                [path],
                |r| r.get(0),
            )?;
            if exists {
                ensure!(
                    *value == self.read_from(&tx, path, None)?,
                    "Já existe um valor diferente para {path}. Nada foi importado."
                );
            } else {
                ensure!(
                    !must_exist.contains(path),
                    "Uma referência já vinculada está ausente. Revise o cofre antes de prosseguir."
                );
                ensure!(
                    !rotation::reserved(path),
                    "Esta chave é gerenciada pelo terminal."
                );
                self.insert(&tx, path, 1, now, value.as_bytes())?;
                created += 1;
            }
        }
        tx.commit()?;
        Ok(created)
    }
}
