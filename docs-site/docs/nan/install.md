# 安裝

VaultCenter 是為 Linux x86-64 發行的。安裝包佇 [GitHub 的版本頁面](https://github.com/DanielMendesSensei/VaultCenter/releases)，攏附一个 `SHA256SUMS` 檔案，通核對下載的檔案。

!!! tip "較愛予 AI 幫你安裝？"
    若是你用會執行指令的代理程式，比如講 Claude Code 抑是 Codex，請複製[安裝請求](ai-setup.md)，貼入對話內底。伊會照這頁的步驟做，到干焦你才做會著的所在就停落來。

## 需求 {#requisitos}

| 項目 | 用途 |
| --- | --- |
| glibc 2.39 抑是較新的 Linux x86-64 | 發行的版本愛這个版本。Fedora 40+、Ubuntu 24.04+ 佮 Debian 13+ 攏符合。 |
| 有開鎖 Secret Service 的圖形工作階段，比如講 GNOME Keyring | 保管本機金鑰庫的加密金鑰。無鑰匙圈，應用程式就拒絕儲存值。 |
| Zenity | 系統確認視窗佮 MCP 的專案選擇器。RPM 佮 DEB 安裝包已經當做相依套件安裝。 |
| AWS CLI v2（選擇性） | 干焦連接 AWS 帳戶、列出設定檔佮開啟登入的時才需要。 |
| Python 3 佮使用者 systemd（選擇性） | 干焦 [S3 自動備份](s3-backup.md)佮[本機程式啟動器](local-apps.md)需要。 |

## 選擇安裝包 {#escolher-o-pacote}

| 檔案 | 內容 |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | 予 Fedora 佮衍生版本的桌面版。嘛包含 CLI 佮佇 `/usr/lib/vaultcenter/bin` 的選擇性程式。 |
| `VaultCenter_<versão>_amd64.deb` | 予 Debian 佮 Ubuntu 的仝款內容。 |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | 無安裝程式的完整套件：`vaultcenter-desktop`、`vaultcenter`、`vaultcenter-app`、`vaultcenter-backup`、`vaultcenter-rotate`、`vaultcenter-session`、S3 的指令碼佮 systemd 單元。 |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | 予 Codex 佮 ChatGPT Desktop 的本機外掛程式形式 MCP App。佇 Claude，仝款的卡片是對 `vaultcenter mcp` 伺服器來的，無需要額外的套件。請看[代理程式佮 MCP](agents.md#widget-e-revisao-em-lote)。 |
| `SHA256SUMS` | 以上所有檔案的核對碼。 |

## 核對下載 {#conferir-os-downloads}

共 `SHA256SUMS` 佮安裝包下載到仝一个資料夾，然後執行：

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

逐个下載的檔案攏愛顯示 `OK`。核對碼會當證明檔案完整，毋過無法度講明是啥人做的。安裝包是作者佇本機編譯的，無數位簽章。[發行](security.md#distribuicao)這節說明若有證明（attestation），欲按怎核對。

## 安裝 {#instalar}

=== "Fedora（RPM）"

    ```sh
    sudo dnf install ./VaultCenter-0.7.2-1.x86_64.rpm
    ```

=== "Debian 佮 Ubuntu（DEB）"

    ```sh
    sudo apt install ./VaultCenter_0.7.2_amd64.deb
    ```

=== "完整套件（tar.gz）"

    ```sh
    tar -xzf vaultcenter-0.7.2-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.2-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    請確認 `~/.local/bin` 佇 `PATH` 內底。桌面版用 `vaultcenter-desktop` 開啟。

共 `0.7.2` 換做你下載的版本。安裝了後，對應用程式選單開啟 VaultCenter，綴[開始使用](quickstart.md)做落去。

!!! note "RPM 佮 DEB 安裝包內底的 CLI"
    系統安裝包共 CLI 囥佇 `/usr/lib/vaultcenter/bin`，無佇 `PATH` 內底。欲佇終端機使用 `vaultcenter`，請佇你的個人資料夾建立一个連結：

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## 更新 {#atualizar}

共新的安裝包裝佇舊的頂懸。目錄、密碼、專案佮連結攏會留佇原位。大版本更新進前，請先建立[加密備份](local-vault.md#criar-uma-copia)。逐个版本的說明佇[版本](releases.md)。

## 檔案囥佇佗位 {#onde-ficam-os-arquivos}

佇 Linux，目錄佇 `~/.local/share/vaultcenter`，若有設定 `$XDG_DATA_HOME`，就佇 `$XDG_DATA_HOME/vaultcenter`。若欲予兩个安裝分開，請佇開啟應用程式抑是 CLI 進前，共 `VAULTCENTER_HOME` 設定做絕對路徑。[本機金鑰庫指南](local-vault.md#recuperar-em-outro-computador)有一个例。

## 對原始碼編譯 {#compilar}

請安裝穩定版 Rust、Node.js 22.12 抑是 22 系列較新的版本，佮 [Tauri 2 的前置需求](https://v2.tauri.app/start/prerequisites/)。佇 Linux，嘛愛安裝 D-Bus、WebKitGTK 4.1 佮 GTK 3 的開發檔案。

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

欲產生 Linux x86-64 的安裝包，請佇專案根目錄執行。路徑對映的變數會避免你的個人資料夾路徑留佇執行檔內底。

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

執行檔會佇 `target/release`。`$out` 資料夾會收著四个安裝包佮 `SHA256SUMS`。若干焦愛 CLI，無桌面版：

```sh
cargo install --locked --path cli
```

## 解除安裝 {#desinstalar}

安裝包佇系統內底的名是 `vault-center`。用 `sudo dnf remove vault-center` 抑是 `sudo apt remove vault-center` 來移除。佇 `~/.local/share/vaultcenter` 的目錄佮鑰匙圈內底的項目猶會留佇電腦。刪掉彼个資料夾進前，請確認你有會當復原的備份：無備份，值就討袂轉來。
