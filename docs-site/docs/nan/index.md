---
title: 首頁
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# 一支金鑰通用佇濟个專案，毋免閣予 `.env` 散佇硬碟各所在

VaultCenter 共開發用的祕密資料囥佇你的電腦，用系統鑰匙圈加密，干焦共每一个值交予你有授權的程式。若是需要佮團隊分享，才連接 AWS Parameter Store。

<div class="vc-actions" markdown>
[:lucide-download: 安裝](install.md){ .md-button .md-button--primary }
[:lucide-bot: 請你的 AI 代替你安裝](ai-setup.md){ .md-button }
[:lucide-circle-play: 開始使用](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![VaultCenter 的金鑰畫面：OpenAI 金鑰佇版本 2，供應兩个專案，一个已經更新，另外一个猶佇版本 1。](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">版本 0.7.2 · Linux x86-64 · MIT 授權</span>

## 會當做啥物 {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **本機金鑰庫**

    ---

    建立金鑰、匯入 `.env`，用 XChaCha20-Poly1305 保存每一个版本。無網路嘛會當用，嘛毋免佇任何所在註冊帳號。

    [本機金鑰庫佮復原](local-vault.md)

-   :lucide-folder:{ .lg } **專案佮連結**

    ---

    共仝一支金鑰連結到濟个專案，逐个專案用程式所欲的變數名稱，閣會當看出佗一个猶咧用舊版本。

    [概念](concepts.md)

-   :lucide-bot:{ .lg } **AI 的請求**

    ---

    代理程式透過 MCP 請求產生、儲存、匯入抑是連結金鑰。你佇應用程式內底用密碼佮系統確認來核准。金鑰值永遠袂經過聊天視窗。

    [代理程式佮 MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **輪替與通知**

    ---

    收到到期提醒，定期產生新的內部祕密資料，嘛會當更新 OpenAI 服務帳戶的金鑰。

    [輪替與通知](rotation.md)

-   :lucide-cloud:{ .lg } **AWS（選擇性）**

    ---

    照設定檔、帳戶佮區域連接 Parameter Store 的前綴，抑是予程式一个幾分鐘後就到期的 AWS 工作階段。

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **加密備份**

    ---

    產生用復原通關片語保護的備份；佇 Linux 上，逐擺有變動就共新的備份送去你的 S3 儲存貯體。

    [S3 自動備份](s3-backup.md)

-   :lucide-terminal:{ .lg } **終端機**

    ---

    `vaultcenter` CLI 佮應用程式用仝一个金鑰庫：匯入、連結、核對版本，閣會當執行有授權的工作。

    [終端機內底的 VaultCenter](cli.md)

-   :lucide-languages:{ .lg } **50 種語言**

    ---

    介面綴系統語言，無網路嘛會當用。這份文件嘛有仝款的語言。

    [語言](languages.md)

</div>

## 按怎運作 {#como-funciona}

1. **金鑰干焦囥一擺。** 值加密了後囥佇本機金鑰庫。加密用的金鑰囥佇系統鑰匙圈，無佇資料庫內底。
2. **逐个專案指向伊。** 編輯器收著 `MODEL_KEY`，索引器收著 `API_KEY`，兩个攏是對 `/local/shared/model` 讀的。
3. **干焦有授權的程式收會著值。** 你核對執行檔、資料夾佮引數，授權了後執行。下一擺執行的時，程式就會收著金鑰的新版本。

!!! tip "無憑證嘛會當試用"
    佇應用程式的第一个畫面，選擇 **使用範例資料試用**。示範用的是虛構的值，袂連去 AWS，嘛袂啟動程式。詳細步驟佇[開始使用](quickstart.md#experimentar-com-dados-de-exemplo)。

## 用真實資料進前 {#antes-de-usar-com-dados-reais}

桌面版本是佇 Fedora 44 x86-64 測試的。Windows 佮 macOS 猶未驗證過。有授權的程式會當讀著佮傳送伊收著的變數，所以干焦授權你有檢查過的程式。共生產環境的祕密資料囥入金鑰庫進前，請先讀[安全模型](security.md)。
