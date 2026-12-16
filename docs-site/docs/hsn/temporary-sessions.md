---
title: 临时 AWS 会话
---

# 给本地任务用个临时 AWS 会话

`vaultcenter-session` 把临时凭据交给密钥库所有者选定个程序。它用[已经连好个 AWS 空间](aws.md)个配置文件、账户跟区域。它在终端里用，MCP 里没得运行工具，也不在密钥库、SSM 或者 `.env` 文件里建密钥。

## 么子时候用 {#quando-usar}

用在短任务上，结果靠退出码或者服务上个预期效果就能验证。程序在当前文件夹里运行，没得标准输入、标准输出，也没得标准错误输出。VaultCenter 告诉你退出码。莫用在要持续运行个服务，或者要开交互式终端个场合。

用 `cargo build --release --locked -p vaultcenter --bin vaultcenter-session` 编译。例子用个是虚构个名称。把空间、角色跟路径换成已经安装个程序。

### 担任一个角色 15 分钟 {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

角色必须在空间个账户里存在，而且允许配置文件个主体担任它。选一个只有任务所需最小权限个角色。批准之后，[STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) 签发一个新会话。这个命令里，默认是 15 分钟，上限是 60。配置文件里个永久凭据可以给发往 STS 个请求签名，但从来不会交给程序。这里不新建角色，也不改 IAM 策略。

### 复用配置文件会话个剩余时间 {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

不写 `--role-arn`，配置文件必须提供一个带令牌个临时凭据，到期时间已知，剩余有效期在 30 秒到 60 分钟之间。要是 SSO 会话更长，就用时长更短个角色。这个命令不打开浏览器，不交互式续登录，也不接受用永久凭据来代替。

## 批准之前核对么子 {#o-que-conferir-antes-de-aprovar}

1. 审查账户、配置文件、区域、角色或者会话模式、文件夹、可执行文件、SHA-256 跟参数。莫把机密放进参数里。它们会出现在审核里，还可能留在终端个历史记录里。
2. 输入 `EXECUTAR`，再输 VaultCenter 个本地密码。审核五分钟后失效，只能用一次。开始之前会再核对一回程序。再运行一次，要重新授权。
3. 核对退出码。尝试结束之后，事件 `awsSession` 登记空间、区域、时间跟结果，不含参数或者凭据个值。

客户端查询 [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html)，来确认源账户。有角色个时候，还会用签发出来个凭据，验证新会话个身份。账户不一样、角色对不上、没得令牌、是永久密钥、到期时间不明，或者时长超出范围，都会中断操作。

程序在干净个环境里收到 `AWS_ACCESS_KEY_ID`、`AWS_SECRET_ACCESS_KEY`、`AWS_SESSION_TOKEN`、`AWS_REGION` 跟 `AWS_DEFAULT_REGION`。EC2 元数据查询，还有通过配置覆盖端点，都是关着个。源配置文件跟密钥库里别个密钥，不会注入进去。启动器把等待限制在会话剩余个期限里，到了限制就试着结束任务。真正个到期，由 AWS 执行。

**程序跟它个子孙可以使用或者复制凭据。** 只运行可信个代码。对可执行文件个审查，不核对依赖、当参数传个脚本，也不核对程序自己做个访问。空间个 SSM 前缀限制个是 VaultCenter 个操作，不限制会话在 IAM 里个权限。结束任务，不会在 AWS 那边撤销会话。凭据可能一直有效到过期。

## Amazon Bedrock {#amazon-bedrock}

用 AWS SDK、做 SigV4 认证个程序，可以用上头个会话，只要角色允许这个操作跟模型。要 `AWS_BEARER_TOKEN_BEDROCK` 个客户端，需要另一种格式。AWS 给 Python、JavaScript 跟 Java 提供一个[官方个 Bedrock 短期令牌生成器](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html)。兼容个使用方，可以在内存里，用临时会话来调这个生成器。令牌继承主体个权限，最迟随源会话一起过期。VaultCenter 不转换 Bedrock 个永久密钥，也不写生成出来个令牌。
