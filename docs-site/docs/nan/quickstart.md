# 開始使用

這份指南對第一擺開鎖，帶你到程式收著正確的金鑰。大概愛十分鐘。若是你較愛先看應用程式運作，請對[範例資料示範](#experimentar-com-dados-de-exemplo)開始。

## 建立本機密碼 {#criar-a-senha-local}

佇圖形工作階段開啟 VaultCenter，建立至少 12 个字元的密碼。這个密碼會開鎖視窗，嘛保護應用程式佮終端機內底敏感的操作。本來就佇用 0.1 版的人，用仝一个密碼進入。

第一擺開啟的時，語言綴系統。若欲改，請用登入畫面頂懸的選單，抑是以後佇 **設定** 內底改。

## 儲存第一支金鑰 {#guardar-a-primeira-chave}

1. 佇 **本機金鑰庫**，開啟 **金鑰**，點 **新增金鑰**。金鑰庫若是空的，按鈕的名是 **建立金鑰**。
2. 佇 **金鑰庫路徑**，揀一个會講出這支金鑰用途的名，比如講 `/local/shared/model`。共值貼佇 **金鑰值**。
3. 儲存。金鑰會出現佇清單內底，版本是 `v1`。

欲以後核對值，**顯示金鑰** 會顯示內容 15 秒，**複製金鑰** 會試著佇 30 秒後共剪貼簿內底的複本清掉。這兩个動作攏愛輸入本機密碼。

欲一擺帶入規个檔案，請用 **匯入 .env 檔案**。應用程式會顯示名稱、指出重複的，閣予你揀逐个變數的目的地。原本的檔案會留佇原位，匯入嘛拒絕取代已經儲存的無仝的值。

!!! warning "鑰匙圈愛會當用"
    佇 Linux，金鑰庫用工作階段的 Secret Service，比如講 GNOME Keyring。若應用程式講鑰匙圈無法度用，請共鑰匙圈開鎖，才閣試一擺。請看[疑難排解](troubleshooting.md#chaveiro-indisponivel)。

## 共金鑰連結到專案 {#ligar-a-chave-a-um-projeto}

1. 佇 **專案**，登錄專案的資料夾佮環境，通常是 `dev`。
2. 點 **連結**，共程式所欲的名稱，比如講 `MODEL_KEY`，佮路徑 `/local/shared/model` 鬥做伙。
3. 若想欲，佇別的專案重複一擺。逐个專案會當對仝一支金鑰用無仝的名稱。

| 專案 | 收著的變數 | 來源 |
| --- | --- | --- |
| Editor | `MODEL_KEY` | `/local/shared/model` |
| Indexador | `API_KEY` | `/local/shared/model` |

## 授權佮執行 {#autorizar-e-executar}

VaultCenter 干焦共值交予你檢查過的指令。授權進前，請核對執行檔、資料夾佮引數。授權有時間限制，你若改專案的資料夾抑是連結，伊就家己失效。

用終端機，流程是按呢：

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

程式佇環境內底收著變數。金鑰若有新版本，伊下一擺執行就會收著新版本。`vaultcenter -p editor doctor` 指令會指出佗一个猶咧用舊版本。詳細的內容佇[終端機內底的 VaultCenter](cli.md#autorizar-e-executar)。

## 建立第一份備份 {#criar-o-primeiro-backup}

開啟 **設定 → 建立備份**，確認密碼，閣揀一个至少 16 个字元的復原通關片語。共 `.vcbackup` 檔案囥佇別的裝置，通關片語囥佇別的所在。

!!! danger "干焦有密碼，是復原袂來的"
    值是看囥佇系統鑰匙圈的金鑰。若原本的鑰匙圈無去，閣無會當復原的備份，VaultCenter 的密碼嘛討袂轉來值。[本機金鑰庫指南](local-vault.md#criar-uma-copia)說明按怎測試復原。

## 用範例資料試用 {#experimentar-com-dados-de-exemplo}

佇第一个畫面，選擇 **使用範例資料試用**。示範用合成的值，袂連去 AWS，袂開啟祕密檔案，嘛袂啟動程式。

1. 選擇 **OpenAI**。兩个專案用仝一支金鑰，毋過名稱無仝。
2. 點 **模擬輪替**。金鑰的版本會向前進，兩个專案攏標示做過期。
3. 干焦佇一个專案點 **重新啟動**。比較版本，閣開啟 **歷程記錄** 來模擬復原。

示範會佇工作階段中間保存狀態。仝款的情境佇終端機嘛有：

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## 後一步 {#proximos-passos}

- 佇[概念](concepts.md)了解應用程式內底的用詞。
- 佇 [AWS Parameter Store](aws.md) 連接 AWS 帳戶，佮團隊分享金鑰。
- 佇[代理程式佮 MCP](agents.md) 予 AI 代理程式請求金鑰，毋免看著值。
- 佇[輪替與通知](rotation.md)設定到期提醒。
