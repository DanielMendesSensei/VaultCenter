---
title: 終端機
---

# 喺終端機用 VaultCenter

`vaultcenter` 執行檔用同桌面版一樣嘅目錄、密碼同連結。唔加 `-w` 嘅話，目的地係本機密鑰庫。受保護嘅操作，密碼由終端機讀取，唔會顯示輸入。第一次用受保護嘅操作時可以設定密碼。視窗鎖定嘅時候，元資料同持有效授權嘅工作仍然可以執行。

完整套件包含兩個選用程式。用 [`vaultcenter-rotate`](rotation.md) 處理已批准嘅政策，同管理 OpenAI 服務帳號。用 [`vaultcenter-session`](temporary-sessions.md) 授權一個使用 AWS 臨時憑證嘅工作。喺 RPM 同 DEB 套件入面，呢啲程式放喺 `/usr/lib/vaultcenter/bin`。

## 本機密鑰庫 {#cofre-local}

喺項目資料夾執行。副本包含所有本機密鑰嘅版本。請喺項目以外揀一個新檔案。

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

如果安裝入面嘅密鑰庫係空嘅，用 `vaultcenter recover "$HOME/VaultCenter.vcbackup"`。換電腦之前，請睇 [復原指南](local-vault.md)。

## 唔使 AWS 帳號嘅測試 {#teste-sem-conta-aws}

喺儲存庫根目錄，用穩定版 Rust 安裝 CLI。

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

`demo` 設定檔只存放版本同虛構數據。`simular` 指令會更新被使用嘅版本，唔會啟動程序。示範會忽略 `save` 嘅輸入，並拒絕讀取同匯出密鑰檔案。

每個指令都接受 `--help`。用 `--json` 令每個結果輸出一行 JSON。預設環境係 `dev`。AWS 帳號同示範要用 `-w` 明確揀選，項目就用 `-p`。目前資料夾永遠唔會自己決定帳號。

## 連接帳號 {#conectar-uma-conta}

之後嘅例子用虛構名稱。喺 AWS CLI v2 設定一個設定檔，權限只夠用於你嘅前綴。如果係 IAM Identity Center，請用 `--sso`。如果設定檔用 `aws login`，就移除呢個選項。將 `ACCOUNT_ID` 設為預期帳號嘅 12 位數字，並喺連接之前同 `identify` 嘅結果比較。

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter 會喺 STS 驗證身份，並將參照限制喺所揀嘅前綴。AWS 設定檔同 IAM 政策都要跟呢個分隔。個人帳號、公司同需要唔同存取級別嘅環境，請用唔同嘅工作空間。

## 建立同共用密鑰 {#criar-e-compartilhar-uma-chave}

`save` 指令會要求輸入值，而且唔會顯示。唔好將密鑰放入參數。用 `--stdin` 嘅話，請直接透過另一個程序嘅私人通道提供值。讀取器會移除結尾嘅換行，並接受最多 4096 位元組。一般建立如果路徑已經存在就會失敗。

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

喺每個項目嘅資料夾入面，每個環境用一次 `init`。下面，第一個區塊適用於編輯器嘅資料夾，第二個適用於索引器嘅資料夾。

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

唔同嘅應用程式可以用唔同嘅名稱嚟用同一個參數。`bind` 會合併參照。如果要改現有連結嘅路徑，請檢查來源再用 `bind --replace NOME=/caminho`。如果只係想移除本機連結，用 `unbind NOME`。資料夾或者連結一改，嗰個環境嘅執行授權就會失效。

如果要查詢已經存放喺唔同路徑嘅重複項目，用 `vaultcenter -w equipe compare --confirm`。呢個確認會授權解密讀取呢個帳號入面最多 60 個已連結嘅參數。比較喺記憶體入面進行，只會傳回路徑相同嘅組別。唔會自動更換任何參照。

## 匯入同匯出 {#importar-e-exportar}

喺項目根目錄，用 `scan` 列出本機檔案名稱，用冇 `--apply` 嘅 `import` 讀取預覽。檢查名稱、敏感資料嘅跡象同重複項目。按名稱分類只係協助審核。

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- 讀取器接受最大 1 MiB、最多 512 個變數嘅普通 UTF-8 檔案，格式係 `.env`、`.env.sufixo` 同 `nome.env`。匯入要求檔案喺項目入面。唔會執行 shell，亦唔會展開變數。
- 重複 `--map` 嚟揀多個變數。用 `--apply` 嘅時候，CLI 會再讀一次檔案，喺寫入期間核對呢次讀取嘅一致性，並用呢次執行時嘅值。之前嘅預覽唔會鎖定檔案版本。
- 目的地入面相同嘅值可以重用。唔同嘅值會阻止匯入。喺幾個建立操作中途發生網絡故障，可能會令部分參數留喺 SSM。重複之前請核對 `list` 同 `audit`。原本嘅檔案保持不變。
- 只喺程式要求磁碟上面有數據嘅時候先匯出。`vaultcenter -w equipe -p editor export .env.local --confirm` 會喺項目資料夾建立一個新嘅純文字檔，喺 Unix 上面模式係 `0600`。現有檔案唔會被取代。請核對目錄權限同 Git 嘅排除規則。

## 授權同執行 {#autorizar-e-executar}

檢查可執行檔、目錄、腳本同依賴。可以嘅話用絕對路徑。批准一個套件管理員，亦等於俾佢啟動嘅程式碼存取權。參數屬於本機登記嘅一部分，絕對唔可以包含密鑰。

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

