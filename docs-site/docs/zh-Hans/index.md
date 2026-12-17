---
title: 首页
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# 一把密钥服务多个项目，磁盘上不再散落 `.env`

VaultCenter 把开发用的密钥保存在你的电脑上，由系统密钥环加密，并且只把值交给你授权过的程序。需要与团队共享时，再连接 AWS Parameter Store。

<div class="vc-actions" markdown>
[:lucide-download: 安装](install.md){ .md-button .md-button--primary }
[:lucide-bot: 让 AI 帮你安装](ai-setup.md){ .md-button }
[:lucide-circle-play: 快速入门](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![VaultCenter 的密钥页面：OpenAI 密钥处于版本 2，供两个项目使用，其中一个已更新，另一个仍在版本 1。](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">版本 0.7.3 · Linux x86-64 · MIT 许可证</span>

## 你可以做什么 {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **本地密钥库**

    ---

    创建密钥、导入 `.env` 文件，并用 XChaCha20-Poly1305 保存每个版本。可离线使用，不需要在任何地方注册账户。

    [本地密钥库与恢复](local-vault.md)

-   :lucide-folder:{ .lg } **项目与关联**

    ---

    把同一个密钥关联到多个项目，每个项目使用程序所期望的变量名，并查看哪些项目还在用旧版本。

    [概念](concepts.md)

-   :lucide-bot:{ .lg } **AI 请求**

    ---

    智能体通过 MCP 请求生成、保存、导入或关联密钥。你在应用中用密码和系统确认来批准。密钥值从不经过聊天。

    [智能体与 MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **轮换与提醒**

    ---

    接收到期提醒，定期生成新的内部密钥，并更新 OpenAI 服务账户的密钥。

    [轮换与提醒](rotation.md)

-   :lucide-cloud:{ .lg } **可选的 AWS**

    ---

    按配置文件、账户和区域连接一个 Parameter Store 前缀，或者给程序提供一个几分钟后就会过期的 AWS 会话。

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **加密备份**

    ---

    生成由恢复口令保护的副本，在 Linux 上还可以在每次变更后把新副本发送到你自己的 S3 存储桶。

    [自动备份到 S3](s3-backup.md)

-   :lucide-terminal:{ .lg } **终端**

    ---

    命令行工具 `vaultcenter` 与应用共用同一个密钥库：导入、关联、核对版本，并运行已授权的任务。

    [在终端使用 VaultCenter](cli.md)

-   :lucide-languages:{ .lg } **50 种语言**

    ---

    界面跟随系统语言，无需联网即可使用。本文档涵盖同样的语言。

    [语言](languages.md)

</div>

## 工作原理 {#como-funciona}

1. **密钥只需保存一次。** 值以加密形式保存在本地密钥库中。加密密钥放在系统密钥环里，不在数据库中。
2. **每个项目指向它。** 编辑器得到 `MODEL_KEY`，索引器得到 `API_KEY`，两者都读取自 `/local/shared/model`。
3. **只有获得授权的程序才能拿到值。** 你检查可执行文件、文件夹和参数，授权后再运行。下次运行时，程序就会直接拿到密钥的新版本。

!!! tip "无需凭据即可试用"
    在应用的第一个界面选择 **使用示例数据试用**。演示使用虚构的值，不会调用 AWS，也不会启动程序。具体步骤见[快速入门](quickstart.md#experimentar-com-dados-de-exemplo)。

## 用于真实数据之前 {#antes-de-usar-com-dados-reais}

桌面版在 Fedora 44 x86-64 上测试过，Windows 和 macOS 尚未验证。获得授权的程序可以读取并传输它收到的变量，所以只授权你审查过的程序。把生产环境的密钥放进密钥库之前，请先阅读[安全模型](security.md)。
