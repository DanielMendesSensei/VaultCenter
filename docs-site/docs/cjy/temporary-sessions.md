---
title: 临时 AWS 会话
---

# 本地任务用嘞临时 AWS 会话

`vaultcenter-session` 把临时凭据交给密钥库主人选定嘞程序。它用[已经连上嘞 AWS 空间](aws.md)里嘞配置文件、账户和区域。在终端里用，MCP 里没有执行工具，也不会在密钥库、SSM 或者 `.env` 文件里建密钥。

## 啥时候用 {#quando-usar}

适合时间短嘞任务，结果能靠退出码或者服务上嘞预期效果来验证。程序在当前文件夹里跑，没有标准输入、标准输出，也没有标准错误输出。VaultCenter 会告诉你退出码。需要一直运行嘞服务，或者要开交互式终端嘞，别用这个。

用 `cargo build --release --locked -p vaultcenter --bin vaultcenter-session` 编译。例子里嘞名字都是虚构嘞。把空间、角色和路径换成你装嘞那个程序。

### 担任角色 15 分钟 {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

这个角色得在空间所属嘞账户里存在，并且允许配置文件嘞主体担任它。选一个只有任务所需最小权限嘞角色。批准之后，[STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) 会签发一个新会话。这个命令里，默认是 15 分钟，上限是 60。配置文件里嘞长期凭据可以给发往 STS 嘞请求签名，但永远不会交给程序。不会建角色，也不会改 IAM 策略。

### 沿用配置文件会话嘞剩余时间 {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

不写 `--role-arn` 嘞话，配置文件得提供一个临时凭据，带令牌、有明确嘞到期时间，剩余有效期在 30 秒到 60 分钟之间。SSO 会话要是更长，就换一个时间更短嘞角色。这个命令不会打开浏览器，不会交互式续登录，也不会拿长期凭据来顶替。

## 批准前要核对嘞 {#o-que-conferir-antes-de-aprovar}

1. 核对账户、配置文件、区域、角色或者会话模式、文件夹、可执行文件、SHA-256 和参数。参数里别放机密。它们会出现在审核里，还可能留在终端嘞历史记录里。
2. 输入 `EXECUTAR` 和 VaultCenter 嘞本机密码。审核五分钟后失效，只能用一回。程序启动前会再核对一遍。再执行一回，要另外授权。
3. 看退出码。尝试结束以后，`awsSession` 事件会记下空间、区域、时间和结果，不带参数，也不带凭据嘞值。

客户端调用 [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html) 来确认来源账户。有角色嘞时候，还会用签发嘞凭据核对新会话嘞身份。账户不同、角色对不上、缺令牌、用嘞是长期密钥、到期时间不明，或者时长超出范围，操作都会中止。

程序在干净嘞环境里拿到 `AWS_ACCESS_KEY_ID`、`AWS_SECRET_ACCESS_KEY`、`AWS_SESSION_TOKEN`、`AWS_REGION` 和 `AWS_DEFAULT_REGION`。EC2 元数据查询和靠配置替换端点，都是关着嘞。来源配置文件和密钥库里嘞其他密钥不会注入。启动器把等待时间限制在会话剩下嘞期限以内，到嘞限就尝试结束任务。真正嘞到期由 AWS 来执行。

**程序和它嘞所有子进程都能使用或者复制这些凭据。**只执行你信得过嘞代码。对可执行文件嘞审核，不会检查依赖、当参数传进去嘞脚本，也不会检查程序自己做嘞访问。空间嘞 SSM 前缀限制嘞是 VaultCenter 嘞操作，限制不了会话在 IAM 里嘞权限。结束任务不会在 AWS 上撤销会话。凭据可能一直有效，直到过期。

## Amazon Bedrock {#amazon-bedrock}

用 AWS SDK 加 SigV4 认证嘞程序，可以用上头嘞会话，前提是角色允许这个操作和这个模型。要 `AWS_BEARER_TOKEN_BEDROCK` 嘞客户端，需要另一种格式。AWS 给 Python、JavaScript 和 Java 提供咧[官方嘞 Bedrock 短期令牌生成器](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html)。兼容嘞消费者可以在内存里，拿临时会话去调这个生成器。令牌继承主体嘞权限，最迟跟来源会话同时到期。VaultCenter 不会转换 Bedrock 嘞长期密钥，也不会把生成嘞令牌写下来。
