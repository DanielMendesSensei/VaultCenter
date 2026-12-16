# 疑難排解

常見个問題、佢兜代表麼个意思，摎愛按樣處理。係講你个情況無在這位，請用虛構資料，在 [GitHub 開 issue](https://github.com/DanielMendesSensei/VaultCenter/issues)。愛回報安全漏洞，請用[私人管道](security.md#comunicar-problemas)。

## 鑰匙圈無法度使用 {#chaveiro-indisponivel}

本機金鑰庫將加密金鑰存放在系統鑰匙圈。在 Linux 頂背，愛有 Secret Service 个圖形工作階段，例如 GNOME Keyring。

1. 確認你係透過圖形工作階段登入，毋係淨有 SSH。
2. 解鎖鑰匙圈再試一擺。
3. 係講鑰匙圈內底个項目無去，毋好刪除目錄，也毋好重新安裝應用程式：這樣無法度復原金鑰。請保留舊資料夾，並在另外一個安裝內底復原備份，做法請看[本機金鑰庫指南](local-vault.md#recuperar-em-outro-computador)。

## 應用程式打毋開：glibc 版本 {#o-app-nao-abre-versao-da-glibc}

已發佈个版本愛 glibc 2.39 或者較新个版本。較舊个發行版會顯示 `GLIBC_2.39 not found` 个錯誤。請更新發行版，或者[從原始碼編譯](install.md#compilar)。

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

RPM 摎 DEB 套件將 CLI 放在 `/usr/lib/vaultcenter/bin`，毋在 `PATH` 內底。請在 `~/.local/bin` 建立一個連結，做法請看[安裝](install.md#instalar)。

## 代理程式看毋到 VaultCenter 个工具 {#o-agente-nao-ve-as-ferramentas}

用專案私人對應表，淨有處理程序從已登記个資料夾內底啟動，MCP 伺服器正會提供工具。在對應表以外，佢故意無任何工具。

- 確認用戶端係在專案資料夾內底開啟工作階段。
- 確認資料夾在 `~/.config/vaultcenter/projects.json` 內底。
- 更改連結之後，請重新啟動 MCP 工作階段。舊个工作階段會繼續使用之前个版本。

詳細說明在[代理程式摎 MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao)。

## AI 个請求無去了 {#o-pedido-da-ia-sumiu}

待處理个請求 15 分鐘後過期。請再請代理程式送一擺，再在對應个金鑰庫打開 **AI 个請求**。係講審核卡片無出現在聊天內底，請用 **本機金鑰庫 → AI 个請求 → 成批檢查**。

## 卡片出現，但無按鈕 {#o-cartao-aparece-sem-botoes}

在 0.6.0 摎 0.7.0 版，MCP App 个卡片停在「Review in VaultCenter」，無 **在這部電腦審核**。用戶端會封鎖卡片个指令稿，因為這兩個版本內底，卡片个安全政策（CSP）內个指令稿雜湊值過時了。0.7.1 版修正這個問題：請更新 VaultCenter，並重新啟動 AI 用戶端。更新之前，請求還係有效：請在應用程式打開 **本機金鑰庫 → AI 个請求**，在該位核准。

## 專案選擇器無出現 {#o-seletor-de-projeto-nao-aparece}

模式 `--choose-project`，用在 Claude Desktop 這類無固定資料夾个用戶端，會透過 Zenity 開啟選擇器。請安裝 Zenity，並確認用戶端在你个圖形工作階段內底執行。

## `doctor` 以代碼 2 結束 {#doctor-termina-com-codigo-2}

診斷使用三個結束碼：

| 代碼 | 意思 |
| --- | --- |
| `0` | 一切都係最新个。 |
| `2` | 缺少某個名稱，或者有程式用舊版本執行。請重新啟動程式，或者核對連結。 |
| `1` | 查詢失敗，例如 AWS 工作階段已過期。 |

## 執行被拒絕 {#a-execucao-foi-recusada}

資料夾、連結或者執行檔有變動，授權就會失效。核心每擺執行，都會比對執行檔个 SHA-256，所以程式更新也愛重新核准。請檢查指令，再重新授權。

在非互動式終端機之外，執行會用限制模式：無輸入摎輸出，時間上限五分鐘。

## AWS 工作階段已過期 {#a-sessao-aws-expirou}

用 `aws sso login --profile <perfil>` 或者 `aws login --profile <perfil>` 重新登入設定檔，再試一擺。依賴 `credential_process` 个設定檔毋支援，中國區域也毋支援。請看 [AWS Parameter Store](aws.md#perfis)。

## 匯入拒絕了一個值 {#a-importacao-recusou-um-valor}

匯入毋會取代目的地已經儲存、但值毋同个項目。請選擇另外一個路徑，或者在寫入新版本之前，先確認兩個哪個係對个。係講網路失敗，中斷了在 AWS 个幾多個新增，重複之前，請先檢查 `list` 摎 `audit`。

## 翻譯看起來毋對 {#uma-traducao-parece-errada}

應用程式摎這份文件个翻譯，都係用 AI 做个，還吂經過母語者審校。在應用程式个對話框，**English** 按鈕會顯示參照文字。核准任何東西之前，請核對資料夾、環境、操作摎目的地。歡迎提出修正；請看[語言](languages.md#como-contribuir)。
