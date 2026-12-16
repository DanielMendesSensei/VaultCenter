---
title: 服务提供商
---

# 各服务提供商嘞轮换和临时访问

查询日期是 2026 年 12 月 15 日。这张表说嘞是 **服务提供商** 提供甚。密钥库里有一把密钥，不能证明它是啥类型、签发人有甚权限，也不能证明有现成嘞集成。

**轮换**就是签发另一份凭据，更新使用方，测试，再在源服务那头让旧嘞作废。光把密钥库里存嘞值换咧，旧密钥在服务提供商那头还是有效嘞。**临时访问**用嘞是会过期嘞凭据。在身份联合（WIF）里，服务拿一个可信嘞身份证明，换一个短期令牌。

**在 VaultCenter 0.7.0 里**，应用提供[按密钥嘞提醒和内部密钥生成](rotation.md)。终端提供给 OpenAI 服务账号嘞新引用做轮换，还有[临时 AWS 会话](temporary-sessions.md)。表里别嘞能力是各服务提供商嘞选项，这个版本里没有原生自动化。选哪种集成，得先确认服务，还有签发凭据嘞那个身份。

| 服务 | 源头嘞签发与撤销 | 临时选项与限制 |
| --- | --- | --- |
| OpenAI API | [Admin API](https://developers.openai.com/api/docs/guides/api-keys) 可以[给服务账号签发](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/projects/subresources/service_accounts/subresources/api_keys/methods/create)带范围和有效期嘞密钥，也可以[按 ID 撤销](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/projects/subresources/api_keys/methods/delete)。个人密钥嘞签发走另一套流程。 | [WIF](https://developers.openai.com/api/docs/guides/workload-identity-federation) 需要签发方，还要映射到一个服务账号。Codex 嘞认证有自己嘞配置。 |
| Anthropic API | [控制台可以签发带可选到期时间嘞密钥](https://platform.claude.com/docs/en/manage-claude/api-keys)。[Admin API](https://platform.claude.com/docs/en/manage-claude/admin-api) 可以查询和停用现有嘞密钥。替换嘞新密钥还得在面板里签发。 | 身份兼容嘞工作负载用 [WIF](https://platform.claude.com/docs/en/manage-claude/authentication)。SDK 里头，已经配好嘞静态密钥可能优先。 |
| AWS IAM 和 S3 | [IAM](https://docs.aws.amazon.com/IAM/latest/UserGuide/id-credentials-access-keys-update.html) 允许先建第二对密钥，迁移使用方，停用再删掉第一对。需要权限，还得有第二对嘞空位。 | [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) 提供有效期有限嘞 ID、机密和会话令牌。核对账户和角色嘞信任策略。光是兼容 S3 嘞存储，不保证支持 IAM 或者 STS。 |
| Amazon Bedrock | [长期令牌](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-how.html)用嘞是服务专用凭据，跟 IAM 密钥对不是一回事。 | [短期令牌](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html)最长 12 小时，或者撑到来源会话结束，哪个先到算哪个。SDK 也接受 AWS 嘞临时凭据。 |
| Vercel | [API 和命令行工具](https://vercel.com/docs/accounts/access-tokens)可以[创建和撤销](https://vercel.com/docs/cli/tokens)令牌。命令行工具要一个经典嘞个人令牌才能签发别嘞令牌。登录嘞 OAuth 会话，或者限定到项目嘞令牌，都不够。 | 设到期时间，或者在 CI 里用[OIDC](https://vercel.com/docs/cli/oidc)，配上策略。 |
| Vercel AI Gateway | [网关嘞密钥](https://vercel.com/docs/ai-gateway/authentication-and-byok)在面板里单独管理，撤销之前一直有效。 | 部署在 Vercel 上嘞应用，网关接受 OIDC。把这条规则用到别嘞网关之前，先确认签发方。 |
| Clerk | [Platform API](https://clerk.com/docs/reference/platform-api/tag/applications) 给你管理嘞应用提供 `rotate_secret_keys`，带过渡窗口。普通嘞后端密钥，在[面板](https://clerk.com/docs/guides/secure/rotate-api-keys)里可以再加一把、验证，再把旧嘞撤下。 | [应用给用户和组织签发嘞密钥](https://clerk.com/docs/guides/development/machine-auth/api-keys)可以设期限。它们替代不了后端嘞机密密钥。 |
| Stripe | [面板](https://docs.stripe.com/keys)可以换密钥，也能安排旧密钥嘞到期。[Webhook 签名机密](https://docs.stripe.com/webhooks#roll-endpoint-signing-secrets)有自己嘞轮换，可以选择新旧重叠。 | 受限密钥能减少权限。Webhook 嘞过渡期不会给支付 API 开临时访问。 |
| PostgreSQL 和 Amazon RDS | [PostgreSQL](https://www.postgresql.org/docs/current/sql-alterrole.html) 可以换密码并设有效期。每个用户一个密码，得协调各个客户端。[Secrets Manager](https://docs.aws.amazon.com/secretsmanager/latest/userguide/rotation-strategy.html) 可以在兼容嘞数据库里轮换用户。 | 用 [IAM 认证嘞 RDS](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/UsingWithRDS.IAMDBAuth.html)，令牌开一回连接有效 15 分钟。已有嘞会话可能接着用。 |
| Supabase | Management API 可以[创建](https://supabase.com/docs/reference/api/v1-create-project-api-key)和[删除](https://supabase.com/docs/reference/api/v1-delete-project-api-key)项目密钥。[旧密钥](https://supabase.com/docs/guides/getting-started/migrating-to-new-api-keys)得单独迁移。 | [临时访问数据库](https://supabase.com/docs/guides/platform/database-token-access)要先开启处在 alpha 阶段嘞功能。这不会把项目嘞 API 密钥变成会话令牌。 |
| Google Cloud 和 Gemini | [密钥管理 API](https://docs.cloud.google.com/docs/authentication/api-keys) 可以创建和删除兼容嘞密钥。迁移之前，先核对密钥嘞类型和权限。 | [Google Cloud 嘞 WIF](https://docs.cloud.google.com/iam/docs/workload-identity-federation) 给兼容嘞服务提供短期令牌，比如 Vertex AI。[Gemini Live 嘞临时令牌](https://ai.google.dev/gemini-api/docs/ephemeral-tokens)有专门嘞用法。 |
| SMTP | 续期看谁在管这个邮箱账号。 | [Gmail](https://developers.google.com/workspace/gmail/imap/xoauth2-protocol) 提供带 XOAUTH2 嘞 OAuth 2.0。[SES 嘞 SMTP](https://docs.aws.amazon.com/ses/latest/dg/smtp-credentials.html) 不接受从 AWS 临时凭据推出来嘞密码。 |
| Slaiky | [`tooling.tokens.rotate`](https://slaiky.xyz/docs/reference/methods/tooling.tokens.rotate) 把 **应用配置** 嘞续期令牌换成新嘞一对。不要把这个方法用在已安装机器人嘞令牌上。 | [配置令牌](https://slaiky.xyz/docs/manifests)有效期 12 小时。续期用一个有效期 30 天嘞一次性令牌。 |

## 运行上嘞限制 {#limites-operacionais}

- [Parameter Store 嘞策略](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-policies.html)可以提醒或者删掉一个参数。要连源头一起更新，[Secrets Manager](https://docs.aws.amazon.com/secretsmanager/latest/userguide/rotating-secrets.html) 需要托管嘞集成，或者合适嘞轮换函数。
- 机器人、应用密码和自己嘞服务，启用自动化之前，先确认有签发和撤销嘞 API。签名和加密嘞密钥，只要还有令牌或者数据依赖旧版本，就保留旧版本嘞读取能力。
- 对 OpenAI 来说，[列出模型](https://developers.openai.com/api/reference/resources/models/methods/list)能测认证，需要模型嘞读取权限。这个测试证明不了生成权限、特定模型嘞访问权，也证明不了还在用旧密钥嘞进程已经迁走咧。管理访问跟使用方嘞进程分开放。
