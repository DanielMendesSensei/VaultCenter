---
title: 終端機
---

# 終端機內底的 VaultCenter

`vaultcenter` 執行檔佮桌面版用仝一个目錄、密碼佮連結。若無寫 `-w`，目的地就是本機金鑰庫。受保護的操作，密碼是透過終端機讀取，無回顯。第一擺用受保護的操作的時，會當設定密碼。視窗鎖起來的時，中繼資料佮有授權的工作執行猶是會當用。

完整套件包含兩个選擇性的程式。用 [`vaultcenter-rotate`](rotation.md) 處理已經核准的政策，閣管理 OpenAI 服務帳戶。用 [`vaultcenter-session`](temporary-sessions.md) 授權用 AWS 暫時憑證的工作。佇 RPM 佮 DEB 安裝包，這寡程式囥佇 `/usr/lib/vaultcenter/bin`。

## 本機金鑰庫 {#cofre-local}

佇專案資料夾執行。備份包含所有本機金鑰的版本。請佇專案外口揀一个新的檔案。

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

佇金鑰庫是空的安裝，請用 `vaultcenter recover "$HOME/VaultCenter.vcbackup"`。換電腦進前，請先看[復原指南](local-vault.md)。

## 無 AWS 帳戶的測試 {#teste-sem-conta-aws}

佇儲存庫的根目錄，用穩定版 Rust 安裝 CLI。

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

`demo` 設定檔干焦保存版本佮虛構的資料。`simular` 指令會更新消費的版本，無啟動程序。示範會忽略 `save` 的輸入，閣拒絕讀取佮匯出祕密檔案。

逐个指令攏接受 `--help`。用 `--json`，逐个結果輸出一行 JSON。預設環境是 `dev`。AWS 帳戶佮示範，請用 `-w` 明確揀，專案用 `-p`。目前的目錄永遠袂家己決定帳戶。

## 連接帳戶 {#conectar-uma-conta}

下跤的範例用虛構的名稱。佇 AWS CLI v2 設定一个設定檔，權限對你的前綴是上少的。用 IAM Identity Center 的時，請用 `--sso`。若設定檔用 `aws login`，請共這个選項拍掉。共 `ACCOUNT_ID` 設做預期帳戶的 12 位數字，閣佇連接進前，佮 `identify` 的結果比較。

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter 佇 STS 驗證身分，閣共參照限制佇所揀的前綴。AWS 設定檔佮 IAM 政策嘛愛遵循這个分隔。個人帳戶、公司，佮需要無仝存取等級的環境，請用無仝的工作區。

## 建立佮分享金鑰 {#criar-e-compartilhar-uma-chave}

`save` 指令會問值，無回顯。毋通共祕密資料囥佇引數內底。用 `--stdin` 的時，請直接透過別个程序的私人通道提供值。讀取器會拍掉尾端的換行，閣接受上濟 4096 位元組。一般的建立，若路徑已經存在，就會失敗。

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

佇逐个專案的資料夾內底，逐个環境用一擺 `init`。下跤，第一个區塊適用佇 editor 的資料夾，第二个適用佇 indexador 的資料夾。

```sh
vaultcenter -w equipe -p editor init
vaultcenter -w equipe -p editor bind MODEL_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p editor doctor
```

```sh
vaultcenter -w equipe -p indexador init
vaultcenter -w equipe -p indexador bind API_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p indexador doctor
```

應用程式會當對仝一个參數用無仝的名稱。`bind` 會合併參照。若欲改現有連結的路徑，請檢查來源，閣用 `bind --replace NOME=/caminho`。若干焦欲移除本機的連結，請用 `unbind NOME`。資料夾抑是連結改變，會使彼个環境的執行授權失效。

若欲查已經儲存佇無仝路徑的重複，請用 `vaultcenter -w equipe compare --confirm`。這个確認授權佇彼个帳戶，解密讀取上濟 60 个已連結的參數。比較是佇記憶體內底進行，干焦回傳相仝路徑的分組。袂自動換任何參照。

## 匯入佮匯出 {#importar-e-exportar}

佇專案根目錄，用 `scan` 列出本機檔案的名稱，閣用無 `--apply` 的 `import` 讀預覽。檢查名稱、敏感資料的跡象佮重複。照名稱分類，干焦是審核的輔助。

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- 讀取器接受 UTF-8 的一般檔案，上大 1 MiB，上濟 512 个變數，格式是 `.env`、`.env.sufixo` 佮 `nome.env`。匯入需要專案內底的檔案。無 shell 執行，嘛無變數展開。
- 重複 `--map` 來揀濟个變數。用 `--apply` 的時，CLI 會閣讀一擺檔案，佇寫入的時核對這擺讀取的一致性，閣用這擺執行有的值。較早的預覽並袂預留檔案版本。
- 目的地的相仝的值會當重複使用。無仝的值會阻止匯入。若佇濟个建立中間網路失敗，可能會留一寡參數佇 SSM。重複進前，請核對 `list` 佮 `audit`。原本的檔案維持無動。
- 干焦佇程式需要磁碟資料的時才匯出。`vaultcenter -w equipe -p editor export .env.local --confirm` 會佇專案資料夾建立新的純文字檔案，佇 Unix 是 `0600` 模式。現有的檔案袂予取代。請核對目錄權限佮 Git 的排除規則。

## 授權佮執行 {#autorizar-e-executar}

