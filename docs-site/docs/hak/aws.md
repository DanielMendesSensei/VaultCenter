---
title: AWS Parameter Store
---

# AWS Parameter Store

本機金鑰庫對一個人做事就夠用。愛摎團隊共用金鑰，請連接 AWS Systems Manager Parameter Store 个一個前綴。VaultCenter 使用階層式、類型係 `SecureString` 个參數，而且毋會在本機金鑰庫摎 AWS 之間搬移值。

## 在應用程式內底連線 {#conectar-pelo-app}

1. 設定一個 AWS CLI v2 个設定檔，[存取權限限定在專案个前綴](#exemplo-de-politica-de-leitura)。打開金鑰庫選擇器，選擇連線帳戶。選設定檔摎區域。
2. 核對 STS 識別出來个帳戶。替金鑰庫取一個名稱，再輸入一個資料夾，例如 `/equipe/dev`。個人帳戶摎組織帳戶請用毋同个金鑰庫。
3. 在 **金鑰**，選一個現有个參數，或者新增一個 `SecureString`。在 **專案**，登記資料夾摎環境。用 **連結** 將路徑摎程式愛个名稱對應起來。
4. 愛從檔案遷移，請打開 **匯入 .env 檔案**。檢查名稱、重複項目摎目的地。原始檔案會保留，匯入也會拒絕取代值毋同个項目。
5. 授權一個你信任个指令再執行。處理程序在環境內底收到變數，下擺執行就會收到更新後个版本。

同一個金鑰庫內底，一個參數做得供應幾多個專案使用。

| 專案 | 收到个變數 | SSM 內底个來源 |
| --- | --- | --- |
| 編輯器 | `MODEL_KEY` | `/equipe/dev/shared/model` |
| 索引器 | `API_KEY` | `/equipe/dev/shared/model` |

重複項目比較係選用个，而且在記憶體內底進行。一般个金鑰查詢淨會取得中繼資料。歷程記錄做得將舊版本復原成新版本。在 SSM 更換值，毋會在外部服務核發或者撤銷金鑰。在終端機做个相同步驟，請看[在終端機使用 VaultCenter](cli.md#conectar-uma-conta)。

## 在主控台找參數 {#encontrar-os-parametros-no-console}

Parameter Store 係 AWS Systems Manager（SSM）个一部分。在 [Systems Manager 主控台](https://console.aws.amazon.com/systems-manager/parameters/)，選擇摎金鑰庫相同个帳戶摎區域，再打開 **Parameter Store**。

## 設定檔 {#perfis}

請用權限有限个開發身分。IAM Identity Center 請用 `aws configure sso` 設定設定檔，再用 `aws sso login --profile equipe-dev` 更新工作階段。透過主控台登入个設定檔，係講你安裝个 AWS CLI v2 支援，就用 `aws login --profile equipe-dev`。

桌面版使用 `PATH` 內底个 AWS CLI 來列出設定檔摎開啟登入。Rust SDK 解析所選个設定檔，再透過 STS 核對帳戶。依賴 `credential_process` 个設定檔毋支援。請使用 `aws` 分區內底个商用區域。STS 摎 SSM 个端點由應用程式決定。毋好使用自訂端點或者中國區域。

## 讀取政策範例 {#exemplo-de-politica-de-leitura}

範例使用虛構个帳戶。指派權限之前，請調整區域、帳戶摎前綴。先從測試環境開始。也請核對其他政策已經授予个權限。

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

動作 [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) 愛 `Resource: "*"`。就算畫面會篩選結果，這項權限還係做得在應用程式以外，查詢該區域其他參數个中繼資料。毋好將機密值放在名稱或者描述內底。係講名稱本身也愛隔離，請將帳戶分開。

- 愛查詢摎復原版本，請在第二個區塊加入 `ssm:GetParameterHistory`。這項權限也可能暴露現行个版本。請當做機密值个讀取權限來處理。
- 愛新增、匯入、更新或者復原，請在第二個區塊加入 `ssm:PutParameter`。寫入驗證愛讀取權限。任何流程都毋使刪除權限。
- 比較摎執行都係逐一使用 `GetParameter`。毋使開放 `GetParametersByPath`，也毋使廣泛開放所有路徑个存取。
- 對於用客戶管理 KMS 金鑰保護个參數，請也檢查該金鑰个政策。將權限限定在正確个金鑰。讀取愛 `kms:Decrypt`，Standard 層級个寫入使用 `kms:Encrypt`，進階層級使用 `kms:GenerateDataKey`。請看 [Parameter Store 个加密文件](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html)。
- 新參數使用 Standard 層級。愛要求寫入使用自己个金鑰，請在連線空間个時節，輸入 KMS 金鑰个完整 ARN，或者用 `connect --kms-key-id ARN`。金鑰愛屬於所選个區域摎帳戶。係講無 ARN，建立時个預設值係 `alias/aws/ssm`。更新會保留現有个金鑰摎層級，識別碼摎要求个 ARN 毋同，就會被拒絕。這個選項毋會遷移現有个參數，也毋會用 KMS 限制讀取。請透過 IAM 摎金鑰政策限制讀取。應用程式个寫入上限係 4096 位元組。

應用程式毋會建立使用者、更改 IAM 政策、授予跨帳戶存取，或者佈建 KMS 金鑰。啟用寫入之前，請先看[存取 Parameter Store 个指引](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html)。
