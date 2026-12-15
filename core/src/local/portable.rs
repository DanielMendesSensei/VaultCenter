//! An owner-approved, offline export of the local vault in the original
//! portable format. Neither the AWS client nor the MCP is involved here.
//! The series key can decrypt that series, so protect it under the OS key
//! with AAD binding both the current vault identity and the approved URI.
use super::{backup, random, seal, unseal, KeyStore, Native, Vault, DB, MISSING};
use crate::{access, store};
use anyhow::{ensure, Context, Result};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    sync::Mutex,
};
use zeroize::Zeroizing;

#[cfg(test)]
mod tests;

const GRANT: &str = "portable-backup.grant";
const MATERIAL: usize = 16 + 32;
const SEALED: usize = 24 + MATERIAL + 16;
const INVALID: &str = "Autorização de backup ausente, inválida ou de outro destino.";

/// Validate before echoing a caller-supplied destination in the local prompt.
pub fn validate_destination(uri: &str) -> Result<()> {
    let bucket = uri
        .strip_prefix("s3://")
        .and_then(|s| s.strip_suffix("/portable/VaultCenter.vcbackup"))
        .unwrap_or_default();
    ensure!(
        (3..=63).contains(&bucket.len())
            && !bucket.starts_with('-')
            && !bucket.ends_with('-')
            && bucket
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
        "Use s3://bucket/portable/VaultCenter.vcbackup com um nome de bucket simples."
    );
    Ok(())
}

fn existing_vault(dir: &Path, keys: &impl KeyStore) -> Result<Vault> {
    let db = store::existing_connection(dir, DB)?;
    let (id, key) = Vault::existing_identity(&db, keys)?.context(MISSING)?;
    Ok(Vault {
        db: Mutex::new(db),
        id,
        key,
    })
}

fn aad(vault: &Vault, destination: &str) -> String {
    format!("vc-portable-grant-v1|{}|{destination}", vault.id)
}

/// An interactive approval never initializes credentials or the local vault.
pub struct Approval<'a> {
    dir: PathBuf,
    password: &'a str,
}

pub fn authenticate(password: &str) -> Result<Approval<'_>> {
    let dir = store::existing_data_dir()?;
    access::authenticate(&dir.join("desktop.phc"), password, false)?;
    Ok(Approval { dir, password })
}

impl Approval<'_> {
    /// An existing grant must be explicitly revoked before changing the series.
    pub fn enable(&self, destination: &str, source: &Path, phrase: &str) -> Result<usize> {
        access::validate_passphrase(phrase, self.password, true)?;
        enroll(&self.dir, destination, source, phrase, &Native)
    }

    /// Do not require access to the system keyring to stop future backups.
    pub fn revoke(self) -> Result<()> {
        let path = self.dir.join(GRANT);
        store::check_file(&path.symlink_metadata()?)?;
        fs::remove_file(path)?;
        File::open(self.dir)?.sync_all()?;
        Ok(())
    }
}

fn enroll(
    dir: &Path,
    destination: &str,
    source: &Path,
    phrase: &str,
    keys: &impl KeyStore,
) -> Result<usize> {
    validate_destination(destination)?;
    let path = dir.join(GRANT);
    ensure!(
        !path.try_exists()?,
        "Revogue a autorização anterior antes de ativar outra."
    );
    store::check_file(&source.symlink_metadata()?)?;
    ensure!(
        source.is_absolute() && source.canonicalize()? == source,
        "Use o caminho absoluto da cópia, sem links."
    );
    let vault = existing_vault(dir, keys)?;
    // Authenticate the original and compare every version and value in memory.
    // A fingerprint only lives long enough to compare the two complete frames.
    let count = Vault::inspect_backup(source, phrase, |original| {
        let (snapshot, count) = vault.snapshot()?;
        ensure!(
            Sha256::digest(original) == Sha256::digest(&*snapshot),
            "A cópia de referência não corresponde ao cofre atual."
        );
        Ok(count)
    })?;
    // A fresh KDF salt separates the unattended key from all manual backups.
    // XChaCha20-Poly1305 gets a new random 192-bit nonce on every export.
    let salt = random::<16>()?;
    let mut material = Zeroizing::new([0u8; MATERIAL]);
    material[..16].copy_from_slice(&salt);
    material[16..].copy_from_slice(backup::derive(phrase, &salt)?.as_slice());
    let blob = seal(
        &vault.key,
        aad(&vault, destination).as_bytes(),
        material.as_slice(),
    )?;
    let mut out = tempfile::NamedTempFile::new_in(dir)?;
    out.write_all(&blob)?;
    out.as_file().sync_all()?;
    out.persist_noclobber(path)?;
    File::open(dir)?.sync_all()?;
    Ok(count)
}

/// No plaintext, names or key material are returned to the scheduler.
pub fn export(destination: &str, file: &Path) -> Result<usize> {
    export_with(&store::existing_data_dir()?, destination, file, &Native)
}

fn export_with(dir: &Path, destination: &str, file: &Path, keys: &impl KeyStore) -> Result<usize> {
    validate_destination(destination)?;
    let parent = file.parent().context("Pasta de destino inválida.")?;
    store::check_directory(parent)?;
    ensure!(
        file.is_absolute() && parent.canonicalize()? == parent,
        "Use uma pasta privada com caminho absoluto e sem links."
    );
    let handle = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(dir.join(GRANT))
        .context(INVALID)?;
    store::check_file(&handle.metadata()?)?;
    let mut blob = Vec::with_capacity(SEALED + 1);
    handle.take((SEALED + 1) as u64).read_to_end(&mut blob)?;
    ensure!(blob.len() == SEALED, INVALID);
    let vault = existing_vault(dir, keys)?;
    let clear = unseal(&vault.key, aad(&vault, destination).as_bytes(), &blob).context(INVALID)?;
    ensure!(clear.len() == MATERIAL, INVALID);
    let count = vault.write_backup(file, clear[..16].try_into()?, &clear[16..])?;
    File::open(parent)?.sync_all()?;
    Ok(count)
}
