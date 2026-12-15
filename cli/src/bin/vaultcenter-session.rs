//! Owner-only terminal launcher. It is never registered as an MCP tool.
use anyhow::{ensure, Result};
use clap::Parser;
use std::io::{self, IsTerminal, Write};
use vaultcenter_core::{access, temporary};
use zeroize::Zeroizing;

#[derive(Parser)]
#[command(
    name = "vaultcenter-session",
    version,
    about = "Executa uma tarefa local silenciosa com credenciais AWS temporárias. Requer o terminal do dono do cofre."
)]
struct Args {
    /// Espaço AWS já conectado ao VaultCenter.
    #[arg(short, long)]
    workspace: String,
    /// Função IAM da mesma conta. Sem ela, use um perfil temporário com até 60 min restantes.
    #[arg(long)]
    role_arn: Option<String>,
    /// Duração do AssumeRole em minutos (15 a 60, padrão 15).
    #[arg(long, requires = "role_arn", value_parser = clap::value_parser!(u16).range(15..=60))]
    minutes: Option<u16>,
    /// Caminho absoluto e argumentos separados, sem valores secretos.
    #[arg(last = true, required = true, num_args = 1.., value_name = "PROGRAMA E ARGUMENTOS")]
    command: Vec<String>,
}

fn main() -> Result<()> {
    let args = Args::parse();
    ensure!(
        io::stdin().is_terminal() && io::stdout().is_terminal() && io::stderr().is_terminal(),
        "Use o terminal interativo local do dono do cofre."
    );
    // Only the profile stored in the selected workspace may choose the account.
    // This standalone process has not started any worker threads yet.
    for (key, _) in std::env::vars_os() {
        if key
            .to_string_lossy()
            .to_ascii_uppercase()
            .starts_with("AWS_")
        {
            std::env::remove_var(key);
        }
    }
    std::env::set_var("AWS_IGNORE_CONFIGURED_ENDPOINT_URLS", "true");
    std::env::set_var("AWS_EC2_METADATA_DISABLED", "true");
    ensure!(
        access::configured(&access::password_file()?)?,
        "Configure sua senha local no VaultCenter."
    );
    let review = temporary::review(&args.workspace, args.role_arn, args.minutes, args.command)?;
    println!("{}", review.description());
    println!("O programa e seus descendentes podem usar a sessão AWS. O prefixo do SSM não limita as permissões do IAM.");
    println!(
        "Entrada e saídas do programa serão descartadas. A autorização vale para esta execução."
    );
    print!("Digite EXECUTAR para confirmar ou Enter para cancelar: ");
    io::stdout().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    ensure!(answer.trim() == "EXECUTAR", "Cancelado.");
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let status = runtime.block_on(review.execute(|attempt| {
        if attempt > 1 {
            eprintln!("Senha incorreta. Tentativa {attempt} de 3. Enter cancela.");
        }
        Ok(Zeroizing::new(rpassword::prompt_password(
            "Senha local do VaultCenter (oculta): ",
        )?))
    }))?;
    println!("Tarefa encerrada com código {status}.");
    std::process::exit(status);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_requires_aws_workspace_and_explicit_command_boundary() {
        for invalid in [
            vec!["--", "/bin/true"],
            vec!["-w", "teste", "/bin/true"],
            vec!["-w", "teste", "--minutes", "15", "--", "/bin/true"],
            vec![
                "-w",
                "teste",
                "--role-arn",
                "teste",
                "--minutes",
                "61",
                "--",
                "/bin/true",
            ],
            vec![
                "-w",
                "teste",
                "--role-arn",
                "teste",
                "--minutes",
                "14",
                "--",
                "/bin/true",
            ],
        ] {
            assert!(Args::try_parse_from(std::iter::once("session").chain(invalid)).is_err());
        }
        let parsed =
            Args::try_parse_from(["session", "-w", "teste", "--", "/bin/program", "--help"])
                .unwrap();
        assert_eq!(parsed.command, ["/bin/program", "--help"]);
    }
}
