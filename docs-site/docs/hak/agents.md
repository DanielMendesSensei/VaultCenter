---
title: 代理程式摎 MCP
---

# 給代理程式使用个 VaultCenter（透過 MCP）

伺服器使用 [MCP（stdio）](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports)。你在用戶端个設定內底，固定空間、專案、環境，摎有需要个時節，固定單一任務。AI 做得請求變更連結，核准在應用程式內底進行。毋好透過聊天傳送任何憑證。

[輪替](rotation.md)摎 [STS 工作階段](temporary-sessions.md)愛在 MCP 以外做本機核准。代理程式無法度設定排程、核發 AWS 工作階段，也無法度收到管理金鑰。已經事先授權个任務，下擺執行就會使用現行个版本。允許這種存取之前，請先檢查該程式摎佢个相依套件。

## 用一份設定使用幾多個本機專案 {#usar-varios-projetos-locais-com-uma-configuracao}

係講用戶端在專案資料夾內底啟動 MCP 處理程序，請用 `vaultcenter mcp --project-map /caminho/absoluto/projetos.json` 註冊一個伺服器。這個模式淨使用本機金鑰庫，環境係 `dev`，毋會執行指令。伺服器會拒絕 `-w`、`-p`、其他環境，摎 `--` 後背个任務。

將對應表放在儲存庫外背个私人資料夾。在 Unix 頂背，檔案愛屬於你个使用者、權限係 `0600`，而且係無連結个一般檔案。請使用標準絕對路徑，例如 `pwd -P` 輸出个路徑，每個資料夾用獨一無二个識別碼。淨放入你愛授權个根目錄。檔案大小上限係 1 MiB。

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

在有 `mcpServers` 區段个用戶端內底，設定看起來係恁樣。

```json
{
  "mcpServers": {
    "vaultcenter": {
      "command": "/opt/tools/vaultcenter",
      "args": ["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json"]
    }
  }
}
```

處理程序啟動个時節，會選最精確个根目錄。在這個範例內底，`editor/api/src` 使用 `editor-api`，`editor/docs` 使用 `editor`，`editor-old` 毋在對應表內底。無對應到，MCP 連線時工具清單係空个，毋會開啟目錄。儲存庫內底个任何檔案都毋會決定範圍，代理程式也無法度用引數更改。另外一個資料夾內底，有身分相同个登記，連線就會中斷。

預設每個項目都包含佢个子資料夾。對於收納幾多個獨立專案个資料夾，請用 `"exact": true`。在範例內底，`site` 獲得授權，`site/cliente` 無任何工具，就算對應表內底有範圍較廣个根目錄也係恁樣。較深一層、明確寫出來个項目還係有效。係講移除了一個資料夾，其他路徑還係做得用。請刪除舊个項目，防止該路徑又再被使用。

第一擺登記之前，做得用佇列个四種請求類型、查詢回條，摎本機審核。請在應用程式內底核對專案个建立、資料夾摎第一個連結。核准个時節，應用程式會同時儲存專案摎連結。拒絕或者讓請求過期，資料夾就會維持無登記个狀態。核准之後，原來个工作階段還做得查詢回條。請重新連線，正會使用新个連結。

範圍跈啟動時處理程序所在个資料夾。更換專案或者編輯對應表之後，請結束處理程序再重新連線。係講用戶端永遠在固定資料夾啟動，或者在幾多個專案之間共用同一個處理程序，請使用本機選擇器，或者替每個專案設定一個明確个伺服器。

### 在 Linux 頂背，每擺請求都選擇專案 {#escolher-o-projeto-a-cada-pedido-no-linux}

在無可靠工作資料夾个用戶端，例如 Claude Desktop，請用下面个引數取代前面个引數。

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

選擇器會忽略目前个資料夾。每擺產生、登記金鑰、匯入或者連結个請求，VaultCenter 都會透過 `/usr/bin/zenity` 開啟一份本機專案清單。請核對專案摎資料夾。選擇目的地淨係將請求放入佇列，核准還係愛在應用程式內底做。取消、視窗開著超過 45 秒，或者無圖形介面就嘗試，請求就會中止。

