---
title: AWS 臨時工作階段
---

# 用於本機工作嘅 AWS 臨時工作階段

`vaultcenter-session` 會將臨時憑證交俾密鑰庫擁有者揀嘅程式。佢用 [已連接嘅 AWS 工作空間](aws.md) 嘅設定檔、帳號同區域。佢透過終端機運作，MCP 入面冇執行工具，亦唔會喺密鑰庫、SSM 或者 `.env` 檔案入面建立密鑰。

## 幾時用 {#quando-usar}

用於短暫嘅工作，而且結果可以用退出碼或者服務上面預期嘅效果核對。程式喺目前資料夾執行，冇標準輸入、標準輸出或者標準錯誤輸出。VaultCenter 會回報退出碼。唔好用喺需要持續運行嘅服務，或者要開啟互動式終端機嘅情況。

用 `cargo build --release --locked -p vaultcenter --bin vaultcenter-session` 編譯。範例用虛構名稱。請將工作空間、角色同路徑換成已安裝嘅程式。

### 擔任角色 15 分鐘 {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

角色必須存在於工作空間嘅帳號，並容許設定檔嘅主體擔任佢。請揀一個只有工作所需最少權限嘅角色。[STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) 喺批准之後簽發新嘅工作階段。呢個指令入面，預設係 15 分鐘，上限係 60 分鐘。設定檔嘅永久憑證可以為對 STS 嘅請求簽名，但永遠唔會交俾程式。唔會建立角色，亦唔會改 IAM 政策。

### 重用設定檔工作階段嘅剩餘時間 {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

如果冇 `--role-arn`，設定檔必須提供一個帶令牌、到期時間已知，而且剩餘有效期喺 30 秒至 60 分鐘之間嘅臨時憑證。如果 SSO 工作階段更長，請用有效期較短嘅角色。呢個指令唔會開啟瀏覽器、互動式更新登入，或者接受永久憑證作為替代。

## 批准之前要核對嘅嘢 {#o-que-conferir-antes-de-aprovar}

1. 檢查帳號、設定檔、區域、角色或者工作階段模式、資料夾、可執行檔、SHA-256 同參數。唔好喺參數入面放密鑰。佢哋會出現喺審核入面，亦可能保存喺終端機歷史記錄。
2. 輸入 `EXECUTAR` 同 VaultCenter 嘅本機密碼。審核五分鐘後失效，而且只可以用一次。程式喺啟動之前會再核對。新嘅執行需要另一次授權。
3. 核對退出碼。`awsSession` 事件會喺嘗試之後，記錄工作空間、區域、時間同結果，唔包括參數或者憑證嘅值。

客戶端會查詢 [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html)，確認來源嘅帳號。如果有角色，仲會用簽發嘅憑證核對新工作階段嘅身份。帳號唔同、角色唔一致、冇令牌、永久密鑰、到期時間未知，或者有效期超出範圍，都會中斷操作。

程式喺乾淨嘅環境入面收到 `AWS_ACCESS_KEY_ID`、`AWS_SECRET_ACCESS_KEY`、`AWS_SESSION_TOKEN`、`AWS_REGION` 同 `AWS_DEFAULT_REGION`。EC2 元資料查詢，同按設定替換端點，都被停用。來源設定檔同密鑰庫嘅其他密鑰唔會被注入。啟動器將等待時間限制喺工作階段嘅剩餘期限，並喺到達呢個限制時嘗試結束工作。實際嘅到期由 AWS 執行。

**程式同佢嘅子孫可以使用或者複製憑證。** 只執行信任嘅程式碼。審核可執行檔，並唔會核對依賴、當參數傳入嘅腳本，或者程式自己做嘅存取。工作空間嘅 SSM 前綴，限制嘅係 VaultCenter 嘅操作，唔係工作階段喺 IAM 入面嘅權限。結束工作唔會喺 AWS 撤銷工作階段。憑證可能仍然有效，直到過期。

## Amazon Bedrock {#amazon-bedrock}

用緊 AWS SDK 並用 SigV4 驗證嘅程式，可以用上面嘅工作階段，前提係角色容許呢個操作同模型。要求 `AWS_BEARER_TOKEN_BEDROCK` 嘅客戶端，需要另一種格式。AWS 為 Python、JavaScript 同 Java 提供 [官方嘅 Bedrock 短期令牌產生器](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html)。相容嘅使用方可以喺記憶體入面，用臨時工作階段呼叫產生器。令牌繼承主體嘅權限，最遲喺來源工作階段到期時失效。VaultCenter 唔會轉換 Bedrock 嘅永久密鑰，亦唔會儲存產生出嚟嘅令牌。
