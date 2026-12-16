---
title: 代理同 MCP
---

# 透過 MCP 俾代理用嘅 VaultCenter

伺服器講 [MCP over stdio](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports)。你喺客戶端設定入面固定工作空間、項目、環境，如有需要仲可以固定單一工作。AI 可以請求改連結，而批准喺應用程式入面進行。千祈唔好透過對話傳送憑證。

[輪換](rotation.md) 同 [STS 工作階段](temporary-sessions.md) 需要喺 MCP 以外做本機批准。代理唔可以設定排程、簽發 AWS 工作階段，或者收到管理密鑰。已經預先授權嘅工作，下次執行就會用現行版本。准許呢個存取之前，請先檢查程式同佢嘅依賴。

## 用一個設定處理多個本機項目 {#usar-varios-projetos-locais-com-uma-configuracao}

如果客戶端喺項目資料夾入面啟動 MCP 程序，請用 `vaultcenter mcp --project-map /caminho/absoluto/projetos.json` 登記一個伺服器。呢個模式只用本機密鑰庫，喺 `dev` 環境，唔會執行指令。伺服器會拒絕 `-w`、`-p`、其他環境，同埋 `--` 後面嘅工作。

將對應表存放喺儲存庫以外嘅私人資料夾。喺 Unix 上面，檔案要屬於你嘅使用者、權限係 `0600`，並且係冇連結嘅普通檔案。用規範嘅絕對路徑，例如 `pwd -P` 嘅輸出，並且每個資料夾用獨一無二嘅識別碼。只放你想授權嘅根目錄。檔案上限係 1 MiB。

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

喺有 `mcpServers` 區段嘅客戶端，設定係咁樣。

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

程序啟動嗰時會揀最具體嘅根目錄。喺例子入面，`editor/api/src` 用 `editor-api`，`editor/docs` 用 `editor`，而 `editor-old` 就唔喺對應表入面。冇符合嘅話，MCP 會用空嘅工具清單連接，唔會開啟目錄。儲存庫入面冇任何檔案可以揀範圍。代理亦唔可以用參數改佢。如果另一個資料夾有同一個身份嘅登記，連接會中斷。

預設情況下，每個條目都包含佢嘅子資料夾。對於裝住多個獨立項目嘅資料夾，用 `"exact": true`。喺例子入面，`site` 獲授權，而 `site/cliente` 冇工具，就算對應表入面有更闊嘅根目錄都一樣。更深一層嘅明確條目仍然有效。如果移除咗一個資料夾，其他路由仍然可用。請移除舊條目，避免個路徑又被用返。

第一次登記之前，隊列嘅四種請求、收據查詢同本機審核都可以用。請喺應用程式入面核對項目嘅建立、資料夾同第一個連結。批准嗰時，應用程式會一齊寫入項目同連結。拒絕或者任由佢過期，資料夾都會保持未登記。批准之後，原本嘅工作階段仍然可以查詢收據。重新連接就可以用新連結工作。

範圍跟隨程序啟動時嘅資料夾。轉項目或者編輯對應表之後，請結束程序再重新連接。如果客戶端永遠喺固定資料夾啟動，或者喺不同項目之間重用同一個程序，就用本機選擇器，或者為每個項目設定一個明確嘅伺服器。

### 喺 Linux 上面每次請求都揀項目 {#escolher-o-projeto-a-cada-pedido-no-linux}

如果客戶端冇可靠嘅工作資料夾，例如 Claude Desktop，請用以下參數取代之前嗰組。

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

選擇器會忽略目前資料夾。每次產生、登記密鑰、匯入或者連結嘅請求，VaultCenter 都會透過 `/usr/bin/zenity` 開啟一個本機項目清單。請核對項目同資料夾。揀目的地只係將請求放入隊列，批准仍然要喺應用程式入面做。取消、等視窗開住 45 秒，或者喺冇圖形介面嘅情況下嘗試，都會中斷請求。

客戶端會收到識別碼、狀態同期限。批准之後，卡片亦會顯示數量。對應表同連結唔會出現喺回應入面。查詢只接受同一個連接最近簽發嘅 50 個識別碼。重新連接會結束呢個查詢。呢個模式冇一般診斷、獨立嘅存取請求，亦唔可以執行工作。

