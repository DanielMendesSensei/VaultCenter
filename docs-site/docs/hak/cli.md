---
title: 終端機
---

# 在終端機使用 VaultCenter

執行檔 `vaultcenter` 使用摎桌面版相同个目錄、密碼摎連結。無加 `-w`，目的地就係本機金鑰庫。受保護个操作，密碼由終端機讀取，毋會顯示在畫面。第一擺使用受保護个功能，做得設定密碼。視窗鎖定个時節，中繼資料，摎有現行授權个任務執行，都還做得用。

完整套件包含兩個選用程式。用 [`vaultcenter-rotate`](rotation.md) 處理已經核准个政策，並管理 OpenAI 服務帳戶。用 [`vaultcenter-session`](temporary-sessions.md) 授權一個使用 AWS 臨時憑證个任務。在 RPM 摎 DEB 套件內底，這兜程式放在 `/usr/lib/vaultcenter/bin`。

## 本機金鑰庫 {#cofre-local}

在專案資料夾內底執行。備份包含本機金鑰个所有版本。請在專案外背選一個新个檔案。

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

在金鑰庫係空个个安裝內底，用 `vaultcenter recover "$HOME/VaultCenter.vcbackup"`。更換電腦之前，請看[復原指南](local-vault.md)。

## 無 AWS 帳戶也做得測試 {#teste-sem-conta-aws}

在儲存庫根目錄，用 Rust 穩定版安裝 CLI。

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

設定檔 `demo` 淨儲存虛構个版本摎資料。指令 `simular` 更新被使用个版本，但毋會啟動處理程序。示範會忽略 `save` 个輸入，也拒絕讀取摎匯出機密檔案。

每個指令都接受 `--help`。用 `--json`，每個結果輸出一行 JSON。預設環境係 `dev`。AWS 帳戶摎示範，請用 `-w` 明確選擇，專案用 `-p` 選擇。目前个資料夾絕對毋會自家決定帳戶。

## 連線帳戶 {#conectar-uma-conta}

下面个範例使用虛構个名稱。在 AWS CLI v2 設定一個設定檔，權限限定在你个前綴所需个最小範圍。IAM Identity Center 請用 `--sso`。係講設定檔使用 `aws login`，就將這個選項拿掉。將 `ACCOUNT_ID` 設做預期帳戶个 12 位數字，連線之前，同 `identify` 个結果比對。

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter 透過 STS 驗證身分，並將參照限定在所選个前綴內底。AWS 設定檔摎 IAM 政策也愛遵守這個區隔。個人帳戶、公司，摎愛求毋同存取層級个環境，請用毋同个空間。

## 新增摎共用金鑰 {#criar-e-compartilhar-uma-chave}

指令 `save` 會要求輸入值，而且毋會顯示在畫面。毋好將機密值放在引數內底。用 `--stdin` 个時節，請由另外一個處理程序个私人通道直接提供值。讀取器會去掉最後一個換行字元，最多接受 4096 位元組。一般个新增，係講路徑已經存在，就會失敗。

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

在每個專案个資料夾內底，每個環境用 `init` 一擺。下面，第一個區塊適用於編輯器个資料夾，第二個適用於索引器个資料夾。

```sh
vaultcenter -w equipe -p editor init
vaultcenter -w equipe -p editor bind MODEL_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p editor doctor
```

```sh
vaultcenter -w equipe -p indexador init
vaultcenter -w equipe -p indexador bind API_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p indexador doctor
```

毋同个應用程式做得替同一個參數用毋同个名稱。`bind` 會合併參照。愛更改現有連結个路徑，請先檢查來源，再用 `bind --replace NOME=/caminho`。淨想移除本機个連結，請用 `unbind NOME`。更改資料夾或者連結，會令該環境个執行授權失效。

愛調查已經用毋同路徑儲存个重複項目，請用 `vaultcenter -w equipe compare --confirm`。確認代表授權解密讀取該帳戶內最多 60 個已連結个參數。比較在記憶體內底進行，淨會傳回值相同个路徑群組。毋會自動更換任何參照。

## 匯入摎匯出 {#importar-e-exportar}

在專案根目錄，用 `scan` 列出本機檔案个名稱，用毋加 `--apply` 个 `import` 讀取預覽。檢查名稱、疑似敏感資料个跡象，摎重複項目。按名稱分類，淨係幫助審核。

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- 讀取器接受最大 1 MiB、最多 512 個變數个一般 UTF-8 檔案，格式有 `.env`、`.env.sufixo` 摎 `nome.env`。匯入愛求檔案在專案內底。毋會執行 shell，也毋會展開變數。
- 愛選擇幾多個變數，請重複 `--map`。加了 `--apply`，CLI 會重新讀取檔案，在寫入期間核對這擺讀取个一致性，並使用這擺執行當時存在个值。先前个預覽毋會保留檔案个版本。
- 目的地內底值相同个，做得重複使用。值毋同个，匯入就會被擋住。幾多個新增做到一半網路失敗，可能會在 SSM 留下部分參數。重複之前，請先檢查 `list` 摎 `audit`。原始檔案維持原樣。
- 淨有程式愛求磁碟頂背有資料个時節，正匯出。`vaultcenter -w equipe -p editor export .env.local --confirm` 會在專案資料夾內底新增一個純文字檔案，在 Unix 个模式係 `0600`。現有个檔案毋會被取代。請檢查目錄權限摎 Git 个排除規則。

