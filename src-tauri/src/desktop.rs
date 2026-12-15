//! The WebView has one permission. Route each request through a session gate
//! and require a system dialog for operations with an external side effect.
use anyhow::{anyhow, bail, ensure, Context, Result};
use rfd::{AsyncFileDialog, AsyncMessageDialog, MessageButtons, MessageDialogResult, MessageLevel};
use serde_json::{json, Value};
use std::{
    path::Path,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tauri::Manager;
use vaultcenter_core::{access, provider};
use zeroize::Zeroizing;

mod about;
mod batch;
mod i18n;
mod requests;
mod wake;

use i18n::Locale;

const IDLE: Duration = Duration::from_secs(300);
const LOCKED: &str = "VaultCenter bloqueado.";

#[derive(Default)]
struct Session {
    last: Option<Instant>,
    failures: u32,
    retry_at: Option<Instant>,
    generation: u64,
}

impl Session {
    fn open(&self) -> bool {
        self.last.is_some_and(|t| t.elapsed() < IDLE)
    }

    fn lock(&mut self) {
        self.last = None;
        self.generation = self.generation.wrapping_add(1);
    }

    fn authorize(&mut self, action: &str) -> Result<u64> {
        ensure!(self.open(), LOCKED);
        // The inbox refreshes in the background. No poll is user activity.
        if !matches!(action, "pendingRequests" | "previewBatch" | "rotationList") {
            self.last = Some(Instant::now());
        }
        Ok(self.generation)
    }

    fn authenticate(&mut self, file: &Path, password: &str, setup: bool) -> Result<()> {
        ensure!(
            self.retry_at.is_none_or(|t| Instant::now() >= t),
            "Aguarde um momento antes de tentar outra vez."
        );
        if let Err(error) = access::authenticate(file, password, setup) {
            if !setup {
                self.failures = self.failures.saturating_add(1);
                self.retry_at = Some(
                    Instant::now()
                        + Duration::from_secs(1 << self.failures.saturating_sub(1).min(5)),
                );
            }
            return Err(error);
        }
        self.failures = 0;
        self.retry_at = None;
        if !self.open() {
            // An expired native dialog must stay invalid after unlocking,
            // even if the WebView never asked for session status in between.
            self.generation = self.generation.wrapping_add(1);
        }
        self.last = Some(Instant::now());
        Ok(())
    }
}

#[derive(Default, Clone)]
struct Gate {
    state: Arc<Mutex<Session>>,
    clipboard: Arc<Mutex<Option<HeldCopy>>>,
    review: Arc<Mutex<Option<(Instant, String)>>>,
}
struct HeldCopy {
    board: arboard::Clipboard,
    value: Zeroizing<String>,
    at: Instant,
}
impl Drop for HeldCopy {
    fn drop(&mut self) {
        // Do not destroy text the user copied later in another application.
        if let Ok(current) = self.board.get_text() {
            if Zeroizing::new(current).as_str() == self.value.as_str() {
                let _ = self.board.clear();
            }
        }
    }
}

impl Gate {
    fn session(&self) -> Result<std::sync::MutexGuard<'_, Session>> {
        self.state
            .lock()
            .map_err(|_| anyhow!("Sessão local indisponível."))
    }
    fn lock(&self) {
        if let Ok(mut s) = self.state.lock() {
            s.lock()
        }
        if let Ok(mut handle) = self.clipboard.lock() {
            handle.take();
        }
    }
    fn copy(&self, value: Zeroizing<String>, ticket: u64) -> Result<()> {
        let session = self.session()?;
        ensure!(session.open() && session.generation == ticket, LOCKED);
        let mut clip = self
            .clipboard
            .lock()
            .map_err(|_| anyhow!("Cópia indisponível."))?;
        clip.take();
        let mut board = arboard::Clipboard::new()
            .map_err(|_| anyhow!("Não consegui abrir a área de transferência."))?;
        board
            .set_text(value.as_str())
            .map_err(|_| anyhow!("Não foi possível copiar."))?;
        let at = Instant::now();
        *clip = Some(HeldCopy { board, value, at });
        let handle = self.clipboard.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(30));
            if let Ok(mut active) = handle.lock() {
                if active.as_ref().is_some_and(|c| c.at == at) {
                    active.take();
                }
            }
        });
        Ok(())
    }
    fn verify(&self, ticket: u64) -> Result<()> {
        let s = self.session()?;
        ensure!(s.open() && s.generation == ticket, LOCKED);
        Ok(())
    }
}

