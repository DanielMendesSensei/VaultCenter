---
title: AWS Parameter Store
---

# AWS Parameter Store

一个人做工課，本機金鑰庫就夠用。欲佮團隊分享金鑰，請連接 AWS Systems Manager Parameter Store 的前綴。VaultCenter 處理階層式、類型是 `SecureString` 的參數，閣永遠袂佇本機金鑰庫佮 AWS 之間搬值。

## 用應用程式連接 {#conectar-pelo-app}

1. 設定一个 AWS CLI v2 的設定檔，權限[限制佇專案的前綴](#exemplo-de-politica-de-leitura)。開啟金鑰庫選擇器，選擇連接帳戶。揀設定檔佮區域。
2. 核對 STS 辨識出的帳戶。替金鑰庫號一个名，閣輸入一个資料夾，比如講 `/equipe/dev`。個人帳戶佮組織的帳戶，請用無仝的金鑰庫。
3. 佇 **金鑰**，揀一个已經有的參數，抑是建立一个 `SecureString`。佇 **專案**，登錄資料夾佮環境。用 **連結** 共路徑佮程式所欲的名稱鬥做伙。
4. 欲對檔案搬過來，請開啟 **匯入 .env 檔案**。檢查名稱、重複的項目佮目的地。原本的檔案會保留，匯入嘛拒絕取代無仝的值。
5. 授權一个你信任的指令，閣執行。程序佇環境內底收著變數，下一擺執行就收著更新過的版本。

一个參數會當予仝一个金鑰庫內底濟个專案用。

| 專案 | 收著的變數 | SSM 的來源 |
| --- | --- | --- |
| Editor | `MODEL_KEY` | `/equipe/dev/shared/model` |
| Indexador | `API_KEY` | `/equipe/dev/shared/model` |

重複值的比較是選擇性的，佇記憶體內底進行。一般查詢金鑰，干焦取回中繼資料。歷程記錄會當共舊版本復原做新版本。佇 SSM 換值，並袂佇外部供應商核發抑是撤銷金鑰。用終端機做仝款的步驟，佇[終端機內底的 VaultCenter](cli.md#conectar-uma-conta)。

## 佇主控台揣參數 {#encontrar-os-parametros-no-console}

Parameter Store 是 AWS Systems Manager（SSM）的一部分。佇 [Systems Manager 主控台](https://console.aws.amazon.com/systems-manager/parameters/)，選擇佮金鑰庫仝款的帳戶佮區域，開啟 **Parameter Store**。

## 設定檔 {#perfis}

請用權限有限制的開發身分。若是 IAM Identity Center，用 `aws configure sso` 設定設定檔，閣用 `aws sso login --profile equipe-dev` 更新工作階段。用主控台登入的設定檔，若是合你的 AWS CLI v2 安裝，就用 `aws login --profile equipe-dev`。

桌面版用 `PATH` 內底的 AWS CLI 列出設定檔，閣開啟登入。Rust SDK 解析選擇的設定檔，用 STS 核對帳戶。靠 `credential_process` 的設定檔無支援。請用 `aws` 分區的商用區域。STS 佮 SSM 的端點由應用程式決定。毋通用自訂端點抑是中國區域。

## 讀取政策範例 {#exemplo-de-politica-de-leitura}

範例用的是虛構的帳戶。指派權限進前，請調整區域、帳戶佮前綴。先對測試環境開始。嘛愛核對別的政策已經授予的權限。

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

[DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) 這个動作需要 `Resource: "*"`。就算畫面有過濾結果，這个權限嘛會當予人佇應用程式以外，查詢區域內底別的參數的中繼資料。毋通共祕密資料囥佇名稱抑是描述內底。若是名稱本身嘛需要隔離，請共帳戶分開。

- 欲查詢佮復原版本，請佇第二區塊加 `ssm:GetParameterHistory`。這个權限嘛可能會洩漏目前的版本。請共伊當做讀取祕密資料的存取權。
- 欲建立、匯入、更新抑是復原，請佇第二區塊加 `ssm:PutParameter`。寫入的驗證需要讀取。任何流程攏無需要刪除權限。
- 比較佮執行是一个一个用 `GetParameter`。毋免開放 `GetParametersByPath`，嘛毋免開放所有路徑的廣泛存取。
- 若參數是用客戶管理的 KMS 金鑰保護，嘛愛核對彼支金鑰的政策。共權限限制佇正確的金鑰。讀取需要 `kms:Decrypt`，Standard 的寫入用 `kms:Encrypt`，進階的用 `kms:GenerateDataKey`。請看 [Parameter Store 加密的文件](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html)。
- 新的參數用 Standard 層級。若是欲佇寫入的時，要求用你家己的金鑰，請佇連接工作區的時輸入 KMS 金鑰的完整 ARN，抑是用 `connect --kms-key-id ARN`。這支金鑰一定愛屬佇所選的區域佮帳戶。若 ARN 無提供，建立的預設值是 `alias/aws/ssm`。更新會保留現有的金鑰佮層級，若識別碼佮要求的 ARN 無一致，就會拒絕。這个選項袂搬移現有的參數，嘛袂用 KMS 限制讀取。讀取的限制，請用 IAM 佮金鑰的政策來做。應用程式的寫入上限是 4096 位元組。

應用程式袂建立使用者、改 IAM 政策、授予跨帳戶存取，抑是佈建 KMS 金鑰。啟用寫入進前，請先看 [Parameter Store 的存取指引](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html)。
