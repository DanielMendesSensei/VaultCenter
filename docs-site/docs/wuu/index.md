---
title: 首页
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# 一把密钥好以用勒多个项目，磁盘浪勿会再散落一地 `.env`

VaultCenter 拿开发密钥存勒侬自家个电脑浪，由系统密钥环加密，每个值只交拨侬授权过个程序。要搭团队一道用个辰光，再连 AWS Parameter Store。

<div class="vc-actions" markdown>
[:lucide-download: 安装](install.md){ .md-button .md-button--primary }
[:lucide-bot: 让侬个 AI 帮侬安装](ai-setup.md){ .md-button }
[:lucide-circle-play: 快速上手](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![VaultCenter 个密钥界面：OpenAI 密钥勒第 2 版，供两个项目使用，一个已经更新，另一个还勒用第 1 版。](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">版本 0.7.3 · Linux x86-64 · MIT 许可证</span>

## 可以做点啥 {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **本机密钥库**

    ---

    新建密钥，导入 `.env`，每一版都用 XChaCha20-Poly1305 加密保存。勿联网也能用，勿需要勒任何地方注册账号。

    [本机密钥库搭恢复](local-vault.md)

-   :lucide-folder:{ .lg } **项目搭关联**

    ---

    拿同一把密钥连到多个项目，每个项目用程序要个变量名，还好以看出啥人仍旧勒用旧版本。

    [基本概念](concepts.md)

-   :lucide-bot:{ .lg } **AI 个请求**

    ---

    智能体通过 MCP 请求生成、保存、导入或者关联密钥。侬勒应用里输入密码、再经过系统确认，才好批准。密钥个值永远勿会经过聊天窗口。

    [智能体搭 MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **轮换与提醒**

    ---

    到期前收提醒，隔一段辰光生成新个内部密钥，还好以更新 OpenAI 服务账号个密钥。

    [轮换搭提醒](rotation.md)

-   :lucide-cloud:{ .lg } **AWS（可选）**

    ---

    按配置文件、账户搭区域连接 Parameter Store 个一个前缀，或者交拨程序一个几分钟就过期个 AWS 会话。

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **加密备份**

    ---

    生成受恢复口令保护个备份。勒 Linux 浪，每次变更之后，还好自动拿新备份传到侬自家个 S3 存储桶。

    [S3 自动备份](s3-backup.md)

-   :lucide-terminal:{ .lg } **终端**

    ---

    命令行工具 `vaultcenter` 搭应用共用一个密钥库：导入、关联、检查版本，还好执行已授权个任务。

    [终端里个 VaultCenter](cli.md)

-   :lucide-languages:{ .lg } **50 种语言**

    ---

    界面跟牢系统语言走，勿联网也好用。搿份文档也提供同样个语言。

    [语言](languages.md)

</div>

## 运行原理 {#como-funciona}

1. **密钥只要存一趟。** 值加密保存勒本机密钥库里。加密密钥放勒系统密钥环里，勿勒数据库里。
2. **每个项目各自指向伊。** 编辑器拿到 `MODEL_KEY`，索引器拿到 `API_KEY`，两个侪是从 `/local/shared/model` 读个。
3. **只有已授权个程序才拿得着值。** 侬核对可执行文件、文件夹搭参数，授权之后再运行。下趟运行个辰光，程序就已经拿到密钥个新版本哉。

!!! tip "呒没凭据也好试用"
    勒应用个第一个界面，选 **使用示例数据试用**。演示用个是虚构个值，勿会调用 AWS，也勿会启动程序。具体步骤见 [快速上手](quickstart.md#experimentar-com-dados-de-exemplo)。

## 用真实数据之前 {#antes-de-usar-com-dados-reais}

桌面应用已经勒 Fedora 44 x86-64 浪测试过。Windows 搭 macOS 还朆验证。已授权个程序好以读取并且转发伊收到个变量，所以只授权侬检查过个程序。拿生产环境个密钥放进密钥库之前，请先读 [安全模型](security.md)。
