use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "vaultcenter",
    version,
    about = "Segredos por conta e projeto, sem valores na linha de comando.",
    after_help = "Use 'vaultcenter list' para o cofre local ou 'vaultcenter demo' para experimentar com dados fictícios. Operações protegidas pedem sua senha no terminal."
)]
pub struct Cli {
    /// Espaço do VaultCenter. O padrão é o cofre local. Para a AWS, escolha -w.
    #[arg(short, long, global = true)]
    pub workspace: Option<String>,
    /// Projeto cadastrado no VaultCenter.
    #[arg(short, long, global = true)]
    pub project: Option<String>,
    /// Ambiente do projeto.
    #[arg(short, long, global = true, default_value = "dev")]
    pub env: String,
    /// Emite JSON compacto em vez de formatado.
    #[arg(long, global = true)]
    pub json: bool,
    #[command(subcommand)]
    pub action: Action,
}

#[derive(Args)]
pub struct Task {
    /// Executável e argumentos exatos, após --. Sem shell intermediário.
    #[arg(required = true, last = true, num_args = 1..)]
    pub command: Vec<String>,
}

#[derive(Subcommand)]
pub enum Manifest {
    /// Cria vault.toml com os vínculos cadastrados de todos os ambientes locais.
    Write,
    /// Confere o manifesto e mostra os vínculos que substituirão os de um ambiente.
    Apply {
        /// Grava os vínculos após a revisão. Não importa autorizações de tarefas.
        #[arg(long)]
        confirm: bool,
    },
}