## 授權摎執行 {#autorizar-e-executar}

檢查執行檔、目錄、指令稿摎相依套件。可以个話，請用絕對路徑。核准一個套件管理員，也等於允許存取佢啟動个程式碼。引數係本機登記个一部分，絕對毋好包含機密值。

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

核准愛輸入密碼，並在終端機確認。預設有效 60 分鐘，範圍係 1 至 1440 分鐘。呼叫時愛重複 `--` 後背完全相同个指令摎引數。核心會核對版本、資料夾、連結，摎執行檔个 SHA-256。直譯器載入个指令稿，摎相依套件，還係由你負責。

三個串流都連接到互動式終端機个時節，程式會收到該終端機。係講有串流被重新導向，就適用[代理程式](agents.md)个限制模式：無輸入或者輸出，執行時間上限五分鐘。程式个結束碼在 0 至 255 之間个時節，`run` 指令會傳回該結束碼。

## 更換金鑰摎找出使用者 {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

請使用歷程記錄內底个真實號碼。復原會在 SSM 建立另外一個版本。服務並無提供在核對摎寫入之間做得原子化个條件式更換。碰到毋一致或者失敗，重複之前請先查詢歷程記錄。更新參數毋會在外部服務建立或者撤銷憑證。

診斷會將現有个參數，摎 VaultCenter 最後記錄个執行比較。新金鑰淨會在程式下擺啟動个時節傳到。一切都係最新个，`doctor` 以 0 結束；有缺少个名稱或者舊版本，以 2 結束；查詢失敗，以 1 結束。

## 淨傳輸參照 {#transportar-apenas-referencias}

愛在目前个資料夾建立新个 `vault.toml`，請執行 `vaultcenter -w equipe -p editor manifest write`。清單檔包含專案已經登記个環境。對於淨有一個環境个專案，檔案可能係恁樣。

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

分享檔案之前，請檢查名稱摎路徑个敏感程度。檔案毋包含值、本機執行路徑或者授權。在另外一部機器，登記空間、進入專案資料夾，再做核對。

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

第二行會用檔案當下个內容，取代**該個環境**个本機連結。毋會有任何指令自動讀取清單檔。授權執行之前，請再檢查一擺任務。

## 指令參考 {#referencia-de-comandos}

適用於所有指令个選項：

| 選項 | 效果 |
| --- | --- |
| `-w`, `--workspace` | 選擇金鑰庫。無加，就係本機金鑰庫。AWS 摎示範，永遠愛明確選擇。 |
| `-p`, `--project` | 已經在 VaultCenter 登記个專案。 |
| `-e`, `--env` | 專案个環境。預設係 `dev`。 |
| `--json` | 每個結果一行 JSON，供指令稿使用。 |

| 指令 | 做麼个 |
| --- | --- |
| `demo` | 準備獨立个示範，毋會存取 AWS。 |
| `profiles` | 列出 AWS CLI 个本機設定檔。 |
| `login --profile P --region R [--sso]` | 在瀏覽器開啟設定檔个驗證。 |
| `identify --profile P --region R` | 透過 STS 核對設定檔个帳戶。 |
| `workspaces` | 列出已經登記个金鑰庫。 |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | 驗證工作階段之後，將 `-w` 个金鑰庫連到一個帳戶、區域摎前綴。 |
| `list` | 淨列出金鑰个中繼資料。 |
| `compare --confirm` | 在記憶體內底比較最多 60 支已連結个金鑰，淨顯示重複个路徑。 |
| `save CAMINHO [--expected-version N] [--stdin]` | 新增金鑰，或者寫入新版本。讀取值个時節毋會顯示在畫面。 |
| `history CAMINHO` | 列出版本，毋含值。 |
| `restore CAMINHO --version N --expected-version M --confirm` | 將舊版本複製成新版本。 |
| `projects` | 列出專案摎連結。 |
| `init` | 替 `-w`、`-p` 摎 `-e` 登記目前个資料夾。 |
| `bind NOME=/caminho... [--replace]` | 新增連結。變更會撤銷該環境个授權。 |
| `unbind NOME...` | 移除本機連結，毋會刪除金鑰。 |
| `manifest write` / `manifest apply [--confirm]` | 寫入或者套用目前資料夾个 `vault.toml`。 |
| `scan` | 列出目前資料夾內底个 `.env` 檔案，毋會開啟。 |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | 顯示匯入預覽。淨有加 `--map` 摎 `--apply` 正會寫入。 |
| `doctor` | 指出缺少个名稱摎舊版本。有待處理事項就以 2 結束。 |
| `export ARQUIVO --confirm` | 將值以純文字寫入新檔案，權限受限。 |
| `backup ARQUIVO` | 替本機金鑰庫个所有版本，新增加密備份。 |
| `recover ARQUIVO` | 將備份復原到空个本機金鑰庫。 |
| `approve [--ttl-minutes N] -- COMANDO...` | 授權一個完全相同个指令，1 至 1440 分鐘（預設 60）。 |
| `revoke -- COMANDO...` | 撤銷一個完全相同个指令个授權。 |
| `run -- COMANDO...` | 執行已授權个任務。 |
| `audit` | 顯示本機事件，毋含值。 |
| `request NOME` | 在本機活動內底記錄一筆請求，毋會授予存取權限。 |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | 透過 stdio 啟動 MCP 伺服器。請看[代理程式摎 MCP](agents.md)。 |

每個指令都接受 `--help`，內有選項个完整說明。
