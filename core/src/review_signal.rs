//! An untrusted wake-up hint, never a capability or a second approval path.
//! Only a request ID is exchanged. The desktop resolves it against its own
//! current, local inbox before focusing. A new hint supersedes an older one.
use crate::store;
use anyhow::{ensure, Context, Result};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::Path,
    process::{Command, Stdio},
    time::Duration,
};
use uuid::Uuid;

const SIGNAL: &str = "review.pending";
const INVALID: &str = "Pedido de revisão inválido.";
const NO_APP: &str = "Abra o VaultCenter neste computador para revisar o pedido.";

fn valid(id: &str) -> bool {
    Uuid::parse_str(id).is_ok_and(|v| {
        v.get_version_num() == 4 && v.get_variant() == uuid::Variant::RFC4122 && v.to_string() == id
    })
}

fn lock(dir: &Path) -> Result<File> {
    let path = dir.join("desktop.lease");
    let mut options = OpenOptions::new();
    options.create(true).read(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let file = options.open(&path)?;
    store::check_file(&file.metadata()?)?;
    store::check_file(&fs::symlink_metadata(&path)?)?;
    Ok(file)
}

/// Keep this handle for the lifetime of the desktop that receives hints.
/// Secondary desktop windows do not consume each other's signals.
pub fn listen() -> Result<File> {
    let file = lock(&store::data_dir()?)?;
    file.try_lock()?;
    Ok(file)
}

fn publish(dir: &Path, id: &str) -> Result<()> {
    ensure!(valid(id), INVALID);
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(id.as_bytes())?;
    tmp.persist(dir.join(SIGNAL))?;
    Ok(())
}

fn launch(dir: &Path) -> Result<()> {
    // Never resolve binaries through PATH, the calling repository or MCP data.
    let exe = std::env::current_exe()?.canonicalize()?;
    let bin = exe.parent().context(NO_APP)?;
    let desktop = bin.join(format!(
        "vaultcenter-desktop{}",
        std::env::consts::EXE_SUFFIX
    ));
    let meta = fs::symlink_metadata(&desktop).context(NO_APP)?;
    ensure!(meta.is_file(), NO_APP);
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let uid = fs::metadata(&exe)?.uid();
        // The executable and its folder must be as trusted as this installation.
        for m in [fs::metadata(bin)?, meta] {
            ensure!(
                (m.uid() == uid || m.uid() == 0) && m.mode() & 0o022 == 0,
                NO_APP
            );
        }
    }
    // Short-lived MCP clients may close their process group as soon as the
    // tool returns. Prefer the user's service manager for a GUI application.
    #[cfg(target_os = "linux")]
    if std::env::var_os("VAULTCENTER_HOME").is_none()
        && std::env::var_os("XDG_RUNTIME_DIR").is_some()
        && Path::new("/usr/bin/systemd-run").is_file()
    {
        let mut service = Command::new("/usr/bin/systemd-run");
        session_environment(&mut service, dir);
        if service
            .args([
                "--user",
                "--collect",
                "--quiet",
                "--property=StandardOutput=null",
                "--property=StandardError=null",
            ])
            .arg(format!("--working-directory={}", dir.display()))
            .arg(format!("--setenv=VAULTCENTER_HOME={}", dir.display()))
            .arg("--")
            .arg(&desktop)
            .status()
            .is_ok_and(|s| s.success())
        {
            return startup(dir);
        }
    }
    let mut command = Command::new(desktop);
    session_environment(&mut command, dir);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = command.spawn().context(NO_APP)?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    startup(dir)
}

fn startup(dir: &Path) -> Result<()> {
    for _ in 0..40 {
        std::thread::sleep(Duration::from_millis(100));
        if !dir.join(SIGNAL).try_exists()? {
            return Ok(());
        }
    }
    anyhow::bail!(NO_APP)
}

