mod manifest;
mod mcp;
mod options;

use anyhow::{bail, ensure, Context, Result};
use clap::{error::ErrorKind, Parser};
use manifest::{parse_bindings, Bindings};
use options::{Action, Cli, Manifest};
use serde_json::{json, Value};
use std::{
    env, fs,
    io::{self, IsTerminal, Read, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};
use tokio::runtime::Runtime;
use vaultcenter_core::dispatch;
use zeroize::Zeroizing;

fn main() -> ExitCode {
    let args = match Cli::try_parse() {
        Ok(args) => args,
        Err(e)
            if matches!(
                e.kind(),
                ErrorKind::DisplayHelp
                    | ErrorKind::DisplayVersion
                    | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
            ) =>
        {
            e.exit()
        }
        Err(_) => {
            // Clap can echo an unexpected positional argument, including a
            // secret mistakenly pasted after "save". Do not print it.
            eprintln!("Argumentos inválidos. Consulte vaultcenter --help ou vaultcenter <comando> --help. Nunca passe valores nos argumentos.");
            return ExitCode::from(2);
        }
    };
    let protocol = matches!(args.action, Action::Mcp { .. });
    match run(args) {
        Ok(code) => ExitCode::from(code),
        Err(err) => {
            if protocol {
                eprintln!(
                    "VaultCenter MCP indisponível. Confira projeto, ambiente e sessão local."
                );
            } else {
                eprintln!("VaultCenter: {err}");
            }
            ExitCode::FAILURE
        }
    }
}

struct Scope {
    workspace: Option<String>,
    project: Option<String>,
    env: String,
}

impl Scope {
    fn workspace(&self) -> Result<&str> {
        self.workspace
            .as_deref()
            .context("Informe o espaço com -w.")
    }
    fn project(&self) -> Result<&str> {
        self.project.as_deref().context("Informe o projeto com -p.")
    }
    fn project_dir(&self) -> Result<PathBuf> {
        if self.workspace()? == "demo" {
            Ok(PathBuf::from(format!("/demo/{}", self.project()?)))
        } else {
            Ok(env::current_dir()?.canonicalize()?)
        }
    }
    fn payload(&self) -> Result<Value> {
        Ok(json!({"workspace":self.workspace()?,"project":self.project()?,"env":self.env}))
    }
    async fn rows(&self) -> Result<Vec<Value>> {
        let result = dispatch("projects", json!({"workspace":self.workspace()?})).await?;
        Ok(serde_json::from_value(result)?)
    }
    async fn row(&self) -> Result<Option<Value>> {
        let project = self.project()?;
        Ok(self
            .rows()
            .await?
            .into_iter()
            .find(|p| p["project"] == project && p["env"] == self.env))
    }
    async fn registered(&self) -> Result<Value> {
        self.row()
            .await?
            .context("Projeto ou ambiente não cadastrado. Use init na pasta do projeto.")
    }
    async fn bind(&self, dir: &Path, bindings: Bindings) -> Result<Value> {
        let mut data = self.payload()?;
        data["dir"] = json!(dir);
        data["bindings"] = json!(bindings);
        dispatch("bind", data).await
    }
}

fn run(args: Cli) -> Result<u8> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    let scope = Scope {
        workspace: args.workspace,
        project: args.project,
        env: args.env,
    };
    if let Action::Mcp { command } = args.action {
        // Fail closed on missing/unknown scope, before reading any client data.
        rt.block_on(scope.registered())?;
        let bound = Session { rt, scope, command };
        mcp::serve(
            io::stdin().lock(),
            io::stdout().lock(),
            !bound.command.is_empty(),
            bound,
        )?;
        return Ok(0);
    }
    let status = matches!(args.action, Action::Doctor);
    let foreground = matches!(args.action, Action::Run(_));
    let result = rt.block_on(execute(&scope, args.action))?;
    if foreground {
        return Ok(result["code"]
            .as_i64()
            .and_then(|c| u8::try_from(c).ok())
            .unwrap_or(1));
    }
    let mut stdout = io::stdout().lock();
    if args.json {
        serde_json::to_writer(&mut stdout, &result)?;
    } else {
        serde_json::to_writer_pretty(&mut stdout, &result)?;
    }
    writeln!(stdout)?;
    Ok(if status && result["ok"] != true { 2 } else { 0 })
}

fn absolute(path: &Path) -> Result<PathBuf> {
    // Keep the file's final component intact. The core rejects symlinks.
    Ok(env::current_dir()?.join(path))
}

fn scan() -> Result<Value> {
    let mut files = Vec::new();
    for item in fs::read_dir(env::current_dir()?)? {
        let item = item?;
        if !item.file_type()?.is_file() {
            continue;
        }
        let Some(name) = item.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if name == ".env" || name.starts_with(".env.") || name.ends_with(".env") {
            files.push(name);
        }
    }
    files.sort();
    Ok(json!(files))
}

