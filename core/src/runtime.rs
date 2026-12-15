//! Only an exact locally approved argv can receive a project's environment.
//! This controls accidental disclosure. It is not a sandbox for untrusted code.
use crate::{dotenv::Values, store::Project};
use anyhow::{bail, ensure, Context, Result};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    env,
    fs::File,
    path::{Path, PathBuf},
    process::Stdio,
    sync::{LazyLock, Mutex},
    time::{Duration, Instant},
};
use tokio::process::{Child, Command};

type Reviews = HashMap<String, (Instant, [u8; 32])>;
static PENDING: LazyLock<Mutex<Reviews>> = LazyLock::new(Default::default);

/// The native prompt and the final authorization share one process. Keep
/// only an expiring digest of the exact object shown before the prompt.
pub fn review_ticket(review: &serde_json::Value, response: Option<&str>) -> Result<String> {
    let digest: [u8; 32] = Sha256::digest(serde_json::to_vec(review)?).into();
    let mut pending = PENDING
        .lock()
        .map_err(|_| anyhow::anyhow!("Revisão indisponível."))?;
    pending.retain(|_, (at, _)| at.elapsed() < Duration::from_secs(300));
    if let Some(id) = response {
        ensure!(
            pending
                .remove(id)
                .is_some_and(|(_, expected)| expected == digest),
            "A revisão venceu ou foi alterada. Confirme novamente."
        );
        return Ok(id.to_owned());
    }
    if pending.len() >= 64 {
        if let Some(oldest) = pending
            .iter()
            .min_by_key(|(_, (at, _))| *at)
            .map(|(key, _)| key.clone())
        {
            pending.remove(&oldest);
        }
    }
    let id = uuid::Uuid::new_v4().to_string();
    pending.insert(id.clone(), (Instant::now(), digest));
    Ok(id)
}

#[derive(Debug, PartialEq, Eq)]
pub struct Target {
    pub executable: String,
    pub digest: String,
    pub directory_id: String,
}

impl Target {
    pub fn demo() -> Self {
        Self {
            executable: "simular".into(),
            digest: "demo".into(),
            directory_id: "demo".into(),
        }
    }
}

pub struct Prepared {
    pub target: Target,
    #[cfg(target_os = "linux")]
    handles: Option<Handles>,
}

#[cfg(target_os = "linux")]
struct Handles {
    binary: File,
    directory: File,
    stamp: std::fs::Metadata,
    elf: bool,
}

pub(crate) fn directory_id(path: &str) -> Result<String> {
    let md = std::fs::metadata(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        // SAFETY: geteuid takes no arguments and cannot fail.
        let uid = unsafe { libc::geteuid() };
        Ok(format!("{uid}:{}:{}", md.dev(), md.ino()))
    }
    #[cfg(not(unix))]
    {
        Ok(format!("{:?}", md.created()?))
    }
}

/// Resolve and hash before approval and again immediately before launch.
/// No command output or environment values participate in the digest.
pub fn prepare(p: &Project, cmd: &[String], demo: bool) -> Result<Prepared> {
    let executable = resolve(p, cmd, demo)?;
    if demo {
        return Ok(Prepared {
            target: Target::demo(),
            #[cfg(target_os = "linux")]
            handles: None,
        });
    }
    let directory_id = directory_id(&p.dir)?;
    let file = File::open(&executable).context("Não consegui verificar o programa escolhido.")?;
    let stamp = file.metadata()?;
    ensure!(stamp.is_file(), "Programa inválido.");
    let mut reader = std::io::BufReader::new(file);
    #[cfg(target_os = "linux")]
    let elf = std::io::BufRead::fill_buf(&mut reader)?.starts_with(b"\x7fELF");
    let mut hash = Sha256::new();
    std::io::copy(&mut reader, &mut hash)?;
    Ok(Prepared {
        target: Target {
            executable,
            digest: format!("{:x}", hash.finalize()),
            directory_id,
        },
        #[cfg(target_os = "linux")]
        handles: Some(Handles {
            binary: reader.into_inner(),
            directory: File::open(&p.dir)?,
            stamp,
            elf,
        }),
    })
}

