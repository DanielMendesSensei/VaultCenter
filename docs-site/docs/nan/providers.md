---
title: 供應商
---

# 照供應商的輪替佮暫時存取

查詢日期是 2026 年 12 月 15 日。這个表格描述**供應商**提供啥物。金鑰庫內底有一支金鑰，並袂證明伊的類型、核發者的權限，抑是整合有可用。

**輪替**的意思是核發別的憑證、更新使用者、測試，閣佇原本的服務共前一个失效。干焦換金鑰庫內底囥的值，前一支金鑰佇供應商遐猶是有效。**暫時存取**是用會到期的憑證。佇身分聯合（WIF），服務會共可信任的身分證明，換做短期的 token。

**佇 VaultCenter 0.7.0**，應用程式提供[逐支金鑰的通知佮內部祕密資料的產生](rotation.md)。終端機提供 OpenAI 服務帳戶新參照的輪替，佮[暫時的 AWS 工作階段](temporary-sessions.md)。表格內底其他的功能，是供應商本身的選項，這个版本猶無原生的自動化。選擇整合進前，愛確認服務佮核發憑證的身分。

| 服務 | 來源端的核發佮撤銷 | 暫時選項佮限制 |
| --- | --- | --- |
| OpenAI API | [Admin API](https://developers.openai.com/api/docs/guides/api-keys) 會當[為服務帳戶核發](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/projects/subresources/service_accounts/subresources/api_keys/methods/create)，閣有範圍佮有效期，嘛會當[按 ID 撤銷](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/projects/subresources/api_keys/methods/delete)。個人金鑰的核發走別條流程。 | [WIF](https://developers.openai.com/api/docs/guides/workload-identity-federation) 愛有核發者，佮對應到服務帳戶的設定。Codex 的驗證有伊家己的設定。 |
| Anthropic API | [Console 核發金鑰](https://platform.claude.com/docs/en/manage-claude/api-keys)，到期日是選擇性的。[Admin API](https://platform.claude.com/docs/en/manage-claude/admin-api) 會當查詢佮停用現有的金鑰。替代金鑰的核發，猶是佇面板內底做。 | 予身分相容的工作負載用的 [WIF](https://platform.claude.com/docs/en/manage-claude/authentication)。已經設定的靜態金鑰，佇 SDK 可能有優先權。 |
| AWS IAM 佮 S3 | [IAM](https://docs.aws.amazon.com/IAM/latest/UserGuide/id-credentials-access-keys-update.html) 容許建立第二組金鑰、搬移使用者、停用，才閣刪掉第一組。愛有權限，閣愛第二組的名額。 | [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) 提供有限期的 ID、祕密佮工作階段 token。請核對帳戶佮角色的信任政策。干焦相容 S3 的儲存，並袂保證支援 IAM 抑是 STS。 |
| Amazon Bedrock | [長期 token](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-how.html) 用服務專屬的憑證，佮 IAM 金鑰組無仝。 | [短期 token](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html) 上長 12 小時，抑是到來源工作階段結束，看佗一个較早。SDK 嘛接受 AWS 的暫時憑證。 |
| Vercel | [API 佮 CLI](https://vercel.com/docs/accounts/access-tokens) 容許[建立佮撤銷](https://vercel.com/docs/cli/tokens) token。CLI 愛經典的個人 token，才會當核發別的。登入的 OAuth 工作階段，抑是限制佇專案的 token，攏無夠。 | 設定到期日，抑是佇 CI 用[OIDC](https://vercel.com/docs/cli/oidc)，閣設定政策。 |
| Vercel AI Gateway | [Gateway 的金鑰](https://vercel.com/docs/ai-gateway/authentication-and-byok)是佇面板分開管理的，撤銷進前攏一直有效。 | 佇佈署佇 Vercel 的應用程式，gateway 接受 OIDC。若欲共這个規則用佇別的 gateway，請先確認核發者。 |
| Clerk | [Platform API](https://clerk.com/docs/reference/platform-api/tag/applications) 為你管理的應用程式，提供 `rotate_secret_keys`，閣有過渡期。普通後端金鑰，佇[面板](https://clerk.com/docs/guides/secure/rotate-api-keys)會當加另外一支、驗證，才共前一支停掉。 | [應用程式為使用者佮組織核發的金鑰](https://clerk.com/docs/guides/development/machine-auth/api-keys)有期限。袂當取代後端的祕密金鑰。 |
| Stripe | [面板](https://docs.stripe.com/keys)容許換金鑰，閣排定舊金鑰的到期。[Webhook 的簽章祕密](https://docs.stripe.com/webhooks#roll-endpoint-signing-secrets)有家己的輪替，會當選擇重疊。 | 限制型金鑰會減少權限。Webhook 的過渡期，並袂予付款 API 有暫時存取。 |
| PostgreSQL 佮 Amazon RDS | [PostgreSQL](https://www.postgresql.org/docs/current/sql-alterrole.html) 容許換密碼，閣設定有效期。逐个使用者一个密碼，愛佮用戶端協調。[Secrets Manager](https://docs.aws.amazon.com/secretsmanager/latest/userguide/rotation-strategy.html) 佇相容的資料庫會當輪流切換使用者。 | 佇[有 IAM 驗證的 RDS](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/UsingWithRDS.IAMDBAuth.html)，token 有效 15 分鐘，用來開一个連線。現有的工作階段可能會繼續。 |
| Supabase | Management API 會當[建立](https://supabase.com/docs/reference/api/v1-create-project-api-key)佮[移除](https://supabase.com/docs/reference/api/v1-delete-project-api-key)專案的金鑰。[舊版金鑰](https://supabase.com/docs/guides/getting-started/migrating-to-new-api-keys)愛家己搬移。 | [暫時的資料庫存取](https://supabase.com/docs/guides/platform/database-token-access)愛啟用 alpha 階段的功能。這並袂共專案的 API 金鑰變做工作階段 token。 |
| Google Cloud 佮 Gemini | [金鑰管理 API](https://docs.cloud.google.com/docs/authentication/api-keys) 容許建立佮移除相容的金鑰。搬移進前，請核對金鑰的類型佮權限。 | [Google Cloud 的 WIF](https://docs.cloud.google.com/iam/docs/workload-identity-federation) 為相容的服務，比如講 Vertex AI，提供短期 token。[Gemini Live 的臨時 token](https://ai.google.dev/gemini-api/docs/ephemeral-tokens)是特定用途。 |
| SMTP | 更新看營運電子郵件帳戶的人按怎處理。 | [Gmail](https://developers.google.com/workspace/gmail/imap/xoauth2-protocol) 提供用 XOAUTH2 的 OAuth 2.0。[SES 的 SMTP](https://docs.aws.amazon.com/ses/latest/dg/smtp-credentials.html) 無接受對 AWS 暫時憑證衍生的密碼。 |
| Slaiky | [`tooling.tokens.rotate`](https://slaiky.xyz/docs/reference/methods/tooling.tokens.rotate) 共**應用程式設定**的更新 token，換做新的一組。毋通共這个方法用佇已安裝機器人的 token。 | [設定 token](https://slaiky.xyz/docs/manifests) 有效 12 小時。更新用有效 30 天、干焦會當用一擺的 token。 |

## 營運限制 {#limites-operacionais}

- [Parameter Store 的政策](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-policies.html)會當警告抑是刪掉參數。若欲連來源嘛一起更新，[Secrets Manager](https://docs.aws.amazon.com/secretsmanager/latest/userguide/rotating-secrets.html) 需要受管理的整合，抑是適當的輪替函式。
- 若是機器人、應用程式密碼佮家己的服務，開啟自動化進前，請先確認有核發佮撤銷的 API。若是簽章佮加密，只要猶有 token 抑是資料倚靠，就愛保留讀取進前版本的能力。
- 對 OpenAI 來講，[列出模型](https://developers.openai.com/api/reference/resources/models/methods/list)是測試驗證，愛有讀取模型的權限。這个測試並袂證明有產生的權限、存取特定模型，抑是猶咧用舊金鑰的程序已經搬完。請共管理存取佮使用的程序分開。
