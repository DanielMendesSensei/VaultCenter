---
title: 本機程式
---

# Linux 頂背个本機程式

選用个執行檔 `vaultcenter-app`，會啟動連結到本機金鑰庫開發專案个程式。審核由金鑰庫擁有者在終端機進行。這項權限摎 MCP 个指令核准係獨立个，也毋會替 MCP 伺服器增加工具。

## 使用之前 {#antes-de-usar}

淨在個人工作階段使用，而且轉接程式个程式碼係你檢查過个。每個轉接程式都係一個本機 Python 程式。佢透過環境收到變數个值。應用程式个程式碼摎子處理程序，都有可能存取憑證。請淨選擇需要个名稱，並將無用到个子處理程序，從環境內底移除這兜變數。任何同一個使用者、做得執行啟動器个處理程序，都做得請求已授權个設定檔。也請保護這個系統帳戶。

啟動器會核對路徑、資料夾身分、連結、直譯器、轉接程式，摎設定檔內底列出个檔案。核對毋會自動涵蓋所有相依套件，也毋會防止同一個帳戶个另外一個處理程序同時更換檔案。請用私人資料夾，避免專案執行無經過檢查个第三方程式碼。網路隔離愛在每個專案个驗證器內實作。選項 `check` 會關閉標準輸入，並丟棄輸出。

## 準備設定檔 {#preparar-um-perfil}

用 `cargo build --release --locked -p vaultcenter --bin vaultcenter-app` 編譯。將執行檔安裝到受保護个個人資料夾。在 `~/.local/lib/vaultcenter/consumers/` 為你个轉接程式建立一個私人資料夾。每個檔案个權限愛係 `0600` 或者 `0700`。系統个 Python 用 `-I -B` 執行檔案。啟動器摎轉接程式之間，無任何指令直譯器。

請將計畫放在儲存庫外背个私人 JSON 內底。用真實个絕對路徑。範例假設專案已經在 `dev` 環境登記。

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

欄位 `names` 無寫，或者係空个，就包含所有連結。欄位 `source` 指出初次比較使用个檔案。開啟 `forward` 个時節，轉接程式愛在使用引數之前驗證佢兜。毋好接受任意程式、shell 指令、外掛程式資料夾，或者由呼叫者選擇个設定檔。毋好在引數內底放憑證。

## 核對摎授權 {#conferir-e-autorizar}

在本機核准，輸入 `ATIVAR`，並使用 VaultCenter 个密碼。輸入內容會隱藏。每擺審核做得嘗試最多三擺，或者欄位空白按 Enter 取消。

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

選項 `--compare` 會在登記授權之前，核對金鑰庫摎原始檔案內底已連結个值。有差異，整批就會取消。有用个測試，愛用一份私人設定複本開啟應用程式个載入器，複本內底無已經遷移个那幾行。從原始檔案移除這兜行之前，請先核對結果。保留一份加密備份，更換之後重複測試。

愛納入平常使用个設定檔，請審核同一份計畫，再毋加 `--checks-only` 核准。預設有效期係 24 小時。明確選項 `--until-revoked` 會讓設定檔維持授權，直到撤銷或者連結變動。清理檔案之後，更新時請省略 `--compare`。固定个檔案一有變動，就無法度執行，直到重新審核。

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

撤銷會影響新个執行。現有个處理程序，在重新啟動之前，可能會繼續用之前个憑證。設定檔毋會隨金鑰庫个可攜備份一齊移動。請將計畫摎轉接程式另外保管，復原安裝个時節，再檢查權限。

## 遷移之後新增識別碼 {#acrescentar-identificadores-depois-da-migracao}

公開識別碼个文字，摎測試憑證相同个時節，請保留毋同个參照。這樣，更換憑證就毋會改變識別碼。準備一份計畫，包含單一專案个所有設定檔，同一個資料夾，同一個來源檔案。在用選項 `--add-id=EXAMPLE_CLIENT_ID` 个 `approve` 之前，先用 `review`。這個選項做得重複，用在以 `_CLIENT_ID` 或者 `_ACCESS_KEY_ID` 結尾个名稱。每個變數會在 `/local/<projeto>/dev/` 下得到自己个參照。

審核會顯示名稱摎目的地。確認之前，檔案愛維持原樣。專案个新版本會令之前个授權失效，並淨記錄已核准个設定檔。這個操作毋會從來源檔案移除任何行。編輯檔案之前，請用乾淨个設定重複測試。更換之後，更新清單檔摎備份。