fn get<'a>(data: &'a Value, field: &str) -> Result<&'a str> {
    data[field].as_str().context("Preencha todos os campos.")
}

fn demo_action(action: &str, data: &Value) -> bool {
    data["workspace"] == "demo"
        && match action {
            "addWorkspace" => data["demo"] == true,
            "list" | "save" | "history" | "restore" | "projects" | "bind" | "doctor" | "run"
            | "approve" | "revoke" | "audit" | "compare" => true,
            _ => false,
        }
}

fn reauthentication_required(action: &str) -> bool {
    matches!(
        action,
        "copy"
            | "reveal"
            | "export"
            | "approve"
            | "compare"
            | "backupLocal"
            | "recoverLocal"
            | "previewRequest"
            | "approveRequest"
            | "approveBatch"
            | "rotationPolicy"
            | "rotationRun"
    )
}

// The stored workspace, rather than any backend hint sent by the WebView,
// determines which account is named in the native consent dialog.
async fn destination(action: &str, data: &Value) -> Result<Value> {
    if matches!(action, "addWorkspace" | "login") {
        return Ok(json!({
            "profile": data["profile"], "account": data["account"], "region": data["region"],
            "prefix": data["prefix"], "kmsKeyId": data["kmsKeyId"]
        }));
    }
    let slug = get(data, "workspace")?;
    let spaces = vaultcenter_core::dispatch("workspaces", json!({})).await?;
    spaces
        .as_array()
        .and_then(|items| items.iter().find(|v| v["workspace"] == slug))
        .cloned()
        .context("Espaço desconhecido. Atualize a lista.")
}

fn operation(action: &str) -> Option<&'static str> {
    Some(match action {
        "login" => "Abrir a autenticação AWS no navegador",
        "addWorkspace" => "Cadastrar o perfil AWS nesta instalação",
        "save" => "Gravar uma versão criptografada da chave",
        "rotationPolicy" => "Alterar a política de rotação desta chave",
        "rotationRun" => "Gerar e verificar uma nova versão do segredo interno agora",
        "restore" => "Recuperar o valor anterior em uma nova versão",
        "export" => "Exportar os valores em texto simples. Outros programas com acesso ao arquivo poderão ler as chaves.",
        "import" => "Importar as variáveis selecionadas",
        "compare" => "Comparar até 60 chaves vinculadas. Os valores serão lidos em memória. Só caminhos serão exibidos.",
        "approve" => "Permitir que este programa e seus processos filhos recebam as variáveis listadas. Até o vencimento, o terminal e agentes poderão executar esta tarefa mesmo com a janela bloqueada.",
        "run" => "Executar o comando aprovado com as variáveis do projeto",
        "bind" => "Salvar vínculos do projeto. Alterações revogam as permissões dos comandos.",
        "backupLocal" => "Salvar todas as versões das chaves em uma cópia criptografada. Guarde a frase de recuperação separadamente.",
        "recoverLocal" => "Recuperar as chaves em um cofre local vazio. Vínculos e autorizações não serão importados.",
        _ => return None,
    })
}

