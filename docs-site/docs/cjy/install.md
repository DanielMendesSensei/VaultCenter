# 安装

VaultCenter 发布嘞是 Linux x86-64 版本。安装包在 [GitHub 嘞发布页](https://github.com/DanielMendesSensei/VaultCenter/releases)下载，每回都带一个 `SHA256SUMS` 文件，用来核对下载嘞文件。

!!! tip "想让 AI 帮你装？"
    你要是用能跑命令嘞智能体，比如 Claude Code 或者 Codex，就把[安装请求](ai-setup.md)复制下来，粘贴到对话里。它会把这一页上嘞步骤做完，碰到只有你能做嘞地方就停下来。

## 系统要求 {#requisitos}

| 项目 | 干甚用 |
| --- | --- |
| Linux x86-64，glibc 2.39 或者更新 | 发布嘞构建要求这个版本。Fedora 40+、Ubuntu 24.04+ 和 Debian 13+ 都满足。 |
| 图形会话，Secret Service 已解锁，比如 GNOME Keyring | 保存本机密钥库嘞加密密钥。没有密钥环嘞话，应用拒绝保存值。 |
| Zenity | 系统确认窗口，还有 MCP 嘞项目选择器。RPM 和 DEB 包会把它当依赖一起装上。 |
| AWS CLI v2（可选） | 只在连接 AWS 账户、列出配置文件和打开登录嘞时候才用。 |
| Python 3 和用户级 systemd（可选） | 只给 [S3 自动备份](s3-backup.md)和[本地程序启动器](local-apps.md)用。 |

## 选安装包 {#escolher-o-pacote}

| 文件 | 内容 |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | 给 Fedora 和它嘞衍生版用嘞桌面应用。还带着命令行工具和放在 `/usr/lib/vaultcenter/bin` 里嘞可选程序。 |
| `VaultCenter_<versão>_amd64.deb` | 给 Debian 和 Ubuntu 用嘞，内容一样。 |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | 不带安装器嘞完整包：`vaultcenter-desktop`、`vaultcenter`、`vaultcenter-app`、`vaultcenter-backup`、`vaultcenter-rotate`、`vaultcenter-session`、S3 脚本和 systemd 单元。 |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | 作为本地插件给 Codex 和 ChatGPT Desktop 用嘞 MCP App。在 Claude 里，同样嘞卡片由 `vaultcenter mcp` 服务器提供，不用另外装包。见[智能体与 MCP](agents.md#widget-e-revisao-em-lote)。 |
| `SHA256SUMS` | 上面所有文件嘞校验和。 |

## 核对下载嘞文件 {#conferir-os-downloads}

把 `SHA256SUMS` 下载到跟安装包同一个文件夹里，然后运行：

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

每个下载嘞文件后面都得显示 `OK`。校验和只能证明副本完整，说不了是谁做嘞。这些包是作者在本地编译嘞，没有数字签名。要是以后有咧证明文件，怎么核对见[分发](security.md#distribuicao)一节。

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

    看一下 `~/.local/bin` 在不在 `PATH` 里。桌面应用用 `vaultcenter-desktop` 打开。

把 `0.7.2` 换成你下载嘞版本号。装完以后，从应用菜单里打开 VaultCenter，照着[快速上手](quickstart.md)往下走。

!!! note "RPM 和 DEB 包里嘞命令行工具"
    系统包把命令行工具放在 `/usr/lib/vaultcenter/bin`，不在 `PATH` 里。想在终端里用 `vaultcenter`，在你嘞用户目录里建一个链接：

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## 更新 {#atualizar}

把新包直接装到旧版本上头。数据库、密码、项目和关联都还在原处。大版本更新之前，先建一份[加密备份](local-vault.md#criar-uma-copia)。每个版本嘞说明见[版本](releases.md)。

## 文件放在哪 {#onde-ficam-os-arquivos}

在 Linux 上，数据库放在 `~/.local/share/vaultcenter`，要是定义咧 `$XDG_DATA_HOME`，就放在 `$XDG_DATA_HOME/vaultcenter`。想让两套安装分开，打开应用或者命令行工具之前，先把 `VAULTCENTER_HOME` 设成一个绝对路径。[本机密钥库指南](local-vault.md#recuperar-em-outro-computador)里有个例子。

## 从源码编译 {#compilar}

装上稳定版 Rust、Node.js 22.12 或者 22 系列里更新嘞版本，还有 [Tauri 2 嘞前置条件](https://v2.tauri.app/start/prerequisites/)。在 Linux 上，还得装 D-Bus、WebKitGTK 4.1 和 GTK 3 嘞开发文件。

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

要生成 Linux x86-64 嘞安装包，在项目根目录运行下面嘞命令。这些映射变量能防止你用户目录嘞路径被写进二进制文件。

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

可执行文件放在 `target/release`。`$out` 文件夹里有四个包和 `SHA256SUMS`。只要命令行工具、不要桌面应用嘞话：

```sh
cargo install --locked --path cli
```

## 卸载 {#desinstalar}

系统里嘞包名是 `vault-center`。用 `sudo dnf remove vault-center` 或者 `sudo apt remove vault-center` 卸掉。`~/.local/share/vaultcenter` 里嘞数据库和密钥环里嘞条目还留在电脑上。删这个文件夹之前，先确认你有能恢复嘞备份：没有嘞话，这些值就回不来咧。
