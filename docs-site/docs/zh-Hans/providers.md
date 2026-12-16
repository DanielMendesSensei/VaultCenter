---
title: 提供方
---

# 各提供方的轮换与临时访问

查询日期：2026年12月15日。下表描述**提供方**所提供的能力。密钥库中存有某个密钥，并不能确认它的类型、签发者的权限，或某项集成是否可用。

**轮换** 指签发另一个凭据、更新使用方、测试，并在原服务中使旧凭据失效。仅仅更换密钥库中保存的值，会让旧密钥在提供方处仍然有效。**临时访问** 使用会过期的凭据。在工作负载身份联合（WIF）中，服务把可信的身份证明换成一个短期令牌。

**在 VaultCenter 0.7.0 中**，应用提供[按密钥的提醒和内部密钥生成](rotation.md)。终端提供针对 OpenAI 服务账户新引用的轮换，以及 [AWS 临时会话](temporary-sessions.md)。表中其余的能力是提供方自身的选项，此版本没有原生自动化。选择某项集成，需要先确认签发该凭据的服务和身份。

| 服务 | 在源头签发与撤销 | 临时选项与限制 |
| --- | --- | --- |
| OpenAI API | [Admin API](https://developers.openai.com/api/docs/guides/api-keys) 可以为服务账户[签发密钥](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/projects/subresources/service_accounts/subresources/api_keys/methods/create)，设置范围和有效期，并[按 ID 撤销](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/projects/subresources/api_keys/methods/delete)。个人密钥的签发走另一套流程。 | [WIF](https://developers.openai.com/api/docs/guides/workload-identity-federation) 需要签发方，并映射到一个服务账户。Codex 的认证有它自己的配置。 |
| Anthropic API | [控制台可签发带可选到期时间的密钥](https://platform.claude.com/docs/en/manage-claude/api-keys)。[Admin API](https://platform.claude.com/docs/en/manage-claude/admin-api) 可查询并停用现有密钥。替代密钥仍需在控制面板中签发。 | 适用于具有兼容身份的工作负载的 [WIF](https://platform.claude.com/docs/en/manage-claude/authentication)。已配置的静态密钥在 SDK 中可能优先生效。 |
| AWS IAM 和 S3 | [IAM](https://docs.aws.amazon.com/IAM/latest/UserGuide/id-credentials-access-keys-update.html) 允许创建第二对密钥，迁移使用方，停用并随后删除第一对。需要相应权限，并且要有第二对密钥的名额。 | [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) 提供有限有效期的 ID、密钥和会话令牌。请核对账户和角色的信任策略。仅仅兼容 S3 的存储，并不保证支持 IAM 或 STS。 |
| Amazon Bedrock | [长期令牌](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-how.html)使用服务专用凭据，不同于 IAM 密钥对。 | [短期令牌](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html)最长持续 12 小时，或持续到源会话结束，以先到者为准。SDK 也接受 AWS 临时凭据。 |
| Vercel | [API 和 CLI](https://vercel.com/docs/accounts/access-tokens) 允许[创建和撤销](https://vercel.com/docs/cli/tokens)令牌。CLI 需要经典的个人令牌才能签发其他令牌。登录产生的 OAuth 会话或仅限项目的令牌都不够。 | 设置到期时间，或在 CI 中使用配置了策略的 [OIDC](https://vercel.com/docs/cli/oidc)。 |
| Vercel AI Gateway | [网关密钥](https://vercel.com/docs/ai-gateway/authentication-and-byok)在控制面板中单独管理，在被撤销之前一直有效。 | 对于部署在 Vercel 上的应用，网关接受 OIDC。把这条规则用于其他网关之前，请先确认签发方。 |
| Clerk | [Platform API](https://clerk.com/docs/reference/platform-api/tag/applications) 为你管理的应用提供带过渡窗口的 `rotate_secret_keys`。对于普通的后端密钥，可在[控制面板](https://clerk.com/docs/guides/secure/rotate-api-keys)中添加另一个、验证后再停用之前的。 | [由应用为用户和组织签发的密钥](https://clerk.com/docs/guides/development/machine-auth/api-keys)可设置期限。它们不能取代后端的密钥。 |
| Stripe | [控制面板](https://docs.stripe.com/keys)允许更换密钥，并为旧密钥安排过期时间。[webhook 签名密钥](https://docs.stripe.com/webhooks#roll-endpoint-signing-secrets)有自己的轮换机制，可选择重叠期。 | 受限密钥可减少权限。webhook 的过渡期并不提供对支付 API 的临时访问。 |
| PostgreSQL 和 Amazon RDS | [PostgreSQL](https://www.postgresql.org/docs/current/sql-alterrole.html) 允许更换密码并设置有效期。每个用户一个密码，需要协调各个客户端。[Secrets Manager](https://docs.aws.amazon.com/secretsmanager/latest/userguide/rotation-strategy.html) 可以在兼容的数据库中交替使用用户。 | 在[使用 IAM 认证的 RDS](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/UsingWithRDS.IAMDBAuth.html) 中，令牌可在 15 分钟内用于建立连接。现有会话可能继续存在。 |
| Supabase | Management API 可以[创建](https://supabase.com/docs/reference/api/v1-create-project-api-key)和[删除](https://supabase.com/docs/reference/api/v1-delete-project-api-key)项目密钥。[旧版密钥](https://supabase.com/docs/guides/getting-started/migrating-to-new-api-keys)需要单独迁移。 | [临时数据库访问](https://supabase.com/docs/guides/platform/database-token-access)需要启用处于 alpha 阶段的功能。这并不会把项目的 API 密钥变成会话令牌。 |
| Google Cloud 和 Gemini | [密钥管理 API](https://docs.cloud.google.com/docs/authentication/api-keys) 允许创建和删除兼容的密钥。迁移之前，请检查密钥的类型和权限。 | [Google Cloud 上的 WIF](https://docs.cloud.google.com/iam/docs/workload-identity-federation) 为 Vertex AI 等兼容服务提供短期令牌。[Gemini Live 的临时令牌](https://ai.google.dev/gemini-api/docs/ephemeral-tokens)有特定的用途。 |
| SMTP | 续期取决于运营邮箱账户的一方。 | [Gmail](https://developers.google.com/workspace/gmail/imap/xoauth2-protocol) 提供带 XOAUTH2 的 OAuth 2.0。[SES 的 SMTP](https://docs.aws.amazon.com/ses/latest/dg/smtp-credentials.html) 不接受由 AWS 临时凭据派生的密码。 |
| Slaiky | [`tooling.tokens.rotate`](https://slaiky.xyz/docs/reference/methods/tooling.tokens.rotate) 用一对新令牌换掉 **应用配置** 的刷新令牌。不要把这个方法用于已安装机器人的令牌。 | [配置令牌](https://slaiky.xyz/docs/manifests)有效期为 12 小时。续期使用有效期为 30 天的一次性令牌。 |

## 运行限制 {#limites-operacionais}

- [Parameter Store 策略](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-policies.html)可以对某个参数发出提醒或将其删除。要同时更新源头，[Secrets Manager](https://docs.aws.amazon.com/secretsmanager/latest/userguide/rotating-secrets.html) 需要托管的集成或合适的轮换函数。
- 对于机器人、应用密码和自有服务，在启用自动化之前，请先确认存在签发和撤销的 API。对于签名和加密，只要还有依赖旧版本的令牌或数据，就要保留对之前版本的读取。
- 对于 OpenAI，[列出模型](https://developers.openai.com/api/reference/resources/models/methods/list)可以测试认证，并且需要读取模型的权限。这个测试不能证明具备生成权限、能访问某个特定模型，也不能证明仍在使用旧密钥的进程已完成迁移。请把管理访问与使用方进程分开。
