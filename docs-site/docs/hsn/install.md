# 安装

VaultCenter 发布个是 Linux x86-64 版。安装包放得 [GitHub 个发布页](https://github.com/DanielMendesSensei/VaultCenter/releases)，每回都带一个 `SHA256SUMS` 文件，用来核对下载个文件。

!!! tip "想让 AI 帮你装？"
    要是你用个是能运行命令个智能体，比如 Claude Code 或者 Codex，就复制[安装请求](ai-setup.md)，粘到对话里。它会照这一页个步骤做，碰到只有你才能做个事就停下来。

## 要求 {#requisitos}

| 项目 | 用来做么子 |
| --- | --- |
| Linux x86-64，glibc 2.39 或者更新 | 发布个构建要这个版本。Fedora 40+、Ubuntu 24.04+ 跟 Debian 13+ 都满足。 |
| 带已解锁 Secret Service 个图形会话，比如 GNOME Keyring | 保存本地密钥库个加密密钥。没得密钥环，应用不肯保存值。 |
| Zenity | 系统确认窗口，还有 MCP 个项目选择器。RPM 跟 DEB 包会当依赖自动装上。 |
| AWS CLI v2（可选） | 只有连接 AWS 账户、列出配置文件、打开登录个时候才要。 |
| Python 3 跟用户级 systemd（可选） | 只有 [S3 自动备份](s3-backup.md)跟[本地程序启动器](local-apps.md)才要。 |

## 选安装包 {#escolher-o-pacote}

| 文件 | 内容 |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | 给 Fedora 跟衍生版个桌面应用。还带着 CLI 跟可选程序，放得 `/usr/lib/vaultcenter/bin`。 |
| `VaultCenter_<versão>_amd64.deb` | 同样个内容，给 Debian 跟 Ubuntu。 |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | 不带安装程序个完整包：`vaultcenter-desktop`、`vaultcenter`、`vaultcenter-app`、`vaultcenter-backup`、`vaultcenter-rotate`、`vaultcenter-session`、S3 脚本跟 systemd 单元。 |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | 给 Codex 跟 ChatGPT Desktop 用个本地插件形式个 MCP App。在 Claude 里，同一张卡片由 `vaultcenter mcp` 服务器提供，不用额外个包。见[智能体跟 MCP](agents.md#widget-e-revisao-em-lote)。 |
| `SHA256SUMS` | 上面所有文件个校验和。 |

## 核对下载个文件 {#conferir-os-downloads}

把 `SHA256SUMS` 下载到安装包所在个文件夹，然后运行：

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

每个下载个文件都要显示 `OK`。校验和只能证明这份副本完整，说不出是哪个人做个。安装包由作者在本地编译，没得数字签名。有证明个时候，怎么核对见[分发](security.md#distribuicao)一节。

## 安装 {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.2-1.x86_64.rpm
    ```

=== "Debian 跟 Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.2_amd64.deb
    ```

=== "完整包 (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.2-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.2-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    核对 `~/.local/bin` 在不在 `PATH` 里。桌面应用用 `vaultcenter-desktop` 打开。

把 `0.7.2` 换成你下载个版本。装好哒，从应用菜单打开 VaultCenter，照着[入门](quickstart.md)往下做。

!!! note "RPM 跟 DEB 包里个 CLI"
    系统包把 CLI 放得 `/usr/lib/vaultcenter/bin`，不在 `PATH` 里。要在终端里用 `vaultcenter`，就在你个用户目录里建一个链接：

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## 更新 {#atualizar}

直接把新包装得旧包上面。目录、密码、项目跟关联都还在原处。大版本更新之前，先做一份[加密备份](local-vault.md#criar-uma-copia)。每个版本个说明见[版本](releases.md)。

## 文件放得哪里 {#onde-ficam-os-arquivos}

在 Linux 上，目录放得 `~/.local/share/vaultcenter`；要是设哒 `$XDG_DATA_HOME`，就放得 `$XDG_DATA_HOME/vaultcenter`。要让两份安装互相分开，打开应用或者 CLI 之前，先把 `VAULTCENTER_HOME` 设成一个绝对路径。[本地密钥库指南](local-vault.md#recuperar-em-outro-computador)里有个例子。

## 从源码编译 {#compilar}

装好稳定版 Rust、Node.js 22.12 或者 22 系列里更新个版本，还有 [Tauri 2 个前置条件](https://v2.tauri.app/start/prerequisites/)。在 Linux 上，还要装 D-Bus、WebKitGTK 4.1 跟 GTK 3 个开发文件。

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

要生成 Linux x86-64 个安装包，在项目根目录运行下面这些。路径映射变量可以防止你个用户目录路径被写进二进制文件。

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

可执行文件放得 `target/release`。`$out` 文件夹里有四个安装包跟 `SHA256SUMS`。只要 CLI、不要桌面应用个话：

```sh
cargo install --locked --path cli
```

## 卸载 {#desinstalar}

系统里个包名是 `vault-center`。用 `sudo dnf remove vault-center` 或者 `sudo apt remove vault-center` 来移除。`~/.local/share/vaultcenter` 里个目录跟密钥环里个条目还留得电脑上。删这个文件夹之前，先确定你有一份能恢复个备份：没得它，值就找不回来哒。
