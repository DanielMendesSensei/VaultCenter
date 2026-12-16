---
title: 暫時的 AWS 工作階段
---

# 予本機工作用的暫時 AWS 工作階段

`vaultcenter-session` 會共暫時憑證交予金鑰庫主人揀的程式。伊用[已經連接的 AWS 工作區](aws.md)的設定檔、帳戶佮區域。伊是透過終端機運作，MCP 無執行工具，嘛袂佇金鑰庫、SSM 抑是 `.env` 檔案內底建立金鑰。

## 啥物時陣用 {#quando-usar}

予短時間的工作用，結果會當用結束碼抑是服務上預期的效果驗證。程式佇目前的資料夾執行，無標準輸入、標準輸出抑是標準錯誤。VaultCenter 會回報結束碼。毋通用佇需要一直運作，抑是愛開互動式終端機的服務。

用 `cargo build --release --locked -p vaultcenter --bin vaultcenter-session` 編譯。範例用的是虛構的名稱。請共工作區、角色佮路徑，換做你安裝的程式。

### 擔任角色 15 分鐘 {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

角色一定愛存在佇工作區的帳戶，閣允許設定檔的主體來擔任。請揀一个對這个工作權限上少的角色。[STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) 佇核准了後核發新的工作階段。這个指令的預設是 15 分鐘，上限是 60 分鐘。設定檔的永久憑證會當簽 STS 的請求，毋過永遠袂交予程式。無建立角色，嘛無改 IAM 政策。

### 重複利用設定檔工作階段賰的時間 {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

若無寫 `--role-arn`，設定檔就愛提供一个有 token、知影到期時間，閣賰 30 秒到 60 分鐘有效期的暫時憑證。若 SSO 工作階段較長，請用有效期較短的角色。指令袂開啟瀏覽器、互動式更新登入，嘛袂接受永久憑證做替代。

## 核准進前愛核對啥物 {#o-que-conferir-antes-de-aprovar}

1. 檢查帳戶、設定檔、區域、角色抑是工作階段模式、資料夾、執行檔、SHA-256 佮引數。毋通共祕密資料囥佇引數內底。伊們會顯示佇審核內底，嘛可能留佇終端機的歷史記錄。
2. 輸入 `EXECUTAR` 佮 VaultCenter 的本機密碼。審核佇五分鐘後到期，干焦有效一擺。程式佇啟動進前會閣核對一擺。若欲閣執行，愛閣授權。
3. 核對結束碼。`awsSession` 事件會佇嘗試了後，記錄工作區、區域、時間佮結果，毋過無引數，嘛無憑證的值。

用戶端會查詢 [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html)，確認來源的帳戶。若有角色，閣會用核發的憑證，驗證新工作階段的身分。帳戶無仝、角色無一致、欠 token、永久金鑰、到期時間無知，抑是有效期超出範圍，攏會中斷操作。

程式佇乾淨的環境收著 `AWS_ACCESS_KEY_ID`、`AWS_SECRET_ACCESS_KEY`、`AWS_SESSION_TOKEN`、`AWS_REGION` 佮 `AWS_DEFAULT_REGION`。查詢 EC2 中繼資料，佮用設定取代端點，攏會關掉。來源設定檔佮金鑰庫內底別的金鑰，袂注入。啟動器共等待時間限制佇工作階段賰的期限，閣佇到達這个限制的時，試著結束工作。實際的到期是由 AWS 執行。

**程式佮伊的後代程序，攏會當使用抑是複製憑證。** 請干焦執行你信任的程式碼。執行檔的審核，並無核對相依套件、做引數傳入的指令碼，抑是程式本身做的存取。工作區的 SSM 前綴限制的是 VaultCenter 的操作，毋是工作階段佇 IAM 的權限。結束工作並袂佇 AWS 撤銷工作階段。憑證可能繼續有效，到到期為止。

## Amazon Bedrock {#amazon-bedrock}

用 AWS SDK 做 SigV4 驗證的程式，會當用頂懸的工作階段，只要角色允許該操作佮模型。需要 `AWS_BEARER_TOKEN_BEDROCK` 的用戶端，愛別種格式。AWS 有提供 Python、JavaScript 佮 Java 用的[官方 Bedrock 短期 token 產生器](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html)。相容的消費者會當佇記憶體內底，對暫時工作階段呼叫這个產生器。這个 token 繼承主體的權限，上晚佮來源工作階段仝時到期。VaultCenter 袂轉換永久的 Bedrock 金鑰，嘛袂儲存產生的 token。