用戶端會收到識別碼、狀態摎期限。核准之後，卡片也會顯示數量。對應表摎連結毋會出現在回應內底。查詢淨接受同一個連線最近發出个 50 個識別碼。重新連線就會結束該個查詢。這個模式無一般診斷、獨立个存取請求，也無任務執行。

## MCP App 摎成批審核 {#widget-e-revisao-em-lote}

從 0.5.0 版開始，VaultCenter 在本機伺服器內底包含一個 [MCP App](https://modelcontextprotocol.io/extensions/apps/overview)：出現在對話內底个審核卡片。舊版本叫做 widget。資源 `ui://vaultcenter/review.html` 使用 MCP Apps 通訊協定，也接受 OpenAI 个 widget 橋接，所以同一張卡片 Claude 摎 Codex 都做得用。佢毋使 HTTP 伺服器、通道或者雲端帳戶。顯示結果看用戶端摎版本：在終端機內底，請求會顯示成文字。本機个 `stdio` 設定，愛放在有金鑰庫个電腦頂背。佢無法度將遠端聊天連到電腦。

卡片使用應用程式个顏色、字型摎圖示，也跈用戶端个淺色或者深色佈景主題。佢會顯示請求个狀態、期限摎已核准个數量，絕對毋會顯示變數名稱、路徑或者值。

![MCP App 卡片，顯示一個虛構个待處理請求，摎「在這部電腦審核」按鈕](../assets/images/review-widget.png)

1. 請求按專案匯入，或者連結一個現有个參照。請求 15 分鐘後過期。請 AI 指向 VaultCenter，並要求佢毋好打開檔案，也毋好顯示檔案內容。
2. 在卡片頂背，按 **在這部電腦審核**。係講用戶端淨顯示文字，請佢用請求个識別碼呼叫 `vaultcenter_review`，或者打開 **本機金鑰庫 → AI 个請求 → 成批審核**。在原生視窗解鎖金鑰庫。核對標示出來个專案，摎其他包含在內个請求。
3. 一擺審核最多包含 20 個在 `dev` 內底、毋同个本機專案。每一個匯入，應用程式會先嘗試根目錄个 `.env`；無，就嘗試唯一一個以 `.env` 結尾个檔案。有懷疑个時節，在應用程式內底選擇檔案。用 **揀建議項目**，再核對名稱。有明確參照个連結，愛你勾選專案或者變數个核取方塊。愛選擇毋同个參照，或者在金鑰庫內底找相同个金鑰，請用單獨審核。
4. 按 **審核**，核對會被排除个專案、檔案摎目的地。勾選確認、輸入本機密碼，再選 **成批核准**。核對系統對話框。操作在第一擺寫入失敗个時節就會停止，並保留已經核准个項目。無在所選範圍內底个請求，會繼續留在佇列內底，直到被處理或者過期。
5. 重新整理卡片，查詢該筆請求。工具 `vaultcenter_review_status` 淨會傳回識別碼、狀態、期限摎已核准个數量。對固定專案做个一般查詢 `vaultcenter_request_status`，也做得傳回已核准个名稱摎參照。這兜工具都毋會提供值，也毋會授權指令。

![在應用程式內底審核，三個虛構專案當中已經選了一個](../assets/images/review-batch.png)

### 在本機用戶端安裝 {#instalar-nos-clientes-locais}

- **Codex 摎 Claude Code** 做得用上面說明个資料夾對應表。更新執行檔之後，請重新啟動 MCP 處理程序。愛自動開啟，請將同一個版本个 `vaultcenter` 摎 `vaultcenter-desktop` 安裝在同一個信任个資料夾。
- **Claude Desktop** 用 `mcpServers` 設定摎上面个 Linux 選擇器顯示卡片。在 Linux 頂背，檔案係 `~/.config/Claude/claude_desktop_config.json`。佢可能存放其他伺服器个機密值，所以請你自家編輯，毋好將內容貼入對話。係講用戶端重新啟動連線，請直接在 VaultCenter 內底追蹤之前个請求。
- 支援[本機外掛程式](https://developers.openai.com/plugins/deploy/desktop-only)个 **ChatGPT Desktop 摎 Codex**，使用版本頁面个 `vaultcenter-widget` 套件，佢將 MCP App 當做外掛程式提供。每擺請求，佢都會透過 Zenity 詢問專案。請先在 `~/.config/vaultcenter/projects.json` 建立對應表，權限設做 `0600`，並用 `SHA256SUMS` 核對套件。

```sh
tar -xzf vaultcenter-widget-0.7.3-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.3"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

重新開啟用戶端，確認外掛程式已啟用。係講已經有按資料夾設定个伺服器，送出每筆請求个時節，請淨選其中一個。套件包含執行檔摎外掛程式个公開設定。請將私人對應表放在套件外背。每個版本都愛安裝新个套件。愛從原始碼產生套件，請照[編譯指南](install.md#compilar)編譯兩個執行檔，再在儲存庫外背个新資料夾內底，執行 `bash scripts/package-widget.sh`。

## 連接本機專案 {#conectar-um-projeto-local}

在應用程式內底登記專案摎環境，或者在專案資料夾內底執行 `vaultcenter -p editor -e dev init`。用已安裝執行檔个絕對路徑，設定 MCP 用戶端。範例使用預設个本機金鑰庫，無任務存取權限。

```json
{
  "mcpServers": {
    "vaultcenter-editor": {
      "command": "/opt/tools/vaultcenter",
      "args": ["-p", "editor", "-e", "dev", "mcp"]
    }
  }
}
```

請使用摎應用程式相同个使用者摎資料目錄。對於已經登記个 AWS 空間，請在 `"-p"` 前背加上 `"-w", "equipe"`。每個專案摎環境建立一份設定。

## 核准請求 {#aprovar-um-pedido}

例如，請 AI 透過 VaultCenter 產生 `JWT_SECRET`，並等待你核准。對於由其他服務核發个憑證，請佢按名稱請求登記變數。

1. AI 會收到一個識別碼、請求狀態，摎一個以 Unix 秒為單位个期限。就算應用程式關起來，請求也做得送達。
2. 在應用程式內底打開對應个空間，進入 **AI 个請求**，核對操作、專案、資料夾、環境摎連結。愛拒絕，請用 **拒絕**。
3. 愛儲存外部憑證，請在應用程式个受保護欄位輸入值。愛匯入，請選專案內底个檔案，並在預覽內底選擇變數。愛連結，請選一支現有个金鑰，或者核對建議个參照。
4. 檢查目的地，用你个密碼摎系統對話框確認核准。AI 做得用識別碼查詢回條。淨有在固定專案工作階段內底、查詢已核准个請求，回條正會包含已授權連結个名稱摎路徑。

| 工具 | 輸入範例 | 核准之後个效果 |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | 在 VaultCenter 內底產生 32 位元組个隨機資料，存成 64 個十六進位字元，並連結變數。 |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | 儲存你在應用程式內底輸入个值，並連結。 |
| `vaultcenter_import` | `{}` | 匯入並連結你在應用程式內底做个選擇。代理程式毋會提供檔案路徑，也收毋到預覽。 |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | 連結同一個空間內底个一支金鑰。AI 做得建議一個已知个參照，例如 `{"name":"API_KEY","reference":"/local/shared/api"}`。 |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | 在同一個空間、專案摎環境查詢請求。毋會核准，也毋會延長請求。 |

愛產生、儲存或者連結金鑰，請在環境內底選一個還無人用个變數名稱。匯入會保留現有个連結，也允許重複使用值相同个參照。在本機金鑰庫，預覽最多比較 60 支金鑰，用來建議重複項目。在 AWS 空間，預覽毋會走遍金鑰庫去找相同个值。

在下面个畫面內底，第一個變數重複使用現有个金鑰，第二個變數新增一支金鑰，第三個變數無包含在匯入內底。核准之後，MCP 用戶端淨會收到選好个兩個連結。

![應用程式內底个匯入預覽，有一個虛構專案摎已隱藏个值](../assets/images/pedidos-da-ia.png)

請求个狀態做得係待處理（`pending`）、執行中（`processing`）、已核准（`approved`）、已拒絕（`rejected`）、已過期（`expired`）、已過時（`stale`），或者失敗（`failed`）。待處理个請求 15 分鐘後過期。每個空間最多有 50 筆未結案个請求。回條在建立後最多 24 小時內做得查詢。係講失敗，重複操作之前，請先檢查金鑰庫。

變更連結會撤銷該環境个指令授權。請重新啟動 MCP 伺服器，正使用新个版本。之前个工作階段還做得用識別碼查詢回條。請求無法度讀取值、核准、列出金鑰、選擇檔案，也無法度寫入透過通訊協定收到个值。

## 用虛構資料測試 {#testar-com-dados-ficticios}

安裝 [CLI](cli.md)，執行一擺 `vaultcenter demo`，再在 MCP 用戶端註冊一個本機伺服器。下面个範例使用有 `mcpServers` 區段个用戶端格式。請用你信任个執行檔安裝个絕對路徑。

```json
{
  "mcpServers": {
    "vaultcenter-demo": {
      "command": "/opt/tools/vaultcenter",
      "args": ["-w", "demo", "-p", "transcritor", "-e", "dev", "mcp", "--", "simular"]
    }
  }
}
```

請代理程式呼叫 `vaultcenter_status`。示範從一個變數開始。愛模擬更換，請在新个示範設定檔內底，執行 `vaultcenter -w demo save /demo/shared/openai --expected-version 1`。下擺診斷就會找出已過時个參照。`vaultcenter_run` 會更新合成个版本。核准佇列个五個工具，淨會出現在本機或者 AWS 空間。

## 其他工具 {#outras-ferramentas}

| 工具 | 輸入 | 效果 |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | 傳回 `ok`、缺少或者已過時个變數數量摎名稱。 |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | 在本機活動內底記錄一筆指名个請求。毋會授予存取權限，也毋會傳送訊息。 |
| `vaultcenter_run` | `{}` | 淨有設定內底有固定任務个時節正會出現。傳回成功或者失敗，毋含處理程序个輸出。 |

請求內底請使用 `MODEL_KEY` 這類識別碼。舊个工具 `vaultcenter_request_access` 淨會在活動內底建立一筆紀錄。愛請求需要在應用程式核准个變更，請用佇列个工具。

## 連結任務 {#vincular-uma-tarefa}

請選一個執行時間有限、無互動輸入个程式。檢查儲存庫、執行檔、指令稿摎相依套件。指令會在環境內底收到值，繼承值个子處理程序也會收到。佢還係做得按作業系統个權限存取檔案摎網路。

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

然後在伺服器設定內底，使用同樣个引數。

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

每擺執行，核心都會驗證專案版本、資料夾身分、執行檔摎佢个 SHA-256、引數、變數摎期限。核准預設有效 60 分鐘。用 `approve --ttl-minutes 15 -- ...` 設定 1 至 1440 之間个時間。視窗鎖定毋會取消仍然有效个授權。伺服器在啟動時固定版本。係講連結有變動，請重新啟動 MCP 並檢查權限。

處理程序用乾淨个環境啟動，淨有已授權个變數，在 Unix 頂背還有固定个 `PATH`。代理程式模式會拒絕控制變數，丟棄處理程序个三個串流，並將執行時間限制在五分鐘內。代理程式淨會收到結果。操作會記錄在本機目錄。

愛防止新个執行，請執行 `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check`。撤銷毋會結束已經收到變數个處理程序。變更連結也會令之前个核准失效。

## 信任邊界 {#fronteira-de-confianca}

- 請將伺服器設定在由擁有者控制个位置，毋好放在第三方个儲存庫內底。每個環境用一個處理程序，並用存取權限最小个 AWS 身分。
- 係講代理程式也做得毋受限制存取終端機、AWS 設定檔，或者使用者个檔案，佢就做得超出通訊協定个限制行動。只要有這種風險，就愛將代理程式摎保管憑證个使用者隔離。
- 請淨對你信任个任務使用 `vaultcenter_run`。伺服器一擺處理一個請求，並等到任務結束，或者達到五分鐘个上限。
- 通訊使用每行一則 JSON-RPC 訊息，每則收到个訊息上限係 64 KiB。用戶端從 `initialize` 摎 `notifications/initialized` 開始。伺服器毋會開啟網路埠。
