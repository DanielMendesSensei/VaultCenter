//! Local owner review. This binary has no MCP entry point.
#[cfg(target_os = "linux")]
fn main() -> anyhow::Result<()> {
    use anyhow::{bail, ensure};
    use std::{
        env,
        io::{self, IsTerminal, Write},
        path::Path,
    };
    use vaultcenter_core::{access, apps};
    use zeroize::Zeroizing;
    let a: Vec<String> = env::args().skip(1).collect();
    if a.as_slice() == ["--version"] {
        println!("vaultcenter-app {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let password = || -> anyhow::Result<Zeroizing<String>> {
        ensure!(
            io::stdin().is_terminal() && io::stdout().is_terminal() && io::stderr().is_terminal(),
            "Use o terminal local."
        );
        let file = access::password_file()?;
        for attempt in 1..=3 {
            let secret = Zeroizing::new(rpassword::prompt_password(
                "Senha local do VaultCenter (oculta): ",
            )?);
            ensure!(!secret.is_empty(), "Cancelado. Nenhuma alteração.");
            match access::authenticate(&file, &secret, false) {
                Ok(()) => return Ok(secret),
                Err(err) if err.is::<access::IncorrectPassword>() && attempt < 3 => {
                    drop(secret);
                    eprintln!("Senha incorreta. Tentativa {} de 3. Pressione Enter sem digitar para cancelar.",attempt+1);
                    std::thread::sleep(std::time::Duration::from_secs(attempt));
                }
                Err(err) => return Err(err),
            }
        }
        bail!("Operação cancelada.")
    };
    match a.first().map(String::as_str) {
        Some("status") if a.len()==1 => apps::status(),
        Some("run") if a.len()>=2 && (a.len()==2 || a[2]=="--") => {
            let code=apps::run(&a[1],a.get(3..).unwrap_or_default())?;
            std::process::exit(code);
        },
        Some("revoke") if a.len()==2 => apps::revoke(&a[1],&password()?),
        Some(action @ ("review"|"approve")) if a.len()>=2 => {
            ensure!(a[2..].iter().all(|s|s.starts_with("--add-id=")||matches!(s.as_str(),"--details"|"--checks-only"|"--compare"|"--until-revoked")),"Opção inválida.");
            let has=|opt:&str| a[2..].iter().any(|s|s==opt);
            let mut review=apps::review(Path::new(&a[1]),has("--checks-only"))?;
            let additional: Vec<_>=a[2..].iter().filter_map(|s|s.strip_prefix("--add-id=")).collect();
            if !additional.is_empty() {
                ensure!(!has("--compare") && !has("--checks-only"),"Use um plano completo e exclusivo do projeto.");
                review.include_identifiers(&additional)?;
            }
            review.describe(has("--details"));
            let unlimited=has("--until-revoked");
            println!("\nValidade: {}. Revogue com vaultcenter-app revoke --all.",if unlimited {"até revogar"}else{"24 horas"});
            println!("Só os adaptadores aprovados recebem os valores. Eles e seus processos filhos precisam ser de confiança. Esta permissão é independente do MCP.");
            if has("--compare"){println!("Todos os valores serão comparados com os arquivos de origem, sem exibi-los.");}
            if action=="review" {return Ok(());}
            print!("Digite ATIVAR para autorizar, DETALHES para conferir os caminhos ou Enter para cancelar: ");
            io::stdout().flush()?;
            ensure!(io::stdin().is_terminal() && io::stdout().is_terminal(),"Use o terminal local.");
            let mut answer=String::new();
            io::stdin().read_line(&mut answer)?;
            if answer.trim()=="DETALHES"{
                review.describe(true);
                print!("Digite ATIVAR para autorizar ou Enter para cancelar: ");
                io::stdout().flush()?;
                answer.clear();
                io::stdin().read_line(&mut answer)?;
            }
            ensure!(answer.trim()=="ATIVAR","Cancelado.");
            apps::approve(review,&password()?,unlimited,has("--compare"))?;
            println!("Autorização local concluída.");
            Ok(())
        },
        _=>bail!("Uso: vaultcenter-app review|approve PLANO [--details] [--checks-only] [--compare] [--until-revoked] [--add-id=NOME] | status | run ID [-- argumentos] | revoke ID|--all"),
    }
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("Este adaptador requer Linux.");
    std::process::exit(1);
}
