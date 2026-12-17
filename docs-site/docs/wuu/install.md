# 安装

VaultCenter 只提供 Linux x86-64 版本。安装包从 [GitHub 上个版本页面](https://github.com/DanielMendesSensei/VaultCenter/releases) 下载，每趟都带一个 `SHA256SUMS` 文件，用来核对下载个文件。

!!! tip "想让 AI 帮侬装？"
    要是侬用个是会执行命令个智能体，比如 Claude Code 或者 Codex，拿 [安装请求](ai-setup.md) 拷贝下来，粘贴到对话里。伊会做完搿页里个步骤，碰着只有侬自家好做个事体就停下来。

## 系统要求 {#requisitos}

| 项目 | 用途 |
| --- | --- |
| Linux x86-64，glibc 2.39 或者更新 | 发布个构建要求搿个版本。Fedora 40+、Ubuntu 24.04+ 搭 Debian 13+ 侪满足。 |
| 带已解锁 Secret Service 个图形会话，比如 GNOME Keyring | 保管本机密钥库个加密密钥。呒没密钥环，应用就拒绝保存值。 |
| Zenity | 系统确认窗口，搭 MCP 个项目选择器。RPM 搭 DEB 包会作为依赖自动装好。 |
| AWS CLI v2（可选） | 只勒连接 AWS 账户、列出配置文件搭打开登录页个辰光要用。 |
| Python 3 搭用户级 systemd（可选） | 只勒 [S3 自动备份](s3-backup.md) 搭 [本机程序启动器](local-apps.md) 要用。 |

## 选择安装包 {#escolher-o-pacote}

| 文件 | 内容 |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | 给 Fedora 搭衍生发行版用个桌面应用。同时带上 CLI 搭可选个程序，放勒 `/usr/lib/vaultcenter/bin`。 |
| `VaultCenter_<versão>_amd64.deb` | 同样个内容，给 Debian 搭 Ubuntu 用。 |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | 勿带安装器个完整包：`vaultcenter-desktop`、`vaultcenter`、`vaultcenter-app`、`vaultcenter-backup`、`vaultcenter-rotate`、`vaultcenter-session`、S3 脚本搭 systemd 单元。 |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | MCP App，作为本机插件给 Codex 搭 ChatGPT Desktop 用。勒 Claude 里，同样个卡片由 `vaultcenter mcp` 服务器提供，勿需要额外个包。见 [智能体搭 MCP](agents.md#widget-e-revisao-em-lote)。 |
| `SHA256SUMS` | 以上所有文件个校验和。 |

## 核对下载个文件 {#conferir-os-downloads}

拿 `SHA256SUMS` 下载到搭安装包同一个文件夹里，然后运行：

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

每个下载个文件后头侪要显示 `OK`。校验和只能证明拷贝是完整个，证明勿了是啥人做个。安装包是作者勒本地编译个，呒没数字签名。[分发](security.md#distribuicao) 搿一节讲仔有证明个辰光哪能核对。

## 安装 {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.2-1.x86_64.rpm
    ```

=== "Debian 搭 Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.2_amd64.deb
    ```

=== "完整包 (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.2-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.2-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    确认 `~/.local/bin` 勒 `PATH` 里。桌面应用用 `vaultcenter-desktop` 打开。

拿 `0.7.2` 换成侬下载个版本。装好之后，从应用菜单里打开 VaultCenter，再照 [快速上手](quickstart.md) 做。

!!! note "RPM 搭 DEB 包里个 CLI"
    系统包拿 CLI 放勒 `/usr/lib/vaultcenter/bin`，勿勒 `PATH` 里。要勒终端里用 `vaultcenter`，勒侬个用户目录里建一个链接：

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## 更新 {#atualizar}

拿新包直接装勒旧个浪头。目录、密码、项目搭关联侪勿会动。大版本更新之前，先创建一份 [加密备份](local-vault.md#criar-uma-copia)。每个版本个说明见 [版本](releases.md)。

## 文件存勒阿里 {#onde-ficam-os-arquivos}

勒 Linux 浪，目录放勒 `~/.local/share/vaultcenter`；如果设置仔 `$XDG_DATA_HOME`，就放勒 `$XDG_DATA_HOME/vaultcenter`。要让两套安装互相分开，打开应用或者 CLI 之前，拿 `VAULTCENTER_HOME` 设成一个绝对路径。[本机密钥库指南](local-vault.md#recuperar-em-outro-computador) 里有一个例子。

## 从源码编译 {#compilar}

安装稳定版 Rust、Node.js 22.12 或者 22 系列更新个版本，搭 [Tauri 2 个前置条件](https://v2.tauri.app/start/prerequisites/)。勒 Linux 浪，还要装 D-Bus、WebKitGTK 4.1 搭 GTK 3 个开发文件。

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

要生成 Linux x86-64 个安装包，勒项目根目录运行下面个命令。路径映射变量可以防止侬个用户目录路径被写进二进制文件。

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

可执行文件放勒 `target/release`。`$out` 文件夹里会有四个安装包搭 `SHA256SUMS`。只要 CLI、勿要桌面应用个话：

```sh
cargo install --locked --path cli
```

## 卸载 {#desinstalar}

系统里个包名是 `vault-center`。用 `sudo dnf remove vault-center` 或者 `sudo apt remove vault-center` 删除。`~/.local/share/vaultcenter` 里个目录搭密钥环里个条目仍旧留勒电脑浪。删搿个文件夹之前，先确认侬有可以恢复个备份：呒没备份，值就拿勿回来哉。
