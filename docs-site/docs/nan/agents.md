---
title: 代理程式佮 MCP
---

# 予代理程式用的 VaultCenter（MCP）

伺服器講的是 [stdio 的 MCP](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports)。你佇用戶端的設定內底，固定工作區、專案、環境，若需要，閣固定單一个工作。AI 會當請求改連結。核准是佇應用程式內底進行。永遠毋通用聊天傳送憑證。

[輪替](rotation.md)佮 [STS 工作階段](temporary-sessions.md)需要佇 MCP 外口的本機核准。代理程式無法度設定排程、核發 AWS 工作階段，抑是收著管理金鑰。已經先授權的工作，會佇下一擺執行的時，用目前有效的版本。允許這个存取進前，請檢查程式佮伊的相依套件。

## 用一份設定佮濟个本機專案 {#usar-varios-projetos-locais-com-uma-configuracao}

若用戶端佇專案的資料夾啟動 MCP 程序，請用 `vaultcenter mcp --project-map /caminho/absoluto/projetos.json` 登錄一个伺服器。這个模式干焦用本機金鑰庫，佇 `dev` 環境，無執行指令。伺服器會拒絕 `-w`、`-p`、別的環境，佮 `--` 後壁的工作。

共對照表囥佇儲存庫外口的私人資料夾。佇 Unix，檔案愛屬佇你的使用者，權限是 `0600`，閣是無連結的一般檔案。請用正規的絕對路徑，比如講 `pwd -P` 的結果，閣逐个資料夾用獨一無二的識別碼。干焦包含你欲授權的根目錄。檔案上限是 1 MiB。

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

佇有 `mcpServers` 區段的用戶端，設定看起來按呢。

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

程序佇啟動的時，會揀上特定的根目錄。範例內底，`editor/api/src` 用 `editor-api`，`editor/docs` 用 `editor`，`editor-old` 佇對照表外口。若無對應，MCP 就用空的工具清單連線，袂開啟目錄。儲存庫內底的任何檔案攏袂揀範圍。代理程式無法度用引數改伊。佇別的資料夾有仝款身分的登錄，會中斷連線。

預設逐筆登錄攏包含伊的子資料夾。對包含獨立專案的資料夾，請用 `"exact": true`。範例內底，`site` 有授權，`site/cliente` 無工具，就算對照表內底有較闊的根目錄嘛仝款。較深、明確的項目猶是有效。若資料夾予人移除，其他的路由猶是有效。請移除舊的項目，避免路徑閣被使用。

第一擺登錄進前，佇列的四種請求、收據查詢，佮本機審核攏會當用。請佇應用程式核對專案的建立、資料夾佮第一个連結。核准的時，應用程式會共專案佮連結一起寫入。拒絕抑是任伊到期，資料夾就保持無登錄。核准了後，原本的工作階段猶是會當查詢收據。請重新連線，才用新的連結做工課。

範圍是綴程序佇啟動時的資料夾。換專案抑是編輯對照表的時，請結束程序，閣重新連線。若用戶端攏佇固定的資料夾啟動，抑是佇專案之間重複使用仝一个程序，請用本機選擇器，抑是為逐个專案設定明確的伺服器。

### 佇 Linux 逐擺請求揀專案 {#escolher-o-projeto-a-cada-pedido-no-linux}

佇無可靠工作資料夾的用戶端，比如講 Claude Desktop，請用下跤的引數取代前面的。

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

選擇器會忽略目前的資料夾。逐擺產生、登錄金鑰、匯入抑是連結的請求，VaultCenter 會透過 `/usr/bin/zenity` 開啟本機專案清單。請核對專案佮資料夾。揀目的地，只是共請求放入佇列。核准猶是佇應用程式內底。取消、予視窗開 45 秒，抑是無圖形介面的情形下嘗試，攏會中斷請求。

