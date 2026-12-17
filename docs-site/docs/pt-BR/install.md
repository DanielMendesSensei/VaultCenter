# Instalação

O VaultCenter é distribuído para Linux x86-64. Os pacotes saem da [página de versões no GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), sempre com um arquivo `SHA256SUMS` para conferir os downloads.

!!! tip "Prefere que a IA instale?"
    Se você usa um agente que roda comandos, como Claude Code ou Codex, copie o [pedido de instalação](ai-setup.md) e cole na conversa. Ele faz os passos desta página e para onde só você pode agir.

## Requisitos {#requisitos}

| Item | Para quê |
| --- | --- |
| Linux x86-64 com glibc 2.39 ou mais nova | Os builds publicados exigem essa versão. Fedora 40+, Ubuntu 24.04+ e Debian 13+ atendem. |
| Sessão gráfica com Secret Service desbloqueado, como o GNOME Keyring | Guarda a chave de criptografia do cofre local. Sem chaveiro, o app recusa salvar valores. |
| Zenity | Janelas de confirmação do sistema e o seletor de projeto do MCP. Os pacotes RPM e DEB já instalam como dependência. |
| AWS CLI v2 (opcional) | Só para conectar contas AWS, listar perfis e abrir o login. |
| Python 3 e systemd de usuário (opcional) | Só para o [backup automático no S3](s3-backup.md) e para o [iniciador de programas locais](local-apps.md). |

## Escolher o pacote {#escolher-o-pacote}

| Arquivo | Conteúdo |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Desktop para Fedora e derivados. Traz também a CLI e os programas opcionais em `/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | O mesmo conteúdo para Debian e Ubuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | Pacote completo sem instalador: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, scripts do S3 e unidades do systemd. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | O MCP App como plugin local para o Codex e o ChatGPT Desktop. No Claude, o mesmo cartão vem do servidor `vaultcenter mcp`, sem pacote extra. Veja [Agentes e MCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | Somas de verificação de todos os arquivos acima. |

## Conferir os downloads {#conferir-os-downloads}

Baixe o `SHA256SUMS` na mesma pasta dos pacotes e rode:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

Cada arquivo baixado precisa aparecer com `OK`. A soma confirma que a cópia está íntegra, mas não diz quem a produziu. Os pacotes são compilados localmente pelo autor e não têm assinatura digital. A seção [Distribuição](security.md#distribuicao) explica como conferir uma atestação quando houver.

## Instalar {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.3-1.x86_64.rpm
    ```

=== "Debian e Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.3_amd64.deb
    ```

=== "Pacote completo (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.3-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.3-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    Confira se `~/.local/bin` está no `PATH`. O desktop abre com `vaultcenter-desktop`.

Troque `0.7.3` pela versão que você baixou. Depois de instalar, abra o VaultCenter pelo menu de aplicativos e siga os [primeiros passos](quickstart.md).

!!! note "CLI nos pacotes RPM e DEB"
    Os pacotes do sistema colocam a CLI em `/usr/lib/vaultcenter/bin`, fora do `PATH`. Para usar `vaultcenter` no terminal, crie um link na sua pasta pessoal:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## Atualizar {#atualizar}

Instale o pacote novo por cima do anterior. O catálogo, a senha, os projetos e os vínculos continuam onde estavam. Antes de uma atualização grande, crie um [backup criptografado](local-vault.md#criar-uma-copia). As notas de cada versão estão em [Versões](releases.md).

## Onde ficam os arquivos {#onde-ficam-os-arquivos}

No Linux, o catálogo fica em `~/.local/share/vaultcenter`, ou em `$XDG_DATA_HOME/vaultcenter` quando essa variável está definida. Para manter duas instalações separadas, defina `VAULTCENTER_HOME` com um caminho absoluto antes de abrir o app ou a CLI. O [guia do cofre local](local-vault.md#recuperar-em-outro-computador) mostra um exemplo.

## Compilar a partir do código {#compilar}

Instale Rust estável, Node.js 22.12 ou mais novo da série 22 e os [pré-requisitos do Tauri 2](https://v2.tauri.app/start/prerequisites/). No Linux, instale também os arquivos de desenvolvimento do D-Bus, do WebKitGTK 4.1 e do GTK 3.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Para gerar os pacotes Linux x86-64, rode na raiz do projeto. As variáveis de mapeamento impedem que o caminho da sua pasta pessoal fique gravado nos binários.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

Os executáveis ficam em `target/release`. A pasta `$out` recebe os quatro pacotes e o `SHA256SUMS`. Só a CLI, sem o desktop:

```sh
cargo install --locked --path cli
```

## Desinstalar {#desinstalar}

O nome do pacote no sistema é `vault-center`. Remova com `sudo dnf remove vault-center` ou `sudo apt remove vault-center`. O catálogo em `~/.local/share/vaultcenter` e a entrada no chaveiro continuam no computador. Antes de apagar essa pasta, confira se você tem um backup recuperável: sem ele, os valores não voltam.
