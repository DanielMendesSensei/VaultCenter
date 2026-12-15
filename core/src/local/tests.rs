use super::*;
use crate::{ensure_local, proposed_workspace, store::Store};
use serde_json::json;
use std::{collections::BTreeMap, fs};
use tempfile::TempDir;

#[derive(Default)]
struct Memory(Mutex<BTreeMap<String, Key>>);
impl Vault {
    pub(crate) fn for_test(dir: &Path) -> Result<Self> {
        Self::with_store(dir, &Memory::default())
    }
}
impl KeyStore for Memory {
    fn load(&self, id: &str, create: bool) -> Result<Key> {
        let mut keys = self.0.lock().unwrap();
        if create {
            assert!(!keys.contains_key(id));
            keys.insert(id.into(), Zeroizing::new(random()?));
        }
        keys.get(id).cloned().context(MISSING)
    }
}
fn home() -> Result<TempDir> {
    let dir = tempfile::tempdir()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700))?;
    }
    Ok(dir)
}
const A: &str = "/local/shared/a";
const B: &str = "/local/shared/b";
const FIRST: &str = "synthetic-marker-a-89";
const SECOND: &str = "synthetic-marker-b-47";
const PHRASE: &str = "only in a test fixture 42";

#[test]
fn local_first_preserves_legacy_aws_alias_and_schema() -> Result<()> {
    let dir = home()?;
    let mut store = Store::open(dir.path())?;
    let legacy = json!({"workspace":"local","demo":false,"profile":"sample","account":"111122223333","region":"us-east-1","prefix":"/shared/"});
    let aws = proposed_workspace(&legacy)?;
    assert_eq!(serde_json::to_value(&aws)?, legacy);
    store.add(&aws)?;
    let rows = ensure_local(&mut store)?;
    assert!(rows[0].local && !rows[1].local);
    assert_eq!(rows[0].workspace, "local-2");
    assert_eq!(store.workspace("local")?, aws);
    assert_eq!(rows, ensure_local(&mut store)?);
    Ok(())
}

#[test]
fn new_workspace_is_offline_and_catalog_has_no_values() -> Result<()> {
    let dir = home()?;
    let mut store = Store::open(dir.path())?;
    let rows = ensure_local(&mut store)?;
    assert_eq!(rows.len(), 1);
    assert!(rows[0].local && rows[0].account.is_empty() && rows[0].profile.is_empty());
    assert!(!dir.path().join(DB).exists());
    Ok(())
}

#[test]
fn local_versions_reopen_without_plaintext_or_a_fallback() -> Result<()> {
    let dir = home()?;
    let keys = Memory::default();
    let vault = Vault::with_store(dir.path(), &keys)?;
    assert!(vault.put("/cloud/key", FIRST, 0).is_err());
    assert_eq!(vault.put(A, FIRST, 0)?, 1);
    assert!(vault.put(A, SECOND, 0).is_err());
    assert_eq!(vault.put(A, SECOND, 1)?, 2);
    assert_eq!(vault.list(None)?.len(), 1);
    assert_eq!(vault.list(Some(A))?[0].version, 2);
    drop(vault);
    let bytes = fs::read(dir.path().join(DB))?;
    for marker in [FIRST, SECOND] {
        assert!(!bytes.windows(marker.len()).any(|v| v == marker.as_bytes()));
    }
    let other = Memory::default();
    assert!(Vault::with_store(dir.path(), &other).is_err());
    assert!(other.0.lock().unwrap().is_empty());
    let vault = Vault::with_store(dir.path(), &keys)?;
    assert_eq!(vault.read(A, Some(1))?.as_str(), FIRST);
    assert_eq!(vault.read(A, None)?.as_str(), SECOND);
    assert!(vault.read(A, Some(3)).is_err());
    drop(vault);
    for key in keys.0.lock().unwrap().values_mut() {
        key[0] ^= 1;
    }
    assert!(Vault::with_store(dir.path(), &keys).is_err());
    Ok(())
}

#[test]
fn row_authentication_rejects_swaps_and_changed_metadata() -> Result<()> {
    let dir = home()?;
    let vault = Vault::with_store(dir.path(), &Memory::default())?;
    vault.put(A, FIRST, 0)?;
    vault.put(B, SECOND, 0)?;
    vault.conn()?.execute(
        "UPDATE secrets SET sealed=(SELECT sealed FROM secrets WHERE path=?1) WHERE path=?2",
        [A, B],
    )?;
    assert!(vault.read(B, None).is_err());
    vault
        .conn()?
        .execute("UPDATE secrets SET updated=updated+1 WHERE path=?1", [A])?;
    assert!(vault.read(A, None).is_err());
    assert!(vault.put(A, SECOND, 1).is_err());
    Ok(())
}

#[test]
fn local_import_is_all_or_nothing_even_on_a_late_conflict() -> Result<()> {
    let dir = home()?;
    let vault = Vault::with_store(dir.path(), &Memory::default())?;
    vault.put(B, SECOND, 0)?;
    let mut incoming = Values::from([
        (A.into(), Zeroizing::new(FIRST.into())),
        (B.into(), Zeroizing::new(FIRST.into())),
    ]);
    assert!(vault.import(&incoming, &Default::default()).is_err());
    assert!(vault.read(A, None).is_err());
    incoming.insert(B.into(), Zeroizing::new(SECOND.into()));
    assert_eq!(vault.import(&incoming, &Default::default())?, 1);
    assert_eq!(vault.import(&incoming, &Default::default())?, 0);
    Ok(())
}

#[test]
fn backup_is_authenticated_and_portable_to_a_different_keyring() -> Result<()> {
    let a = home()?;
    let b = home()?;
    let src = Vault::with_store(a.path(), &Memory::default())?;
    let dst = Vault::with_store(b.path(), &Memory::default())?;
    assert_ne!(src.id, dst.id);
    let file = a.path().join("vault.vcbackup");
    assert!(src.backup(&file, "short").is_err());
    src.put(A, FIRST, 0)?;
    src.put(A, SECOND, 1)?;
    src.put(B, FIRST, 0)?;
    assert_eq!(src.backup(&file, PHRASE)?, 2);
    assert!(src.backup(&file, PHRASE).is_err());
    let mut bytes = fs::read(&file)?;
    for marker in [A, FIRST, SECOND, PHRASE] {
        assert!(!bytes.windows(marker.len()).any(|v| v == marker.as_bytes()));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::{symlink, PermissionsExt};
        assert_eq!(fs::metadata(&file)?.permissions().mode() & 0o777, 0o600);
        let link = b.path().join("link");
        symlink(&file, &link)?;
        assert!(dst.recover(&link, PHRASE).is_err());
    }
    assert!(dst.recover(&file, "different example phrase").is_err());
    let broken = b.path().join("broken.vcbackup");
    *bytes.last_mut().unwrap() ^= 1;
    fs::write(&broken, &bytes)?;
    assert!(dst.recover(&broken, PHRASE).is_err());
    assert!(dst.list(None)?.is_empty());
    assert_eq!(dst.recover(&file, PHRASE)?, 2);
    assert_eq!(dst.read(A, Some(1))?.as_str(), FIRST);
    assert_eq!(dst.read(A, None)?.as_str(), SECOND);
    assert_eq!(dst.list(Some(A))?, src.list(Some(A))?);
    assert!(dst.recover(&file, PHRASE).is_err());
    assert_eq!(dst.list(None)?.len(), 2);
    Ok(())
}
