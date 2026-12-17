---
title: 首页
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# 一把密钥管多个项目，磁盘上不再撒一地 `.env`

VaultCenter 把开发用嘞密钥存到你嘞电脑上，用系统密钥环加密，每个值只交给你授权过嘞程序。要跟团队共用咧，就连上 AWS Parameter Store。

<div class="vc-actions" markdown>
[:lucide-download: 安装](install.md){ .md-button .md-button--primary }
[:lucide-bot: 让 AI 帮你安装](ai-setup.md){ .md-button }
[:lucide-circle-play: 快速上手](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![VaultCenter 嘞密钥界面：OpenAI 密钥是第 2 版，供给两个项目用，一个已经更新，另一个还停在第 1 版。](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">版本 0.7.3 · Linux x86-64 · MIT 许可证</span>

## 能干些甚 {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **本机密钥库**

    ---

    新建密钥、导入 `.env`，每个版本都用 XChaCha20-Poly1305 加密保存。不用联网，也不用在任何地方注册账号。

    [本机密钥库与恢复](local-vault.md)

-   :lucide-folder:{ .lg } **项目与关联**

    ---

    同一把密钥可以关联到多个项目，每个项目用程序要嘞变量名，还能看出哪个项目还在用旧版本。

    [基本概念](concepts.md)

-   :lucide-bot:{ .lg } **AI 申请**

    ---

    智能体通过 MCP 申请生成、保存、导入或者关联密钥。你在应用里用密码和系统确认来批准。密钥值从来不会经过聊天窗口。

    [智能体与 MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **轮换与提醒**

    ---

    到期前收到提醒，隔一段时间生成新嘞内部密钥，还能更新 OpenAI 服务账号嘞密钥。

    [轮换与提醒](rotation.md)

-   :lucide-cloud:{ .lg } **可选嘞 AWS**

    ---

    按配置文件、账户和区域连上 Parameter Store 嘞一个前缀，或者给程序一个几分钟就过期嘞 AWS 会话。

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **加密备份**

    ---

    生成一份用恢复口令保护嘞副本，在 Linux 上还能每次有变化就把新副本传到你嘞 S3 存储桶。

    [S3 自动备份](s3-backup.md)

-   :lucide-terminal:{ .lg } **终端**

    ---

    命令行工具 `vaultcenter` 跟应用用同一个密钥库：导入、关联、核对版本，还能执行已授权嘞任务。

    [终端里嘞 VaultCenter](cli.md)

-   :lucide-languages:{ .lg } **50 种语言**

    ---

    界面跟着系统语言走，不联网也能用。这份文档支持同样嘞语言。

    [语言](languages.md)

</div>

## 咋个运转 {#como-funciona}

1. **密钥只用存一回。** 值加密后放在本机密钥库里，加密密钥放在系统密钥环里，不放在数据库里。
2. **每个项目指向它。** 编辑器拿到 `MODEL_KEY`，索引器拿到 `API_KEY`，都是从 `/local/shared/model` 读嘞。
3. **只有授权过嘞程序才能拿到值。** 你核对可执行文件、文件夹和参数，授权之后再执行。下回执行嘞时候，程序就拿到密钥嘞新版本咧。

!!! tip "没有凭据也能试一下"
    在应用嘞第一个界面选 **使用示例数据试用**。演示用嘞是虚构嘞值，不调用 AWS，也不启动程序。具体步骤见[快速上手](quickstart.md#experimentar-com-dados-de-exemplo)。

## 用真实数据前先看这里 {#antes-de-usar-com-dados-reais}

桌面应用在 Fedora 44 x86-64 上测试过。Windows 和 macOS 还没验证。已授权嘞程序可以读取并外传它拿到嘞变量，所以只授权你审查过嘞程序。往密钥库里放生产环境嘞机密之前，先看[安全模型](security.md)。
