//! The WebView has one permission. Route each request through a session gate
//! and require a system dialog for operations with an external side effect.
use anyhow::{anyhow, bail, ensure, Context, Result};
use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use rand_core::OsRng;
use rfd::{AsyncFileDialog, AsyncMessageDialog, MessageButtons, MessageDialogResult, MessageLevel};
use serde_json::{json, Value};
use std::{
    fs,
    io::Write,
    path::Path,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tauri::Manager;
use vaultcenter_core::{data_dir, provider};
use zeroize::Zeroizing;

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

    fn authorize(&mut self) -> Result<u64> {
        ensure!(self.open(), LOCKED);
        self.last = Some(Instant::now());
        Ok(self.generation)
    }

    fn authenticate(&mut self, file: &Path, password: &str, setup: bool) -> Result<()> {
        ensure!(
            self.retry_at.is_none_or(|t| Instant::now() >= t),
            "Aguarde um momento antes de tentar outra vez."
        );
        ensure!(password.len() <= 1024, "Senha longa demais.");
        if setup {
            ensure!(
                password.trim().chars().count() >= 12,
                "Use pelo menos 12 caracteres na senha local."
            );
            ensure!(
                !file.try_exists()?,
                "Senha já definida. Desbloqueie o VaultCenter."
            );
            let salt = SaltString::generate(&mut OsRng);
            let hash = Argon2::default()
                .hash_password(password.as_bytes(), &salt)
                .map_err(|_| anyhow!("Não foi possível proteger a senha."))?
                .to_string();
            let mut temp =
                tempfile::NamedTempFile::new_in(file.parent().context("Pasta inválida.")?)?;
            temp.write_all(hash.as_bytes())?;
            temp.as_file().sync_all()?;
            temp.persist_noclobber(file)
                .map_err(|_| anyhow!("Não foi possível gravar a configuração local."))?;
        } else {
            let meta = fs::symlink_metadata(file).context("Configure sua senha local.")?;
            ensure!(
                meta.is_file() && meta.len() < 512,
                "Configuração local inválida."
            );
            let raw = fs::read_to_string(file)?;
            let hash =
                PasswordHash::new(&raw).map_err(|_| anyhow!("Configuração de senha inválida."))?;
            if Argon2::default()
                .verify_password(password.as_bytes(), &hash)
                .is_err()
            {
                self.failures = self.failures.saturating_add(1);
                self.retry_at = Some(
                    Instant::now()
                        + Duration::from_secs(1 << self.failures.saturating_sub(1).min(5)),
                );
                bail!("Senha incorreta. Aguarde um momento e tente novamente.");
            }
        }
        self.failures = 0;
        self.retry_at = None;
        self.last = Some(Instant::now());
        Ok(())
    }
}

