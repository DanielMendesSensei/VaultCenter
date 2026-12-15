use super::*;
use crate::local::Key;
use std::os::unix::fs::{symlink, PermissionsExt};
use tempfile::TempDir;

const DEST: &str = "s3://example-archive-01/portable/VaultCenter.vcbackup";
const OTHER: &str = "s3://example-archive-02/portable/VaultCenter.vcbackup";
const A: &str = "/local/example/a";
const B: &str = "/local/example/b";
const FIRST: &str = "synthetic-first-value";
const SECOND: &str = "synthetic-rotated-value";
const PHRASE: &str = "synthetic portable test phrase";

struct TestKeys(Key);
impl KeyStore for TestKeys {
    fn load(&self, _: &str, _: bool) -> Result<Key> {
        Ok(self.0.clone())
    }
}

fn home() -> Result<TempDir> {
    let root = tempfile::tempdir()?;
    fs::set_permissions(root.path(), fs::Permissions::from_mode(0o700))?;
    Ok(root)
}

#[test]
fn updates_and_history_round_trip_in_an_independent_vault() -> Result<()> {
    let source = home()?;
    let dir = source.path();
    let keys = TestKeys(Zeroizing::new(random()?));
    let vault = Vault::with_store(dir, &keys)?;
    vault.put(A, FIRST, 0)?;
    let initial = dir.join("original.vcbackup");
    vault.backup(&initial, PHRASE)?;
    assert_eq!(enroll(dir, DEST, &initial, PHRASE, &keys)?, 1);
    let grant = dir.join(GRANT);
    let sealed = fs::read(&grant)?;
    assert_eq!(sealed.len(), SEALED);
    assert_eq!(grant.metadata()?.permissions().mode() & 0o777, 0o600);
    assert!(enroll(dir, OTHER, &initial, PHRASE, &keys).is_err());
    assert_eq!(fs::read(&grant)?, sealed);

    vault.put(A, SECOND, 1)?;
    vault.put(B, FIRST, 0)?;
    let first = dir.join("sync1.vcbackup");
    let second = dir.join("sync2.vcbackup");
    assert_eq!(export_with(dir, DEST, &first, &keys)?, 2);
    assert_eq!(export_with(dir, DEST, &second, &keys)?, 2);
    assert_eq!(first.metadata()?.permissions().mode() & 0o777, 0o600);
    let original = fs::read(initial)?;
    let one = fs::read(&first)?;
    let two = fs::read(&second)?;
    assert_eq!(&one[..8], b"VCBACK01");
    assert_ne!(&one[8..24], &original[8..24]);
    assert_eq!(&one[8..24], &two[8..24]);
    assert_ne!(&one[24..48], &two[24..48]);
    assert!(export_with(dir, DEST, &first, &keys).is_err());
    assert_eq!(fs::read(&first)?, one);
    for marker in [A, FIRST, SECOND, PHRASE] {
        for file in [&sealed, &one, &two] {
            assert!(!file.windows(marker.len()).any(|v| v == marker.as_bytes()));
        }
    }
    let dest = home()?;
    let restored = Vault::for_test(dest.path())?;
    assert!(restored.recover(&first, "wrong test passphrase").is_err());
    assert!(restored.list(None)?.is_empty());
    assert_eq!(restored.recover(&first, PHRASE)?, 2);
    assert_eq!(restored.read(A, Some(1))?.as_str(), FIRST);
    assert_eq!(restored.read(A, None)?.as_str(), SECOND);
    assert_eq!(restored.read(B, None)?.as_str(), FIRST);
    assert_eq!(restored.list(Some(A))?, vault.list(Some(A))?);
    Ok(())
}

