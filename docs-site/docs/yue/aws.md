---
title: AWS Parameter Store
---

# AWS Parameter Store

如果只係一個人用，本機密鑰庫已經夠。如果要同團隊共用密鑰，就連接 AWS Systems Manager Parameter Store 嘅一個前綴。VaultCenter 處理階層式、類型係 `SecureString` 嘅參數，而且永遠唔會喺本機密鑰庫同 AWS 之間轉移密鑰值。

## 透過應用程式連接 {#conectar-pelo-app}

1. 設定一個 AWS CLI v2 設定檔，並 [限制佢只可以存取項目嘅前綴](#exemplo-de-politica-de-leitura)。開啟密鑰庫選擇器，揀連接帳號。揀設定檔同區域。
2. 核對 STS 識別出嚟嘅帳號。為密鑰庫起個名，並填一個資料夾，例如 `/equipe/dev`。個人帳號同組織帳號請用唔同嘅密鑰庫。
3. 喺 **密鑰** 度揀一個現有嘅參數，或者建立一個 `SecureString`。喺 **項目** 度登記資料夾同環境。用 **連結** 將路徑同程式要求嘅名稱配對。
4. 如果要由檔案遷移，開啟 **匯入 .env 檔案**。檢查名稱、重複項目同目的地。原本嘅檔案會保留，而且如果已經有唔同嘅值，匯入會拒絕覆蓋。
5. 授權一個信任嘅指令並執行。程序喺環境入面收到變數，下次執行就會收到更新後嘅版本。

同一個密鑰庫入面，一個參數可以供應多個項目。

| 項目 | 收到嘅變數 | SSM 入面嘅來源 |
| --- | --- | --- |
| 編輯器 | `MODEL_KEY` | `/equipe/dev/shared/model` |
| 索引器 | `API_KEY` | `/equipe/dev/shared/model` |

重複項目嘅比較係選用嘅，並喺記憶體入面進行。一般嘅密鑰查詢只會攞元資料。歷史記錄可以將舊版本復原成新版本。喺 SSM 換值，並唔會喺外部供應商簽發或者撤銷密鑰。用終端機嘅相同步驟見 [喺終端機用 VaultCenter](cli.md#conectar-uma-conta)。

## 喺控制台搵參數 {#encontrar-os-parametros-no-console}

Parameter Store 屬於 AWS Systems Manager (SSM)。喺 [Systems Manager 控制台](https://console.aws.amazon.com/systems-manager/parameters/) 揀同密鑰庫一樣嘅帳號同區域，然後開啟 **Parameter Store**。

## 設定檔 {#perfis}

請用權限有限嘅開發身份。如果係 IAM Identity Center，用 `aws configure sso` 設定設定檔，再用 `aws sso login --profile equipe-dev` 更新工作階段。透過控制台登入嘅設定檔，如果同你安裝嘅 AWS CLI v2 相容，就用 `aws login --profile equipe-dev`。

桌面版用 `PATH` 入面嘅 AWS CLI 嚟列出設定檔同開啟登入。Rust SDK 解析選咗嘅設定檔，並透過 STS 核對帳號。依賴 `credential_process` 嘅設定檔唔支援。請用 `aws` 分區嘅商業區域。STS 同 SSM 嘅端點由應用程式決定。唔好用自訂端點或者中國區域。

## 讀取政策範例 {#exemplo-de-politica-de-leitura}

範例用虛構帳號。授予權限之前，請調整區域、帳號同前綴。先喺測試環境開始。核對其他政策已經授予嘅權限。

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Sid": "ListMetadataInRegion",
      "Effect": "Allow",
      "Action": "ssm:DescribeParameters",
      "Resource": "*",
      "Condition": { "StringEquals": { "aws:RequestedRegion": "us-east-1" } }
    },
    {
      "Sid": "ReadOnlyProjectParameters",
      "Effect": "Allow",
      "Action": ["ssm:GetParameter"],
      "Resource": "arn:aws:ssm:us-east-1:123456789012:parameter/equipe/dev/*"
    }
  ]
}
```

[DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) 操作需要 `Resource: "*"`。就算畫面會篩選結果，呢個權限都可以喺應用程式以外查詢同一個區域入面其他參數嘅元資料。唔好將密鑰放入名稱或者描述。如果名稱本身都需要隔離，請分開帳號。

- 如果要查詢同復原版本，請將 `ssm:GetParameterHistory` 加到第二個區塊。呢個權限亦可能洩露現行版本。請當佢係密鑰嘅讀取權限。
- 如果要建立、匯入、更新或者復原，請將 `ssm:PutParameter` 加到第二個區塊。寫入驗證需要讀取權限。冇任何流程需要刪除權限。
- 比較同執行都係逐個用 `GetParameter`。唔使開放 `GetParametersByPath`，亦唔使廣泛存取所有路徑。
- 如果參數用客戶管理嘅 KMS 密鑰保護，亦要核對嗰把密鑰嘅政策。將權限限制喺正確嘅密鑰。讀取需要 `kms:Decrypt`，Standard 寫入用 `kms:Encrypt`，進階寫入用 `kms:GenerateDataKey`。見 [Parameter Store 加密文件](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html)。
- 新參數用 Standard 層級。如果要求寫入一定用自己嘅密鑰，請喺連接工作空間時填寫 KMS 密鑰嘅完整 ARN，或者用 `connect --kms-key-id ARN`。密鑰必須屬於所選嘅區域同帳號。如果冇 ARN，建立時嘅預設係 `alias/aws/ssm`。更新會保留現有嘅密鑰同層級，而識別碼同要求嘅 ARN 唔一致嘅話就會被拒絕。呢個選項唔會遷移現有參數，亦唔會透過 KMS 限制讀取。讀取嘅限制請用 IAM 同密鑰政策落實。應用程式嘅寫入上限係 4096 位元組。

應用程式唔會建立使用者、修改 IAM 政策、授予跨帳號存取，或者配置 KMS 密鑰。啟用寫入之前，請先閱讀 [Parameter Store 存取指引](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html)。
