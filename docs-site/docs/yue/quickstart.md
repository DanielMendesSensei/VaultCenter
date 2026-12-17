# 開始使用

呢份指南帶你由第一次解鎖，去到有程式收到正確嘅密鑰，大約要十分鐘。如果想先睇下應用程式點樣運作，可以由 [樣本數據示範](#experimentar-com-dados-de-exemplo) 開始。

## 建立本機密碼 {#criar-a-senha-local}

喺圖形介面工作階段開啟 VaultCenter，然後建立一個最少 12 個字元嘅密碼。呢個密碼用嚟解鎖視窗，同埋保護應用程式同終端機入面嘅敏感操作。用過 0.1 版嘅用戶，用返原本嘅密碼登入就得。

第一次開啟時，語言會跟返系統。如果想轉，可以用登入畫面上嘅語言選單，或者之後喺 **設定** 度轉。

## 儲存第一把密鑰 {#guardar-a-primeira-chave}

1. 喺 **本機密鑰庫** 度開啟 **密鑰**，再撳 **新密鑰**。如果密鑰庫係空嘅，個掣就叫 **建立密鑰**。
2. 喺 **密鑰庫路徑** 度揀一個講明密鑰用途嘅名，例如 `/local/shared/model`。將密鑰嘅值貼入 **密鑰值**。
3. 儲存。密鑰會以版本 `v1` 出現喺清單入面。

如果之後想核對個值，**顯示密鑰** 會顯示內容 15 秒，而 **複製密鑰** 會嘗試喺 30 秒後清除剪貼簿入面嘅副本。兩個操作都需要本機密碼。

如果想匯入成個檔案，用 **匯入 .env 檔案**。應用程式會顯示變數名稱、標示重複項目，並由你決定每個變數嘅目的地。原本嘅檔案會留喺原位，而且如果密鑰庫已經存有唔同嘅值，匯入會拒絕覆蓋。

!!! warning "鑰匙圈一定要可用"
    喺 Linux 上面，密鑰庫使用工作階段嘅 Secret Service，例如 GNOME Keyring。如果應用程式提示鑰匙圈用唔到，請先解鎖鑰匙圈再試一次。見 [疑難排解](troubleshooting.md#chaveiro-indisponivel)。

## 將密鑰連去項目 {#ligar-a-chave-a-um-projeto}

1. 喺 **項目** 度登記項目嘅資料夾同環境，通常係 `dev`。
2. 撳 **連結**，將程式要求嘅名稱（例如 `MODEL_KEY`）同路徑 `/local/shared/model` 配對。
3. 如果想，可以喺另一個項目重複。每個項目都可以用唔同嘅名稱嚟用同一把密鑰。

| 項目 | 收到嘅變數 | 來源 |
| --- | --- | --- |
| 編輯器 | `MODEL_KEY` | `/local/shared/model` |
| 索引器 | `API_KEY` | `/local/shared/model` |

## 授權同執行 {#autorizar-e-executar}

VaultCenter 只會將密鑰值交俾你檢查過嘅指令。授權之前，請先核對可執行檔、資料夾同參數。授權有時限，而且一旦你改咗項目嘅資料夾或者連結，就會自動失效。

喺終端機入面，流程係咁樣：

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

程式會喺環境變數入面收到呢啲值。密鑰有新版本嘅時候，程式下次執行就會收到新版本。`vaultcenter -p editor doctor` 指令會指出邊個仲用緊舊版本。詳情見 [喺終端機用 VaultCenter](cli.md#autorizar-e-executar)。

## 建立第一份備份 {#criar-o-primeiro-backup}

開啟 **設定 → 建立備份**，確認密碼，然後揀一個最少 16 個字元嘅復原短語。將 `.vcbackup` 檔案存放喺另一部裝置，而復原短語就放喺另一個地方。

!!! danger "淨係得密碼係復原唔到嘢"
    密鑰值要靠存放喺系統鑰匙圈入面嘅密鑰先解到。如果原本嘅鑰匙圈冇咗，又冇可以復原嘅備份，VaultCenter 嘅密碼係攞唔返啲值嘅。[本機密鑰庫指南](local-vault.md#criar-uma-copia) 會講解點樣測試復原。

## 試用樣本數據 {#experimentar-com-dados-de-exemplo}

喺第一個畫面揀 **試用樣本數據**。示範用嘅係合成嘅值，唔會連去 AWS，唔會開啟密鑰檔案，亦唔會啟動程式。

1. 揀 **OpenAI**。兩個項目用唔同嘅名稱嚟用同一把密鑰。
2. 撳 **模擬輪換**。密鑰嘅版本會向前，而兩個項目都會被標示為過時。
3. 淨係喺其中一個項目撳 **重新啟動**。比較兩者嘅版本，再開啟 **歷史記錄** 嚟模擬一次復原。

示範會喺不同工作階段之間保留狀態。終端機都有同一個情境：

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## 下一步 {#proximos-passos}

- 喺 [基本概念](concepts.md) 了解應用程式入面嘅詞彙。
- 喺 [AWS Parameter Store](aws.md) 連接 AWS 帳號，同團隊共用密鑰。
- 喺 [代理同 MCP](agents.md) 俾 AI 代理請求密鑰，而唔使睇到密鑰值。
- 喺 [輪換同通知](rotation.md) 設定到期提醒。