pub fn directory(raw: &str, demo: bool) -> Result<String> {
    ensure!(
        !raw.is_empty() && !raw.chars().any(char::is_control),
        "Pasta inválida."
    );
    if demo {
        ensure!(
            raw.starts_with("/demo/") && !raw.contains(".."),
            "Na demonstração use /demo/nome."
        );
        return Ok(raw.to_owned());
    }
    let path = Path::new(raw);
    ensure!(
        path.is_absolute() && path.is_dir(),
        "Selecione uma pasta absoluta existente."
    );
    Ok(path
        .canonicalize()
        .context("Não consegui abrir a pasta do projeto.")?
        .to_str()
        .context("A pasta precisa ter nome em UTF-8.")?
        .to_owned())
}

pub fn check_dir(p: &Project) -> Result<()> {
    ensure!(
        directory(&p.dir, false)? == p.dir,
        "A pasta foi movida ou trocada. Revise a autorização."
    );
    Ok(())
}

pub fn validate_command(cmd: &[String]) -> Result<()> {
    ensure!(
        !cmd.is_empty()
            && cmd.len() <= 128
            && !cmd[0].trim().is_empty()
            && cmd
                .iter()
                .all(|arg| arg.len() <= 2048 && !arg.chars().any(char::is_control)),
        "Comando inválido. Informe o programa e seus argumentos separadamente."
    );
    // Arguments are persisted as part of the exact approval. Never accept the
    // common inline environment assignment form.
    ensure!(
        !cmd.iter().any(|arg| arg
            .split_once('=')
            .is_some_and(|(k, _)| crate::dotenv::valid_name(k))),
        "Use vínculos para variáveis, nunca VALOR=segredo nos argumentos."
    );
    Ok(())
}

pub fn resolve(p: &Project, cmd: &[String], demo: bool) -> Result<String> {
    validate_command(cmd)?;
    if demo {
        return Ok("simular".to_owned());
    }
    check_dir(p)?;
    let executable = Path::new(&cmd[0]);
    let candidates: Vec<PathBuf> = if executable.is_absolute() {
        vec![executable.to_path_buf()]
    } else if executable.components().count() > 1 {
        vec![Path::new(&p.dir).join(executable)]
    } else {
        env::split_paths(&env::var_os("PATH").unwrap_or_default())
            .filter(|part| part.is_absolute())
            .map(|part| part.join(executable))
            .collect()
    };
    for candidate in candidates {
        #[cfg(windows)]
        let candidate = if candidate.extension().is_none() {
            candidate.with_extension("exe")
        } else {
            candidate
        };
        #[cfg(windows)]
        if !candidate
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
        {
            continue;
        }
        if !candidate.is_file() {
            continue;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if candidate.metadata()?.permissions().mode() & 0o111 == 0 {
                continue;
            }
        }
        let actual = candidate.canonicalize()?;
        return Ok(actual
            .to_str()
            .context("Executável precisa ter nome em UTF-8.")?
            .to_owned());
    }
    bail!("Executável não encontrado. Use o caminho absoluto de um programa instalado.")
}

#[derive(Clone, Copy)]
pub enum Channel {
    Foreground,
    Quiet,
    Agent,
}

impl Channel {
    pub fn validate(self, p: &Project) -> Result<()> {
        if matches!(self, Self::Agent) {
            for name in p.bindings.keys() {
                let upper = name.to_ascii_uppercase();
                ensure!(
                    !matches!(
                        upper.as_str(),
                        "PATH"
                            | "HOME"
                            | "USERPROFILE"
                            | "APPDATA"
                            | "LOCALAPPDATA"
                            | "SYSTEMROOT"
                            | "VAULTCENTER_HOME"
                            | "DBUS_SESSION_BUS_ADDRESS"
                            | "AWS_PROFILE"
                            | "AWS_CONFIG_FILE"
                            | "AWS_SHARED_CREDENTIALS_FILE"
                            | "BASH_ENV"
                            | "ENV"
                            | "NODE_OPTIONS"
                            | "NODE_PATH"
                            | "PYTHONPATH"
                            | "PYTHONHOME"
                    ) && !upper.starts_with("LD_")
                        && !upper.starts_with("DYLD_"),
                    "O projeto usa uma variável de controle incompatível com tarefas de agentes."
                );
            }
        }
        Ok(())
    }

