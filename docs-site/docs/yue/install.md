# 安裝

VaultCenter 提供 Linux x86-64 版本。安裝包由 [GitHub 嘅版本頁](https://github.com/DanielMendesSensei/VaultCenter/releases) 下載，每次都附有一個 `SHA256SUMS` 檔案，用嚟核對下載內容。

!!! tip "想叫 AI 幫你安裝？"
    如果你用緊可以執行指令嘅代理，例如 Claude Code 或者 Codex，複製 [安裝請求](ai-setup.md) 再貼入對話就得。佢會做哂呢頁嘅步驟，並喺只有你先做到嘅地方停低。

## 系統要求 {#requisitos}

| 項目 | 用途 |
| --- | --- |
| Linux x86-64，glibc 2.39 或更新 | 已發佈嘅版本需要呢個版本。Fedora 40+、Ubuntu 24.04+ 同 Debian 13+ 符合。 |
| 已解鎖 Secret Service 嘅圖形介面工作階段，例如 GNOME Keyring | 存放本機密鑰庫嘅加密密鑰。冇鑰匙圈嘅話，應用程式會拒絕儲存密鑰值。 |
| Zenity | 系統確認視窗，同 MCP 嘅項目選擇器。RPM 同 DEB 套件會將佢當作依賴一齊安裝。 |
| AWS CLI v2（選用） | 只係用嚟連接 AWS 帳號、列出設定檔同開啟登入。 |
| Python 3 同使用者 systemd（選用） | 只係用於 [自動備份到 S3](s3-backup.md) 同 [本機程式啟動器](local-apps.md)。 |

## 揀選套件 {#escolher-o-pacote}

| 檔案 | 內容 |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | 適用於 Fedora 同衍生版本嘅桌面版。同時包含 CLI 同放喺 `/usr/lib/vaultcenter/bin` 嘅選用程式。 |
| `VaultCenter_<versão>_amd64.deb` | 同樣內容，適用於 Debian 同 Ubuntu。 |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | 唔使安裝程式嘅完整套件：`vaultcenter-desktop`、`vaultcenter`、`vaultcenter-app`、`vaultcenter-backup`、`vaultcenter-rotate`、`vaultcenter-session`、S3 嘅腳本，同 systemd 單元。 |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | 以本機外掛形式提供嘅 MCP App，適用於 Codex 同 ChatGPT Desktop。喺 Claude 入面，同一張卡片由 `vaultcenter mcp` 伺服器提供，唔使額外套件。見 [代理同 MCP](agents.md#widget-e-revisao-em-lote)。 |
| `SHA256SUMS` | 以上所有檔案嘅校驗和。 |

## 核對下載 {#conferir-os-downloads}

將 `SHA256SUMS` 同安裝包下載到同一個資料夾，然後執行：

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

每個下載嘅檔案都要顯示 `OK`。校驗和只可以確認副本完整，並唔會話你知係邊個製作。呢啲安裝包係作者喺本機編譯，冇數碼簽署。[發佈](security.md#distribuicao) 一節會解釋有證明嘅時候點樣核對。

## 安裝 {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.1-1.x86_64.rpm
    ```

=== "Debian 同 Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.1_amd64.deb
    ```

=== "完整套件 (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.1-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.1-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    確認 `~/.local/bin` 喺 `PATH` 入面。桌面版用 `vaultcenter-desktop` 開啟。

請將 `0.7.1` 換成你下載嗰個版本。安裝完之後，由應用程式選單開啟 VaultCenter，再跟住 [開始使用](quickstart.md)。

!!! note "RPM 同 DEB 套件入面嘅 CLI"
    系統套件將 CLI 放喺 `/usr/lib/vaultcenter/bin`，唔喺 `PATH` 入面。如果想喺終端機用 `vaultcenter`，請喺你自己嘅資料夾建立一個連結：

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## 更新 {#atualizar}

直接將新套件安裝喺舊版本上面。目錄、密碼、項目同連結都會原封不動。大型更新之前，請先建立一份 [加密備份](local-vault.md#criar-uma-copia)。每個版本嘅說明見 [版本](releases.md)。

## 檔案存放喺邊 {#onde-ficam-os-arquivos}

喺 Linux 上面，目錄放喺 `~/.local/share/vaultcenter`，如果有設定 `$XDG_DATA_HOME` 就放喺 `$XDG_DATA_HOME/vaultcenter`。如果想將兩個安裝分開，請喺開啟應用程式或者 CLI 之前，將 `VAULTCENTER_HOME` 設為絕對路徑。[本機密鑰庫指南](local-vault.md#recuperar-em-outro-computador) 有一個例子。

## 由原始碼編譯 {#compilar}

安裝穩定版 Rust、Node.js 22.12 或者 22 系列更新嘅版本，同 [Tauri 2 嘅先決條件](https://v2.tauri.app/start/prerequisites/)。喺 Linux 上面，亦要安裝 D-Bus、WebKitGTK 4.1 同 GTK 3 嘅開發檔案。

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

如果要產生 Linux x86-64 套件，請喺項目根目錄執行。路徑對應變數可以避免你個人資料夾嘅路徑被寫入執行檔。

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

執行檔會喺 `target/release`。`$out` 資料夾會收到四個套件同 `SHA256SUMS`。如果淨係要 CLI，唔要桌面版：

```sh
cargo install --locked --path cli
```

## 解除安裝 {#desinstalar}

系統入面嘅套件名稱係 `vault-center`。用 `sudo dnf remove vault-center` 或者 `sudo apt remove vault-center` 移除。`~/.local/share/vaultcenter` 入面嘅目錄同鑰匙圈入面嘅項目會繼續留喺電腦。刪除呢個資料夾之前，請確認你有可以復原嘅備份：冇備份嘅話，啲密鑰值係攞唔返嘅。
