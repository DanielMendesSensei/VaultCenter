//! Password verification shared by the desktop and the terminal. This verifier
//! authenticates a person to VaultCenter. It is never a vault encryption key.
use anyhow::{anyhow, ensure, Context, Result};
use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2, Params,
};
use rand_core::OsRng;
use std::{
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};
use zeroize::Zeroizing;

const INVALID: &str = "Configuração de senha inválida ou sem privacidade. Verifique desktop.phc.";

pub fn password_file() -> Result<PathBuf> {
    Ok(crate::data_dir()?.join("desktop.phc"))
}

fn validate(meta: &fs::Metadata) -> Result<()> {
    ensure!(meta.is_file() && (1..512).contains(&meta.len()), INVALID);
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        // SAFETY: geteuid has no arguments or failure cases.
        ensure!(
            meta.uid() == unsafe { libc::geteuid() }
                && meta.mode() & 0o077 == 0
                && meta.nlink() == 1,
            INVALID
        );
    }
    Ok(())
}

/// Fail closed for inaccessible files and dangling links. Only a genuinely
/// absent file enables first-use enrollment.
pub fn configured(file: &Path) -> Result<bool> {
    match fs::symlink_metadata(file) {
        Ok(meta) => validate(&meta).map(|_| true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(_) => Err(anyhow!(INVALID)),
    }
}

#[derive(Debug)]
pub struct IncorrectPassword;

impl std::fmt::Display for IncorrectPassword {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Senha incorreta. Aguarde um momento e tente novamente.")
    }
}

impl std::error::Error for IncorrectPassword {}

pub fn authenticate(file: &Path, password: &str, setup: bool) -> Result<()> {
    ensure!(password.len() <= 1024, "Senha longa demais.");
    if setup {
        ensure!(
            password.trim().chars().count() >= 12,
            "Use pelo menos 12 caracteres na senha local."
        );
        ensure!(
            !configured(file)?,
            "Senha já definida. Desbloqueie o VaultCenter."
        );
        let salt = SaltString::generate(&mut OsRng);
        let hash = Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map_err(|_| anyhow!("Não foi possível proteger a senha."))?
            .to_string();
        let mut temp = tempfile::NamedTempFile::new_in(file.parent().context("Pasta inválida.")?)?;
        temp.write_all(hash.as_bytes())?;
        temp.as_file().sync_all()?;
        temp.persist_noclobber(file)
            .map_err(|_| anyhow!("Não foi possível gravar a configuração local."))?;
        return Ok(());
    }
    ensure!(configured(file)?, "Configure sua senha local.");
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let handle = options.open(file).context(INVALID)?;
    validate(&handle.metadata()?)?;
    let mut raw = Zeroizing::new(String::new());
    handle.take(512).read_to_string(&mut raw).context(INVALID)?;
    ensure!(raw.len() < 512, INVALID);
    let hash = PasswordHash::new(&raw).map_err(|_| anyhow!(INVALID))?;
    // Check the PHC before the verifier allocates resources according to it.
    // VaultCenter 0.1 and 0.2 both use the Argon2id v19 default cost profile.
    let params = Params::try_from(&hash).map_err(|_| anyhow!(INVALID))?;
    ensure!(
        hash.algorithm.as_str() == "argon2id"
            && hash.version == Some(19)
            && params.m_cost() == Params::DEFAULT_M_COST
            && params.t_cost() == Params::DEFAULT_T_COST
            && params.p_cost() == Params::DEFAULT_P_COST
            && params.output_len() == Some(Params::DEFAULT_OUTPUT_LEN),
        INVALID
    );
    Argon2::default()
        .verify_password(password.as_bytes(), &hash)
        .map_err(|_| IncorrectPassword.into())
}

pub fn validate_passphrase(phrase: &str, password: &str, backup: bool) -> Result<()> {
    ensure!(
        phrase.trim().chars().count() >= 16 && phrase.len() <= 1024,
        "Use uma frase de recuperação de pelo menos 16 caracteres e até 1024 bytes."
    );
    ensure!(
        !backup || phrase.trim() != password.trim(),
        "Escolha uma frase de recuperação diferente da senha do VaultCenter."
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_and_recovery_are_independent() {
        let f = tempfile::tempdir().unwrap();
        let file = f.path().join("desktop.phc");
        let password = "synthetic example password";
        assert!(!configured(&file).unwrap());
        assert!(authenticate(&file, "too short", true).is_err());
        authenticate(&file, password, true).unwrap();
        assert!(configured(&file).unwrap());
        assert!(authenticate(&file, "different password", true).is_err());
        authenticate(&file, password, false).unwrap();
        assert!(authenticate(&file, "wrong", false).is_err());
        assert!(validate_passphrase(password, password, true).is_err());
        assert!(validate_passphrase("a separate backup phrase", password, true).is_ok());
        assert!(validate_passphrase("too short", password, false).is_err());
        let original = fs::read_to_string(&file).unwrap();
        let expensive = original.replace("m=19456", "m=99999999");
        assert_ne!(original, expensive);
        fs::write(&file, expensive).unwrap();
        assert_eq!(
            authenticate(&file, password, false)
                .unwrap_err()
                .to_string(),
            INVALID
        );
    }

    #[cfg(unix)]
    #[test]
    fn refuses_broad_permissions_and_links_even_on_first_use() {
        use std::os::unix::fs::{symlink, PermissionsExt};
        let f = tempfile::tempdir().unwrap();
        let path = f.path().join("desktop.phc");
        let alias = f.path().join("alias");
        symlink(&path, &alias).unwrap();
        assert!(configured(&alias).is_err());
        fs::write(&path, b"synthetic").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(configured(&path).is_err());
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        assert!(configured(&alias).is_err());
        fs::hard_link(&path, f.path().join("second")).unwrap();
        assert!(configured(&path).is_err());
    }
}
