---
title: AWS 临时会话
---

# 给本机任务用个 AWS 临时会话

`vaultcenter-session` 拿临时凭据交拨密钥库个所有者选定个程序。伊用 [已经连好个 AWS 空间](aws.md) 个配置文件、账户搭区域。伊勒终端里工作，勿需要 MCP 里个执行工具，也勿会勒密钥库、SSM 或者 `.env` 文件里创建密钥。

## 啥辰光用 {#quando-usar}

用勒短时间个任务，任务个结果好以通过退出码或者勒服务里预期个效果来核对。程序勒当前文件夹里运行，呒没标准输入、标准输出搭标准错误。VaultCenter 会告诉侬退出码。勿要用勒要持续运行个服务，或者要打开交互终端个场合。

用 `cargo build --release --locked -p vaultcenter --bin vaultcenter-session` 编译。例子用虚构个名字。拿空间、角色搭路径换成侬装好个程序。

### 假定一个角色 15 分钟 {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

角色要存勒空间个账户里，并且允许配置文件个主体去假定伊。选一个只有任务所需最小权限个角色。批准之后，[STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) 签发一个新会话。搿条命令里，默认值是 15 分钟，上限 60 分钟。配置文件里个永久凭据好以用来给发给 STS 个请求签名，但是永远勿会交拨程序。勿创建角色，也勿修改 IAM 策略。

### 复用配置文件会话个剩余时间 {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

勿带 `--role-arn` 个辰光，配置文件必须提供一份带令牌个临时凭据，到期时间已知，剩余有效期勒 30 秒到 60 分钟之间。要是 SSO 会话比搿个长，就用有效期更短个角色。搿条命令勿打开浏览器，勿以交互方式续登录，也勿接受永久凭据作为替代。

## 批准之前要核对点啥 {#o-que-conferir-antes-de-aprovar}

1. 检查账户、配置文件、区域、角色或者会话模式、文件夹、可执行文件、SHA-256 搭参数。勿要拿秘密放勒参数里。伊拉会出现勒审核里，也可能留勒终端个历史记录里。
2. 输入 `EXECUTAR` 搭 VaultCenter 个本机密码。审核五分钟后过期，只能用一趟。程序启动之前会再核对一趟。再运行一趟，就要重新授权。
3. 核对退出码。尝试之后，事件 `awsSession` 记录空间、区域、时间搭结果，勿含参数或者凭据个值。

客户端会查询 [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html)，确认来源个账户。有角色个辰光，还会用签发出来个凭据核对新会话个身份。账户勿对、角色勿一致、缺令牌、永久密钥、到期时间未知，或者有效期勿勒范围里，操作侪会中断。

程序勒干净个环境里收到 `AWS_ACCESS_KEY_ID`、`AWS_SECRET_ACCESS_KEY`、`AWS_SESSION_TOKEN`、`AWS_REGION` 搭 `AWS_DEFAULT_REGION`。对 EC2 元数据个查询，搭通过配置覆盖端点，侪被关脱。来源配置文件搭密钥库里别个密钥，勿会被注入。启动器拿等待个时间限制勒会话剩余个期限里，到限制就试着结束任务。实际个到期由 AWS 执行。

**程序搭伊个子孙进程好以使用或者拷贝凭据。** 只运行可信个代码。对可执行文件个审核，勿检查依赖、当作参数传进去个脚本，也勿检查程序自家做个访问。空间个 SSM 前缀限制个是 VaultCenter 个操作，勿是会话勒 IAM 里个权限。结束任务勿会勒 AWS 里撤销会话。凭据可能一直有效到过期。

## Amazon Bedrock {#amazon-bedrock}

用 AWS SDK、走 SigV4 认证个程序，好以用上头个会话，只要角色允许搿个操作搭模型。要求 `AWS_BEARER_TOKEN_BEDROCK` 个客户端，需要另外一种格式。AWS 为 Python、JavaScript 搭 Java 提供 [官方个 Bedrock 短期令牌生成器](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html)。兼容个使用方好以勒内存里，从临时会话调用搿个生成器。令牌继承主体个权限，最迟勒来源会话到期个辰光失效。VaultCenter 勿转换 Bedrock 个永久密钥，也勿保存生成出来个令牌。
