//! Client without a reliable working directory. Never inherit the project
//! from a previous conversation or accept a selector in a tool argument.
use crate::mcp::{BoundProject, Report, Request};
use anyhow::{ensure, Result};
use serde_json::Value;
use std::{collections::VecDeque, path::Path};
use vaultcenter_core::project_map::MappedProject;

const RECEIPTS: usize = 50;

pub struct Chooser<'a> {
    path: &'a Path,
    issued: VecDeque<(String, MappedProject)>,
}

impl<'a> Chooser<'a> {
    pub fn new(path: &'a Path) -> Result<Self> {
        ensure!(cfg!(target_os = "linux"), "O seletor requer Linux.");
        MappedProject::validate_map(path)?;
        Ok(Self {
            path,
            issued: VecDeque::new(),
        })
    }
}

impl BoundProject for Chooser<'_> {
    fn local_inbox(&self) -> bool {
        true
    }

    fn registered(&self) -> bool {
        false
    }
    fn check(&mut self) -> Option<Report> {
        None
    }
    fn run(&mut self) -> Option<bool> {
        None
    }
    fn request(&mut self, _name: &str) -> bool {
        false
    }
    fn request_prefix(&self) -> Option<&str> {
        Some("/local/")
    }

    fn propose_or_check(&mut self, request: Request<'_>) -> Option<Value> {
        match request {
            Request::Propose {
                kind,
                name,
                reference,
            } => {
                let project = MappedProject::choose(self.path, pick).ok()?;
                let receipt = project.propose(kind, name, reference).ok()?;
                let id = receipt["id"].as_str()?;
                self.issued.retain(|(existing, _)| existing != id);
                if self.issued.len() == RECEIPTS {
                    self.issued.pop_front();
                }
                self.issued.push_back((id.into(), project));
                Some(receipt)
            }
            Request::Status(id) => {
                let (_, project) = self.issued.iter().find(|(issued, _)| issued == id)?;
                project.status(id).ok()
            }
        }
    }
}

#[cfg(target_os = "linux")]
fn pick(rows: &[(&str, &str)]) -> Option<String> {
    use std::{
        env,
        io::Write,
        process::{Command, Stdio},
    };
    if !["DISPLAY", "WAYLAND_DISPLAY"]
        .iter()
        .any(|key| env::var_os(key).is_some_and(|v| !v.is_empty()))
    {
        return None;
    }
    let mut cmd = Command::new("/usr/bin/zenity");
    cmd.env_clear()
        .env("PATH", "/usr/bin:/bin")
        .current_dir("/");
    for key in [
        "HOME",
        "LANG",
        "LC_ALL",
        "DISPLAY",
        "WAYLAND_DISPLAY",
        "XAUTHORITY",
        "XDG_RUNTIME_DIR",
        "DBUS_SESSION_BUS_ADDRESS",
        "XDG_CURRENT_DESKTOP",
        "XDG_SESSION_TYPE",
    ] {
        if let Some(v) = env::var_os(key) {
            cmd.env(key, v);
        }
    }
    // Only static arguments. Map contents go to Zenity through a dedicated
    // private pipe, never through argv or the MCP streams. No agent text.
    let mut child = cmd.args([
        "--list", "--title=VaultCenter", "--width=780", "--height=480", "--timeout=45",
        "--text=Escolha o projeto local (dev) para este pedido da IA. A aprovação será feita no VaultCenter.",
        "--column=Projeto", "--column=Pasta", "--print-column=1",
        "--ok-label=Escolher", "--cancel-label=Cancelar",
    ]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let sent = child.stdin.take().is_some_and(|mut input| {
        rows.iter()
            .all(|(project, dir)| writeln!(input, "{project}\n{dir}").is_ok())
    });
    let out = child.wait_with_output().ok()?;
    if !sent || !out.status.success() {
        return None;
    }
    let line = std::str::from_utf8(&out.stdout).ok()?.strip_suffix('\n')?;
    rows.iter()
        .find(|(project, _)| *project == line)
        .map(|(project, _)| (*project).to_owned())
}

#[cfg(not(target_os = "linux"))]
fn pick(_rows: &[(&str, &str)]) -> Option<String> {
    None
}
