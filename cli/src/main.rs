mod chooser;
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
use vaultcenter_core::{access, dispatch, project_map::MappedProject};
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

async fn default_workspace(action: &Action, requested: Option<String>) -> Result<Option<String>> {
    if matches!(action, Action::Connect { .. }) {
        ensure!(requested.is_some(), "Escolha o nome do espaço AWS com -w.");
    }
    if requested.is_some()
        || matches!(
            action,
            Action::Demo
                | Action::Profiles
                | Action::Login { .. }
                | Action::Identify { .. }
                | Action::Workspaces
                | Action::Scan
        )
    {
        return Ok(requested);
    }
    // A legacy account may already be named "local". Never infer the backend
    // from a string if no workspace was explicitly selected.
    let spaces = dispatch("workspaces", json!({})).await?;
    Ok(Some(local_slug(&spaces)?.to_owned()))
}

fn local_slug(spaces: &Value) -> Result<&str> {
    spaces
        .as_array()
        .and_then(|items| items.iter().find(|v| v["local"] == true))
        .and_then(|w| w["workspace"].as_str())
        .context("Cofre local indisponível.")
}

fn needs_auth(action: &Action, workspace: Option<&str>) -> bool {
    match action {
        // The explicit AWS commands are not demo operations, even with -w demo.
        Action::Profiles | Action::Login { .. } | Action::Identify { .. } | Action::Connect { .. }
        | Action::Backup { .. } | Action::Recover { .. } => true,
        Action::Demo | Action::Scan | Action::Workspaces | Action::List
        | Action::History { .. } | Action::Projects | Action::Doctor
        | Action::Request { .. } | Action::Audit | Action::Mcp { .. }
        // Invocation requires a separate reviewed, expiring grant in Rust.
        | Action::Run(_) => false,
        _ => workspace != Some("demo"),
    }
}

fn hidden(prompt: &str) -> Result<Zeroizing<String>> {
    // rpassword uses the controlling terminal, never stdin. A secret value
    // piped into 'save --stdin' must not be mistaken for a password.
    ensure!(
        io::stderr().is_terminal(),
        "Esta ação exige um terminal interativo ou o aplicativo do VaultCenter."
    );
    Ok(Zeroizing::new(rpassword::prompt_password(prompt).context(
        "Não foi possível abrir um terminal seguro para a senha.",
    )?))
}

fn authenticate() -> Result<Zeroizing<String>> {
    let file = access::password_file()?;
    let setup = !access::configured(&file)?;
    let password = hidden(if setup {
        "Crie sua senha do VaultCenter (mínimo de 12 caracteres): "
    } else {
        "Senha do VaultCenter: "
    })?;
    if setup {
        let confirmation = hidden("Confirme a senha do VaultCenter: ")?;
        ensure!(password == confirmation, "As senhas não coincidem.");
    }
    access::authenticate(&file, &password, setup)?;
    Ok(password)
}

async fn archive(scope: &Scope, file: &Path, backup: bool, password: &str) -> Result<Value> {
    let workspace = scope.workspace()?;
    let spaces = dispatch("workspaces", json!({})).await?;
    ensure!(
        spaces.as_array().is_some_and(|items| items
            .iter()
            .any(|v| v["workspace"] == workspace && v["local"] == true)),
        "Escolha o cofre local para a cópia criptografada."
    );
    let mut phrase = hidden(if backup {
        "Crie uma frase de recuperação distinta (mínimo de 16 caracteres): "
    } else {
        "Frase de recuperação da cópia: "
    })?;
    access::validate_passphrase(&phrase, password, backup)?;
    if backup {
        let confirmation = hidden("Confirme a frase de recuperação: ")?;
        ensure!(
            phrase == confirmation,
            "As frases de recuperação não coincidem."
        );
    }
    let mut data = json!({"workspace":workspace,"file":absolute(file)?});
    data["passphrase"] = Value::String(std::mem::take(&mut *phrase));
    dispatch(
        if backup {
            "backupLocal"
        } else {
            "recoverLocal"
        },
        data,
    )
    .await
}

