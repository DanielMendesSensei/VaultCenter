# 安裝

VaultCenter 提供 Linux x86-64 版本。安裝包放在 [GitHub 个版本頁面](https://github.com/DanielMendesSensei/VaultCenter/releases)，每擺都附一個 `SHA256SUMS` 檔案，用來核對下載个檔案。

!!! tip "愛分 AI 幫你安裝？"
    係講你用得執行指令个代理程式，例如 Claude Code 或者 Codex，請複製[安裝請求](ai-setup.md)貼入對話。佢會做完這頁个步驟，到淨你自家做得个地方正停下來。

## 系統需求 {#requisitos}

| 項目 | 用途 |
| --- | --- |
| Linux x86-64，glibc 2.39 或者較新 | 已發佈个版本愛這個版本。Fedora 40+、Ubuntu 24.04+ 摎 Debian 13+ 都符合。 |
| 圖形工作階段，而且 Secret Service 已解鎖，例如 GNOME Keyring | 保管本機金鑰庫个加密金鑰。無鑰匙圈，應用程式就拒絕儲存值。 |
| Zenity | 系統確認視窗摎 MCP 个專案選擇器。RPM 摎 DEB 套件會當做相依套件自動安裝。 |
| AWS CLI v2（選用） | 淨有連線 AWS 帳戶、列出設定檔摎開啟登入頁个時節正愛。 |
| Python 3 摎使用者層級 systemd（選用） | 淨有 [S3 自動備份](s3-backup.md)摎[本機程式啟動器](local-apps.md)正愛。 |

## 選擇安裝包 {#escolher-o-pacote}

| 檔案 | 內容 |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | 給 Fedora 摎衍生版本个桌面版。也包含 CLI，摎放在 `/usr/lib/vaultcenter/bin` 个選用程式。 |
| `VaultCenter_<versão>_amd64.deb` | 給 Debian 摎 Ubuntu 个相同內容。 |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | 無安裝程式个完整套件：`vaultcenter-desktop`、`vaultcenter`、`vaultcenter-app`、`vaultcenter-backup`、`vaultcenter-rotate`、`vaultcenter-session`、S3 指令稿摎 systemd 單元。 |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | 給 Codex 摎 ChatGPT Desktop 使用个本機外掛程式形式个 MCP App。在 Claude 內底，同一張卡片由 `vaultcenter mcp` 伺服器提供，毋使另外裝套件。請看[代理程式摎 MCP](agents.md#widget-e-revisao-em-lote)。 |
| `SHA256SUMS` | 以上所有檔案个校驗碼。 |

## 核對下載个檔案 {#conferir-os-downloads}

將 `SHA256SUMS` 下載到摎安裝包同一個資料夾，然後執行：

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

每個下載个檔案都愛顯示 `OK`。校驗碼證明檔案完整，但毋會講出係哪位製作个。這兜安裝包由作者在本機編譯，無數位簽章。有認證證明个時節，[發佈方式](security.md#distribuicao)一節會說明按樣核對。

## 安裝 {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.3-1.x86_64.rpm
    ```

=== "Debian 摎 Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.3_amd64.deb
    ```

=== "完整套件 (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.3-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.3-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    請確認 `~/.local/bin` 在 `PATH` 內底。桌面版用 `vaultcenter-desktop` 開啟。

請將 `0.7.3` 換成你下載个版本。安裝完成後，從應用程式選單開啟 VaultCenter，再跈[開始使用](quickstart.md)个步驟做。

!!! note "RPM 摎 DEB 套件內底个 CLI"
    系統套件將 CLI 放在 `/usr/lib/vaultcenter/bin`，毋在 `PATH` 內底。愛在終端機使用 `vaultcenter`，請在你个家目錄建立一個連結：

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## 更新 {#atualizar}

直接將新安裝包裝在舊个頂背。目錄、密碼、專案摎連結都會留在原來个所在。大版本更新之前，請先新增[加密備份](local-vault.md#criar-uma-copia)。每個版本个說明在[版本](releases.md)。

## 檔案放在哪位 {#onde-ficam-os-arquivos}

在 Linux 頂背，目錄放在 `~/.local/share/vaultcenter`；係講有設定 `$XDG_DATA_HOME`，就放在 `$XDG_DATA_HOME/vaultcenter`。愛分開保存兩個安裝，請在開啟應用程式或者 CLI 之前，將 `VAULTCENTER_HOME` 設成一個絕對路徑。[本機金鑰庫指南](local-vault.md#recuperar-em-outro-computador)有一個範例。

## 從原始碼編譯 {#compilar}

請安裝 Rust 穩定版、Node.js 22.12 或者 22 系列較新个版本，摎 [Tauri 2 个前置需求](https://v2.tauri.app/start/prerequisites/)。在 Linux 頂背，還愛安裝 D-Bus、WebKitGTK 4.1 摎 GTK 3 个開發檔案。

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

愛產生 Linux x86-64 安裝包，請在專案根目錄執行下面个指令。路徑對應變數會防止你家目錄个路徑留在執行檔內底。

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

執行檔放在 `target/release`。`$out` 資料夾會得到四個安裝包摎 `SHA256SUMS`。淨安裝 CLI、毋含桌面版个話：

```sh
cargo install --locked --path cli
```

## 解除安裝 {#desinstalar}

系統內底个套件名稱係 `vault-center`。用 `sudo dnf remove vault-center` 或者 `sudo apt remove vault-center` 移除。`~/.local/share/vaultcenter` 內底个目錄摎鑰匙圈內底个項目會留在電腦頂背。刪除該資料夾之前，請確認你有做得復原个備份：無備份，值就拿毋轉來。