fn confirmation(operation: &str, data: &Value, workspace: &Value, locale: Locale) -> String {
    let destination = if workspace["local"] == true {
        locale.label("Cofre local")
    } else {
        "AWS".to_owned()
    };
    let mut lines = vec![
        operation.to_owned(),
        String::new(),
        format!("{}: {destination}", locale.label("Destino")),
    ];
    for (source, fields) in [
        (
            workspace,
            &[
                ("profile", "Perfil"),
                ("account", "Conta"),
                ("region", "Região"),
                ("prefix", "Prefixo"),
                ("kmsKeyId", "Chave KMS"),
            ][..],
        ),
        (
            data,
            &[
                ("workspace", "Espaço"),
                ("project", "Projeto"),
                ("env", "Ambiente"),
                ("dir", "Diretório"),
                ("revision", "Revisão"),
                ("path", "Chave"),
                ("file", "Arquivo"),
                ("executable", "Executável"),
                ("digest", "SHA-256"),
            ][..],
        ),
    ] {
        for (key, label) in fields {
            if let Some(value) = source[*key].as_str().filter(|s| !s.is_empty()) {
                lines.push(format!("{}: {}", locale.label(label), value.escape_debug()));
            }
        }
    }
    if let Some(argv) = data["command"].as_array() {
        lines.push(format!(
            "{}: {}",
            locale.label("Programa e argumentos"),
            json!(argv).to_string().escape_debug()
        ));
    }
    if data.get("intervalDays").is_some() {
        let policy = match (data["enabled"].as_bool(), data["mode"].as_str()) {
            (Some(false), _) => "Desativar",
            (Some(true), Some("generate")) => "Trocar automaticamente mesmo com a janela bloqueada. Reinicie os programas vinculados.",
            _ => "Somente lembrete",
        };
        lines.push(locale.notice(policy));
        if data["enabled"] == true && data["mode"] == "generate" {
            if let Some(consumers) = data["consumers"].as_array() {
                lines.push(format!(
                    "{} ({})",
                    locale.label("Vínculos"),
                    consumers.len()
                ));
                for item in consumers {
                    if let (Some(project), Some(env), Some(name)) =
                        (item[0].as_str(), item[1].as_str(), item[3].as_str())
                    {
                        lines.push(format!(
                            "{} · {} → {}",
                            project.escape_debug(),
                            env.escape_debug(),
                            name.escape_debug()
                        ));
                    }
                }
            }
        }
        for (key, label) in [
            ("intervalDays", "Intervalo em dias"),
            ("warnDays", "Aviso em dias"),
            ("expiresAt", "Vencimento (Unix)"),
        ] {
            if let Some(n) = data[key].as_i64() {
                lines.push(format!("{}: {n}", locale.label(label)));
            }
        }
    }
    if let Some(bindings) = data["bindings"].as_object() {
        lines.push(format!("{} ({})", locale.label("Vínculos"), bindings.len()));
        for (name, path) in bindings {
            if let Some(path) = path.as_str() {
                lines.push(format!("{} → {}", name.escape_debug(), path.escape_debug()));
            }
        }
    }
    for (key, label) in [
        ("version", "Versão escolhida"),
        ("expectedVersion", "Versão atual"),
        ("ttlMinutes", "Validade em minutos"),
    ] {
        if let Some(number) = data[key].as_i64() {
            lines.push(format!("{}: {number}", locale.label(label)));
        }
    }
    lines.join("\n")
}

async fn reviewed(data: &Value) -> Result<Value> {
    let mut payload = json!({
        "workspace":get(data,"workspace")?, "project":get(data,"project")?,
        "env":get(data,"env")?, "revision":get(data,"revision")?, "command":data["command"]
    });
    if let Some(ttl) = data.get("ttlMinutes") {
        payload["ttlMinutes"] = ttl.clone();
    }
    let review = vaultcenter_core::dispatch("review", payload).await?;
    ensure!(
        review["dir"] == data["dir"] && review["bindings"] == data["bindings"],
        "Os vínculos ou a pasta mudaram. Atualize o projeto e tente de novo."
    );
    Ok(review)
}

async fn confirm(message: String, locale: Locale) -> Result<()> {
    ensure!(
        message.chars().count() <= 3800,
        "A confirmação é muito longa. Divida a operação."
    );
    let approve = locale.label("Confirmar");
    let cancel = locale.label("Cancelar");
    ensure!(approve.trim() != cancel.trim(), "Operação indisponível.");
    let response = AsyncMessageDialog::new()
        .set_title(locale.label("VaultCenter · Confirmação"))
        .set_level(MessageLevel::Warning)
        .set_description(message)
        .set_buttons(MessageButtons::OkCancelCustom(approve.clone(), cancel))
        .show()
        .await;
    ensure!(
        matches!(response, MessageDialogResult::Ok)
            || matches!(response,MessageDialogResult::Custom(ref s) if s==&approve),
        "Operação cancelada. Nada foi alterado."
    );
    Ok(())
}

