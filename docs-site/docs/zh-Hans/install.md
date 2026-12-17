# 安装

VaultCenter 面向 Linux x86-64 发布。安装包可从 [GitHub 发布页面](https://github.com/DanielMendesSensei/VaultCenter/releases)获取，并始终附带一个 `SHA256SUMS` 文件，用来核对下载内容。

!!! tip "想让 AI 来安装？"
    如果你在用能运行命令的智能体，例如 Claude Code 或 Codex，可以复制[安装请求](ai-setup.md)并粘贴到对话中。它会完成本页的各个步骤，并在只有你能操作的地方停下来。

## 系统要求 {#requisitos}

| 项目 | 用途 |
| --- | --- |
| glibc 2.39 或更高版本的 Linux x86-64 | 已发布的构建需要这个版本。Fedora 40+、Ubuntu 24.04+ 和 Debian 13+ 均满足。 |
| 已解锁 Secret Service 的图形会话，例如 GNOME Keyring | 保存本地密钥库的加密密钥。没有密钥环时，应用拒绝保存值。 |
| Zenity | 系统确认窗口和 MCP 的项目选择器。RPM 和 DEB 包会自动作为依赖安装。 |
| AWS CLI v2（可选） | 仅用于连接 AWS 账户、列出配置文件和打开登录页面。 |
| Python 3 和用户级 systemd（可选） | 仅用于[自动备份到 S3](s3-backup.md)和[本地程序启动器](local-apps.md)。 |

## 选择安装包 {#escolher-o-pacote}

| 文件 | 内容 |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | 面向 Fedora 及其衍生版的桌面版。同时包含命令行工具和位于 `/usr/lib/vaultcenter/bin` 的可选程序。 |
| `VaultCenter_<versão>_amd64.deb` | 面向 Debian 和 Ubuntu 的相同内容。 |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | 不带安装程序的完整包：`vaultcenter-desktop`、`vaultcenter`、`vaultcenter-app`、`vaultcenter-backup`、`vaultcenter-rotate`、`vaultcenter-session`、S3 脚本和 systemd 单元。 |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | 作为 Codex 和 ChatGPT Desktop 本地插件的 MCP App。在 Claude 中，同样的卡片由 `vaultcenter mcp` 服务器提供，无需额外的包。参见[智能体与 MCP](agents.md#widget-e-revisao-em-lote)。 |
| `SHA256SUMS` | 以上所有文件的校验和。 |

## 核对下载内容 {#conferir-os-downloads}

把 `SHA256SUMS` 下载到与安装包相同的文件夹，然后运行：

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

每个下载的文件都必须显示 `OK`。校验和能确认副本完整，但不能说明它由谁制作。这些安装包由作者在本地编译，没有数字签名。[分发](security.md#distribuicao)一节说明了在有认证证明时如何核对。

## 安装 {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.2-1.x86_64.rpm
    ```

=== "Debian 和 Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.2_amd64.deb
    ```

=== "完整包 (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.2-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.2-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    请确认 `~/.local/bin` 在 `PATH` 中。桌面版用 `vaultcenter-desktop` 打开。

请把 `0.7.2` 换成你下载的版本。安装后，从应用菜单打开 VaultCenter，并按照[快速入门](quickstart.md)操作。

!!! note "RPM 和 DEB 包中的命令行工具"
    系统包把命令行工具放在 `/usr/lib/vaultcenter/bin`，不在 `PATH` 中。要在终端使用 `vaultcenter`，请在你的主目录中创建一个链接：

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## 更新 {#atualizar}

直接用新包覆盖安装即可。目录、密码、项目和关联都会保留。大版本更新之前，请创建一份[加密备份](local-vault.md#criar-uma-copia)。每个版本的说明见[版本](releases.md)。

## 文件保存在哪里 {#onde-ficam-os-arquivos}

在 Linux 上，目录位于 `~/.local/share/vaultcenter`；如果定义了 `$XDG_DATA_HOME`，则位于 `$XDG_DATA_HOME/vaultcenter`。要让两个安装互相独立，请在打开应用或命令行之前，把 `VAULTCENTER_HOME` 设为一个绝对路径。[本地密钥库指南](local-vault.md#recuperar-em-outro-computador)给出了一个示例。

## 从源代码编译 {#compilar}

安装稳定版 Rust、Node.js 22.12 或 22 系列中更新的版本，以及 [Tauri 2 的先决条件](https://v2.tauri.app/start/prerequisites/)。在 Linux 上，还要安装 D-Bus、WebKitGTK 4.1 和 GTK 3 的开发文件。

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

要生成 Linux x86-64 的安装包，请在项目根目录运行下面的命令。路径映射变量可以避免你的主目录路径被写入二进制文件。

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

可执行文件位于 `target/release`。`$out` 文件夹会得到四个安装包和 `SHA256SUMS`。如果只要命令行工具、不要桌面版：

```sh
cargo install --locked --path cli
```

## 卸载 {#desinstalar}

系统中的包名是 `vault-center`。用 `sudo dnf remove vault-center` 或 `sudo apt remove vault-center` 移除。位于 `~/.local/share/vaultcenter` 的目录和密钥环中的条目会留在电脑上。删除该文件夹之前，请确认你有可恢复的备份：没有备份，这些值就找不回来。
