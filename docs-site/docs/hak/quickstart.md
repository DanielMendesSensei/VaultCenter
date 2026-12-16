# 開始使用

這份指南帶你從第一擺解鎖，到程式收到正確个金鑰，大約愛十分鐘。係講想先看應用程式運作，請先從[使用範例資料試用](#experimentar-com-dados-de-exemplo)開始。

## 新增本機密碼 {#criar-a-senha-local}

在圖形工作階段開啟 VaultCenter，設定一個至少 12 個字元个密碼。佢用來解鎖視窗，也保護應用程式摎終端機內底个敏感操作。本來用 0.1 版个人，繼續用原來个密碼登入。

第一擺開啟个時節，語言跈系統設定。愛更換，請用登入畫面頂背个語言選擇器，或者事後在 **設定** 內底更換。

## 儲存第一支金鑰 {#guardar-a-primeira-chave}

1. 在 **本機金鑰庫** 打開 **金鑰**，按 **新增金鑰**。金鑰庫為空个時節，按鈕叫做 **新增金鑰**。
2. 在 **金鑰庫路徑**，選一個看得出金鑰用途个名稱，例如 `/local/shared/model`。將值貼入 **金鑰值**。
3. 儲存。金鑰就會以版本 `v1` 出現在清單內底。

事後愛核對值，**顯示金鑰** 會將內容顯示 15 秒，**複製金鑰** 會在 30 秒後嘗試清空剪貼簿。這兩個操作都愛輸入本機密碼。

愛匯入整個檔案，請用 **匯入 .env 檔案**。應用程式會顯示變數名稱、標出重複个項目，也分你選擇每個變數个目的地。原始檔案會留在原位，而且匯入時會拒絕取代已經儲存、但值毋同个金鑰。

!!! warning "鑰匙圈愛處於可用狀態"
    在 Linux 頂背，金鑰庫使用工作階段个 Secret Service，例如 GNOME Keyring。係講應用程式提示鑰匙圈無法度使用，請解鎖鑰匙圈再試一擺。請看[疑難排解](troubleshooting.md#chaveiro-indisponivel)。

## 將金鑰連結到專案 {#ligar-a-chave-a-um-projeto}

1. 在 **專案**，登記專案資料夾摎環境，通常係 `dev`。
2. 按 **連結**，將程式愛个名稱，例如 `MODEL_KEY`，對應到路徑 `/local/shared/model`。
3. 係講有需要，在另外一個專案重複同樣个步驟。每個專案做得替同一支金鑰用毋同个名稱。

| 專案 | 收到个變數 | 來源 |
| --- | --- | --- |
| 編輯器 | `MODEL_KEY` | `/local/shared/model` |
| 索引器 | `API_KEY` | `/local/shared/model` |

## 授權摎執行 {#autorizar-e-executar}

VaultCenter 淨會將值交分你檢查過个指令。授權之前，請核對執行檔、資料夾摎引數。授權有時間限制，而且你更改專案个資料夾或者連結个時節，授權會自動失效。

在終端機內底，流程係恁樣：

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

程式會在環境內底收到變數。金鑰有新版本个時節，程式下擺執行就會收到新版本。指令 `vaultcenter -p editor doctor` 會指出哪位還在用舊版本。詳細說明在[在終端機使用 VaultCenter](cli.md#autorizar-e-executar)。

## 新增第一份備份 {#criar-o-primeiro-backup}

打開 **設定 → 新增備份**，確認密碼，再設定一個至少 16 個字元个復原通關片語。將 `.vcbackup` 檔案放在另外一部裝置，片語放在別个所在。

!!! danger "淨有密碼無法度復原任何東西"
    值倚靠保管在系統鑰匙圈个金鑰。係講原來个鑰匙圈無去，又無做得復原个備份，VaultCenter 个密碼就拿毋轉值。[本機金鑰庫指南](local-vault.md#criar-uma-copia)有說明按樣測試復原。

## 使用範例資料試用 {#experimentar-com-dados-de-exemplo}

在第一個畫面，選 **使用範例資料試用**。示範用合成个值，毋會連線到 AWS，毋會開啟機密檔案，也毋會啟動程式。

1. 選 **OpenAI**。兩個專案用同一支金鑰，但名稱毋同。
2. 按 **模擬輪替**。金鑰个版本會往前進，兩個專案都會標示為已過時。
3. 淨在其中一個專案按 **重新啟動**。比較版本，再打開 **歷程記錄** 來模擬復原。

示範會在工作階段之間保留狀態。終端機內底也有同樣个情境：

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## 下一步 {#proximos-passos}

- 在[基本概念](concepts.md)了解應用程式內底个詞彙。
- 在 [AWS Parameter Store](aws.md) 連線 AWS 帳戶，摎團隊共用金鑰。
- 在[代理程式摎 MCP](agents.md) 讓 AI 代理程式請求金鑰，但毋會看到值。
- 在[金鑰輪替摎通知](rotation.md)設定到期提醒。
