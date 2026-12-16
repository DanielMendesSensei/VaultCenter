---
title: 供應商
---

# 按供應商劃分嘅輪換同臨時存取

查詢日期係 2026 年 12 月 15 日。呢個表描述嘅係 **供應商** 提供嘅功能。密鑰庫入面有一把密鑰，並唔代表可以確認佢嘅類型、簽發者嘅權限，或者整合係咪可用。

**輪換** 意思係簽發另一個憑證、更新使用者、測試，然後喺原本嘅服務令舊嗰個失效。淨係更換密鑰庫入面儲存嘅值，舊密鑰喺供應商嗰邊仍然有效。**臨時存取** 用一個會過期嘅憑證。喺身份聯邦（WIF）入面，服務會將一個受信任嘅身份證明，換成一個短期令牌。

**喺 VaultCenter 0.7.0**，應用程式提供 [每把密鑰嘅通知，同內部密鑰嘅產生](rotation.md)。終端機提供 OpenAI 服務帳號新參照嘅輪換，同 [AWS 臨時工作階段](temporary-sessions.md)。表入面其他功能係供應商嘅選項，喺呢個版本冇原生自動化。揀選整合之前，必須確認簽發憑證嘅服務同身份。

| 服務 | 喺來源簽發同撤銷 | 臨時選項同限制 |
| --- | --- | --- |
| OpenAI API | [Admin API](https://developers.openai.com/api/docs/guides/api-keys) 容許 [為服務帳號簽發](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/projects/subresources/service_accounts/subresources/api_keys/methods/create)，可以設定範圍同有效期，亦可以 [按 ID 撤銷](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/projects/subresources/api_keys/methods/delete)。個人密鑰嘅簽發跟另一個流程。 | [WIF](https://developers.openai.com/api/docs/guides/workload-identity-federation) 需要簽發者同對服務帳號嘅對應。Codex 嘅驗證有自己嘅設定。 |
| Anthropic API | [Console 簽發密鑰，到期係選用](https://platform.claude.com/docs/en/manage-claude/api-keys)。[Admin API](https://platform.claude.com/docs/en/manage-claude/admin-api) 查詢同停用現有密鑰。替代密鑰仍然要喺控制面板簽發。 | [WIF](https://platform.claude.com/docs/en/manage-claude/authentication) 適用於身份相容嘅工作負載。已經設定咗嘅靜態密鑰，喺 SDK 入面可能有優先權。 |
| AWS IAM 同 S3 | [IAM](https://docs.aws.amazon.com/IAM/latest/UserGuide/id-credentials-access-keys-update.html) 容許建立第二對密鑰、遷移使用者、停用，之後移除第一對。需要權限，同一個俾第二對用嘅空位。 | [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) 提供有限有效期嘅 ID、密鑰同工作階段令牌。請核對帳號同角色嘅信任政策。單靠同 S3 儲存相容，唔保證支援 IAM 或者 STS。 |
| Amazon Bedrock | [長期令牌](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-how.html) 用服務專屬憑證，同 IAM 密鑰對唔同。 | [短期令牌](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html) 最長 12 小時，或者到來源工作階段結束，以較早者為準。SDK 亦接受 AWS 臨時憑證。 |
| Vercel | [API 同 CLI](https://vercel.com/docs/accounts/access-tokens) 容許 [建立同撤銷](https://vercel.com/docs/cli/tokens) 令牌。CLI 需要一個經典個人令牌先可以簽發其他令牌。登入嘅 OAuth 工作階段，或者限制喺項目嘅令牌並唔夠。 | 設定到期，或者喺 CI 用 [OIDC](https://vercel.com/docs/cli/oidc) 並配置政策。 |
| Vercel AI Gateway | [Gateway 密鑰](https://vercel.com/docs/ai-gateway/authentication-and-byok) 喺控制面板獨立管理，而且喺撤銷之前一直有效。 | 喺部署喺 Vercel 嘅應用程式入面，Gateway 接受 OIDC。將呢個規則套用喺另一個 Gateway 之前，請先確認簽發者。 |
| Clerk | [Platform API](https://clerk.com/docs/reference/platform-api/tag/applications) 為你管理嘅應用程式提供 `rotate_secret_keys`，並有過渡期。對於一般嘅後端密鑰，[控制面板](https://clerk.com/docs/guides/secure/rotate-api-keys) 容許新增另一把、驗證，然後撤走舊嗰把。 | [由應用程式為使用者同組織簽發嘅密鑰](https://clerk.com/docs/guides/development/machine-auth/api-keys) 可以設定期限。佢哋唔可以取代後端嘅密鑰。 |
| Stripe | [控制面板](https://docs.stripe.com/keys) 容許更換密鑰，並安排舊密鑰過期。[Webhook 簽名密鑰](https://docs.stripe.com/webhooks#roll-endpoint-signing-secrets) 有獨立嘅輪換，可以選擇重疊。 | 受限密鑰減少權限。Webhook 嘅過渡期唔會授予付款 API 嘅臨時存取。 |
| PostgreSQL 同 Amazon RDS | [PostgreSQL](https://www.postgresql.org/docs/current/sql-alterrole.html) 容許更換密碼同套用有效期。每個使用者一個密碼，需要協調客戶端。[Secrets Manager](https://docs.aws.amazon.com/secretsmanager/latest/userguide/rotation-strategy.html) 可以喺相容嘅資料庫入面輪流切換使用者。 | 喺 [使用 IAM 驗證嘅 RDS](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/UsingWithRDS.IAMDBAuth.html) 入面，令牌有效 15 分鐘，用嚟開啟一個連接。現有工作階段可以繼續。 |
| Supabase | Management API [建立](https://supabase.com/docs/reference/api/v1-create-project-api-key) 同 [移除](https://supabase.com/docs/reference/api/v1-delete-project-api-key) 項目密鑰。[舊版密鑰](https://supabase.com/docs/guides/getting-started/migrating-to-new-api-keys) 需要自己嘅遷移。 | [臨時資料庫存取](https://supabase.com/docs/guides/platform/database-token-access) 需要啟用處於 alpha 階段嘅功能。呢個唔會令項目嘅 API 密鑰變成工作階段令牌。 |
| Google Cloud 同 Gemini | [密鑰管理 API](https://docs.cloud.google.com/docs/authentication/api-keys) 容許建立同移除相容嘅密鑰。遷移之前，請核對密鑰嘅類型同權限。 | [Google Cloud 嘅 WIF](https://docs.cloud.google.com/iam/docs/workload-identity-federation) 為相容嘅服務（例如 Vertex AI）提供短期令牌。[Gemini Live 嘅臨時令牌](https://ai.google.dev/gemini-api/docs/ephemeral-tokens) 有特定用途。 |
| SMTP | 更新要睇營運電郵帳號嘅人。 | [Gmail](https://developers.google.com/workspace/gmail/imap/xoauth2-protocol) 提供用 XOAUTH2 嘅 OAuth 2.0。[SES 嘅 SMTP](https://docs.aws.amazon.com/ses/latest/dg/smtp-credentials.html) 唔接受由 AWS 臨時憑證衍生嘅密碼。 |
| Slaiky | [`tooling.tokens.rotate`](https://slaiky.xyz/docs/reference/methods/tooling.tokens.rotate) 將 **應用程式設定** 嘅更新令牌，換成一對新嘅。唔好將呢個方法用於已安裝機械人嘅令牌。 | [設定令牌](https://slaiky.xyz/docs/manifests) 有效 12 小時。更新用一個有效 30 日嘅一次性令牌。 |

## 營運限制 {#limites-operacionais}

- [Parameter Store 政策](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-policies.html) 可以提醒或者刪除參數。如果亦要更新來源，[Secrets Manager](https://docs.aws.amazon.com/secretsmanager/latest/userguide/rotating-secrets.html) 需要受管理嘅整合，或者合適嘅輪換函數。
- 對於機械人、應用程式密碼同自己嘅服務，啟用自動化之前，請先確認有簽發同撤銷嘅 API。對於簽名同加密，只要仲有依賴舊版本嘅令牌或者數據，就要保留舊版本嘅讀取權。
- 對於 OpenAI，[列出模型](https://developers.openai.com/api/reference/resources/models/methods/list) 可以測試驗證，並需要模型嘅讀取權限。呢個測試唔能證明有產生嘅權限、特定模型嘅存取權，亦唔證明仍然用緊舊密鑰嘅程序已經遷移。請將管理存取同使用方程序分開。