#[derive(Default, Clone)]
struct Gate {
    state: Arc<Mutex<Session>>,
    clipboard: Arc<Mutex<Option<HeldCopy>>>,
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

fn confirmation(action: &str, data: &Value) -> Option<String> {
    let operation=match action {
        "login"=>"Abrir a autenticação AWS no navegador",
        "addWorkspace"=>"Cadastrar o perfil nesta instalação",
        "save" if data["expectedVersion"]==0=>"Criar parâmetro criptografado na AWS",
        "save"=>"Gravar nova versão na AWS",
        "restore"=>"Restaurar em uma nova versão na AWS",
        "export"=>"Exportar os valores sem criptografia para um arquivo local",
        "import"=>"Importar variáveis selecionadas para a AWS",
        "compare"=>"Comparar até 60 chaves vinculadas nesta conta. Os valores serão lidos em memória. Só caminhos serão exibidos.",
        "approve"=>"Permitir que este comando e os processos filhos recebam as variáveis do projeto",
        "run"=>"Executar o comando aprovado com as variáveis do projeto",
        "bind"=>"Salvar vínculos do projeto e revisar permissões dos comandos",
        _=>return None,
    };
    let fields = [
        ("workspace", "Espaço"),
        ("profile", "Perfil"),
        ("account", "Conta"),
        ("region", "Região"),
        ("prefix", "Prefixo"),
        ("project", "Projeto"),
        ("env", "Ambiente"),
        ("dir", "Diretório"),
        ("path", "Chave"),
        ("file", "Arquivo"),
    ];
    let mut lines = vec![operation.to_owned(), String::new()];
    for (key, label) in fields {
        if let Some(v) = data[key].as_str() {
            lines.push(format!("{label}: {}", v.escape_debug()));
        }
    }
    if let Some(argv) = data["command"].as_array() {
        lines.push(format!("Programa e argumentos: {}", json!(argv)));
    }
    if let Some(bindings) = data["bindings"].as_object() {
        lines.push(format!("Variáveis selecionadas: {}", bindings.len()));
    }
    if let Some(v) = data["version"].as_i64() {
        lines.push(format!("Versão escolhida: {v}"));
    }
    Some(lines.join("\n"))
}

async fn confirm(message: String) -> Result<()> {
    ensure!(
        message.chars().count() <= 3800,
        "A confirmação é muito longa. Divida a operação."
    );
    let response = AsyncMessageDialog::new()
        .set_title("VaultCenter · Confirmação")
        .set_level(MessageLevel::Warning)
        .set_description(message)
        .set_buttons(MessageButtons::OkCancelCustom(
            "Confirmar".into(),
            "Cancelar".into(),
        ))
        .show()
        .await;
    ensure!(
        matches!(response, MessageDialogResult::Ok)
            || matches!(response,MessageDialogResult::Custom(ref s) if s=="Confirmar"),
        "Operação cancelada. Nada foi alterado."
    );
    Ok(())
}

async fn handle(gate: Gate, action: &str, mut data: Value) -> Result<Value> {
    let password = Zeroizing::new(match data.get_mut("password").map(Value::take) {
        Some(Value::String(value)) => value,
        _ => String::new(),
    });
    let file = data_dir()?.join("desktop.phc");
    match action {
        "session" => {
            let open = gate.session()?.open();
            if !open {
                gate.lock();
            }
            return Ok(json!({"locked":!open,"configured":file.try_exists()?}));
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
        return vaultcenter_core::dispatch(action, data).await;
    }
    let ticket = gate.session()?.authorize()?;
    if action == "activity" {
        return Ok(json!({"locked":false}));
    }
    if let Some(prompt) = confirmation(action, &data) {
        confirm(prompt).await?;
        gate.verify(ticket)?;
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
            let dialog = AsyncFileDialog::new();
            let picked = match action {
                "chooseDir" => dialog.pick_folder().await,
                "chooseExport" => {
                    let dialog = match data["dir"].as_str() {
                        Some(dir) if !dir.is_empty() => dialog.set_directory(dir),
                        _ => dialog,
                    };
                    dialog.set_file_name(".env.local").save_file().await
                }
                _ => dialog.pick_file().await,
            };
            gate.verify(ticket)?;
            Ok(json!(
                picked.map(|p| p.path().to_string_lossy().into_owned())
            ))
        }
        "copy" | "reveal" => {
            let g = gate.clone();
            tokio::task::spawn_blocking(move || {
                let mut s = g.session()?;
                ensure!(s.open() && s.generation == ticket, LOCKED);
                s.authenticate(&file, &password, false)
            })
            .await??;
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
        | "audit" | "compare" => {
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
) -> Result<Value, String> {
    handle(gate.inner().clone(), &action, data)
        .await
        .map_err(|e| e.to_string())
}

pub fn start() {
    let app = tauri::Builder::default()
        .manage(Gate::default())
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
    #[test]
    fn lockout_and_idle_are_enforced_in_rust() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("local.phc");
        let mut s = Session::default();
        assert!(s.authorize().is_err());
        s.authenticate(&file, "temporary password", true).unwrap();
        assert!(!fs::read_to_string(&file)
            .unwrap()
            .contains("temporary password"));
        assert!(s.authenticate(&file, "temporary password", true).is_err());
        let t = s.authorize().unwrap();
        s.lock();
        assert!(s.generation != t);
        assert!(s.authenticate(&file, "incorrect", false).is_err());
        assert!(s.authenticate(&file, "temporary password", false).is_err());
        s.retry_at = None;
        s.authenticate(&file, "temporary password", false).unwrap();
        s.last = Some(Instant::now() - IDLE);
        assert!(s.authorize().is_err());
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
            "save",
            &json!({"value":"do-not-display","password":"do-not-display","path":"/safe/path"}),
        )
        .unwrap();
        assert!(!description.contains("do-not-display"));
        assert!(description.contains("/safe/path"));
    }
}
