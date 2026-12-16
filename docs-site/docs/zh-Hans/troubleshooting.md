# 故障排除

常见问题、它们的含义以及该怎么做。如果你的情况不在这里，请用虚构的数据在 [GitHub 上提交 issue](https://github.com/DanielMendesSensei/VaultCenter/issues)。安全漏洞请使用[私密渠道](security.md#comunicar-problemas)。

## 密钥环不可用 {#chaveiro-indisponivel}

本地密钥库把加密密钥保存在系统密钥环中。在 Linux 上，这需要带有 Secret Service 的图形会话，例如 GNOME Keyring。

1. 确认你是通过图形会话登录的，而不只是通过 SSH。
2. 解锁密钥环并重试。
3. 如果密钥环中的条目已经消失，不要删除目录，也不要重新安装应用：那样无法找回密钥。请保留旧文件夹，并如[本地密钥库指南](local-vault.md#recuperar-em-outro-computador)所示，在另一个安装中恢复备份。

## 应用无法打开：glibc 版本 {#o-app-nao-abre-versao-da-glibc}

已发布的构建需要 glibc 2.39 或更高版本。较旧的发行版会显示带有 `GLIBC_2.39 not found` 的错误。请升级发行版，或[从源代码编译](install.md#compilar)。

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

RPM 和 DEB 包把命令行工具放在 `/usr/lib/vaultcenter/bin`，不在 `PATH` 中。请如[安装](install.md#instalar)中所示，在 `~/.local/bin` 创建一个链接。

## 智能体看不到 VaultCenter 的工具 {#o-agente-nao-ve-as-ferramentas}

使用私有的项目映射时，只有当进程在已登记的文件夹内启动，MCP 服务器才会提供工具。在映射之外，它会特意不提供任何工具。

- 确认客户端是在项目文件夹中打开会话的。
- 确认该文件夹在 `~/.config/vaultcenter/projects.json` 中。
- 修改关联之后，请重启 MCP 会话。旧会话仍使用之前的修订。

详细说明见[智能体与 MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao)。

## AI 请求不见了 {#o-pedido-da-ia-sumiu}

待处理的请求 15 分钟后过期。请让智能体重新发起，并在对应的密钥库中打开 **AI 请求**。如果聊天中没有出现审核卡片，请使用 **本地密钥库 → AI 请求 → 批量审核**。

## 卡片没有按钮 {#o-cartao-aparece-sem-botoes}

在 0.6.0 和 0.7.0 版本中，MCP App 卡片停在 "Review in VaultCenter"，没有 **在此电脑上审核**。客户端阻止了卡片的脚本，因为在这些版本中，它在卡片的安全策略（CSP）里的哈希已经过期。0.7.1 版修复了这个缺陷：请更新 VaultCenter 并重启 AI 客户端。在更新之前，请求依然有效：在应用中打开 **本地密钥库 → AI 请求** 并在那里批准。

## 项目选择器没有出现 {#o-seletor-de-projeto-nao-aparece}

`--choose-project` 模式用于像 Claude Desktop 这样没有固定文件夹的客户端，它通过 Zenity 打开选择器。请安装 Zenity，并确认客户端运行在你的图形会话中。

## `doctor` 以代码 2 结束 {#doctor-termina-com-codigo-2}

诊断使用三种退出码：

| 代码 | 含义 |
| --- | --- |
| `0` | 一切正常。 |
| `2` | 缺少某个名称，或某个程序以旧版本运行过。请重启程序或检查关联。 |
| `1` | 查询失败，例如 AWS 会话已过期。 |

## 执行被拒绝 {#a-execucao-foi-recusada}

当文件夹、关联或可执行文件发生变化时，授权就会失效。核心每次运行都会比较可执行文件的 SHA-256，所以程序更新之后也需要重新批准。请检查命令并再次授权。

不在交互式终端中时，执行会以受限模式运行：没有输入和输出，并有五分钟的上限。

## AWS 会话已过期 {#a-sessao-aws-expirou}

用 `aws sso login --profile <perfil>` 或 `aws login --profile <perfil>` 续期配置文件的登录，然后重试。依赖 `credential_process` 的配置文件不受支持，中国区域也不受支持。参见 [AWS Parameter Store](aws.md#perfis)。

## 导入拒绝了某个值 {#a-importacao-recusou-um-valor}

导入不会替换目标中已保存的不同的值。请选择另一个路径，或在写入新版本之前，先弄清两个值中哪一个是对的。如果网络故障打断了 AWS 中的多次创建，请在重复之前检查 `list` 和 `audit`。

## 译文似乎有误 {#uma-traducao-parece-errada}

应用和本文档的译文是用 AI 完成的，尚未经过母语者审校。在应用的对话框中，按钮 **English** 会显示参考文本。批准任何操作之前，请核对文件夹、环境、操作和目标。欢迎提出更正，参见[语言](languages.md#como-contribuir)。
