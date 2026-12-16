---
title: 首頁
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# 一支金鑰用得幾多專案，磁碟內底毋使再散落 `.env`

VaultCenter 將開發用个機密值加密儲存在你个電腦頂背，加密个鎖匙由系統鑰匙圈保管，每一個值淨分你授權過个程式。愛摎團隊共用个時節，連接 AWS Parameter Store 就得。

<div class="vc-actions" markdown>
[:lucide-download: 安裝](install.md){ .md-button .md-button--primary }
[:lucide-bot: 請你个 AI 幫忙安裝](ai-setup.md){ .md-button }
[:lucide-circle-play: 開始使用](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![VaultCenter 个金鑰畫面：OpenAI 金鑰係版本 2，供應兩個專案使用，其中一個已經更新，另外一個還在版本 1。](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">版本 0.7.1 · Linux x86-64 · MIT 授權條款</span>

## 做得做麼个 {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **本機金鑰庫**

    ---

    新增金鑰、匯入 `.env`，每一個版本都用 XChaCha20-Poly1305 加密儲存。毋使連網路，也毋使在任何所在註冊帳戶。

    [本機金鑰庫摎復原](local-vault.md)

-   :lucide-folder:{ .lg } **專案摎連結**

    ---

    將同一支金鑰連結到幾多專案，每個專案用程式愛个變數名稱，還做得看出哪位還在用舊版本。

    [基本概念](concepts.md)

-   :lucide-bot:{ .lg } **AI 个請求**

    ---

    AI 代理程式透過 MCP 請求產生、儲存、匯入或連結金鑰。你在應用程式內底用密碼摎系統確認視窗核准。金鑰值從來毋會經過聊天內容。

    [代理程式摎 MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **金鑰輪替摎通知**

    ---

    接收到期提醒、定期產生新个內部機密值，也做得更新 OpenAI 服務帳戶个金鑰。

    [金鑰輪替摎通知](rotation.md)

-   :lucide-cloud:{ .lg } **AWS（選用）**

    ---

    按設定檔、帳戶摎區域連接 Parameter Store 个前綴，或者分程式一個幾分鐘就會過期个 AWS 工作階段。

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **加密備份**

    ---

    產生用復原通關片語保護个備份，在 Linux 頂背，每擺有變動，就會自動將新備份傳到你个 S3 bucket。

    [S3 自動備份](s3-backup.md)

-   :lucide-terminal:{ .lg } **終端機**

    ---

    CLI `vaultcenter` 摎應用程式共用同一個金鑰庫：匯入、連結、檢查版本，還有執行已授權个任務。

    [在終端機使用 VaultCenter](cli.md)

-   :lucide-languages:{ .lg } **50 種語言**

    ---

    介面跈系統語言，無網路也做得用。這份文件也支援同樣个語言。

    [語言](languages.md)

</div>

## 運作方式 {#como-funciona}

1. **金鑰淨愛存一擺。** 金鑰值加密儲存在本機金鑰庫，加密用个鎖匙放在系統鑰匙圈，毋係放在資料庫內底。
2. **每個專案指向佢。** 編輯器收到 `MODEL_KEY`，索引器收到 `API_KEY`，兩個都係從 `/local/shared/model` 讀取。
3. **淨有獲得授權个程式正收得到值。** 你先檢查執行檔、資料夾摎引數，確認授權正執行。下擺執行个時節，程式就會自動拿到新版本个金鑰。

!!! tip "無憑證也做得試用"
    在應用程式个第一個畫面，選 **使用範例資料試用**。示範模式用虛構个值，毋會連線到 AWS，也毋會啟動任何程式。詳細步驟在[開始使用](quickstart.md#experimentar-com-dados-de-exemplo)。

## 使用真實資料之前 {#antes-de-usar-com-dados-reais}

桌面版在 Fedora 44 x86-64 頂背測試過，Windows 摎 macOS 還吂驗證。獲得授權个程式做得讀取摎傳送佢收到个變數，所以請淨授權你檢查過个程式。愛將正式環境个機密值放入金鑰庫之前，請先看[安全模型](security.md)。
