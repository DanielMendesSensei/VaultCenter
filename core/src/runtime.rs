//! Only an exact locally approved argv can receive a project's environment.
//! This controls accidental disclosure. It is not a sandbox for untrusted code.
use crate::{dotenv::Values, store::Project};
use anyhow::{bail, ensure, Context, Result};
use std::{
    env,
    path::{Path, PathBuf},
    process::Stdio,
};
use tokio::process::{Child, Command};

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

pub fn spawn(
    p: &Project,
    cmd: &[String],
    executable: &str,
    values: &Values,
    quiet: bool,
) -> Result<Child> {
    ensure!(
        resolve(p, cmd, false)? == executable,
        "O executável mudou desde a aprovação. Revise a autorização."
    );
    let mut child = Command::new(executable);
    child
        .current_dir(&p.dir)
        .args(&cmd[1..])
        .env_clear()
        .kill_on_drop(true);
    #[cfg(unix)]
    child.arg0(&cmd[0]);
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
    for (name, value) in values {
        child.env(name, value.as_str());
    }
    if quiet {
        child
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
    }
    child
        .spawn()
        .map_err(|_| anyhow::anyhow!("Não foi possível iniciar o comando aprovado."))
}