    pub async fn wait(self, child: &mut Child) -> Result<std::process::ExitStatus> {
        if matches!(self, Self::Agent) {
            return wait_bounded(child, std::time::Duration::from_secs(300)).await;
        }
        child.wait().await.context("Falha ao aguardar o processo.")
    }
}

pub(crate) async fn wait_bounded(
    child: &mut Child,
    timeout: std::time::Duration,
) -> Result<std::process::ExitStatus> {
    match tokio::time::timeout(timeout, child.wait()).await {
        Ok(status) => status.context("Falha ao aguardar a tarefa do agente."),
        Err(_) => {
            #[cfg(unix)]
            if let Some(id) = child.id() {
                // SAFETY: the agent's child is started in its own process
                // group. It has not yet been reaped, so the pid can't recycle.
                unsafe {
                    libc::killpg(id as libc::pid_t, libc::SIGKILL);
                }
            }
            let _ = child.kill().await;
            bail!("A tarefa do agente atingiu o limite de tempo.")
        }
    }
}

pub fn spawn(
    p: &Project,
    cmd: &[String],
    prepared: Prepared,
    values: &Values,
    channel: Channel,
) -> Result<Child> {
    ensure!(
        resolve(p, cmd, false)? == prepared.target.executable
            && directory_id(&p.dir)? == prepared.target.directory_id,
        "O programa ou a pasta mudou. Revise a autorização."
    );
    // Execute an ELF binary by its already hashed descriptor, and enter the
    // opened directory. Scripts require their path for interpreter startup
    // and relative file resolution, so their source tree must be trusted.
    #[cfg(target_os = "linux")]
    let (program, cwd) = {
        use std::os::unix::{fs::MetadataExt, io::AsRawFd};
        let Handles {
            binary: file,
            directory: dir,
            stamp,
            elf,
        } = prepared
            .handles
            .as_ref()
            .context("Simulação não executa comandos.")?;
        let md = dir.metadata()?;
        let current = std::fs::metadata(&p.dir)?;
        ensure!(
            (md.dev(), md.ino()) == (current.dev(), current.ino()),
            "A pasta mudou."
        );
        let path = std::fs::metadata(&prepared.target.executable)?;
        let identity = |m: &std::fs::Metadata| (m.dev(), m.ino(), m.ctime(), m.ctime_nsec());
        ensure!(identity(stamp) == identity(&path), "O programa mudou.");
        let path = if *elf {
            format!("/proc/self/fd/{}", file.as_raw_fd())
        } else {
            prepared.target.executable
        };
        (path, format!("/proc/self/fd/{}", dir.as_raw_fd()))
    };
    #[cfg(not(target_os = "linux"))]
    let (program, cwd) = (prepared.target.executable, &p.dir);
    let mut child = Command::new(program);
    child
        .current_dir(cwd)
        .args(&cmd[1..])
        .env_clear()
        .kill_on_drop(true);
    #[cfg(unix)]
    child.arg0(&cmd[0]);
    if matches!(channel, Channel::Agent) {
        channel.validate(p)?;
        #[cfg(unix)]
        child.process_group(0).env("PATH", "/usr/bin:/bin");
    } else {
        for name in [
            "PATH",
            "HOME",
            "LANG",
            "LC_ALL",
            "TERM",
            "USER",
            "TMPDIR",
            "SystemRoot",
            "USERPROFILE",
            "LOCALAPPDATA",
            "APPDATA",
            "TEMP",
            "TMP",
        ] {
            if let Some(value) = env::var_os(name) {
                child.env(name, value);
            }
        }
    }
    for (name, value) in values {
        child.env(name, value.as_str());
    }
    if !matches!(channel, Channel::Foreground) {
        child
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
    }
    child
        .spawn()
        .map_err(|_| anyhow::anyhow!("Não foi possível iniciar o comando aprovado."))
}
