---
title: 临时 AWS 会话
---

# 为本地任务提供临时 AWS 会话

`vaultcenter-session` 会把临时凭据交给密钥库所有者选定的程序。它使用[已连接的 AWS 工作区](aws.md)的配置文件、账户和区域。它通过终端工作，MCP 中没有执行工具，也不会在密钥库、SSM 或 `.env` 文件中创建密钥。

## 何时使用 {#quando-usar}

适用于短时任务，其结果可以通过退出码或服务中预期的效果来验证。程序在当前文件夹中运行，没有标准输入、标准输出或标准错误。VaultCenter 会报告退出码。不要用于需要持续运行或打开交互式终端的服务。

用 `cargo build --release --locked -p vaultcenter --bin vaultcenter-session` 编译。示例使用虚构的名称。请把工作区、角色和路径换成已安装的程序。

### 扮演角色 15 分钟 {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

该角色必须存在于工作区的账户中，并允许配置文件的主体扮演它。请选择一个只有任务所需最小权限的角色。批准之后，[STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) 会签发一个新会话。在这条命令中，默认值是 15 分钟，上限是 60 分钟。配置文件的永久凭据可以为发往 STS 的请求签名，但绝不会交给程序。不会创建角色，也不会更改 IAM 策略。

### 复用配置文件会话的剩余时间 {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

不带 `--role-arn` 时，配置文件必须提供一个带令牌的临时凭据，到期时间已知，并且剩余有效期在 30 秒到 60 分钟之间。如果 SSO 会话持续更久，请使用时长更短的角色。该命令不会打开浏览器、交互式地续期登录，也不会接受永久凭据作为替代。

## 批准之前要检查什么 {#o-que-conferir-antes-de-aprovar}

1. 检查账户、配置文件、区域、角色或会话模式、文件夹、可执行文件、SHA-256 和参数。不要把密钥放进参数。它们会出现在审核中，并可能保存在终端的历史记录里。
2. 输入 `EXECUTAR` 和 VaultCenter 的本地密码。审核在五分钟后失效，并且只能使用一次。程序在启动之前会被再次检查。再次运行需要另一次授权。
3. 检查退出码。事件 `awsSession` 会在尝试之后记录工作区、区域、时间和结果，不含参数或凭据的值。

客户端会查询 [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html) 来确认来源的账户。如果有角色，它还会用签发的凭据验证新会话的身份。账户不同、角色不一致、缺少令牌、存在永久密钥、到期时间未知或时长超出范围，都会中断操作。

程序在干净的环境中收到 `AWS_ACCESS_KEY_ID`、`AWS_SECRET_ACCESS_KEY`、`AWS_SESSION_TOKEN`、`AWS_REGION` 和 `AWS_DEFAULT_REGION`。对 EC2 元数据的查询以及通过配置覆盖端点的做法都被禁用。来源配置文件和密钥库中的其他密钥不会被注入。启动器把等待时间限制在会话的剩余期限内，并在到达该限制时尝试结束任务。实际的到期由 AWS 执行。

**程序及其后代进程可以使用或复制这些凭据。** 只运行可信的代码。对可执行文件的检查不会验证依赖、作为参数传入的脚本，也不会验证程序自身所做的访问。工作区的 SSM 前缀限制的是 VaultCenter 的操作，而不是会话在 IAM 中的权限。结束任务并不会在 AWS 中撤销会话。凭据可能在过期之前一直有效。

## Amazon Bedrock {#amazon-bedrock}

使用带 SigV4 认证的 AWS SDK 的程序，只要角色允许该操作和该模型，就可以使用上面的会话。要求 `AWS_BEARER_TOKEN_BEDROCK` 的客户端需要另一种格式。AWS 为 Python、JavaScript 和 Java 提供了[官方的 Bedrock 短期令牌生成器](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html)。兼容的使用方可以基于临时会话，在内存中调用该生成器。令牌继承主体的权限，最迟随源会话一同过期。VaultCenter 不会转换 Bedrock 的永久密钥，也不会保存生成的令牌。