## MCP App 同批次審核 {#widget-e-revisao-em-lote}

由 0.5.0 版開始，VaultCenter 喺本機伺服器入面包含一個 [MCP App](https://modelcontextprotocol.io/extensions/apps/overview)：一張喺對話入面出現嘅審核卡片。早期版本叫佢做 widget。資源 `ui://vaultcenter/review.html` 用 MCP Apps 協定，亦接受 OpenAI 嘅 widget 橋接，所以同一張卡片可以俾 Claude 同 Codex 用。佢唔使 HTTP 伺服器、通道或者雲端帳號。會唔會顯示要睇客戶端同版本：喺終端機入面，請求會以文字顯示。透過 `stdio` 嘅本機設定必須喺有密鑰庫嘅電腦上面。佢唔會將遠端對話連去呢部電腦。

卡片用應用程式嘅顏色、字體同圖示，並跟隨客戶端嘅淺色或者深色主題。佢會顯示請求狀態、期限同已批准嘅數量，絕對唔會顯示變數名稱、路徑或者密鑰值。

![MCP App 卡片，顯示一個虛構嘅待處理請求同「喺呢部電腦審核」掣](../assets/images/review-widget.png)

1. 請求按項目匯入，或者連結一個現有嘅參照。請求 15 分鐘後過期。叫 AI 指向 VaultCenter，並要求佢唔好開啟檔案，亦唔好顯示內容。
2. 喺卡片入面撳 **喺呢部電腦審核**。如果客戶端只顯示文字，就叫佢用請求嘅識別碼呼叫 `vaultcenter_review`，或者開啟 **本機密鑰庫 → AI 請求 → 一次過檢查**。喺原生視窗解鎖密鑰庫。核對標示出嚟嘅項目，同埋包括咗嘅其他請求。
3. 審核最多可以合併 20 個唔同嘅本機 `dev` 項目。每個匯入，應用程式都會嘗試根目錄嘅 `.env`，冇嘅話就搵單一一個以 `.env` 結尾嘅檔案。如果有疑問，就喺應用程式入面揀檔案。用 **揀選建議項目** 並核對名稱。有明確參照嘅連結，需要你剔項目或者變數嘅方格。如果想揀另一個參照，或者喺密鑰庫入面搵相同嘅密鑰，請用逐個審核。
4. 撳 **審核**，核對會被排除嘅項目、檔案同目的地。剔選確認，輸入本機密碼，再揀 **一次過批准**。核對系統對話框。操作會喺第一次寫入失敗就停，並保留已經批准嘅部分。唔喺揀選範圍入面嘅請求會繼續留喺隊列，直到處理完或者過期。
5. 重新整理卡片就可以查詢嗰個請求。`vaultcenter_review_status` 工具只會傳回識別碼、狀態、期限同已批准嘅數量。固定項目工作階段嘅 `vaultcenter_request_status` 一般查詢，亦可能傳回已批准嘅名稱同參照。兩個工具都唔會提供密鑰值，亦唔會授權指令。

![應用程式入面嘅審核畫面，三個虛構項目入面揀咗一個](../assets/images/review-batch.png)

### 喺本機客戶端安裝 {#instalar-nos-clientes-locais}

- **Codex 同 Claude Code** 可以用上面講嘅按資料夾對應表。更新執行檔之後，請重新啟動 MCP 程序。如果要自動開啟，請將同一版本嘅 `vaultcenter` 同 `vaultcenter-desktop` 安裝喺同一個信任嘅資料夾。
- **Claude Desktop** 用 `mcpServers` 設定同上面嘅 Linux 選擇器顯示卡片。喺 Linux 上面，檔案係 `~/.config/Claude/claude_desktop_config.json`。佢可能存有其他伺服器嘅密鑰，所以請自己編輯，唔好將內容貼入對話。如果客戶端重新啟動連接，請直接喺 VaultCenter 入面追蹤之前嘅請求。
- 支援 [本機外掛](https://developers.openai.com/plugins/deploy/desktop-only) 嘅 **ChatGPT Desktop 同 Codex**，用版本頁入面嘅 `vaultcenter-widget` 套件，佢以外掛形式帶有 MCP App。每次請求佢都會透過 Zenity 問你揀項目。請先喺 `~/.config/vaultcenter/projects.json` 建立對應表，權限設為 `0600`，並用 `SHA256SUMS` 核對套件。

```sh
tar -xzf vaultcenter-widget-0.7.1-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.1"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

重新開啟客戶端，確認外掛已啟用。如果已經有按資料夾嘅伺服器，每次請求只揀其中一個發送。套件載有執行檔同外掛嘅公開設定。請將私人對應表放喺套件以外。每個版本都要安裝新套件。如果要由原始碼產生套件，請按 [編譯指南](install.md#compilar) 編譯兩個執行檔，然後喺儲存庫以外一個新資料夾執行 `bash scripts/package-widget.sh`。

## 連接本機項目 {#conectar-um-projeto-local}

喺應用程式入面登記項目同環境，或者喺項目資料夾執行 `vaultcenter -p editor -e dev init`。用已安裝執行檔嘅絕對路徑設定 MCP 客戶端。例子用預設嘅本機密鑰庫，冇任何工作嘅存取權。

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

要用同應用程式一樣嘅使用者同資料目錄。如果係已登記嘅 AWS 工作空間，請喺 `"-p"` 前面加入 `"-w", "equipe"`。每個項目同環境建立一份設定。

## 批准一個請求 {#aprovar-um-pedido}

舉例，叫 AI 透過 VaultCenter 產生 `JWT_SECRET`，並等你批准。如果係另一個服務簽發嘅憑證，就叫佢按名稱請求登記呢個變數。

1. AI 會收到一個識別碼、請求狀態，同一個以 Unix 秒數表示嘅期限。就算應用程式關咗，請求都可以送到。
2. 喺應用程式入面開啟對應嘅工作空間，進入 **AI 請求**，核對操作、項目、資料夾、環境同連結。如果要拒絕，用 **拒絕**。
3. 如果要儲存外部憑證，請喺應用程式受保護嘅欄位輸入值。如果要匯入，請揀項目內嘅一個檔案，並喺預覽入面揀變數。如果要連結，請揀一把現有嘅密鑰，或者核對建議嘅參照。
4. 檢查目的地，並用密碼同系統對話框確認批准。AI 可以用識別碼查詢收據。只有固定項目工作階段入面已批准請求嘅查詢，先會包含已授權連結嘅名稱同路徑。

| 工具 | 輸入範例 | 批准後嘅效果 |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | 喺 VaultCenter 入面產生 32 個隨機位元組，儲存為 64 個十六進位字元，並連結變數。 |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | 儲存你喺應用程式入面輸入嘅值，並連結。 |
| `vaultcenter_import` | `{}` | 匯入並連結你喺應用程式入面嘅選擇。代理唔會提供檔案路徑，亦唔會收到預覽。 |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | 連結同一個工作空間嘅一把密鑰。AI 可以建議一個已知嘅參照，例如 `{"name":"API_KEY","reference":"/local/shared/api"}`。 |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | 喺同一個工作空間、項目同環境查詢請求。唔會批准，亦唔會延長請求。 |

如果要產生、儲存或者連結密鑰，請揀一個環境入面仲未用過嘅變數名稱。匯入會保留現有連結，並容許重用值相同嘅參照。喺本機密鑰庫，預覽最多比較 60 把密鑰嚟建議重複項。喺 AWS 工作空間，預覽唔會喺密鑰庫入面搜尋相同嘅值。

喺下面嘅畫面入面，第一個變數重用咗一把現有密鑰，第二個建立一把密鑰，而第三個就唔喺今次匯入入面。MCP 客戶端喺批准之後，只會收到揀咗嘅兩個連結。

![應用程式入面嘅匯入預覽，有一個虛構項目同隱藏咗嘅值](../assets/images/pedidos-da-ia.png)

請求可以係待處理（`pending`）、執行中（`processing`）、已批准（`approved`）、已拒絕（`rejected`）、已過期（`expired`）、已過時（`stale`）或者失敗（`failed`）。待處理嘅請求 15 分鐘後過期。每個工作空間最多有 50 個未完成嘅請求。收據由建立之後最多保留 24 小時。如果失敗，重複操作之前請先檢查密鑰庫。

改連結會撤銷嗰個環境入面指令嘅授權。請重新啟動 MCP 伺服器，先至用新嘅修訂版本。之前嘅工作階段仍然可以用識別碼查詢收據。呢啲請求唔准讀取密鑰值、批准、列出密鑰、揀檔案，或者寫入透過協定收到嘅值。

## 用虛構數據測試 {#testar-com-dados-ficticios}

安裝 [CLI](cli.md)，執行一次 `vaultcenter demo`，然後喺 MCP 客戶端登記一個本機伺服器。下面嘅例子用有 `mcpServers` 區段嘅客戶端格式。請用你信任嘅執行檔安裝嘅絕對路徑。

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

叫代理呼叫 `vaultcenter_status`。示範由一個變數開始。喺全新嘅示範設定檔入面執行 `vaultcenter -w demo save /demo/shared/openai --expected-version 1`，就可以模擬換密鑰。下一次診斷會指出過時嘅參照。`vaultcenter_run` 會更新合成版本。批准隊列嘅五個工具，只會出現喺本機或者 AWS 工作空間。

## 其他工具 {#outras-ferramentas}

| 工具 | 輸入 | 效果 |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | 傳回 `ok`、數量，同缺少或者過時嘅變數名稱。 |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | 喺本機活動入面記錄一個具名請求。唔會授予存取權，亦唔會傳送訊息。 |
| `vaultcenter_run` | `{}` | 只會喺設定入面有固定工作嘅時候出現。傳回成功或者失敗，冇程序輸出。 |

請求入面請用 `MODEL_KEY` 呢類識別碼。舊嘅 `vaultcenter_request_access` 工具只係喺活動入面建立一條記錄。如果要請求一項需要喺應用程式批准嘅改動，請用隊列嘅工具。

## 連結一個工作 {#vincular-uma-tarefa}

揀一個運行時間有限、冇互動輸入嘅程式。檢查儲存庫、可執行檔、腳本同依賴。指令喺環境入面收到值，繼承呢啲值嘅任何子程序亦一樣。佢仍然可以按作業系統嘅權限存取檔案同網絡。

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

之後，喺伺服器設定入面用同一組參數。

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

每次執行，核心都會核對項目修訂版本、資料夾身份、可執行檔同佢嘅 SHA-256、參數、變數同期限。批准預設有效 60 分鐘。可以用 `approve --ttl-minutes 15 -- ...` 設定 1 至 1440 嘅區間。鎖定視窗唔會取消仍然有效嘅授權。伺服器喺啟動時固定修訂版本。如果連結有變，請重新啟動 MCP 並檢查權限。

程序用乾淨嘅環境啟動，只有已授權嘅變數，喺 Unix 上面仲有固定嘅 `PATH`。代理模式會拒絕控制變數，丟棄程序嘅三個串流，並將執行限制喺五分鐘。代理只會收到結果。操作會記錄喺本機目錄。

如果要阻止新嘅執行，執行 `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check`。撤銷唔會結束已經收到變數嘅程序。改連結亦會令之前嘅批准失效。

## 信任邊界 {#fronteira-de-confianca}

- 喺由擁有者控制、唔屬於第三方儲存庫嘅位置設定伺服器。每個環境用一個程序，同埋用權限最少嘅 AWS 身份。
- 如果代理亦可以不受限制咁用終端機、AWS 設定檔或者使用者嘅檔案，佢就可以喺協定嘅限制以外行動。只要風險係咁，就要將代理同持有憑證嘅使用者隔離。
- `vaultcenter_run` 只配合信任嘅工作使用。伺服器一次處理一個請求，並等到工作完成或者五分鐘上限。
- 通訊用每行一個 JSON-RPC 訊息，每個收到嘅訊息上限係 64 KiB。客戶端以 `initialize` 同 `notifications/initialized` 開始。伺服器唔會開啟網絡埠。