fn run(args: Cli) -> Result<u8> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    if let Action::Mcp {
        project_map: Some(path),
        choose_project,
        command,
    } = &args.action
    {
        ensure!(
            args.workspace.is_none()
                && args.project.is_none()
                && args.env == "dev"
                && command.is_empty(),
            "O mapa escolhe um projeto local de desenvolvimento sem execução de comandos."
        );
        if *choose_project {
            let chooser = chooser::Chooser::new(path)?;
            mcp::serve(io::stdin().lock(), io::stdout().lock(), false, chooser)?;
            return Ok(0);
        }
        let mapped = MappedProject::resolve(path)?;
        let scope = Scope {
            workspace: mapped.as_ref().map(|p| p.workspace().into()),
            project: mapped.as_ref().map(|p| p.project().into()),
            env: "dev".into(),
        };
        let bound = Session {
            rt,
            scope,
            command: Vec::new(),
            revision: mapped
                .as_ref()
                .map(|p| p.revision().into())
                .unwrap_or_default(),
            prefix: mapped.as_ref().map(|p| p.prefix().into()),
            local_inbox: mapped.is_some(),
            mapped,
        };
        mcp::serve(io::stdin().lock(), io::stdout().lock(), false, bound)?;
        return Ok(0);
    }
    let scope = Scope {
        workspace: rt.block_on(default_workspace(&args.action, args.workspace))?,
        project: args.project,
        env: args.env,
    };
    if let Action::Mcp { command, .. } = args.action {
        // Fail closed on missing/unknown scope, before reading any client data.
        let revision = rt.block_on(scope.registered())?["revision"]
            .as_str()
            .context("Revisão do projeto indisponível.")?
            .to_owned();
        let workspace = scope.workspace()?;
        let spaces = rt.block_on(dispatch("workspaces", json!({})))?;
        let selected = spaces
            .as_array()
            .and_then(|items| items.iter().find(|item| item["workspace"] == workspace))
            .filter(|item| item["demo"] == false);
        let prefix = selected
            .and_then(|item| item["prefix"].as_str())
            .map(str::to_owned);
        let local_inbox = scope.env == "dev" && selected.is_some_and(|item| item["local"] == true);
        let bound = Session {
            rt,
            scope,
            command,
            revision,
            prefix,
            local_inbox,
            mapped: None,
        };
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
    let password = needs_auth(&args.action, scope.workspace.as_deref())
        .then(authenticate)
        .transpose()?;
    let result = match &args.action {
        Action::Backup { file } | Action::Recover { file } => {
            let password = password.as_ref().context("Autenticação necessária.")?;
            rt.block_on(archive(
                &scope,
                file,
                matches!(args.action, Action::Backup { .. }),
                password,
            ))?
        }
        _ => {
            drop(password);
            rt.block_on(execute(&scope, args.action))?
        }
    };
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

fn authorize_interactively(review: &Value) -> Result<()> {
    ensure!(
        io::stdin().is_terminal() && io::stderr().is_terminal(),
        "A aprovação exige um terminal interativo ou o aplicativo."
    );
    eprintln!("O programa, seus scripts e processos filhos receberão as variáveis listadas. O terminal e agentes poderão repetir a tarefa até o vencimento, mesmo com a janela bloqueada.");
    let mut displayed = review.clone();
    if let Some(fields) = displayed.as_object_mut() {
        fields.remove("reviewId");
    }
    eprintln!("{}", serde_json::to_string_pretty(&displayed)?);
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
        Action::Connect { profile, account, region, prefix, kms_key_id } => {
            dispatch(
                "addWorkspace",
                json!({"workspace":workspace()?,"demo":false,"profile":profile,"account":account,"region":region,"prefix":prefix,"kmsKeyId":kms_key_id}),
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
            data["revision"] = scope.registered().await?["revision"].clone();
            data["file"] = json!(absolute(&file)?);
            dispatch("export", data).await
        }
        Action::Backup { .. } | Action::Recover { .. } => bail!("Use o fluxo de cópia autenticada."),
        Action::Approve { task, ttl_minutes } => {
            let row = scope.registered().await?;
            let mut data = scope.payload()?;
            data["command"] = json!(task.command);
            data["ttlMinutes"] = json!(ttl_minutes);
            data["revision"] = row["revision"].clone();
            let review = dispatch("review", data).await?;
            authorize_interactively(&review)?;
            dispatch("approve", review).await
        }
        Action::Revoke(task) => {
            let mut data = scope.payload()?;
            data["command"] = json!(task.command);
            dispatch("revoke", data).await
        }
        Action::Run(task) => {
            let interactive = io::stdin().is_terminal() && io::stdout().is_terminal() && io::stderr().is_terminal();
            invoke(scope, &task.command, !interactive, None).await
        }
        Action::Request { name } => request(scope, &name, None).await,
        Action::Audit => dispatch("audit", json!({"workspace":workspace()?})).await,
        Action::Mcp { .. } => bail!("Use o transporte stdio."),
    }
}

async fn invoke(
    scope: &Scope,
    command: &[String],
    agent: bool,
    revision: Option<&str>,
) -> Result<Value> {
    let mut data = scope.payload()?;
    data["command"] = json!(command);
    data["quiet"] = json!(agent);
    data["agent"] = json!(agent);
    if let Some(revision) = revision {
        data["revision"] = json!(revision);
    }
    dispatch("run", data).await
}

async fn request(scope: &Scope, name: &str, revision: Option<&str>) -> Result<Value> {
    let mut data = scope.payload()?;
    if let Some(revision) = revision {
        data["revision"] = json!(revision);
    }
    data["name"] = json!(name);
    dispatch("request", data).await
}

struct Session {
    local_inbox: bool,
    rt: Runtime,
    scope: Scope,
    command: Vec<String>,
    revision: String,
    prefix: Option<String>,
    mapped: Option<MappedProject>,
}

impl mcp::BoundProject for Session {
    fn local_inbox(&self) -> bool {
        self.local_inbox
    }

    fn share_bindings(&self) -> bool {
        true
    }

    fn registered(&self) -> bool {
        self.scope.project.is_some() && self.mapped.as_ref().is_none_or(MappedProject::registered)
    }

    fn check(&mut self) -> Option<mcp::Report> {
        if let Some(mapped) = &self.mapped {
            mapped.verify().ok()?;
        }
        self.rt.block_on(async {
            let row = self.scope.registered().await.ok()?;
            if row["revision"] != self.revision {
                return None;
            }
            let bindings = row["bindings"].as_object()?;
            let mut data = self.scope.payload().ok()?;
            data["revision"] = json!(self.revision);
            let status = dispatch("doctor", data).await.ok()?;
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
            .block_on(invoke(
                &self.scope,
                &self.command,
                true,
                Some(&self.revision),
            ))
            .ok()?;
        Some(result["code"].as_i64()? == 0)
    }

    fn request(&mut self, name: &str) -> bool {
        if self.mapped.as_ref().is_some_and(|p| p.verify().is_err()) {
            return false;
        }
        self.rt
            .block_on(request(&self.scope, name, Some(&self.revision)))
            .is_ok_and(|v| v["ok"] == true)
    }

    fn request_prefix(&self) -> Option<&str> {
        self.prefix.as_deref()
    }

    fn propose_or_check(&mut self, request: mcp::Request<'_>) -> Option<Value> {
        if let Some(mapped) = &self.mapped {
            return match request {
                mcp::Request::Propose {
                    kind,
                    name,
                    reference,
                } => mapped.propose(kind, name, reference),
                mcp::Request::Status(id) => mapped.status(id),
            }
            .ok();
        }
        let mut data = self.scope.payload().ok()?;
        let action = match request {
            mcp::Request::Propose {
                kind,
                name,
                reference,
            } => {
                data["revision"] = json!(self.revision);
                data["kind"] = json!(kind);
                if let Some(name) = name {
                    data["name"] = json!(name);
                }
                if let Some(path) = reference {
                    data["reference"] = json!(path);
                }
                "propose"
            }
            mcp::Request::Status(id) => {
                // Query by UUID within the original scope even after the owner
                // approves a binding. Never advance the session's revision.
                data["id"] = json!(id);
                "proposalStatus"
            }
        };
        self.rt.block_on(dispatch(action, data)).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_never_selects_a_legacy_aws_alias_named_local() {
        let rows = json!([
            {"workspace":"local","profile":"legacy"},
            {"workspace":"local-2","local":true}
        ]);
        assert_eq!(local_slug(&rows).unwrap(), "local-2");
        assert!(local_slug(&json!([{"workspace":"local"}])).is_err());
    }
}
