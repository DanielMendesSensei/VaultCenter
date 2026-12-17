# 疑難排解

常見的問題、伊的意思，佮欲按怎處理。若是你的情形無佇這，請用虛構的資料，佇 [GitHub 開 issue](https://github.com/DanielMendesSensei/VaultCenter/issues)。若是安全漏洞，請用[私人管道](security.md#comunicar-problemas)。

## 鑰匙圈無法度用 {#chaveiro-indisponivel}

本機金鑰庫共加密金鑰囥佇系統鑰匙圈。佇 Linux，這愛有 Secret Service 的圖形工作階段，比如講 GNOME Keyring。

1. 確認你是用圖形工作階段登入，毋是干焦用 SSH。
2. 共鑰匙圈開鎖，才閣試一擺。
3. 若鑰匙圈的項目無去，毋通刪目錄，嘛毋通重新安裝應用程式：按呢袂予金鑰討轉來。請保留舊的資料夾，閣照[本機金鑰庫指南](local-vault.md#recuperar-em-outro-computador)所示，佇獨立的安裝內復原備份。

## 應用程式開袂著：glibc 版本 {#o-app-nao-abre-versao-da-glibc}

發行的版本愛 glibc 2.39 抑是較新的。較舊的發行版會顯示有 `GLIBC_2.39 not found` 的錯誤。請更新發行版，抑是[對原始碼編譯](install.md#compilar)。

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

RPM 佮 DEB 安裝包共 CLI 囥佇 `/usr/lib/vaultcenter/bin`，無佇 `PATH` 內底。請照[安裝](install.md#instalar)所示，佇 `~/.local/bin` 建立一个連結。

## 代理程式看無 VaultCenter 的工具 {#o-agente-nao-ve-as-ferramentas}

用私人專案對照表的時，MCP 伺服器干焦佇程序是佇登錄過的資料夾內底啟動的時，才提供工具。對照表以外，伊會刻意無工具。

- 核對用戶端是佇專案的資料夾開啟工作階段。
- 核對資料夾佇 `~/.config/vaultcenter/projects.json` 內底。
- 改過連結了後，請重新啟動 MCP 工作階段。舊的工作階段猶是用較早的修訂。

詳細的內容佇[代理程式佮 MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao)。

## AI 的請求無去 {#o-pedido-da-ia-sumiu}

待處理的請求佇 15 分鐘後到期。請閣請代理程式請求一擺，閣佇對應的金鑰庫開啟 **AI 的請求**。若審核卡片無出現佇聊天內底，請用 **本機金鑰庫 → AI 的請求 → 規批審核**。

## 卡片出現，毋過無按鈕 {#o-cartao-aparece-sem-botoes}

佇 0.6.0 佮 0.7.0 版，MCP App 的卡片停佇「Review in VaultCenter」，無「**在這台電腦上審核**」。用戶端共卡片的指令碼擋掉，因為伊佇卡片安全政策（CSP）內底的雜湊值，佇這兩个版本過時去。0.7.1 版已經修正這个缺陷：請更新 VaultCenter，閣重新啟動 AI 用戶端。更新進前，請求猶是有效：佇應用程式開啟 **本機金鑰庫 → AI 的請求**，佇遐核准就好。

## 專案選擇器無出現 {#o-seletor-de-projeto-nao-aparece}

`--choose-project` 模式，用佇無固定資料夾的用戶端，比如講 Claude Desktop，會透過 Zenity 開啟選擇器。請安裝 Zenity，閣確認用戶端是佇你的圖形工作階段執行。

## `doctor` 用代碼 2 結束 {#doctor-termina-com-codigo-2}

診斷用三个結束碼：

| 代碼 | 意思 |
| --- | --- |
| `0` | 攏是最新的。 |
| `2` | 欠一寡名稱，抑是有程式用舊版本執行。請重新啟動程式，抑是核對連結。 |
| `1` | 查詢失敗，比如講 AWS 工作階段已經到期。 |

## 執行予人拒絕 {#a-execucao-foi-recusada}

資料夾、連結抑是執行檔若有變，授權就失效。核心每一擺執行攏會比較執行檔的 SHA-256，所以程式更新嘛愛閣核准。請檢查指令，閣授權一擺。

若無佇互動式終端機，執行會用限制模式：無輸入，嘛無輸出，上限五分鐘。

## AWS 工作階段已經到期 {#a-sessao-aws-expirou}

用 `aws sso login --profile <perfil>` 抑是 `aws login --profile <perfil>` 更新設定檔的登入，才閣試一擺。靠 `credential_process` 的設定檔無支援，中國區域嘛無支援。請看 [AWS Parameter Store](aws.md#perfis)。

## 匯入拒絕一个值 {#a-importacao-recusou-um-valor}

匯入袂取代目的地已經儲存的無仝的值。請揀別的路徑，抑是寫入新版本進前，先確認兩个值佗一个是對的。若網路中斷，致使 AWS 佇濟擺建立的中間失敗，重複進前請核對 `list` 佮 `audit`。

## 翻譯看起來毋著 {#uma-traducao-parece-errada}

應用程式佮這份文件的翻譯是用 AI 做的，猶未予母語人士看過。佇應用程式的對話框，**English** 按鈕會顯示參考文字。核准任何物件進前，請核對資料夾、環境、動作佮目的地。歡迎提供修正；請看[語言](languages.md#como-contribuir)。
