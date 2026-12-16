---
title: 本機程式
---

# Linux 的本機程式

選擇性的 `vaultcenter-app` 執行檔，會啟動連結到本機金鑰庫開發專案的程式。審核是由金鑰庫的主人佇終端機做的。這个權限佮 MCP 的指令核准是獨立的，嘛袂予 MCP 伺服器加任何工具。

## 使用進前 {#antes-de-usar}

請干焦佇個人工作階段，搭配你有檢查過程式碼的轉接器來用。逐个轉接器是一个本機的 Python 程式。伊透過環境收著變數的值。應用程式的程式碼佮子程序攏有可能存取憑證。請干焦揀需要的名稱，閣對無需要用的子程序，共環境變數移掉。仝一个使用者的任何程序，只要有法度執行啟動器，就會當請求一个有授權的設定檔。請嘛保護彼个系統帳號。

啟動器會核對路徑、資料夾的身分、連結、直譯器、轉接器，佮設定檔列出的檔案。這个核對並袂自動涵蓋所有的相依套件，嘛無法度阻止仝一个帳號的別个程序同時換檔案。請用私人的資料夾，閣避免執行無審閱過的第三方程式碼的專案。網路隔離愛佇逐个專案的驗證器內底實作。`check` 選項會共標準輸入關掉，閣共輸出攏拍掉。

## 準備設定檔 {#preparar-um-perfil}

用 `cargo build --release --locked -p vaultcenter --bin vaultcenter-app` 編譯。共執行檔安裝佇受保護的個人資料夾。佇 `~/.local/lib/vaultcenter/consumers/` 建立一个私人資料夾，囥你的轉接器。逐个檔案的權限攏愛是 `0600` 抑是 `0700`。系統的 Python 用 `-I -B` 執行檔案。啟動器佮轉接器之間，無指令直譯器。

共計畫囥佇一个私人的 JSON，囥佇儲存庫外口。請用真實的絕對路徑。範例假設專案已經登錄佇 `dev` 環境。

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

`names` 欄位若無寫抑是空的，就包含所有的連結。`source` 欄位指出起初比較用的檔案。若開啟 `forward`，轉接器愛佇使用引數進前先驗證。永遠毋通接受任意程式、shell 指令、外掛目錄，抑是呼叫者揀的設定檔。毋通共憑證囥佇引數內底。

## 核對佮授權 {#conferir-e-autorizar}

佇本機核准，輸入 `ATIVAR`，閣用 VaultCenter 的密碼。輸入的時會隱藏。逐擺審核你有三擺機會，抑是佇欄位空的時按 Enter 來取消。

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

`--compare` 選項會佇登錄授權進前，核對金鑰庫佮原本檔案內底連結的值。若有差異，整批就取消。有用的測試，應該用一份私人的設定複本開啟應用程式的載入器，複本內底無已經搬走的彼幾行。共這幾行對原本的檔案抽掉進前，先核對結果。保留一份加密的複本，換過了後閣測試一擺。

若欲包含一般使用的設定檔，請審核仝一份計畫，閣無用 `--checks-only` 核准。預設有效期是 24 小時。明確用 `--until-revoked` 選項，設定檔會一直保持授權，直到撤銷抑是連結變更。清理檔案了後，更新的時請省略 `--compare`。釘住的檔案若有變，就無法度執行，愛等新的審核。

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

撤銷會影響新的執行。現有的程序可能會繼續用較早的憑證，直到重新啟動。設定檔袂綴著金鑰庫的可攜式備份。請共計畫佮轉接器另外保留，復原安裝的時，嘛愛重新檢查權限。

## 搬移了後加識別碼 {#acrescentar-identificadores-depois-da-migracao}

當公開的識別碼佮測試憑證的文字相仝，請保持無仝的參照。按呢換憑證就袂改著識別碼。準備一份計畫，包含單一專案所有的設定檔、仝一个資料夾，佮仝一个來源檔案。佇用 `--add-id=EXAMPLE_CLIENT_ID` 選項做 `approve` 進前，先用 `review`。這个選項會當重複，用佇以 `_CLIENT_ID` 抑是 `_ACCESS_KEY_ID` 結尾的名稱。逐个變數攏會佇 `/local/<projeto>/dev/` 得著家己的參照。

審核會顯示名稱佮目的地。到確認進前，檔案愛維持無變。專案的新修訂會使較早的授權失效，閣干焦登錄核准的設定檔。這个操作袂對來源檔案刪掉任何行。編輯檔案進前，請用清理過的設定重複測試。變更了後，記得更新清單佮備份。
