---
title: 首頁
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# 一把密鑰用於多個項目，唔使再喺磁碟度四圍放 `.env`

VaultCenter 將開發用嘅密鑰存放喺你部電腦度，由系統鑰匙圈加密，並且只會將每個值交俾你授權嘅程式。如果要同團隊共用，就連接 AWS Parameter Store。

<div class="vc-actions" markdown>
[:lucide-download: 安裝](install.md){ .md-button .md-button--primary }
[:lucide-bot: 叫 AI 幫你安裝](ai-setup.md){ .md-button }
[:lucide-circle-play: 開始使用](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![VaultCenter 嘅密鑰畫面：OpenAI 密鑰係版本 2，供應俾兩個項目，一個已更新，另一個仲喺版本 1。](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">版本 0.7.1 · Linux x86-64 · MIT 授權</span>

## 可以做啲乜 {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **本機密鑰庫**

    ---

    建立密鑰、匯入 `.env`，並用 XChaCha20-Poly1305 保存每個版本。可以離線使用，唔使喺任何地方註冊帳號。

    [本機密鑰庫同復原](local-vault.md)

-   :lucide-folder:{ .lg } **項目同連結**

    ---

    將同一把密鑰連去多個項目，每個項目用返程式要求嘅變數名稱，仲可以睇到邊個仲用緊舊版本。

    [基本概念](concepts.md)

-   :lucide-bot:{ .lg } **AI 請求**

    ---

    代理透過 MCP 請求產生、儲存、匯入或者連結密鑰。你喺應用程式入面用密碼同系統確認嚟批准。密鑰值永遠唔會經過對話。

    [代理同 MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **輪換同通知**

    ---

    收到到期提醒，定期產生新嘅內部密鑰，並更新 OpenAI 服務帳號嘅密鑰。

    [輪換同通知](rotation.md)

-   :lucide-cloud:{ .lg } **AWS（選用）**

    ---

    按設定檔、帳號同區域連接 Parameter Store 嘅前綴，或者俾程式一個幾分鐘後就會失效嘅 AWS 工作階段。

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **加密備份**

    ---

    建立一份由復原短語保護嘅備份，而喺 Linux 上面，每次有改動都可以將新備份傳去你嘅 S3 儲存桶。

    [自動備份到 S3](s3-backup.md)

-   :lucide-terminal:{ .lg } **終端機**

    ---

    `vaultcenter` CLI 同應用程式用同一個密鑰庫：匯入、連結、檢查版本，同埋執行已授權嘅工作。

    [喺終端機用 VaultCenter](cli.md)

-   :lucide-languages:{ .lg } **50 種語言**

    ---

    介面跟返系統語言，唔使上網都用到。呢份文件都提供同樣嘅語言。

    [語言](languages.md)

</div>

## 運作方式 {#como-funciona}

1. **你只需要存一次密鑰。** 密鑰值加密後存放喺本機密鑰庫。加密用嘅密鑰就放喺系統鑰匙圈，唔喺資料庫入面。
2. **每個項目都指向佢。** 編輯器收到 `MODEL_KEY`，索引器收到 `API_KEY`，兩者都係由 `/local/shared/model` 讀取。
3. **只有獲授權嘅程式先會收到密鑰值。** 你檢查可執行檔、資料夾同參數，授權之後就可以執行。程式下次執行嗰時，已經會收到新版本嘅密鑰。

!!! tip "唔使憑證都可以試用"
    喺應用程式第一個畫面揀 **試用樣本數據**。示範用嘅係虛構嘅值，唔會連去 AWS，亦唔會啟動程式。步驟見 [開始使用](quickstart.md#experimentar-com-dados-de-exemplo)。

## 用真實數據之前 {#antes-de-usar-com-dados-reais}

桌面版係喺 Fedora 44 x86-64 上面測試過。Windows 同 macOS 仲未驗證。獲授權嘅程式可以讀取同傳送佢收到嘅變數，所以只授權你檢查過嘅程式。喺密鑰庫放入正式環境嘅密鑰之前，請先閱讀 [安全模型](security.md)。