fn read_value(stdin: bool) -> Result<Zeroizing<String>> {
    let mut value = Zeroizing::new(String::new());
    if stdin {
        ensure!(
            !io::stdin().is_terminal(),
            "Para digitar sem eco, remova --stdin."
        );
        io::stdin()
            .lock()
            .take(4099)
            .read_to_string(&mut value)
            .context("Entrada inválida.")?;
        if value.ends_with('\n') {
            value.pop();
            if value.ends_with('\r') {
                value.pop();
            }
        }
    } else {
        *value = rpassword::prompt_password("Novo valor (oculto): ")
            .context("Não foi possível ler do terminal.")?;
    }
    ensure!(
        !value.is_empty() && value.len() <= 4096,
        "O valor deve ter de 1 a 4096 bytes."
    );
    Ok(value)
}

fn authorize_interactively(scope: &Scope, row: &Value, command: &[String]) -> Result<()> {
    ensure!(
        io::stdin().is_terminal() && io::stderr().is_terminal(),
        "A aprovação exige um terminal interativo ou o aplicativo."
    );
    eprintln!("Revise o programa e seus scripts. Eles terão acesso às variáveis, inclusive nos processos filhos.");
    let mut details = scope.payload()?;
    details["dir"] = row["dir"].clone();
    details["bindings"] = row["bindings"].clone();
    details["command"] = json!(command);
    eprintln!("{}", serde_json::to_string_pretty(&details)?);
    eprint!("Digite AUTORIZAR para permitir esta tarefa: ");
    io::stderr().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    ensure!(answer.trim() == "AUTORIZAR", "Aprovação cancelada.");
    Ok(())
}

