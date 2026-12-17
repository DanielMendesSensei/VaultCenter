# 疑難排解

常見問題、代表乜嘢，同點樣處理。如果你嘅情況唔喺度，請用虛構數據開一個 [GitHub issue](https://github.com/DanielMendesSensei/VaultCenter/issues)。如果係安全漏洞，請用 [私人管道](security.md#comunicar-problemas)。

## 鑰匙圈用唔到 {#chaveiro-indisponivel}

本機密鑰庫將加密密鑰存放喺系統鑰匙圈。喺 Linux 上面，呢個需要有 Secret Service 嘅圖形工作階段，例如 GNOME Keyring。

1. 確認你係由圖形工作階段登入，而唔係淨係用 SSH。
2. 解鎖鑰匙圈，再試一次。
3. 如果鑰匙圈入面嘅項目冇咗，唔好刪除目錄或者重新安裝應用程式：咁樣唔會令密鑰返嚟。請保留舊資料夾，並喺另一個安裝復原備份，做法見 [本機密鑰庫指南](local-vault.md#recuperar-em-outro-computador)。

## 應用程式開唔到：glibc 版本 {#o-app-nao-abre-versao-da-glibc}

已發佈嘅構建需要 glibc 2.39 或者更新。較舊嘅發行版會顯示帶 `GLIBC_2.39 not found` 嘅錯誤。請更新發行版，或者 [由原始碼編譯](install.md#compilar)。

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

RPM 同 DEB 套件將 CLI 放喺 `/usr/lib/vaultcenter/bin`，唔喺 `PATH` 入面。請喺 `~/.local/bin` 建立一個連結，做法見 [安裝](install.md#instalar)。

## 代理睇唔到 VaultCenter 嘅工具 {#o-agente-nao-ve-as-ferramentas}

用私人項目對應表嘅時候，MCP 伺服器只會喺程序喺已登記嘅資料夾入面啟動時，先提供工具。喺對應表以外，佢會刻意冇工具。

- 確認客戶端喺項目資料夾開啟工作階段。
- 確認資料夾喺 `~/.config/vaultcenter/projects.json` 入面。
- 改咗連結之後，請重新啟動 MCP 工作階段。舊工作階段仍然用之前嘅修訂版本。

詳情見 [代理同 MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao)。

## AI 請求唔見咗 {#o-pedido-da-ia-sumiu}

待處理嘅請求喺 15 分鐘後過期。請再叫代理請求一次，並喺對應嘅密鑰庫開啟 **AI 請求**。如果審核卡片冇喺對話入面出現，用 **本機密鑰庫 → AI 請求 → 一次過審核**。

## 卡片冇掣 {#o-cartao-aparece-sem-botoes}

喺 0.6.0 同 0.7.0 版，MCP App 卡片停留喺 "Review in VaultCenter"，冇 **喺呢部電腦審核**。客戶端封鎖咗卡片嘅腳本，因為佢喺卡片安全政策（CSP）入面嘅雜湊值，喺呢啲版本過時咗。0.7.1 版修正咗呢個缺陷：請更新 VaultCenter 並重新啟動 AI 客戶端。喺更新之前，請求仍然有效：喺應用程式開啟 **本機密鑰庫 → AI 請求**，並喺嗰度批准。

## 項目選擇器冇出現 {#o-seletor-de-projeto-nao-aparece}

`--choose-project` 模式用於冇固定資料夾嘅客戶端（例如 Claude Desktop），會透過 Zenity 開啟選擇器。請安裝 Zenity，並確認客戶端喺你嘅圖形工作階段運行。

## `doctor` 以代碼 2 結束 {#doctor-termina-com-codigo-2}

診斷用三個退出碼：

| 代碼 | 意思 |
| --- | --- |
| `0` | 一切最新。 |
| `2` | 缺少某啲名稱，或者有程式用舊版本運行。請重新啟動程式，或者核對連結。 |
| `1` | 查詢失敗，例如 AWS 工作階段過期。 |

## 執行被拒絕 {#a-execucao-foi-recusada}

資料夾、連結或者可執行檔一改，授權就失效。核心每次執行都會比較可執行檔嘅 SHA-256，所以更新程式亦需要重新批准。請檢查指令，再授權一次。

喺互動式終端機以外，執行用限制模式：冇輸入同輸出，有五分鐘上限。

## AWS 工作階段過期 {#a-sessao-aws-expirou}

用 `aws sso login --profile <perfil>` 或者 `aws login --profile <perfil>` 更新設定檔嘅登入，再試一次。依賴 `credential_process` 嘅設定檔唔支援，中國區域亦唔支援。見 [AWS Parameter Store](aws.md#perfis)。

## 匯入拒絕咗一個值 {#a-importacao-recusou-um-valor}

匯入唔會取代目的地已經存有嘅唔同值。請揀另一個路徑，或者喺寫入新版本之前，確認兩者邊個啱。如果網絡故障中斷咗 AWS 入面幾個建立操作，重複之前請核對 `list` 同 `audit`。

## 翻譯睇落有問題 {#uma-traducao-parece-errada}

應用程式同呢份文件嘅翻譯係用 AI 做嘅，仲未經過母語人士審核。喺應用程式嘅對話框入面，**English** 掣會顯示參考文字。批准任何嘢之前，請核對資料夾、環境、操作同目的地。歡迎提出修正；見 [語言](languages.md#como-contribuir)。