async fn handle(gate: Gate, action: &str, mut data: Value, locale: Locale) -> Result<Value> {
    if action == "takeReviewSignal" {
        return wake::take(&gate);
    }
    if action == "openAboutLink" {
        return about::open(gate, &data).await;
    }
    // A rejected password, cancellation or lock must also wipe the value.
    let request_value = if action == "approveRequest" {
        data.as_object_mut()
            .and_then(|obj| obj.remove("value"))
            .map(|v| match v {
                Value::String(s) => Ok(Zeroizing::new(s)),
                _ => bail!("Valor inválido."),
            })
            .transpose()?
    } else {
        None
    };
    let password = Zeroizing::new(match data.get_mut("password").map(Value::take) {
        Some(Value::String(value)) => value,
        _ => String::new(),
    });
    let mut phrase = Zeroizing::new(match data.get_mut("passphrase").map(Value::take) {
        Some(Value::String(value)) => value,
        _ => String::new(),
    });
    let file = access::password_file()?;
    match action {
        "session" => {
            let open = gate.session()?.open();
            if !open {
                gate.lock();
            }
            return Ok(json!({"locked":!open,"configured":access::configured(&file)?}));
        }
        "lock" => {
            gate.lock();
            return Ok(json!({"locked":true}));
        }
        "setup" | "unlock" => {
            let setup = action == "setup";
            tokio::task::spawn_blocking(move || {
                gate.session()?.authenticate(&file, &password, setup)
            })
            .await??;
            return Ok(json!({"locked":false}));
        }
        _ => (),
    }
    if demo_action(action, &data) {
        if action == "approve" {
            data = reviewed(&data).await?;
        }
        return vaultcenter_core::dispatch(action, data).await;
    }
    let ticket = gate.session()?.authorize(action)?;
    if action == "activity" {
        return Ok(json!({"locked":false}));
    }
    let archive = matches!(action, "backupLocal" | "recoverLocal");
    if reauthentication_required(action) {
        if archive {
            access::validate_passphrase(&phrase, &password, action == "backupLocal")?;
        }
        let g = gate.clone();
        tokio::task::spawn_blocking(move || {
            let mut s = g.session()?;
            ensure!(s.open() && s.generation == ticket, LOCKED);
            s.authenticate(&file, &password, false)
        })
        .await??;
        gate.verify(ticket)?;
    }
    if action == "approve" {
        data = reviewed(&data).await?;
    }
    if matches!(action, "previewBatch" | "approveBatch") {
        return batch::handle(&gate, ticket, action, data, locale).await;
    }
    if matches!(
        action,
        "pendingRequests" | "rejectRequest" | "previewRequest" | "approveRequest"
    ) {
        return requests::handle(&gate, ticket, action, data, request_value, locale).await;
    }
    if archive {
        let dialog =
            AsyncFileDialog::new().add_filter(locale.t("Cópia do VaultCenter"), &["vcbackup"]);
        let selected = if action == "backupLocal" {
            dialog
                .set_title(locale.t("Salvar cópia criptografada"))
                .set_file_name("VaultCenter.vcbackup")
                .save_file()
                .await
        } else {
            dialog
                .set_title(locale.t("Abrir cópia criptografada"))
                .pick_file()
                .await
        }
        .context("Operação cancelada. Nada foi alterado.")?;
        gate.verify(ticket)?;
        data = json!({"workspace":get(&data,"workspace")?,
            "file":selected.path().to_str().context("O caminho deve estar em UTF-8.")?});
    }
    if let Some(label) = operation(action) {
        let workspace = destination(action, &data).await?;
        ensure!(
            !archive || workspace["local"] == true,
            "Escolha o cofre local."
        );
        gate.verify(ticket)?;
        confirm(
            confirmation(&locale.notice(label), &data, &workspace, locale),
            locale,
        )
        .await?;
        gate.verify(ticket)?;
    }
    if archive {
        data["passphrase"] = Value::String(std::mem::take(&mut *phrase));
    }
    match action {
        "profiles" => Ok(json!(provider::profiles().await?)),
        "login" | "identify" => {
            let profile = get(&data, "profile")?;
            let region = get(&data, "region")?;
            let account = if action == "login" {
                provider::login(profile, region, data["sso"] == true).await?
            } else {
                provider::identify(profile, region).await?
            };
            gate.verify(ticket)?;
            Ok(json!({"account":account}))
        }
        "chooseDir" | "chooseFile" | "chooseExport" => {
            let dialog = match (action, data["dir"].as_str()) {
                ("chooseFile" | "chooseExport", Some(dir)) if !dir.is_empty() => {
                    AsyncFileDialog::new().set_directory(dir)
                }
                _ => AsyncFileDialog::new(),
            };
            let picked = match action {
                "chooseDir" => {
                    dialog
                        .set_title(locale.t("Escolher a pasta do projeto"))
                        .pick_folder()
                        .await
                }
                "chooseExport" => {
                    dialog
                        .set_title(locale.t("Exportar arquivo .env"))
                        .set_file_name(".env.local")
                        .save_file()
                        .await
                }
                _ => {
                    dialog
                        .set_title(locale.t("Escolher um arquivo .env"))
                        .pick_file()
                        .await
                }
            };
            gate.verify(ticket)?;
            Ok(json!(
                picked.map(|p| p.path().to_string_lossy().into_owned())
            ))
        }
        "copy" | "reveal" => {
            let secret =
                vaultcenter_core::read_secret(get(&data, "workspace")?, get(&data, "path")?)
                    .await?;
            gate.verify(ticket)?;
            if action == "copy" {
                gate.copy(secret, ticket)?;
                Ok(json!({"ok":true}))
            } else {
                Ok(json!({"value":secret.as_str()}))
            }
        }
        "workspaces" | "addWorkspace" | "list" | "save" | "history" | "restore" | "projects"
        | "bind" | "preview" | "import" | "doctor" | "export" | "approve" | "revoke" | "run"
        | "audit" | "compare" | "backupLocal" | "recoverLocal" | "rotationList"
        | "rotationPolicy" | "rotationRun" => {
            if action == "run" {
                data["quiet"] = json!(true);
            }
            let out = vaultcenter_core::dispatch(action, data).await?;
            gate.verify(ticket)?;
            Ok(out)
        }
        _ => bail!("Operação indisponível."),
    }
}