批准會要求密碼同終端機確認。預設有效 60 分鐘，範圍係 1 至 1440 分鐘。呼叫必須重複 `--` 之後確切嘅指令同參數。核心會核對修訂版本、資料夾、連結同可執行檔嘅 SHA-256。直譯器載入嘅腳本同依賴仍然由你負責。

當三個串流都連接住互動式終端機，程式就會得到呢個終端機。如果有任何一個串流被重新導向，就跟 [代理](agents.md) 嘅限制模式：冇輸入或者輸出，並且有五分鐘上限。`run` 指令嘅退出碼喺 0 至 255 之間時，會傳回程式嘅退出碼。

## 輪換密鑰同搵出使用者 {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

請用歷史記錄入面嘅真實號碼。復原會喺 SSM 建立另一個版本。服務唔提供核對同寫入之間嘅原子條件式更換。遇到差異或者失敗，重複之前請先查閱歷史記錄。更新參數唔會喺外部供應商建立或者撤銷憑證。

診斷會將可用嘅參數同 VaultCenter 記錄嘅上一次執行比較。新密鑰要等到程式下次啟動先會到達。`doctor` 全部最新時以 0 退出，有缺少嘅名稱或者舊版本時以 2 退出，查詢失敗時以 1 退出。

## 淨係搬運參照 {#transportar-apenas-referencias}

如果要喺目前資料夾建立新嘅 `vault.toml`，執行 `vaultcenter -w equipe -p editor manifest write`。清單包含項目已登記嘅環境。如果項目只有一個環境，檔案可以係咁樣。

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

共用檔案之前，請檢查名稱同路徑嘅敏感程度。佢唔包含密鑰值、本機執行路徑或者授權。喺另一部機，登記工作空間、進入項目資料夾，然後核對。

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

第二行會將 **嗰個環境** 嘅本機連結，換成檔案喺嗰一刻入面嘅連結。冇任何指令會自動讀取清單。授權執行之前，請再檢查一次工作。

## 指令參考 {#referencia-de-comandos}

適用於所有指令嘅選項：

| 選項 | 效果 |
| --- | --- |
| `-w`, `--workspace` | 揀密鑰庫。唔加就用本機密鑰庫。AWS 同示範一定要明確揀。 |
| `-p`, `--project` | 喺 VaultCenter 登記咗嘅項目。 |
| `-e`, `--env` | 項目環境。預設係 `dev`。 |
| `--json` | 每個結果一行 JSON，方便腳本使用。 |

| 指令 | 作用 |
| --- | --- |
| `demo` | 準備隔離嘅示範，唔會存取 AWS。 |
| `profiles` | 列出 AWS CLI 嘅本機設定檔。 |
| `login --profile P --region R [--sso]` | 喺瀏覽器開啟設定檔嘅驗證。 |
| `identify --profile P --region R` | 透過 STS 核對設定檔嘅帳號。 |
| `workspaces` | 列出已登記嘅密鑰庫。 |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | 驗證工作階段之後，將 `-w` 嘅密鑰庫連去一個帳號、區域同前綴。 |
| `list` | 只列出密鑰嘅元資料。 |
| `compare --confirm` | 喺記憶體入面比較最多 60 把已連結嘅密鑰，只顯示重複嘅路徑。 |
| `save CAMINHO [--expected-version N] [--stdin]` | 建立密鑰或者寫入新版本。讀取值時唔顯示輸入。 |
| `history CAMINHO` | 列出版本，唔包括值。 |
| `restore CAMINHO --version N --expected-version M --confirm` | 將舊版本複製成新版本。 |
| `projects` | 列出項目同連結。 |
| `init` | 為 `-w`、`-p` 同 `-e` 登記目前資料夾。 |
| `bind NOME=/caminho... [--replace]` | 新增連結。改動會撤銷環境嘅授權。 |
| `unbind NOME...` | 移除本機連結，唔會刪除密鑰。 |
| `manifest write` / `manifest apply [--confirm]` | 寫入或者套用目前資料夾嘅 `vault.toml`。 |
| `scan` | 列出目前資料夾嘅 `.env` 檔案，唔會開啟佢哋。 |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | 顯示匯入預覽。只有喺有 `--map` 同 `--apply` 嗰陣先寫入。 |
| `doctor` | 指出缺少嘅名稱同舊版本。如果有待處理事項，以 2 退出。 |
| `export ARQUIVO --confirm` | 將值以純文字寫入一個新檔案，權限受限。 |
| `backup ARQUIVO` | 為本機密鑰庫所有版本建立加密副本。 |
| `recover ARQUIVO` | 將副本復原到空嘅本機密鑰庫。 |
| `approve [--ttl-minutes N] -- COMANDO...` | 授權一個確切嘅指令，1 至 1440 分鐘（預設 60）。 |
| `revoke -- COMANDO...` | 撤銷一個確切指令嘅授權。 |
| `run -- COMANDO...` | 執行已授權嘅工作。 |
| `audit` | 顯示本機事件，唔包括值。 |
| `request NOME` | 喺本機活動入面記錄一個請求，唔會授予存取權。 |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | 啟動 stdio 嘅 MCP 伺服器。見 [代理同 MCP](agents.md)。 |

每個指令都接受 `--help`，顯示選項嘅完整說明。
