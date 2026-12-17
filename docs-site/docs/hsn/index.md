---
title: 首页
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# 一个密钥供多个项目共用，硬盘上莫再到处丢 `.env`

VaultCenter 把开发用个机密存在你自家个电脑上，由系统密钥环加密，只把每个值交把你授权过个程序。要跟团队共用，就连上 AWS Parameter Store。

<div class="vc-actions" markdown>
[:lucide-download: 安装](install.md){ .md-button .md-button--primary }
[:lucide-bot: 让你个 AI 来安装](ai-setup.md){ .md-button }
[:lucide-circle-play: 入门](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![VaultCenter 个密钥界面：OpenAI 密钥是第 2 版，供两个项目用，一个已经更新哒，另一个还停得第 1 版。](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">版本 0.7.2 · Linux x86-64 · MIT 许可证</span>

## 能做么子 {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **本地密钥库**

    ---

    新建密钥、导入 `.env`，每一版都用 XChaCha20-Poly1305 加密保存。离线也能用，哪里都不要注册账号。

    [本地密钥库跟恢复](local-vault.md)

-   :lucide-folder:{ .lg } **项目跟关联**

    ---

    同一个密钥可以关联到多个项目，每个项目用程序要个变量名，还看得到哪些项目还用得旧版本。

    [概念](concepts.md)

-   :lucide-bot:{ .lg } **AI 的请求**

    ---

    智能体通过 MCP 请求生成、保存、导入或者关联密钥。你在应用里用密码跟系统确认来批准。密钥值从来不过聊天窗口。

    [智能体跟 MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **轮换与提醒**

    ---

    到期会提醒你，定期生成新个内部机密，还能轮换 OpenAI 服务账号个密钥。

    [轮换与提醒](rotation.md)

-   :lucide-cloud:{ .lg } **可选个 AWS**

    ---

    按配置文件、账户跟区域连接 Parameter Store 个一个前缀，或者给程序一个几分钟就过期个 AWS 会话。

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **加密备份**

    ---

    生成一份用恢复口令保护个副本，在 Linux 上还能每次有变化就把新副本传到你自家个 S3 存储桶。

    [S3 自动备份](s3-backup.md)

-   :lucide-terminal:{ .lg } **终端**

    ---

    CLI `vaultcenter` 跟应用用同一个密钥库：导入、关联、核对版本、运行已授权个任务。

    [终端里个 VaultCenter](cli.md)

-   :lucide-languages:{ .lg } **50 种语言**

    ---

    界面跟到系统语言走，不联网也能用。这份文档也有同样个语言版本。

    [语言](languages.md)

</div>

## 怎么运作个 {#como-funciona}

1. **密钥只要存一回。** 值加密存得本地密钥库里。加密密钥放得系统密钥环里，不在数据库里。
2. **每个项目指向它。** 编辑器拿到 `MODEL_KEY`，索引器拿到 `API_KEY`，都是从 `/local/shared/model` 读个。
3. **只有已授权个程序才拿得到值。** 你核对可执行文件、文件夹跟参数，授权之后再运行。下次运行，程序就直接拿到密钥个新版本。

!!! tip "没得凭据也能试"
    应用第一个界面里，选 **使用示例数据试用**。演示用个都是虚构个值，不调用 AWS，也不启动任何程序。步骤见[入门](quickstart.md#experimentar-com-dados-de-exemplo)。

## 用真实数据之前 {#antes-de-usar-com-dados-reais}

桌面应用在 Fedora 44 x86-64 上测试过。Windows 跟 macOS 还没得验证。获得授权个程序可以读取并往外传它拿到个变量，所以只授权你审查过个程序。往密钥库里放生产环境个机密之前，先读[安全模型](security.md)。