fn session_environment(command: &mut Command, dir: &Path) {
    command
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // Only pass session paths required by the native UI, not the client's
    // environment or dynamic loader flags.
    command.env_clear();
    for name in [
        "HOME",
        "USER",
        "LANG",
        "LC_ALL",
        "LC_CTYPE",
        "DISPLAY",
        "WAYLAND_DISPLAY",
        "XDG_RUNTIME_DIR",
        "DBUS_SESSION_BUS_ADDRESS",
        "XAUTHORITY",
        "XDG_CURRENT_DESKTOP",
        "XDG_DATA_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_DIRS",
        "XDG_SESSION_TYPE",
        "VAULTCENTER_HOME",
        "APPDATA",
        "LOCALAPPDATA",
        "USERPROFILE",
        "SystemRoot",
        "TEMP",
        "TMP",
        "TMPDIR",
    ] {
        if let Some(value) = std::env::var_os(name) {
            command.env(name, value);
        }
    }
    #[cfg(unix)]
    command.env("PATH", "/usr/bin:/bin");
}

/// Called only after the MCP session resolved a pending request in its scope.
pub fn notify(id: &str) -> Result<()> {
    ensure!(valid(id), INVALID);
    let dir = store::data_dir()?;
    let lease = lock(&dir)?;
    let needs_launch = match lease.try_lock() {
        Ok(()) => true,
        Err(std::fs::TryLockError::WouldBlock) => false,
        Err(std::fs::TryLockError::Error(e)) => return Err(e.into()),
    };
    publish(&dir, id)?;
    if needs_launch {
        drop(lease);
        launch(&dir)?;
    }
    Ok(())
}

fn take(dir: &Path) -> Result<Option<String>> {
    let signal = dir.join(SIGNAL);
    // A directory must never be moved into a recursively cleaned tempdir.
    match fs::symlink_metadata(&signal) {
        Ok(md) => store::check_file(&md)?,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err.into()),
    }
    let tmp = tempfile::tempdir_in(dir)?;
    let path = tmp.path().join("wake");
    fs::rename(&signal, &path)?;
    let md = fs::symlink_metadata(&path)?;
    store::check_file(&md)?;
    ensure!(
        md.len() == 36 && md.modified()?.elapsed()? < Duration::from_secs(60),
        INVALID
    );
    let mut id = String::new();
    File::open(path)?.take(37).read_to_string(&mut id)?;
    ensure!(valid(&id), INVALID);
    Ok(Some(id))
}

pub fn receive() -> Result<Option<String>> {
    take(&store::data_dir()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn last_hint_is_private_single_use_and_not_a_command() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let p = dir.path();
        assert!(take(p)?.is_none());
        for id in [
            "../project",
            "javascript:alert(1)",
            "00000000-0000-0000-0000-000000000000",
        ] {
            assert!(publish(p, id).is_err());
        }
        publish(p, &Uuid::new_v4().to_string())?;
        let id = Uuid::new_v4().to_string();
        publish(p, &id)?;
        assert_eq!(take(p)?.as_deref(), Some(id.as_str()));
        assert!(take(p)?.is_none());
        let first = lock(p)?;
        first.try_lock()?;
        assert!(matches!(
            lock(p)?.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        Ok(())
    }
    #[test]
    fn never_consume_a_directory() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let signal = dir.path().join(SIGNAL);
        fs::create_dir(&signal)?;
        fs::write(signal.join("data"), b"preserved")?;
        assert!(take(dir.path()).is_err());
        assert_eq!(fs::read(signal.join("data"))?, b"preserved");
        Ok(())
    }
    #[cfg(unix)]
    #[test]
    fn never_follow_links() -> Result<()> {
        use std::os::unix::fs::symlink;
        let dir = tempfile::tempdir()?;
        let path = dir.path();
        let source = path.join("unrelated");
        fs::write(&source, b"unchanged")?;
        symlink(&source, path.join(SIGNAL))?;
        assert!(take(path).is_err());
        symlink(&source, path.join("desktop.lease"))?;
        assert!(lock(path).is_err());
        assert_eq!(fs::read(source)?, b"unchanged");
        Ok(())
    }
}
