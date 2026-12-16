---
title: AWS 臨時工作階段
---

# 本機任務使用个 AWS 臨時工作階段

`vaultcenter-session` 將臨時憑證交分金鑰庫擁有者選定个程式。佢使用[已經連線个 AWS 空間](aws.md)个設定檔、帳戶摎區域。佢透過終端機運作，MCP 無執行工具，也毋會在金鑰庫、SSM 或者 `.env` 檔案內底建立金鑰。

## 幾時使用 {#quando-usar}

適用於短時間个任務，結果做得用結束碼，或者服務端預期个效果來驗證。程式在目前个資料夾執行，無標準輸入、標準輸出或者標準錯誤輸出。VaultCenter 會回報結束碼。毋好用在愛持續運作，或者愛開啟互動式終端機个服務。

用 `cargo build --release --locked -p vaultcenter --bin vaultcenter-session` 編譯。範例使用虛構个名稱。請將空間、角色摎路徑，換成你已安裝个程式。

### 假設角色 15 分鐘 {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

角色愛存在空間个帳戶內底，而且允許設定檔个主體假設佢。請選擇權限剛好符合任務所需个角色。核准之後，[STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) 會核發新个工作階段。這個指令个預設值係 15 分鐘，上限係 60 分鐘。設定檔个永久憑證，做得簽署對 STS 个請求，但絕對毋會交分程式。毋會建立角色，也毋會更改 IAM 政策。

### 重複使用設定檔工作階段个剩餘時間 {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

無 `--role-arn`，設定檔愛提供一個有權杖个臨時憑證，到期時間已知，而且剩餘有效期在 30 秒至 60 分鐘之間。係講 SSO 工作階段較長，請用有效期較短个角色。指令毋會開啟瀏覽器、互動式重新登入，也毋會接受永久憑證做替代。

## 核准之前愛核對麼个 {#o-que-conferir-antes-de-aprovar}

1. 檢查帳戶、設定檔、區域、角色或者工作階段模式、資料夾、執行檔、SHA-256 摎引數。毋好將機密值放在引數內底。佢兜會出現在審核內容內底，也可能留在終端機个歷程記錄。
2. 輸入 `EXECUTAR` 摎 VaultCenter 个本機密碼。審核五分鐘後過期，淨做得用一擺。啟動之前會再次核對程式。再執行一擺，愛重新授權。
3. 核對結束碼。嘗試之後，事件 `awsSession` 會記錄空間、區域、時間摎結果，毋含引數或者憑證值。

用戶端會查詢 [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html)，確認來源帳戶。有角色个時節，也會用核發出來个憑證，驗證新工作階段个身分。帳戶毋同、角色毋符、無權杖、永久金鑰、到期時間未知，或者有效期超出範圍，都會中止操作。

程式在乾淨个環境收到 `AWS_ACCESS_KEY_ID`、`AWS_SECRET_ACCESS_KEY`、`AWS_SESSION_TOKEN`、`AWS_REGION` 摎 `AWS_DEFAULT_REGION`。EC2 中繼資料查詢，摎按設定覆寫端點，都會停用。來源設定檔摎金鑰庫內底其他金鑰，毋會被注入。啟動器將等待時間限制在工作階段剩餘个期限內，到達上限就會嘗試結束任務。實際到期由 AWS 執行。

**程式摎佢个子孫，做得使用或者複製憑證。** 請淨執行你信任个程式碼。執行檔審核毋會核對相依套件、當做引數傳入个指令稿，也毋會核對程式自家做个存取。空間个 SSM 前綴，限制个係 VaultCenter 个操作，毋係工作階段在 IAM 內底个權限。結束任務並毋會在 AWS 撤銷工作階段。憑證可能會繼續有效，直到過期。

## Amazon Bedrock {#amazon-bedrock}

使用 AWS SDK、採用 SigV4 驗證个程式，做得用上面个工作階段，前提係角色允許該操作摎模型。愛求 `AWS_BEARER_TOKEN_BEDROCK` 个用戶端，愛另外一種格式。AWS 為 Python、JavaScript 摎 Java，提供[官方个 Bedrock 短期權杖產生器](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html)。相容个使用者，做得從臨時工作階段，在記憶體內底呼叫產生器。權杖繼承主體个權限，最多到來源工作階段結束就失效。VaultCenter 毋會轉換 Bedrock 个永久金鑰，也毋會寫入產生出來个權杖。
