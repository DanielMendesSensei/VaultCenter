//! Local owner controls only. Never expose these operations via MCP.
use anyhow::{bail, ensure, Result};
use clap::{Parser, Subcommand};
use std::io::{self, IsTerminal, Write};
use vaultcenter_core::{access, rotation};
use zeroize::Zeroizing;

#[derive(Parser)]
#[command(
    name = "vaultcenter-rotate",
    version,
    about = "Agendador local e autorização de rotação para contas de serviço"
)]
struct Args {
    #[command(subcommand)]
    action: Action,
}

#[derive(Subcommand)]
enum Action {
    /// Executa apenas políticas vencidas já autorizadas. Não aceita credenciais.
    Tick {
        /// Mostra só contagens, sem nomes, no Linux com sessão gráfica.
        #[arg(long)]
        notify: bool,
    },
    /// Cria uma nova referência exclusiva, sem adotar ou revogar chaves preexistentes.
    EnableOpenai {
        #[arg(long)]
        alias: String,
        #[arg(long)]
        project: String,
        #[arg(long)]
        service_account: String,
        /// Repita a opção. Inclua api.model.read para a verificação sem inferência.
        #[arg(long = "scope", required = true)]
        scopes: Vec<String>,
        #[arg(long, default_value_t = 30)]
        interval_days: i64,
        #[arg(long, default_value_t = 45)]
        lifetime_days: i64,
        #[arg(long, default_value_t = 7)]
        warning_days: i64,
    },
    /// Apaga a autorização administrativa deste computador, sem revogar no provedor.
    DisableOpenai {
        #[arg(long)]
        alias: String,
    },
}

fn consent(word: &str) -> Result<Zeroizing<String>> {
    ensure!(
        io::stdin().is_terminal() && io::stdout().is_terminal() && io::stderr().is_terminal(),
        "A autorização requer um terminal local interativo."
    );
    print!("Digite {word} para confirmar ou Enter para cancelar. ");
    io::stdout().flush()?;
    let mut response = String::new();
    io::stdin().read_line(&mut response)?;
    ensure!(response.trim() == word, "Operação cancelada.");
    let file = access::password_file()?;
    for attempt in 1..=3 {
        let password = Zeroizing::new(rpassword::prompt_password(
            "Senha local do VaultCenter (oculta): ",
        )?);
        match access::authenticate(&file, &password, false) {
            Ok(()) => return Ok(password),
            Err(e) if e.is::<access::IncorrectPassword>() && attempt < 3 => {
                eprintln!("Senha incorreta. Tente novamente.");
                std::thread::sleep(std::time::Duration::from_secs(attempt));
            }
            Err(e) => return Err(e),
        }
    }
    bail!("Operação cancelada.")
}

#[tokio::main]
async fn main() -> Result<()> {
    match Args::parse().action {
        Action::Tick { notify } => {
            let summary = rotation::tick().await?;
            println!("{}", serde_json::to_string(&summary)?);
            if notify && summary.alerts + summary.failed + summary.pending > 0 {
                #[cfg(target_os = "linux")]
                {
                    let text = format!(
                        "{} alerta(s), {} pendência(s), {} falha(s). Confira a aba Chaves.",
                        summary.alerts, summary.pending, summary.failed
                    );
                    let _ = std::process::Command::new("/usr/bin/notify-send")
                        .args(["--app-name=VaultCenter", "VaultCenter", &text])
                        .status();
                }
            }
            ensure!(
                summary.failed == 0,
                "Revise as rotações suspensas no VaultCenter."
            );
        }
        Action::EnableOpenai {
            alias,
            project,
            service_account,
            scopes,
            interval_days,
            lifetime_days,
            warning_days,
        } => {
            let plan = rotation::Enrollment {
                alias,
                project,
                service_account,
                scopes,
                interval_days,
                lifetime_days,
                warning_days,
            };
            let path = plan.path()?;
            println!("OpenAI · nova referência local {path}\nProjeto {} · conta de serviço {}\nPermissões solicitadas {:?}",
                plan.project,plan.service_account,plan.scopes);
            println!("Emissão imediata. Troca a cada {interval_days} dias, validade de {lifetime_days} dias e aviso {warning_days} dias antes.");
            println!("O VaultCenter guardará a chave administrativa criptografada nesta instalação até a desativação.");
            println!("A autorização continua com o app bloqueado. Use uma conta dedicada. Vínculos só para consumidores controlados.");
            println!("A listagem de modelos valida autenticação, sem testar inferência. A revogação exige um comando bem-sucedido por projeto e ambiente na nova versão.");
            println!("Reinicie os demais processos antes da revogação. Um comando bem-sucedido não comprova a migração de todos eles.");
            println!("A expiração no provedor continua valendo mesmo com o computador desligado ou em caso de falha.");
            let password = consent("ATIVAR")?;
            let admin = Zeroizing::new(rpassword::prompt_password(
                "Chave administrativa OpenAI (oculta, somente neste terminal): ",
            )?);
            let path = rotation::enroll_openai(plan, &password, admin).await?;
            println!("Referência criada e verificada em {path}. Vincule os projetos no app e valide seus comandos.");
        }
        Action::DisableOpenai { alias } => {
            ensure!(
                alias.len() <= 48
                    && alias
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')),
                "Nome inválido."
            );
            println!("Desativar rotação para {alias} e apagar a autorização administrativa local. As chaves já emitidas continuam no provedor.");
            let pass = consent("DESATIVAR")?;
            rotation::disable_openai(&alias, &pass)?;
            println!("Autorização removida. Revise as chaves existentes diretamente no provedor.");
        }
    }
    Ok(())
}