用戶端會收著識別碼、狀態佮期限。核准了後，卡片嘛會顯示數量。對照表佮連結袂佇回應內底。查詢干焦接受仝一个連線近來核發的 50 个識別碼。重新連線，這个查詢就結束。這个模式無一般診斷、無單獨的存取請求，嘛無工作執行。

## MCP App 佮批次審核 {#widget-e-revisao-em-lote}

對 0.5.0 版開始，VaultCenter 佇本機伺服器包含一个 [MCP App](https://modelcontextprotocol.io/extensions/apps/overview)：出現佇對話內底的審核卡片。較早的版本內底，伊號做 widget。資源 `ui://vaultcenter/review.html` 用 MCP Apps 通訊協定，嘛接受 OpenAI 的 widget 橋接，所以仝一張卡片 Claude 佮 Codex 攏會當用。伊免 HTTP 伺服器、通道抑是雲端帳戶就會當運作。顯示看用戶端佮版本：佇終端機，請求會用文字顯示。本機 `stdio` 設定，愛佇有金鑰庫的電腦上。伊無法度共遠端聊天連到電腦。

卡片用應用程式的顏色、字型佮圖示，閣綴用戶端的淺色抑是深色主題。伊顯示請求的狀態、期限佮核准的數量，永遠袂顯示變數名稱、路徑抑是值。

![MCP App 的卡片，顯示一个虛構、待處理的請求，佮「在這台電腦上審核」按鈕](../assets/images/review-widget.png)

1. 請求用專案匯入，抑是連結一个現有的參照。請求佇 15 分鐘後到期。共 AI 指向 VaultCenter，叫伊毋通開檔案，嘛毋通顯示檔案的內容。
2. 佇卡片，點 **在這台電腦上審核**。若用戶端干焦顯示文字，請伊用請求的識別碼呼叫 `vaultcenter_review`，抑是開啟 **本機金鑰庫 → AI 的請求 → 規批檢查**。佇原生視窗共金鑰庫開鎖。核對標示出來的專案，佮包含的其他請求。
3. 審核會集合上濟 20 个佇 `dev` 的本機專案。逐筆匯入，應用程式會先試根目錄的 `.env`，若無，就試結尾是 `.env` 的唯一檔案。若有疑問，請佇應用程式內底揀檔案。使用 **揀建議項目**，核對名稱。有明確參照的連結，需要你勾選專案抑是變數的核取方塊。若欲揀無仝的參照，抑是佇金鑰庫揣相仝的金鑰，請用個別審核。
4. 點 **審核**，核對會留佇外口的專案、檔案佮目的地。勾選確認，輸入本機密碼，閣揀 **規批批准**。核對系統對話框。操作會佇第一个寫入失敗的時陣停落來，閣保留已經核准的。無佇揀選內的請求，會繼續留佇佇列，到處理抑是到期為止。
5. 更新卡片，查詢彼个請求。`vaultcenter_review_status` 工具干焦回傳識別碼、狀態、期限佮核准的數量。固定專案的一般查詢 `vaultcenter_request_status`，嘛可能回傳核准的名稱佮參照。這兩个工具攏袂提供值，嘛袂授權指令。

![佇應用程式內底的審核，三个虛構專案內底有一个已經揀起來](../assets/images/review-batch.png)

### 佇本機用戶端安裝 {#instalar-nos-clientes-locais}

- **Codex 佮 Claude Code** 會當用頂懸描述、照資料夾的對照表。更新執行檔了後，請重新啟動 MCP 程序。若欲自動開啟，請共仝版本的 `vaultcenter` 佮 `vaultcenter-desktop` 安裝佇仝一个受信任的資料夾。
- **Claude Desktop** 用 `mcpServers` 設定佮頂懸的 Linux 選擇器，會顯示卡片。佇 Linux，檔案是 `~/.config/Claude/claude_desktop_config.json`。伊可能囥別个伺服器的祕密資料，所以請你家己編輯，毋通共內容貼入對話。若用戶端重新啟動連線，請直接佇 VaultCenter 追蹤較早的請求。
- 有支援[本機外掛程式](https://developers.openai.com/plugins/deploy/desktop-only)的 **ChatGPT Desktop 佮 Codex**，用版本頁面的 `vaultcenter-widget` 套件，伊會予 MCP App 做外掛程式。伊逐擺請求，攏透過 Zenity 問專案。請先佇 `~/.config/vaultcenter/projects.json` 建立對照表，權限是 `0600`，閣用 `SHA256SUMS` 核對套件。

```sh
tar -xzf vaultcenter-widget-0.7.1-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.1"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

重新開啟用戶端，確認外掛程式已經啟用。若已經有逐个資料夾的伺服器，請干焦揀其中一个來送逐筆請求。套件包含執行檔佮外掛程式的公開設定。請共私人的對照表留佇外口。逐个版本攏愛安裝新的套件。若欲對程式碼產生套件，請照[編譯指南](install.md#compilar)編譯兩个執行檔，閣佇儲存庫外口，用新的資料夾執行 `bash scripts/package-widget.sh`。

## 連接本機專案 {#conectar-um-projeto-local}

佇應用程式登錄專案佮環境，抑是佇專案資料夾執行 `vaultcenter -p editor -e dev init`。用已安裝執行檔的絕對路徑設定 MCP 用戶端。範例用預設的本機金鑰庫，無存取工作的權限。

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

請用佮應用程式仝一个使用者佮資料目錄。若是已經登錄的 AWS 工作區，請佇 `"-p"` 進前加 `"-w", "equipe"`。逐个專案佮環境攏愛一份設定。

## 核准請求 {#aprovar-um-pedido}

比如講，請 AI 透過 VaultCenter 產生 `JWT_SECRET`，閣等你核准。若是別个服務核發的憑證，請伊用名稱請求登錄變數。

1. AI 會收著一个識別碼、請求的狀態，佮用 Unix 秒做單位的期限。應用程式關起來的時，請求嘛會當送到。
2. 佇應用程式開啟對應的工作區，進入 **AI 的請求**，核對動作、專案、資料夾、環境佮連結。若欲拒絕，請用 **拒絕**。
3. 欲儲存外部的憑證，請佇應用程式受保護的欄位輸入值。欲匯入，請揀專案內底的檔案，閣佇預覽內底揀變數。欲連結，請揀現有的金鑰，抑是核對建議的參照。
4. 檢查目的地，用密碼佮系統對話框確認核准。AI 會當用識別碼查詢收據。干焦佇固定專案工作階段查詢已核准的請求，才會包含授權連結的名稱佮路徑。

| 工具 | 範例輸入 | 核准後的效果 |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | 佇 VaultCenter 產生 32 个隨機位元組，儲存做 64 个十六進位字元，閣連結變數。 |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | 儲存你佇應用程式輸入的值，閣連結。 |
| `vaultcenter_import` | `{}` | 匯入閣連結你佇應用程式做的選擇。代理程式無提供檔案路徑，嘛收無預覽。 |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | 連結仝一个工作區的金鑰。AI 會當建議知影的參照，比如講 `{"name":"API_KEY","reference":"/local/shared/api"}`。 |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | 佇仝一个工作區、專案佮環境查詢請求。袂核准，嘛袂更新請求。 |

欲產生、儲存抑是連結金鑰，請揀環境內底猶閒的變數名稱。匯入會保留現有的連結，閣容許重複使用值相仝的參照。佇本機金鑰庫，預覽會比較上濟 60 支金鑰，來建議重複的。佇 AWS 工作區，預覽袂佇金鑰庫內底揣相仝的值。

佇下跤的畫面，第一个變數重複使用現有的金鑰，第二个建立金鑰，第三个留佇匯入以外。MCP 用戶端佇核准了後，干焦收著你揀的兩个連結。

![佇應用程式內底的匯入預覽，有一个虛構的專案佮隱藏的值](../assets/images/pedidos-da-ia.png)

請求的狀態會當是待處理（`pending`）、執行中（`processing`）、已核准（`approved`）、已拒絕（`rejected`）、已到期（`expired`）、已過時（`stale`），抑是失敗（`failed`）。待處理的請求佇 15 分鐘後到期。逐个工作區上濟 50 个進行中的請求。收據佇建立後上濟保留 24 小時。若失敗，重複操作進前請先核對金鑰庫。

改連結會撤銷彼个環境指令的授權。請重新啟動 MCP 伺服器，才用新的修訂做工課。較早的工作階段猶是會當用識別碼查詢收據。請求無法度讀值、核准、列出金鑰、揀檔案，抑是寫入通訊協定收著的值。

## 用虛構資料測試 {#testar-com-dados-ficticios}

安裝 [CLI](cli.md)，執行一擺 `vaultcenter demo`，閣佇 MCP 用戶端登錄本機伺服器。下跤的範例用有 `mcpServers` 區段的用戶端格式。請用你信任的執行檔安裝的絕對路徑。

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

請代理程式呼叫 `vaultcenter_status`。示範用一个變數開始。佇新的示範設定檔執行 `vaultcenter -w demo save /demo/shared/openai --expected-version 1`，來模擬換金鑰。下一擺診斷會指出過時的參照。`vaultcenter_run` 會更新合成的版本。核准佇列的五个工具，干焦佇本機抑是 AWS 工作區才會出現。

## 其他工具 {#outras-ferramentas}

| 工具 | 輸入 | 效果 |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | 回傳 `ok`、數量，佮欠缺抑是過時變數的名稱。 |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | 佇本機活動記錄指名的請求。袂授予存取，嘛袂送訊息。 |
| `vaultcenter_run` | `{}` | 干焦佇設定內底有固定工作的時才出現。回傳成功抑是失敗，無程序的輸出。 |

請求內底請用 `MODEL_KEY` 這種識別碼。舊的 `vaultcenter_request_access` 工具，干焦佇活動內底建立記錄。若欲請求需要佇應用程式核准的改變，請用佇列的工具。

## 連結工作 {#vincular-uma-tarefa}

請揀時間有限、無互動輸入的程式。核對儲存庫、執行檔、指令碼佮相依套件。指令佇環境內底收著值，繼承伊們的任何子程序嘛仝款。伊猶是會當照作業系統的權限存取檔案佮網路。

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

後來，佇伺服器設定使用仝款的引數。

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

逐擺執行，核心都會驗證專案修訂、資料夾身分、執行檔佮伊的 SHA-256、引數、變數佮期限。核准預設有效 60 分鐘。用 `approve --ttl-minutes 15 -- ...` 設定 1 到 1440 的間隔。鎖起來視窗並袂取消有效的授權。伺服器佇啟動的時陣固定修訂。若連結有變，請重新啟動 MCP，閣檢查權限。

程序用乾淨的環境啟動，干焦有授權的變數，閣佇 Unix 有固定的 `PATH`。代理程式模式會拒絕控制變數、共三條串流攏拍掉，閣共執行限制佇五分鐘。代理程式干焦收著結果。操作會記錄佇本機目錄。

欲阻止新的執行，請執行 `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check`。撤銷並袂結束已經收著變數的程序。改連結嘛會使較早的核准失效。

## 信任邊界 {#fronteira-de-confianca}

- 請佇擁有者控制的位置設定伺服器，佇第三方儲存庫外口。逐个環境一个程序，閣用權限上少的 AWS 身分。
- 若代理程式嘛有終端機、AWS 設定檔抑是使用者檔案的無限制存取，伊就會當佇通訊協定的限制外口行動。若這是風險，請共代理程式佮保管憑證的使用者隔離。
- `vaultcenter_run` 干焦搭配你信任的工作使用。伺服器一擺處理一个請求，閣等工作結束，抑是到五分鐘的限制。
- 通訊用逐行一則 JSON-RPC 訊息，收著的訊息上限是 64 KiB。用戶端對 `initialize` 佮 `notifications/initialized` 開始。伺服器袂開網路埠。