#[test]
fn invalid_or_stale_reference_never_grants_access() -> Result<()> {
    let home = home()?;
    let dir = home.path();
    let keys = TestKeys(Zeroizing::new(random()?));
    assert!(existing_vault(dir, &keys).is_err());
    assert!(!dir.join(DB).exists());
    let vault = Vault::with_store(dir, &keys)?;
    vault.put(A, FIRST, 0)?;
    let initial = dir.join("initial");
    vault.backup(&initial, PHRASE)?;
    let link = dir.join("link");
    symlink(&initial, &link)?;
    assert!(enroll(dir, DEST, &link, PHRASE, &keys).is_err());
    assert!(enroll(dir, DEST, &initial, "wrong example phrase", &keys).is_err());
    let mut bytes = fs::read(&initial)?;
    *bytes.last_mut().unwrap() ^= 1;
    fs::write(&initial, &bytes)?;
    assert!(enroll(dir, DEST, &initial, PHRASE, &keys).is_err());
    *bytes.last_mut().unwrap() ^= 1;
    fs::write(&initial, &bytes)?;
    vault.put(A, SECOND, 1)?;
    assert!(enroll(dir, DEST, &initial, PHRASE, &keys).is_err());
    assert!(!dir.join(GRANT).exists());
    Ok(())
}

#[test]
fn grants_are_private_authenticated_bound_and_revocable() -> Result<()> {
    let source = home()?;
    let dir = source.path();
    let keys = TestKeys(Zeroizing::new(random()?));
    let vault = Vault::with_store(dir, &keys)?;
    vault.put(A, FIRST, 0)?;
    let initial = dir.join("initial");
    vault.backup(&initial, PHRASE)?;
    enroll(dir, DEST, &initial, PHRASE, &keys)?;
    let output = dir.join("sync.vcbackup");
    assert!(export_with(dir, OTHER, &output, &keys).is_err());
    let grant = dir.join(GRANT);
    let original = fs::read(&grant)?;
    let other = home()?;
    // Give both DBs the same simulated OS key to isolate the identity binding.
    let different = Vault::with_store(other.path(), &keys)?;
    different.put(A, SECOND, 0)?;
    fs::copy(&grant, other.path().join(GRANT))?;
    assert!(export_with(other.path(), DEST, &output, &keys).is_err());
    let mut tampered = original.clone();
    tampered[30] ^= 1;
    fs::write(&grant, tampered)?;
    assert!(export_with(dir, DEST, &output, &keys).is_err());
    fs::write(&grant, &original)?;
    let moved = dir.join("moved");
    fs::rename(&grant, &moved)?;
    symlink(&moved, &grant)?;
    assert!(export_with(dir, DEST, &output, &keys).is_err());
    fs::remove_file(&grant)?;
    fs::rename(&moved, &grant)?;
    fs::set_permissions(&grant, fs::Permissions::from_mode(0o644))?;
    assert!(export_with(dir, DEST, &output, &keys).is_err());
    fs::set_permissions(&grant, fs::Permissions::from_mode(0o600))?;
    let unsafe_dir = home()?;
    fs::set_permissions(unsafe_dir.path(), fs::Permissions::from_mode(0o755))?;
    assert!(export_with(dir, DEST, &unsafe_dir.path().join("bad"), &keys).is_err());
    assert!(!output.exists());
    Approval {
        dir: dir.to_owned(),
        password: "local test password",
    }
    .revoke()?;
    assert!(!grant.exists());
    assert!(export_with(dir, DEST, &output, &keys).is_err());
    assert!(initial.exists() && !output.exists());
    Ok(())
}

#[test]
fn rejects_ambiguous_destinations_before_review() {
    assert!(validate_destination(DEST).is_ok());
    for candidate in [
        "s3://bucket/../portable/VaultCenter.vcbackup",
        "s3://bucket/portable/OTHER.vcbackup",
        "s3://-bad/portable/VaultCenter.vcbackup",
        "s3://bad\nterminal/portable/VaultCenter.vcbackup",
        "s3://me@bucket/portable/VaultCenter.vcbackup",
        "https://example.invalid/portable/VaultCenter.vcbackup",
    ] {
        assert!(validate_destination(candidate).is_err());
    }
}
