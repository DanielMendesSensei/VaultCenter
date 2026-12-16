---
title: 服務供應商
---

# 按服務供應商分類个輪替摎臨時存取

查詢日期係 2026 年 12 月 15 日。下面个表描述**服務供應商**提供个功能。金鑰庫內底有一支金鑰，並毋代表可以確認佢个類型、核發者个權限，或者有無提供整合。

**輪替**係指核發另外一個憑證、更新使用者、測試，再在原服務端令舊个憑證失效。淨係更換儲存在金鑰庫个值，舊金鑰在服務供應商端還係有效。**臨時存取**使用會過期个憑證。在身分聯合（WIF）內底，服務將一個可信个身分證明，換成短期个權杖。

**在 VaultCenter 0.7.0**，應用程式提供[按金鑰設定个通知，摎內部機密值个產生](rotation.md)。終端機提供新參照个輪替，對象係 OpenAI 服務帳戶，也提供 [AWS 臨時工作階段](temporary-sessions.md)。表內底其他功能係服務供應商个選項，這個版本無原生自動化。選擇整合之前，愛確認服務，摎核發憑證个身分。

| 服務 | 在來源端核發摎撤銷 | 臨時選項摎限制 |
| --- | --- | --- |
| OpenAI API | [Admin API](https://developers.openai.com/api/docs/guides/api-keys) 做得[替服務帳戶核發](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/projects/subresources/service_accounts/subresources/api_keys/methods/create)，並設定範圍摎有效期，也做得[按 ID 撤銷](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/projects/subresources/api_keys/methods/delete)。個人金鑰个核發走另外个流程。 | [WIF](https://developers.openai.com/api/docs/guides/workload-identity-federation) 愛有核發者，摎對應到服務帳戶个設定。Codex 个驗證有佢自家个設定。 |
| Anthropic API | [Console 核發金鑰，到期日係選填](https://platform.claude.com/docs/en/manage-claude/api-keys)。[Admin API](https://platform.claude.com/docs/en/manage-claude/admin-api) 查詢摎停用現有个金鑰。替代金鑰个核發還係在管理介面進行。 | [WIF](https://platform.claude.com/docs/en/manage-claude/authentication) 適用於身分相容个工作負載。SDK 內底，已經設定个靜態金鑰可能優先。 |
| AWS IAM 摎 S3 | [IAM](https://docs.aws.amazon.com/IAM/latest/UserGuide/id-credentials-access-keys-update.html) 做得建立第二組金鑰，遷移使用者，停用再移除第一組。愛有權限，摎第二組金鑰个名額。 | [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) 提供有效期有限个 ID、機密值摎工作階段權杖。請核對帳戶摎角色个信任政策。淨係相容 S3 个儲存服務，無法度保證支援 IAM 或者 STS。 |
| Amazon Bedrock | [長期權杖](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-how.html)使用服務專用个憑證，摎 IAM 金鑰組無同。 | [短期權杖](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html)最長 12 小時，或者到來源工作階段結束，以較早个為準。SDK 也接受 AWS 臨時憑證。 |
| Vercel | [API 摎 CLI](https://vercel.com/docs/accounts/access-tokens) 做得[建立摎撤銷](https://vercel.com/docs/cli/tokens)權杖。CLI 愛有傳統个個人權杖，正做得核發其他權杖。登入个 OAuth 工作階段，或者限定專案个權杖，都毋夠。 | 設定到期日，或者在 CI 用 [OIDC](https://vercel.com/docs/cli/oidc)，並設定好政策。 |
| Vercel AI Gateway | [Gateway 金鑰](https://vercel.com/docs/ai-gateway/authentication-and-byok)在管理介面另外管理，直到被撤銷前都維持有效。 | 部署在 Vercel 个應用程式，Gateway 接受 OIDC。將這個規則用在其他 Gateway 之前，請先確認核發者。 |
| Clerk | [Platform API](https://clerk.com/docs/reference/platform-api/tag/applications) 對你管理个應用程式，提供 `rotate_secret_keys`，並有過渡期。一般个後端金鑰，[管理介面](https://clerk.com/docs/guides/secure/rotate-api-keys)做得新增另外一支、驗證，再停用舊个。 | [應用程式替使用者摎組織核發个金鑰](https://clerk.com/docs/guides/development/machine-auth/api-keys)做得設定期限。佢無法度取代後端个機密金鑰。 |
| Stripe | [管理介面](https://docs.stripe.com/keys)做得更換金鑰，並排定舊金鑰个到期時間。[Webhook 个簽章機密值](https://docs.stripe.com/webhooks#roll-endpoint-signing-secrets)有佢自家个輪替，做得選擇重疊期。 | 受限金鑰會減少權限。Webhook 个過渡期，毋會授予付款 API 个臨時存取。 |
| PostgreSQL 摎 Amazon RDS | [PostgreSQL](https://www.postgresql.org/docs/current/sql-alterrole.html) 做得更換密碼，並設定有效期。每個使用者一個密碼，愛協調各個用戶端。[Secrets Manager](https://docs.aws.amazon.com/secretsmanager/latest/userguide/rotation-strategy.html) 在相容个資料庫，做得輪流切換使用者。 | 在[使用 IAM 驗證个 RDS](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/UsingWithRDS.IAMDBAuth.html)，權杖開啟連線个有效期係 15 分鐘。現有个工作階段可能會繼續。 |
| Supabase | Management API 做得[建立](https://supabase.com/docs/reference/api/v1-create-project-api-key)摎[移除](https://supabase.com/docs/reference/api/v1-delete-project-api-key)專案金鑰。[舊版金鑰](https://supabase.com/docs/guides/getting-started/migrating-to-new-api-keys)愛另外遷移。 | [資料庫臨時存取](https://supabase.com/docs/guides/platform/database-token-access)愛啟用處於 alpha 階段个功能。這毋會將專案个 API 金鑰變成工作階段權杖。 |
| Google Cloud 摎 Gemini | [金鑰管理 API](https://docs.cloud.google.com/docs/authentication/api-keys) 做得建立摎移除相容个金鑰。遷移之前，請核對金鑰个類型摎權限。 | [Google Cloud 个 WIF](https://docs.cloud.google.com/iam/docs/workload-identity-federation) 為相容个服務，例如 Vertex AI，提供短期權杖。[Gemini Live 个臨時權杖](https://ai.google.dev/gemini-api/docs/ephemeral-tokens)有特定用途。 |
| SMTP | 更新看係哪位在管理電子郵件帳戶。 | [Gmail](https://developers.google.com/workspace/gmail/imap/xoauth2-protocol) 提供使用 XOAUTH2 个 OAuth 2.0。[SES 个 SMTP](https://docs.aws.amazon.com/ses/latest/dg/smtp-credentials.html) 毋接受從 AWS 臨時憑證衍生出來个密碼。 |
| Slaiky | [`tooling.tokens.rotate`](https://slaiky.xyz/docs/reference/methods/tooling.tokens.rotate) 將**應用程式設定**个更新權杖，換成新个一組。毋好將這個方法用在已經安裝个機器人个權杖。 | [設定權杖](https://slaiky.xyz/docs/manifests)有效期係 12 小時。更新使用一個有效期 30 日个單次權杖。 |

## 運作上个限制 {#limites-operacionais}

- [Parameter Store 个政策](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-policies.html)做得提醒或者刪除一個參數。愛連來源也一起更新，[Secrets Manager](https://docs.aws.amazon.com/secretsmanager/latest/userguide/rotating-secrets.html) 愛有受管理个整合，或者適當个輪替函式。
- 對於機器人、應用程式密碼摎自己个服務，啟用自動化之前，請先確認有核發摎撤銷个 API。對於簽章摎加密，只要還有權杖或者資料倚靠舊版本，就愛保留讀取舊版本个能力。
- 對 OpenAI 來講，[列出模型](https://developers.openai.com/api/reference/resources/models/methods/list)用來測試驗證，愛模型讀取權限。這個測試無法度證明有生成權限、有存取特定模型个權限，也無法度證明還在用舊金鑰个處理程序已經遷移。請將管理存取權限，摎使用金鑰个處理程序分開。
