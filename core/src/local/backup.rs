//! Format v1: magic, 16-byte salt, 24-byte nonce, ciphertext with 16-byte
//! tag. The fixed KDF profile and binary framing are versioned by the magic.
//! Neither the original key nor executable grants are portable.
use super::*;
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::AeadInPlace;
use std::{
    fs::{self, OpenOptions},
    io::{Read, Write},
};

const MAGIC: &[u8; 8] = b"VCBACK01";
const LIMIT: usize = 64 * 1024 * 1024;
const INVALID: &str = "Backup inválido, danificado ou frase de recuperação incorreta.";
const TOO_BIG: &str = "O backup excede o limite de 64 MiB.";
const HEADER: usize = 8 + 16 + 24;
const TAG: usize = 16;

pub(super) fn derive(phrase: &str, salt: &[u8]) -> Result<Key> {
    crate::access::validate_passphrase(phrase, "", false)?;
    let params = Params::new(65536, 3, 1, Some(32)).map_err(|_| anyhow!(INVALID))?;
    let mut key = Zeroizing::new([0u8; 32]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(phrase.as_bytes(), salt, key.as_mut())
        .map_err(|_| anyhow!("Não foi possível proteger a cópia."))?;
    Ok(key)
}

fn take<'a>(input: &mut &'a [u8], len: usize) -> Result<&'a [u8]> {
    let (bytes, rest) = input.split_at_checked(len).context(INVALID)?;
    *input = rest;
    Ok(bytes)
}
fn u16_len(input: &mut &[u8]) -> Result<usize> {
    Ok(u16::from_le_bytes(take(input, 2)?.try_into()?) as usize)
}
fn number(input: &mut &[u8]) -> Result<i64> {
    Ok(i64::from_le_bytes(take(input, 8)?.try_into()?))
}

impl Vault {
    pub(crate) fn backup(&self, file: &Path, phrase: &str) -> Result<usize> {
        let salt = random::<16>()?;
        self.write_backup(file, &salt, derive(phrase, &salt)?.as_slice())
    }

    pub(super) fn write_backup(&self, file: &Path, salt: &[u8; 16], key: &[u8]) -> Result<usize> {
        ensure!(
            file.is_absolute() && !file.try_exists()?,
            "Escolha um novo arquivo para o backup. Nenhum arquivo será substituído."
        );
        let nonce = random::<24>()?;
        let cipher = XChaCha20Poly1305::new_from_slice(key).map_err(|_| anyhow!(INVALID))?;
        let (mut clear, count) = self.snapshot()?;
        let tag = cipher
            .encrypt_in_place_detached(XNonce::from_slice(&nonce), MAGIC, clear.as_mut_slice())
            .map_err(|_| anyhow!("Não foi possível criptografar o backup."))?;
        let mut out = tempfile::NamedTempFile::new_in(file.parent().context("Pasta inválida.")?)?;
        for part in [MAGIC.as_slice(), salt, &nonce, &clear, &tag] {
            out.write_all(part)?;
        }
        out.as_file().sync_all()?;
        out.persist_noclobber(file)
            .map_err(|_| anyhow!("Não foi possível salvar sem substituir o arquivo existente."))?;
        Ok(count)
    }

