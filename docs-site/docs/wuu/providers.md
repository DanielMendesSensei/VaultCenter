---
title: 服务提供商
---

# 各服务提供商个轮换搭临时访问

查询日期是 2026 年 12 月 15 日。下头个表讲个是 **服务提供商** 自家提供点啥。密钥库里有一把密钥，并勿能证明伊个类型、签发者个权限，或者某个集成是否可用。

**轮换** 个意思是：签发另外一份凭据，更新使用方，测试，再勒来源服务里拿旧个作废。光是换脱密钥库里存个值，旧密钥勒服务商搿面仍旧有效。**临时访问** 用个是会过期个凭据。勒身份联合（WIF）里，服务拿一个可信个身份证明换成一个短期令牌。

**勒 VaultCenter 0.7.0 里**，应用提供 [按密钥个提醒搭内部密钥生成](rotation.md)。终端提供对 OpenAI 服务账号新引用个轮换，搭 [AWS 临时会话](temporary-sessions.md)。表里其他个能力是服务提供商自家个选项，搿个版本里呒没原生自动化。选哪能个集成之前，要先确认服务搭签发凭据个身份。

| 服务 | 来源处个签发搭撤销 | 临时选项搭限制 |
| --- | --- | --- |
| OpenAI API | [Admin API](https://developers.openai.com/api/docs/guides/api-keys) 允许带范围搭有效期来 [为服务账号签发](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/projects/subresources/service_accounts/subresources/api_keys/methods/create)，也好 [按 ID 撤销](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/projects/subresources/api_keys/methods/delete)。个人密钥个签发走另外一套流程。 | [WIF](https://developers.openai.com/api/docs/guides/workload-identity-federation) 需要签发方搭到服务账号个映射。Codex 个认证有自家个配置。 |
| Anthropic API | [Console 签发个密钥可以选择设置到期](https://platform.claude.com/docs/en/manage-claude/api-keys)。[Admin API](https://platform.claude.com/docs/en/manage-claude/admin-api) 查询搭停用已有个密钥。替换个密钥仍旧要勒控制面板里签发。 | [WIF](https://platform.claude.com/docs/en/manage-claude/authentication) 适用于身份兼容个工作负载。已经配置个静态密钥勒 SDK 里可能优先。 |
| AWS IAM 搭 S3 | [IAM](https://docs.aws.amazon.com/IAM/latest/UserGuide/id-credentials-access-keys-update.html) 允许创建第二对密钥，迁移使用方，停用，再删除第一对。需要权限，搭给第二对留一个名额。 | [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) 提供有效期有限个 ID、密钥搭会话令牌。核对账户搭角色个信任策略。光是兼容 S3 个存储，并勿保证支持 IAM 或者 STS。 |
| Amazon Bedrock | [长期令牌](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-how.html) 用个是服务专用个凭据，搭 IAM 密钥对勿是一桩事体。 | [短期令牌](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html) 最长 12 小时，或者到来源会话结束，哪个早就按哪个。SDK 也接受 AWS 临时凭据。 |
| Vercel | [API 搭 CLI](https://vercel.com/docs/accounts/access-tokens) 允许 [创建搭撤销](https://vercel.com/docs/cli/tokens) 令牌。CLI 要用经典个个人令牌才能签发别个令牌。登录个 OAuth 会话，或者限制勒项目个令牌，是勿够个。 | 设置到期时间，或者勒 CI 里用配置过策略个 [OIDC](https://vercel.com/docs/cli/oidc)。 |
| Vercel AI Gateway | [网关密钥](https://vercel.com/docs/ai-gateway/authentication-and-byok) 勒控制面板里单独管理，勿撤销就一直有效。 | 勒部署到 Vercel 个应用里，网关接受 OIDC。拿搿条规则用到别个网关之前，先确认签发方。 |
| Clerk | [Platform API](https://clerk.com/docs/reference/platform-api/tag/applications) 对侬管理个应用提供 `rotate_secret_keys`，带过渡窗口。普通个后端密钥，用 [控制面板](https://clerk.com/docs/guides/secure/rotate-api-keys) 好以加一把新个，验证，再拿旧个撤脱。 | [应用为用户搭组织签发个密钥](https://clerk.com/docs/guides/development/machine-auth/api-keys) 好以设期限。伊拉替代勿了后端个秘密密钥。 |
| Stripe | [控制面板](https://docs.stripe.com/keys) 允许换密钥，并且预约旧密钥个过期时间。[Webhook 签名密钥](https://docs.stripe.com/webhooks#roll-endpoint-signing-secrets) 有自家个轮换，好以选择新旧重叠。 | 受限密钥会减少权限。Webhook 个过渡期并勿授予对支付 API 个临时访问。 |
| PostgreSQL 搭 Amazon RDS | [PostgreSQL](https://www.postgresql.org/docs/current/sql-alterrole.html) 允许换密码并设置有效期。每个用户一个密码，需要协调客户端。[Secrets Manager](https://docs.aws.amazon.com/secretsmanager/latest/userguide/rotation-strategy.html) 勒兼容个数据库里好以交替用户。 | 勒 [带 IAM 认证个 RDS](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/UsingWithRDS.IAMDBAuth.html) 里，令牌打开一次连接个有效期是 15 分钟。已经有个会话可能继续。 |
| Supabase | Management API 好以 [创建](https://supabase.com/docs/reference/api/v1-create-project-api-key) 搭 [删除](https://supabase.com/docs/reference/api/v1-delete-project-api-key) 项目密钥。[旧版密钥](https://supabase.com/docs/guides/getting-started/migrating-to-new-api-keys) 要单独迁移。 | [临时数据库访问](https://supabase.com/docs/guides/platform/database-token-access) 需要启用处勒 alpha 阶段个功能。搿勿会拿项目个 API 密钥变成会话令牌。 |
| Google Cloud 搭 Gemini | [密钥管理 API](https://docs.cloud.google.com/docs/authentication/api-keys) 允许创建搭删除兼容个密钥。迁移之前，先核对密钥个类型搭权限。 | [Google Cloud 里个 WIF](https://docs.cloud.google.com/iam/docs/workload-identity-federation) 为兼容个服务（比如 Vertex AI）提供短期令牌。[Gemini Live 个临时令牌](https://ai.google.dev/gemini-api/docs/ephemeral-tokens) 有特定个用途。 |
| SMTP | 续期要看啥人勒运营邮箱账户。 | [Gmail](https://developers.google.com/workspace/gmail/imap/xoauth2-protocol) 提供带 XOAUTH2 个 OAuth 2.0。[SES 个 SMTP](https://docs.aws.amazon.com/ses/latest/dg/smtp-credentials.html) 勿接受从 AWS 临时凭据推导出来个密码。 |
| Slaiky | [`tooling.tokens.rotate`](https://slaiky.xyz/docs/reference/methods/tooling.tokens.rotate) 拿 **应用配置** 个刷新令牌换成一对新个。勿要拿搿个方法用到已安装个机器人个令牌浪。 | [配置令牌](https://slaiky.xyz/docs/manifests) 有效期 12 小时。续期用个是有效期 30 天个一次性令牌。 |

## 运行方面个限制 {#limites-operacionais}

- [Parameter Store 个策略](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-policies.html) 好以提醒或者删脱参数。要连来源一道更新，[Secrets Manager](https://docs.aws.amazon.com/secretsmanager/latest/userguide/rotating-secrets.html) 需要托管集成，或者合适个轮换函数。
- 对机器人、应用密码搭自家个服务，启用自动化之前，先确认有签发搭撤销个 API。对签名搭加密，只要还有令牌或者数据依赖旧版本，就要保留读取旧版本个能力。
- 对 OpenAI 来讲，[列出模型](https://developers.openai.com/api/reference/resources/models/methods/list) 好以测试认证，需要读取模型个权限。搿个测试证明勿了生成权限、对某个具体模型个访问，也证明勿了仍旧用旧密钥个进程已经迁移完毕。拿管理访问搭使用方个进程分开。