#[derive(Subcommand)]
pub enum Action {
    /// Inicializa a demonstração isolada, sem acessar a AWS.
    Demo,
    /// Lista os perfis locais da AWS.
    Profiles,
    /// Inicia a autenticação no navegador. Use --sso para o IAM Identity Center.
    Login {
        #[arg(long)]
        profile: String,
        #[arg(long)]
        region: String,
        #[arg(long)]
        sso: bool,
    },
    /// Confere via STS a conta do perfil selecionado.
    Identify {
        #[arg(long)]
        profile: String,
        #[arg(long)]
        region: String,
    },
    /// Lista os espaços cadastrados.
    Workspaces,
    /// Vincula -w a uma conta, região e prefixo, após validar a sessão AWS.
    Connect {
        #[arg(long)]
        profile: String,
        #[arg(long)]
        account: String,
        #[arg(long)]
        region: String,
        #[arg(long)]
        prefix: String,
        /// Opcional. Informe o ARN completo para exigir esta chave KMS no espaço.
        #[arg(long)]
        kms_key_id: Option<String>,
    },
    /// Lista somente metadados dos parâmetros.
    List,
    /// Compara em memória até 60 chaves vinculadas. Exibe apenas caminhos duplicados.
    Compare {
        /// Autoriza a leitura descriptografada das chaves vinculadas deste espaço.
        #[arg(long, required = true)]
        confirm: bool,
    },
    /// Cria uma chave ou grava nova versão. Lê o valor sem eco.
    Save {
        path: String,
        /// Número da versão atual. Zero aceita somente criação.
        #[arg(long, default_value_t = 0)]
        expected_version: u64,
        /// Lê da entrada padrão, retirando uma quebra de linha final.
        #[arg(long)]
        stdin: bool,
    },
    /// Lista versões disponíveis, sem os valores.
    History { path: String },
    /// Restaura uma versão antiga como nova versão.
    Restore {
        path: String,
        #[arg(long)]
        version: u64,
        #[arg(long)]
        expected_version: u64,
        #[arg(long, required = true)]
        confirm: bool,
    },
    /// Lista os projetos e os vínculos locais.
    Projects,
    /// Cadastra a pasta atual para -w, -p e -e.
    Init,
    /// Acrescenta vínculos NOME=/caminho. Mudanças revogam aprovações.
    Bind {
        #[arg(required = true)]
        bindings: Vec<String>,
        /// Permite substituir um caminho já vinculado.
        #[arg(long)]
        replace: bool,
    },
    /// Remove o vínculo local sem apagar o segredo.
    Unbind {
        #[arg(required = true)]
        names: Vec<String>,
    },
    /// Troca referências com vault.toml na pasta atual, sempre explicitamente.
    Manifest {
        #[command(subcommand)]
        op: Manifest,
    },
    /// Lista arquivos .env regulares da pasta atual, sem abri-los.
    Scan,
    /// Mostra nomes e duplicatas. Só grava com --apply e --map explícitos.
    Import {
        #[arg(default_value = ".env")]
        file: PathBuf,
        #[arg(long = "map", value_name = "NOME=/caminho")]
        mappings: Vec<String>,
        /// Grava somente as variáveis selecionadas e vincula ao projeto.
        #[arg(long, requires = "mappings")]
        apply: bool,
    },
    /// Verifica ausências e versões desatualizadas. Código 2 se houver pendências.
    Doctor,
    /// Exporta valores em texto simples em um arquivo novo, com permissão restrita.
    Export {
        file: PathBuf,
        #[arg(long, required = true)]
        confirm: bool,
    },
    /// Cria uma cópia criptografada de todas as versões do cofre local.
    Backup { file: PathBuf },
    /// Restaura uma cópia criptografada em um cofre local vazio.
    Recover { file: PathBuf },
    /// Autoriza um comando exato por tempo limitado após revisão no terminal.
    Approve {
        /// Validade em minutos. A autorização funciona mesmo com a janela bloqueada.
        #[arg(long, default_value_t = 60, value_parser = clap::value_parser!(u16).range(1..=1440))]
        ttl_minutes: u16,
        #[command(flatten)]
        task: Task,
    },
    /// Revoga a autorização de um comando exato.
    Revoke(Task),
    /// Executa uma tarefa aprovada. Sem terminal interativo, limita o ambiente e descarta a saída.
    Run(Task),
    /// Mostra os eventos locais sem revelar valores.
    Audit,
    /// Registra um pedido na atividade local do dono, sem conceder acesso.
    Request { name: String },
    /// Inicia MCP stdio neste projeto. Sem comando fixo não oferece execução.
    Mcp {
        /// Mapa privado absoluto de pastas e projetos locais (dev, sem tarefas).
        #[arg(long, value_name = "ARQUIVO")]
        project_map: Option<PathBuf>,
        /// Abre um seletor local Linux a cada proposta, sem usar a pasta atual.
        #[arg(long, requires = "project_map")]
        choose_project: bool,
        /// Executável e argumentos exatos já aprovados. O agente não os recebe.
        #[arg(last = true, num_args = 1..)]
        command: Vec<String>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn command_contract() {
        Cli::command().debug_assert();
        let run = Cli::try_parse_from([
            "vaultcenter",
            "-w",
            "dev",
            "run",
            "--",
            "tool",
            "--env",
            "other",
            "test alpha",
        ])
        .unwrap();
        let Action::Run(task) = run.action else {
            panic!()
        };
        assert_eq!(task.command, ["tool", "--env", "other", "test alpha"]);
        assert_eq!(run.env, "dev");
        for ttl in ["0", "1441"] {
            assert!(Cli::try_parse_from([
                "vaultcenter",
                "approve",
                "--ttl-minutes",
                ttl,
                "--",
                "tool"
            ])
            .is_err());
        }
        let approval = Cli::try_parse_from(["vaultcenter", "approve", "--", "tool"]).unwrap();
        assert!(matches!(
            approval.action,
            Action::Approve {
                ttl_minutes: 60,
                ..
            }
        ));
        assert!(
            Cli::try_parse_from(["vaultcenter", "backup", "copy", "--passphrase", "dummy"])
                .is_err()
        );
        assert!(
            Cli::try_parse_from(["vaultcenter", "recover", "copy", "--password", "dummy"]).is_err()
        );
        assert!(Cli::try_parse_from(["vaultcenter", "import", "--apply"]).is_err());
        assert!(Cli::try_parse_from(["vaultcenter", "export", ".env"]).is_err());
        assert!(Cli::try_parse_from(["vaultcenter", "compare", "-w", "demo"]).is_err());
        assert!(Cli::try_parse_from(["vaultcenter", "save", "/scope/key", "a-value"]).is_err());
    }
}