    pub(super) fn snapshot(&self) -> Result<(Zeroizing<Vec<u8>>, usize)> {
        let mut db = self.conn()?;
        let tx = db.transaction()?;
        // Reserve the exact size to avoid reallocating a buffer of plaintext.
        let size: i64 = tx.query_row(
            "SELECT coalesce(sum(length(CAST(path AS BLOB))+length(sealed)-40+20),0) FROM secrets",
            [],
            |r| r.get(0),
        )?;
        ensure!(size > 0, "O cofre está vazio.");
        ensure!(size <= (LIMIT - HEADER - TAG) as i64, TOO_BIG);
        let mut out = Zeroizing::new(Vec::with_capacity(size as usize));
        let mut stmt =
            tx.prepare("SELECT path,version,updated,sealed FROM secrets ORDER BY path,version")?;
        let mut rows = stmt.query([])?;
        let mut count = 0;
        let mut last = String::new();
        let mut next: i64 = 1;
        while let Some(row) = rows.next()? {
            let path: String = row.get(0)?;
            let version: i64 = row.get(1)?;
            let updated: i64 = row.get(2)?;
            let value = self.decrypt(&path, version, updated, row.get_ref(3)?.as_blob()?)?;
            if path != last {
                count += 1;
                next = 1;
                last.clone_from(&path);
            }
            ensure!(version == next && updated >= 0, DAMAGED);
            next = next.checked_add(1).context(DAMAGED)?;
            ensure!(
                out.len() + 20 + path.len() + value.len() <= size as usize,
                DAMAGED
            );
            out.extend_from_slice(&(path.len() as u16).to_le_bytes());
            out.extend_from_slice(path.as_bytes());
            out.extend_from_slice(&version.to_le_bytes());
            out.extend_from_slice(&updated.to_le_bytes());
            out.extend_from_slice(&(value.len() as u16).to_le_bytes());
            out.extend_from_slice(&value);
        }
        ensure!(out.len() == size as usize, DAMAGED);
        Ok((out, count))
    }

    pub(crate) fn recover(&self, file: &Path, phrase: &str) -> Result<usize> {
        Self::inspect_backup(file, phrase, |payload| self.restore_snapshot(payload))
    }

    pub(super) fn inspect_backup<T>(
        file: &Path,
        phrase: &str,
        inspect: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        ensure!(
            file.is_absolute() && fs::symlink_metadata(file)?.is_file(),
            "Selecione um backup regular, sem links."
        );
        let mut opts = OpenOptions::new();
        opts.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
        }
        let handle = opts.open(file)?;
        let meta = handle.metadata()?;
        ensure!(meta.is_file() && meta.len() <= LIMIT as u64, TOO_BIG);
        let mut bytes = Zeroizing::new(Vec::with_capacity(meta.len() as usize));
        handle.take(LIMIT as u64 + 1).read_to_end(&mut bytes)?;
        ensure!(
            (HEADER + TAG + 1..=LIMIT).contains(&bytes.len()) && bytes.starts_with(MAGIC),
            INVALID
        );
        let (header, body) = bytes.split_at_mut(HEADER);
        let (payload, tag) = body.split_at_mut(body.len() - TAG);
        let key = derive(phrase, &header[8..24])?;
        let cipher = XChaCha20Poly1305::new(key.as_ref().into());
        cipher
            .decrypt_in_place_detached(
                XNonce::from_slice(&header[24..]),
                MAGIC,
                payload,
                (&*tag).into(),
            )
            .map_err(|_| anyhow!(INVALID))?;
        inspect(payload)
    }

    fn restore_snapshot(&self, mut data: &[u8]) -> Result<usize> {
        let mut db = self.conn()?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        ensure!(
            !tx.query_row("SELECT EXISTS(SELECT 1 FROM secrets)", [], |r| r
                .get::<_, bool>(0))?,
            "A recuperação exige um cofre local vazio. As chaves atuais foram preservadas."
        );
        let mut last = "";
        let mut count = 0;
        let mut next: i64 = 1;
        while !data.is_empty() {
            let len = u16_len(&mut data)?;
            let path = std::str::from_utf8(take(&mut data, len)?).context(INVALID)?;
            let version = number(&mut data)?;
            let updated = number(&mut data)?;
            let len = u16_len(&mut data)?;
            let value = take(&mut data, len)?;
            if path != last {
                ensure!(path > last, INVALID);
                last = path;
                next = 1;
                count += 1;
            }
            ensure!(version == next && updated >= 0, INVALID);
            next = next.checked_add(1).context(INVALID)?;
            self.insert(&tx, path, version, updated, value)?;
        }
        ensure!(count > 0, INVALID);
        tx.commit()?;
        Ok(count)
    }
}
