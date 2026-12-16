---
title: 本機程式
---

# Linux 上面嘅本機程式

選用嘅 `vaultcenter-app` 執行檔會啟動同本機密鑰庫入面開發項目連結嘅程式。審核由密鑰庫擁有者喺終端機做。呢個權限獨立於 MCP 指令嘅批准，亦唔會為 MCP 伺服器增加工具。

## 使用之前 {#antes-de-usar}

只喺個人工作階段，並配合你已經檢查過程式碼嘅配接器使用。每個配接器都係一個本機 Python 程式。佢喺環境入面收到變數嘅值。應用程式嘅程式碼同子程序都可能接觸到憑證。只揀需要嘅名稱，並將唔使用佢哋嘅子程序嘅環境變數移除。同一個使用者入面，任何可以執行啟動器嘅程序，都可以請求一個已授權嘅設定檔。請同時保護呢個系統帳號。

啟動器會核對路徑、資料夾身份、連結、直譯器、配接器，同設定檔列出嘅檔案。呢個核對唔會自動涵蓋所有依賴，亦唔會阻止同一個帳號嘅另一個程序同時更換檔案。請用私人資料夾，並避免執行冇審核過嘅第三方程式碼嘅項目。網絡隔離要喺每個項目嘅驗證器入面實現。`check` 選項會關閉標準輸入並丟棄輸出。

## 準備設定檔 {#preparar-um-perfil}

用 `cargo build --release --locked -p vaultcenter --bin vaultcenter-app` 編譯。將執行檔安裝喺受保護嘅個人資料夾。喺 `~/.local/lib/vaultcenter/consumers/` 為你嘅配接器建立一個私人資料夾。每個檔案嘅權限必須係 `0600` 或者 `0700`。系統 Python 用 `-I -B` 執行檔案。啟動器同配接器之間冇命令直譯器。

將計劃存放喺儲存庫以外嘅私人 JSON。用真實嘅絕對路徑。範例假設項目已經喺 `dev` 環境登記。

```json
[
  {
    "id": "exemplo-check",
    "project": "exemplo",
    "dir": "/home/usuario/projeto",
    "source": ".env",
    "script": "/home/usuario/.local/lib/vaultcenter/consumers/conferir.py",
    "args": [],
    "files": ["/home/usuario/projeto/carregador.py"],
    "forward": false,
    "check": true,
    "names": ["EXAMPLE_TOKEN"]
  }
]
```

`names` 欄位冇或者係空嘅，就包含所有連結。`source` 欄位指出初次比較用嘅檔案。開咗 `forward` 之後，配接器喺使用參數之前必須先驗證。絕對唔好接受任意程式、shell 指令、外掛目錄，或者由呼叫者揀嘅設定檔。唔好喺參數入面放憑證。

## 核對同授權 {#conferir-e-autorizar}

喺本機批准入面，輸入 `ATIVAR` 並用 VaultCenter 嘅密碼。輸入會被隱藏。每次審核最多可以試三次，或者留空欄位撳 Enter 取消。

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

`--compare` 選項會喺記錄授權之前，核對密鑰庫同原本檔案入面已連結嘅值。一有差異，成批就會取消。一個有用嘅測試，應該用私人副本嘅設定（冇已遷移嘅行）開啟應用程式嘅載入器。喺由原件移除嗰啲行之前，請先核對結果。保留一份加密副本，並喺更換之後重複測試。

如果要包含日常使用嘅設定檔，請審核同一份計劃，並喺冇 `--checks-only` 嘅情況下批准。預設有效期係 24 小時。明確嘅 `--until-revoked` 選項會令設定檔保持授權，直到撤銷或者連結有變。清理完檔案之後，更新時請省略 `--compare`。已固定嘅檔案一有變動，就會阻止執行，直到重新審核。

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

撤銷只影響新嘅執行。現有程序可以繼續用之前嘅憑證，直到重新啟動。設定檔唔會跟住密鑰庫嘅可攜副本移動。請將計劃同配接器分開保管，並喺復原安裝時檢查權限。

## 遷移之後新增識別碼 {#acrescentar-identificadores-depois-da-migracao}

如果一個公開識別碼同一個測試憑證嘅文字一樣，請保持分開嘅參照。咁樣更換憑證就唔會改到識別碼。準備一份計劃，載有同一個項目嘅所有設定檔、同一個資料夾同同一個來源檔案。喺 `approve` 之前先用 `review`，並用 `--add-id=EXAMPLE_CLIENT_ID` 選項。呢個選項可以重複，用於以 `_CLIENT_ID` 或者 `_ACCESS_KEY_ID` 結尾嘅名稱。每個變數喺 `/local/<projeto>/dev/` 入面都會有自己嘅參照。

審核會顯示名稱同目的地。檔案必須保持不變，直到確認。新嘅項目修訂版本會令之前嘅授權失效，並且只記錄已批准嘅設定檔。呢個操作唔會由來源檔案移除任何行。編輯檔案之前，請用乾淨嘅設定重複測試。變更之後，更新清單同副本。
