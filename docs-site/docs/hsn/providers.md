---
title: 服务提供商
---

# 按服务商看轮换跟临时访问

2026 年 12 月 15 日查阅。这张表讲个是**服务商**提供么子。密钥库里有一个密钥，不能证明它是么子类型、签发人有哪些权限，也不能证明有某个集成可用。

**轮换** 个意思是：签发另一个凭据，更新使用方，测试，再在源服务那边让旧个失效。光是换掉密钥库里存个值，旧密钥在服务商那里还是有效个。**临时访问** 用个是会过期个凭据。在身份联合（WIF）里，服务把一个可信个身份证明换成一个短期令牌。

**在 VaultCenter 0.7.0 里**，应用提供[按密钥个提醒跟内部机密个生成](rotation.md)。终端提供对 OpenAI 服务账号新引用个轮换，还有 [AWS 临时会话](temporary-sessions.md)。表里别个能力是服务商个选项，这个版本里没得原生自动化。选哪个集成，要先确定服务，还有签发凭据个身份。

| 服务 | 在源头签发跟撤销 | 临时选项跟限制 |
| --- | --- | --- |
| OpenAI API | [Admin API](https://developers.openai.com/api/docs/guides/api-keys) 可以[给服务账号签发](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/projects/subresources/service_accounts/subresources/api_keys/methods/create)带范围跟有效期个密钥，也可以[按 ID 撤销](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/projects/subresources/api_keys/methods/delete)。个人密钥个签发走另一套流程。 | [WIF](https://developers.openai.com/api/docs/guides/workload-identity-federation) 要有签发方，还要映射到一个服务账号。Codex 个认证有它自己个配置。 |
| Anthropic API | [Console 签发密钥](https://platform.claude.com/docs/en/manage-claude/api-keys)，到期时间可选。[Admin API](https://platform.claude.com/docs/en/manage-claude/admin-api) 查询跟停用已有个密钥。替换个新密钥还是要在面板里签发。 | [WIF](https://platform.claude.com/docs/en/manage-claude/authentication) 用于身份兼容个工作负载。已经配好个静态密钥，在 SDK 里可能优先。 |
| AWS IAM 跟 S3 | [IAM](https://docs.aws.amazon.com/IAM/latest/UserGuide/id-credentials-access-keys-update.html) 允许新建第二对密钥、迁移使用方、停用再删除第一对。要有权限，还要有给第二对留个名额。 | [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) 提供有限期个 ID、机密跟会话令牌。核对账户跟角色个信任策略。光是兼容 S3 个存储，不能保证支持 IAM 或者 STS。 |
| Amazon Bedrock | [长期令牌](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-how.html)用服务专属个凭据，跟 IAM 密钥对不是一回事。 | [短期令牌](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html)最长 12 小时，或者到源会话结束，哪个先到算哪个。SDK 也接受 AWS 个临时凭据。 |
| Vercel | [API 跟 CLI](https://vercel.com/docs/accounts/access-tokens)可以[创建跟撤销](https://vercel.com/docs/cli/tokens)令牌。CLI 要用经典个个人令牌才能签发别个令牌。登录个 OAuth 会话，或者限定到项目个令牌，都不够。 | 设到期时间，或者在 CI 里用 [OIDC](https://vercel.com/docs/cli/oidc)，并配好策略。 |
| Vercel AI Gateway | [网关密钥](https://vercel.com/docs/ai-gateway/authentication-and-byok)单独管理，在面板里，撤销之前一直有效。 | 在部署得 Vercel 上个应用里，网关接受 OIDC。要把这条规则用到别个网关之前，先核对签发方。 |
| Clerk | [Platform API](https://clerk.com/docs/reference/platform-api/tag/applications) 给你管理个应用提供 `rotate_secret_keys`，带过渡窗口。对于普通个后端密钥，[面板](https://clerk.com/docs/guides/secure/rotate-api-keys)允许再加一个、验证、再把旧个去掉。 | [应用给用户跟组织签发个密钥](https://clerk.com/docs/guides/development/machine-auth/api-keys)可以设期限。它们代替不了后端个机密密钥。 |
| Stripe | [面板](https://docs.stripe.com/keys)允许换密钥，还能给旧个定一个过期时间。[webhook 个签名机密](https://docs.stripe.com/webhooks#roll-endpoint-signing-secrets)有它自己个轮换，可以选重叠一段时间。 | 受限密钥可以减少权限。webhook 个过渡期，不给支付 API 个临时访问。 |
| PostgreSQL 跟 Amazon RDS | [PostgreSQL](https://www.postgresql.org/docs/current/sql-alterrole.html) 允许换密码、设有效期。每个用户一个密码，要协调各个客户端。[Secrets Manager](https://docs.aws.amazon.com/secretsmanager/latest/userguide/rotation-strategy.html) 在兼容个数据库里可以交替用户。 | 在[带 IAM 认证个 RDS](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/UsingWithRDS.IAMDBAuth.html) 里，令牌用来打开连接，有效 15 分钟。已有个会话可能继续。 |
| Supabase | Management API 可以[创建](https://supabase.com/docs/reference/api/v1-create-project-api-key)跟[删除](https://supabase.com/docs/reference/api/v1-delete-project-api-key)项目个密钥。[旧密钥](https://supabase.com/docs/guides/getting-started/migrating-to-new-api-keys)要单独迁移。 | [临时访问数据库](https://supabase.com/docs/guides/platform/database-token-access)要启用处于 alpha 阶段个功能。这不会把项目个 API 密钥变成会话令牌。 |
| Google Cloud 跟 Gemini | [密钥管理 API](https://docs.cloud.google.com/docs/authentication/api-keys) 允许新建跟删除兼容个密钥。迁移之前，先核对密钥个类型跟权限。 | [Google Cloud 里个 WIF](https://docs.cloud.google.com/iam/docs/workload-identity-federation) 给兼容个服务提供短期令牌，比如 Vertex AI。[Gemini Live 个临时令牌](https://ai.google.dev/gemini-api/docs/ephemeral-tokens)有特定个用途。 |
| SMTP | 续期看谁运营这个邮箱账户。 | [Gmail](https://developers.google.com/workspace/gmail/imap/xoauth2-protocol) 提供带 XOAUTH2 个 OAuth 2.0。[SES 个 SMTP](https://docs.aws.amazon.com/ses/latest/dg/smtp-credentials.html) 不接受从 AWS 临时凭据派生个密码。 |
| Slaiky | [`tooling.tokens.rotate`](https://slaiky.xyz/docs/reference/methods/tooling.tokens.rotate) 把**应用配置**个刷新令牌换成一对新个。莫把这个方法用在已经安装个机器人个令牌上。 | [配置令牌](https://slaiky.xyz/docs/manifests)有效 12 小时。刷新用个是一次性令牌，有效 30 天。 |

## 运行上个限制 {#limites-operacionais}

- [Parameter Store 个策略](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-policies.html)可以提醒，也可以删除一个参数。要把源头也一起更新，[Secrets Manager](https://docs.aws.amazon.com/secretsmanager/latest/userguide/rotating-secrets.html) 需要托管个集成，或者合适个轮换函数。
- 对于机器人、应用密码跟自家个服务，启用自动化之前，先确定有签发跟撤销个 API。对于签名跟加密，只要还有令牌或者数据靠以前个版本，就要保留读取它们个能力。
- 对 OpenAI 来说，[列出模型](https://developers.openai.com/api/reference/resources/models/methods/list)是用来测试认证个，要有读模型个权限。这个测试证明不了生成权限、访问某个具体模型，也证明不了还在用旧密钥个进程已经迁完。把管理访问跟使用方进程分开。