檢查執行檔、目錄、指令碼佮相依套件。若會使，請用絕對路徑。核准套件管理員，嘛等於予伊啟動的程式碼存取。引數是本機登錄的一部分，永遠毋通包含祕密資料。

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

核准會要求密碼佮佇終端機確認。預設有效 60 分鐘，範圍是 1 到 1440 分鐘。呼叫愛佇 `--` 後壁，重複仝款的指令佮引數。核心會核對修訂、資料夾、連結佮執行檔的 SHA-256。直譯器載入的指令碼佮相依套件，猶是你的責任。

三條串流攏連接到互動式終端機的時，程式會收著這个終端機。若有串流被導向，就適用[代理程式](agents.md)的限制模式，無輸入，嘛無輸出，上限五分鐘。當程式的結束碼佇 0 到 255 之間，`run` 指令會回傳伊。

## 換金鑰佮揣使用者 {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

請用歷程記錄的真實數字。復原會佇 SSM 建立另外一个版本。服務並無提供核對佮寫入之間的原子性條件式更換。若有差異抑是失敗，重複進前請先查歷程記錄。更新參數並袂佇外部供應商建立抑是撤銷憑證。

診斷會共可用的參數佮 VaultCenter 記錄的上尾一擺執行比較。新的金鑰，干焦佇下一擺啟動才會到程式。`doctor` 全部攏是最新的就用 0 結束，有欠缺的名稱抑是舊的版本就用 2，查詢失敗就用 1。

## 干焦運送參照 {#transportar-apenas-referencias}

欲佇目前的資料夾建立新的 `vault.toml`，請執行 `vaultcenter -w equipe -p editor manifest write`。清單包含專案已經登錄的環境。若專案干焦有一个環境，檔案可能是按呢。

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

分享檔案進前，請檢查名稱佮路徑的敏感度。伊無包含值、本機的執行路徑，抑是授權。佇別部機器，請登錄工作區，進入專案資料夾，閣做核對。

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

第二行會用彼个時陣檔案內底的連結，取代**彼个環境**的本機連結。無任何指令會自動讀清單。授權執行進前，請閣檢查工作一擺。

## 指令參考 {#referencia-de-comandos}

對所有指令攏適用的選項：

| 選項 | 效果 |
| --- | --- |
| `-w`, `--workspace` | 選擇金鑰庫。無寫，就是本機金鑰庫。AWS 佮示範，攏愛明確選擇。 |
| `-p`, `--project` | 佇 VaultCenter 登錄的專案。 |
| `-e`, `--env` | 專案的環境。預設是 `dev`。 |
| `--json` | 逐个結果一行 JSON，予指令碼用。 |

| 指令 | 作用 |
| --- | --- |
| `demo` | 準備隔離的示範，無存取 AWS。 |
| `profiles` | 列出 AWS CLI 的本機設定檔。 |
| `login --profile P --region R [--sso]` | 佇瀏覽器開啟設定檔的驗證。 |
| `identify --profile P --region R` | 透過 STS 核對設定檔的帳戶。 |
| `workspaces` | 列出已登錄的金鑰庫。 |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | 驗證工作階段了後，共 `-w` 的金鑰庫連接到帳戶、區域佮前綴。 |
| `list` | 干焦列出金鑰的中繼資料。 |
| `compare --confirm` | 佇記憶體內底比較上濟 60 支已連結的金鑰，干焦顯示重複的路徑。 |
| `save CAMINHO [--expected-version N] [--stdin]` | 建立金鑰，抑是寫入新版本。讀值無回顯。 |
| `history CAMINHO` | 列出版本，無值。 |
| `restore CAMINHO --version N --expected-version M --confirm` | 共舊版本複製做新版本。 |
| `projects` | 列出專案佮連結。 |
| `init` | 為 `-w`、`-p` 佮 `-e` 登錄目前的資料夾。 |
| `bind NOME=/caminho... [--replace]` | 新增連結。改變會撤銷環境的授權。 |
| `unbind NOME...` | 移除本機連結，毋過袂刪金鑰。 |
| `manifest write` / `manifest apply [--confirm]` | 寫入抑是套用目前資料夾的 `vault.toml`。 |
| `scan` | 列出目前資料夾的 `.env` 檔案，毋開伊們。 |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | 顯示匯入的預覽。干焦佇有 `--map` 佮 `--apply` 的時才寫入。 |
| `doctor` | 指出欠缺的名稱佮舊的版本。若有待處理，就用 2 結束。 |
| `export ARQUIVO --confirm` | 共值用純文字寫入新的檔案，權限有限制。 |
| `backup ARQUIVO` | 建立本機金鑰庫所有版本的加密備份。 |
| `recover ARQUIVO` | 佇空的本機金鑰庫復原備份。 |
| `approve [--ttl-minutes N] -- COMANDO...` | 授權明確的指令，1 到 1440 分鐘（預設 60）。 |
| `revoke -- COMANDO...` | 撤銷明確指令的授權。 |
| `run -- COMANDO...` | 執行有授權的工作。 |
| `audit` | 顯示本機事件，無值。 |
| `request NOME` | 佇本機活動記錄一个請求，袂授予存取。 |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | 用 stdio 啟動 MCP 伺服器。請看[代理程式佮 MCP](agents.md)。 |

逐个指令攏接受 `--help`，有選項的完整描述。
