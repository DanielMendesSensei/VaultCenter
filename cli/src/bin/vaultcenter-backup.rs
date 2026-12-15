//! Local terminal enrollment and offline, encrypted export only.
#[cfg(target_os = "linux")]
mod linux {
    use anyhow::{bail, ensure, Result};
    use std::{
        env,
        io::{self, IsTerminal, Write},
        path::Path,
        thread::sleep,
        time::Duration,
    };
    use vaultcenter_core::{access, portable};
    use zeroize::Zeroizing;

    fn tty() -> Result<()> {
        ensure!(
            io::stdin().is_terminal() && io::stdout().is_terminal() && io::stderr().is_terminal(),
            "Confirme a autorização no terminal local."
        );
        Ok(())
    }

    fn hidden(prompt: &str) -> Result<Zeroizing<String>> {
        let input = Zeroizing::new(rpassword::prompt_password(prompt)?);
        ensure!(!input.is_empty(), "Operação cancelada.");
        Ok(input)
    }

    fn approved(action: impl FnOnce(portable::Approval<'_>) -> Result<()>) -> Result<()> {
        tty()?;
        for attempt in 1..=3 {
            let password = hidden("Senha local do VaultCenter (oculta): ")?;
            match portable::authenticate(&password) {
                Ok(approval) => return action(approval),
                Err(err) if err.is::<access::IncorrectPassword>() && attempt < 3 => {
                    eprintln!("Senha incorreta. Tentativa {} de 3.", attempt + 1);
                    sleep(Duration::from_secs(attempt));
                }
                Err(err) => return Err(err),
            }
        }
        bail!("Autorização cancelada.")
    }

    fn enable(destination: &str, source: &str) -> Result<()> {
        tty()?;
        portable::validate_destination(destination)?;
        ensure!(
            Path::new(source).is_absolute() && !source.chars().any(char::is_control),
            "Selecione a cópia de referência pelo caminho absoluto."
        );
        println!("VaultCenter • Autorizar backup automático até revogação");
        println!("Destino autorizado: {destination}");
        println!("Cópia de referência: {source:?}");
        println!("Todas as chaves e versões locais serão incluídas nas cópias criptografadas.");
        println!("O chaveiro protegerá uma chave derivada capaz de abrir a série automática.");
        println!("A senha local e a frase não serão salvas. Guarde a frase separadamente.");
        println!("Para revogar, execute vaultcenter-backup revoke. Enter vazio cancela.");
        print!("Digite ATIVAR para autorizar: ");
        io::stdout().flush()?;
        let mut answer = Zeroizing::new(String::new());
        io::stdin().read_line(&mut answer)?;
        ensure!(answer.trim() == "ATIVAR", "Autorização cancelada.");
        approved(|approval| {
            for attempt in 1..=3 {
                let phrase = hidden("Frase de recuperação da cópia de referência (oculta): ")?;
                match approval.enable(destination, Path::new(source), &phrase) {
                    Ok(count) => {
                        println!("Backup automático autorizado. Referências conferidas: {count}.");
                        return Ok(());
                    }
                    Err(err) if attempt < 3 => {
                        eprintln!("{err} Tentativa {} de 3.", attempt + 1);
                        sleep(Duration::from_secs(attempt));
                    }
                    Err(err) => return Err(err),
                }
            }
            bail!("Autorização cancelada.")
        })
    }

    pub fn run() -> Result<()> {
        let args: Vec<_> = env::args().skip(1).collect();
        match args.as_slice() {
            [action] if action == "--version" || action == "-V" => {
                println!("vaultcenter-backup {}", env!("CARGO_PKG_VERSION"));
                Ok(())
            }
            [action, target, source] if action == "enable" => enable(target, source),
            [action, target, output] if action == "export" => {
                let count = portable::export(target, Path::new(output))?;
                println!("{}", serde_json::json!({"count": count}));
                Ok(())
            }
            [action] if action == "revoke" => approved(|approval| {
                approval.revoke()?;
                println!("Autorização local revogada. As cópias anteriores foram preservadas.");
                Ok(())
            }),
            _ => bail!(
                "Uso: vaultcenter-backup enable DESTINO CÓPIA | export DESTINO NOVA-CÓPIA | revoke"
            ),
        }
    }
}

#[cfg(target_os = "linux")]
fn main() {
    if let Err(err) = linux::run() {
        eprintln!("{err}");
        std::process::exit(1);
    }
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("O backup automático requer Linux.");
    std::process::exit(1);
}