#[tauri::command]
async fn dispatch(
    gate: tauri::State<'_, Gate>,
    action: String,
    data: Value,
    locale: Option<String>,
) -> Result<Value, String> {
    let locale = Locale::new(locale.as_deref());
    handle(gate.inner().clone(), &action, data, locale)
        .await
        .map_err(|e| locale.error(&e.to_string()))
}

pub fn start() {
    let app = tauri::Builder::default()
        .manage(Gate::default())
        .setup(|app| {
            wake::listen(app.handle().clone());
            tauri::async_runtime::spawn(async {
                loop {
                    let _ = vaultcenter_core::rotation::tick().await;
                    tokio::time::sleep(Duration::from_secs(900)).await;
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![dispatch])
        .build(tauri::generate_context!())
        .expect("VaultCenter: erro na inicialização");
    app.run(|app, event| {
        if matches!(event, tauri::RunEvent::Exit) {
            app.state::<Gate>().lock()
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn lockout_and_idle_are_enforced_in_rust() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("local.phc");
        let mut s = Session::default();
        assert!(s.authorize("activity").is_err());
        s.authenticate(&file, "temporary password", true).unwrap();
        assert!(!fs::read_to_string(&file)
            .unwrap()
            .contains("temporary password"));
        assert!(s.authenticate(&file, "temporary password", true).is_err());
        let t = s.authorize("activity").unwrap();
        s.lock();
        assert!(s.generation != t);
        assert!(s.authenticate(&file, "incorrect", false).is_err());
        assert!(s.authenticate(&file, "temporary password", false).is_err());
        s.retry_at = None;
        s.authenticate(&file, "temporary password", false).unwrap();
        let old_dialog = s.authorize("approveRequest").unwrap();
        s.last = Some(Instant::now() - IDLE);
        assert!(s.authorize("activity").is_err());
        s.authenticate(&file, "temporary password", false).unwrap();
        assert_ne!(s.generation, old_dialog);
    }

    #[test]
    fn inbox_polling_cannot_extend_a_session_or_revive_a_locked_ticket() {
        let gate = Gate::default();
        let before = Instant::now() - IDLE / 2;
        let ticket = {
            let mut session = gate.session().unwrap();
            assert!(session.authorize("pendingRequests").is_err());
            session.last = Some(before);
            let ticket = session.authorize("pendingRequests").unwrap();
            assert_eq!(session.authorize("rotationList").unwrap(), ticket);
            assert_eq!(session.last, Some(before));
            ticket
        };
        gate.verify(ticket).unwrap();
        gate.lock();
        assert!(gate.verify(ticket).is_err());
        let mut session = gate.session().unwrap();
        session.last = Some(Instant::now() - IDLE);
        assert!(session.authorize("pendingRequests").is_err());
    }
    #[test]
    fn demo_cannot_read_files_or_call_real_accounts() {
        for name in [
            "export",
            "import",
            "preview",
            "copy",
            "reveal",
            "profiles",
            "workspaces",
            "identify",
            "login",
            "chooseDir",
            "backupLocal",
            "recoverLocal",
            "review",
            "pendingRequests",
            "rejectRequest",
            "approveRequest",
            "previewRequest",
            "requestReview",
            "previewBatch",
            "approveBatch",
            "rotationList",
            "rotationPolicy",
            "rotationRun",
            "propose",
            "proposalStatus",
            "openAboutLink",
        ] {
            assert!(!demo_action(name, &json!({"workspace":"demo"})));
        }
        assert!(!demo_action(
            "addWorkspace",
            &json!({"workspace":"demo","demo":false})
        ));
        assert!(!demo_action(
            "run",
            &json!({"workspace":"personal","demo":true})
        ));
        assert!(demo_action("run", &json!({"workspace":"demo"})));
    }
    #[test]
    fn confirmations_never_include_secrets() {
        let description = confirmation(
            operation("save").unwrap(),
            &json!({"value":"do-not-display","password":"do-not-display","passphrase":"do-not-display","path":"/safe/path"}),
            &json!({"local":true}),
            Locale::default(),
        );
        assert!(description.contains("Cofre local"));
        assert!(!description.contains("AWS"));
        assert!(!description.contains("do-not-display"));
        assert!(description.contains("/safe/path"));
    }

    #[test]
    fn localization_changes_only_trusted_dialog_text() {
        let en = Locale::new(Some("en"));
        for action in [
            "login",
            "addWorkspace",
            "save",
            "rotationPolicy",
            "rotationRun",
            "restore",
            "export",
            "import",
            "compare",
            "approve",
            "run",
            "bind",
            "backupLocal",
            "recoverLocal",
        ] {
            let label = operation(action).unwrap();
            assert_ne!(en.t(label), label, "{action}");
        }
        let data = json!({
            "project":"Destino", "env":"Perfil", "dir":"/Arquivo\nAccount: fake",
            "command":["Programa", "Chave"], "bindings":{"PROFILE":"/Região"},
            "password":"private-value","value":"private-value","passphrase":"private-value"
        });
        let original = data.clone();
        let description = confirmation(
            en.t(operation("approve").unwrap()),
            &data,
            &json!({"local":true}),
            en,
        );
        for expected in [
            "Destination: Local vault",
            "Project: Destino",
            "Environment: Perfil",
            r"Directory: /Arquivo\nAccount: fake",
            "Program and arguments",
            "Programa",
            "Chave",
            "PROFILE → /Região",
        ] {
            assert!(description.contains(expected), "{expected}");
        }
        assert!(!description.contains("private-value"));
        assert!(!description.contains("\nAccount: fake"));
        assert_eq!(data, original);
    }

    #[test]
    fn approvals_show_a_complete_rust_review_and_sensitive_actions_reauthenticate() {
        for action in [
            "rotationPolicy",
            "rotationRun",
            "export",
            "copy",
            "reveal",
            "approve",
            "backupLocal",
            "recoverLocal",
            "compare",
            "previewRequest",
            "approveRequest",
            "approveBatch",
        ] {
            assert!(reauthentication_required(action));
        }
        let description = confirmation(
            operation("approve").unwrap(),
            &json!({
                "workspace":"personal", "revision":"r1", "dir":"/app", "ttlMinutes":60,
                "executable":"/usr/bin/program", "digest":"abc123", "command":["program","start"],
                "bindings":{"APP_KEY":"/path"}, "local":true, "account":"spoofed"
            }),
            &json!({"local":false, "account":"123456789012"}),
            Locale::default(),
        );
        for field in [
            "AWS",
            "123456789012",
            "r1",
            "/app",
            "60",
            "/usr/bin/program",
            "abc123",
            "start",
            "APP_KEY",
            "/path",
        ] {
            assert!(description.contains(field));
        }
        assert!(!description.contains("spoofed"));
    }
}