async fn execute(scope: &Scope, action: Action) -> Result<Value> {
    let workspace = || scope.workspace();
    match action {
        Action::Demo => dispatch("addWorkspace", json!({"workspace":"demo","demo":true})).await,
        Action::Profiles => Ok(json!(vaultcenter_core::provider::profiles().await?)),
        Action::Login { profile, region, sso } => {
            let account = vaultcenter_core::provider::login(&profile, &region, sso).await?;
            Ok(json!({"profile":profile,"region":region,"account":account}))
        }
        Action::Identify { profile, region } => {
            let account = vaultcenter_core::provider::identify(&profile, &region).await?;
            Ok(json!({"profile":profile,"region":region,"account":account}))
        }
        Action::Workspaces => dispatch("workspaces", json!({})).await,
        Action::Connect { profile, account, region, prefix } => {
            dispatch(
                "addWorkspace",
                json!({"workspace":workspace()?,"demo":false,"profile":profile,"account":account,"region":region,"prefix":prefix}),
            )
            .await
        }
        Action::List => dispatch("list", json!({"workspace":workspace()?})).await,
        Action::Compare { confirm } => {
            ensure!(confirm, "Use --confirm para autorizar a leitura das chaves vinculadas.");
            dispatch("compare",json!({"workspace":workspace()?})).await
        }
        Action::Save { path, expected_version, stdin } => {
            let w = workspace()?;
            let mut data = json!({"workspace":w,"path":path,"expectedVersion":expected_version});
            // No real input is needed or accepted by a demonstration.
            data["value"] = if w == "demo" {
                json!("simulation")
            } else {
                Value::String(std::mem::take(&mut *read_value(stdin)?))
            };
            dispatch("save", data).await
        }
        Action::History { path } => dispatch("history", json!({"workspace":workspace()?,"path":path})).await,
        Action::Restore {
            path,
            version,
            expected_version,
            confirm,
        } => {
            ensure!(confirm && version > 0 && expected_version > 0, "Confirme as versões de origem e de destino.");
            dispatch("restore", json!({"workspace":workspace()?,"path":path,"version":version,"expectedVersion":expected_version})).await
        }
        Action::Projects => Ok(json!(scope.rows().await?)),
        Action::Init => {
            ensure!(scope.row().await?.is_none(), "O projeto já está cadastrado neste ambiente.");
            scope.bind(&scope.project_dir()?, Bindings::new()).await
        }
        Action::Bind { bindings, replace } => {
            let row = scope.registered().await?;
            let mut merged: Bindings = serde_json::from_value(row["bindings"].clone())?;
            for (name, path) in parse_bindings(&bindings)? {
                ensure!(
                    replace || merged.get(&name).is_none_or(|old| old == &path),
                    "Este nome já aponta para outro caminho. Revise e use --replace."
                );
                merged.insert(name, path);
            }
            scope.bind(Path::new(row["dir"].as_str().context("Pasta inválida.")?), merged).await
        }
        Action::Unbind { names } => {
            let row = scope.registered().await?;
            let mut bindings: Bindings = serde_json::from_value(row["bindings"].clone())?;
            for name in names {
                ensure!(bindings.remove(&name).is_some(), "Vínculo não encontrado. Nada mudou.");
            }
            scope.bind(Path::new(row["dir"].as_str().context("Pasta inválida.")?), bindings).await
        }
        Action::Manifest { op } => {
            let dir = env::current_dir()?;
            match op {
                Manifest::Write => {
                    let n = manifest::write(&dir, workspace()?, scope.project()?, &scope.rows().await?)?;
                    Ok(json!({"file":"vault.toml","environments":n}))
                }
                Manifest::Apply { confirm } => {
                    let bindings = manifest::read(&dir, workspace()?, scope.project()?, &scope.env)?;
                    let project_dir = scope.project_dir()?;
                    if let Some(old) = scope.row().await? {
                        ensure!(old["dir"] == json!(project_dir), "Esta pasta não corresponde ao cadastro. Nenhum vínculo alterado.");
                    }
                    if !confirm {
                        return Ok(json!({"applied":false,"bindings":bindings,"env":scope.env}));
                    }
                    scope.bind(&project_dir, bindings).await
                }
            }
        }
        Action::Scan => scan(),
        Action::Import { file, mappings, apply } => {
            let file = absolute(&file)?;
            let mut data = json!({"workspace":workspace()?,"file":file});
            let bindings = parse_bindings(&mappings)?;
            let preview = dispatch("preview", data.clone()).await?;
            if !apply {
                return Ok(json!({"preview":preview,"bindings":bindings,"applied":false}));
            }
            ensure!(!bindings.is_empty(), "Selecione as variáveis com --map.");
            data["dir"] = json!(env::current_dir()?);
            data["project"] = json!(scope.project()?);
            data["env"] = json!(scope.env);
            data["bindings"] = json!(bindings);
            dispatch("import", data).await
        }
        Action::Doctor => dispatch("doctor", scope.payload()?).await,
        Action::Export { file, confirm } => {
            ensure!(confirm, "Confirme a exportação com --confirm.");
            let mut data = scope.payload()?;
            data["file"] = json!(absolute(&file)?);
            dispatch("export", data).await
        }
        Action::Approve(task) => {
            let row = scope.registered().await?;
            authorize_interactively(scope, &row, &task.command)?;
            ensure!(scope.registered().await? == row, "O projeto mudou. Confira os dados outra vez.");
            let mut data = scope.payload()?;
            data["command"] = json!(task.command);
            dispatch("approve", data).await
        }
        Action::Revoke(task) => {
            let mut data = scope.payload()?;
            data["command"] = json!(task.command);
            dispatch("revoke", data).await
        }
        Action::Run(task) => invoke(scope, &task.command, false).await,
        Action::Request { name } => request(scope, &name).await,
        Action::Audit => dispatch("audit", json!({"workspace":workspace()?})).await,
        Action::Mcp { .. } => bail!("Use o transporte stdio."),
    }
}

async fn invoke(scope: &Scope, command: &[String], quiet: bool) -> Result<Value> {
    let mut data = scope.payload()?;
    data["command"] = json!(command);
    data["quiet"] = json!(quiet);
    dispatch("run", data).await
}

async fn request(scope: &Scope, name: &str) -> Result<Value> {
    let mut data = scope.payload()?;
    data["name"] = json!(name);
    dispatch("request", data).await
}

struct Session {
    rt: Runtime,
    scope: Scope,
    command: Vec<String>,
}

impl mcp::BoundProject for Session {
    fn check(&mut self) -> Option<mcp::Report> {
        self.rt.block_on(async {
            let row = self.scope.registered().await.ok()?;
            let bindings = row["bindings"].as_object()?;
            let status = dispatch("doctor", self.scope.payload().ok()?).await.ok()?;
            let missing = serde_json::from_value::<Vec<String>>(status["missing"].clone()).ok()?;
            let outdated =
                serde_json::from_value::<Vec<String>>(status["outdated"].clone()).ok()?;
            // No provider paths or diagnostics can escape via the response.
            if missing
                .iter()
                .chain(&outdated)
                .any(|name| !bindings.contains_key(name))
            {
                return None;
            }
            Some(mcp::Report {
                count: bindings.len(),
                missing,
                outdated,
            })
        })
    }

    fn run(&mut self) -> Option<bool> {
        let result = self
            .rt
            .block_on(invoke(&self.scope, &self.command, true))
            .ok()?;
        Some(result["code"].as_i64()? == 0)
    }

    fn request(&mut self, name: &str) -> bool {
        self.rt
            .block_on(request(&self.scope, name))
            .is_ok_and(|v| v["ok"] == true)
    }
}
