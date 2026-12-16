# 问题排查

常见嘞问题、它们啥意思、该咋办。你嘞情况要是这儿没有，就用虚构嘞数据到 [GitHub 嘞 issue](https://github.com/DanielMendesSensei/VaultCenter/issues) 里提一条。安全漏洞走[私密渠道](security.md#comunicar-problemas)。

## 密钥环用不了 {#chaveiro-indisponivel}

本机密钥库把加密密钥放在系统密钥环里。在 Linux 上，这要有带 Secret Service 嘞图形会话，比如 GNOME Keyring。

1. 看一下你是不是从图形会话登录嘞，不光是靠 SSH。
2. 解锁密钥环，再试一遍。
3. 密钥环里嘞那一条不见咧，别删数据库，也别重装应用：这样找不回密钥。保留旧文件夹，在单独嘞一套安装里恢复备份，做法见[本机密钥库指南](local-vault.md#recuperar-em-outro-computador)。

## 应用打不开：glibc 版本 {#o-app-nao-abre-versao-da-glibc}

发布嘞构建要求 glibc 2.39 或者更新。更老嘞发行版会报一个带 `GLIBC_2.39 not found` 嘞错。升级发行版，或者[从源码编译](install.md#compilar)。

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

RPM 和 DEB 包把命令行工具放在 `/usr/lib/vaultcenter/bin`，不在 `PATH` 里。在 `~/.local/bin` 里建一个链接，见[安装](install.md#instalar)。

## 智能体看不到 VaultCenter 嘞工具 {#o-agente-nao-ve-as-ferramentas}

用私有嘞项目映射嘞时候，MCP 服务器只有在进程是从登记过嘞文件夹里启动嘞，才会提供工具。在映射以外，它故意不带工具。

- 看一下客户端是不是在项目文件夹里开嘞会话。
- 看一下这个文件夹在不在 `~/.config/vaultcenter/projects.json` 里。
- 改咧关联以后，重启 MCP 会话。旧会话还停在之前嘞修订上。

详细说明见[智能体与 MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao)。

## AI 嘞申请不见咧 {#o-pedido-da-ia-sumiu}

待处理嘞申请 15 分钟后过期。让智能体再申请一回，在对应嘞密钥库里打开 **AI 申请**。聊天里要是没出现审核卡片，用 **本机密钥库 → AI 申请 → 整批查看**。

## 卡片出来咧，可是没有按钮 {#o-cartao-aparece-sem-botoes}

在 0.6.0 和 0.7.0 版里，MCP App 卡片停在“Review in VaultCenter”，没有 **在本机审核**。客户端拦咧卡片嘞脚本，因为这两个版本里，脚本在卡片安全策略（CSP）里嘞哈希过期咧。0.7.1 版修好咧这个毛病：更新 VaultCenter，再重启 AI 客户端。更新之前，这条申请还是有效嘞：在应用里打开 **本机密钥库 → AI 申请**，从那儿批准。

## 项目选择器没出来 {#o-seletor-de-projeto-nao-aparece}

`--choose-project` 模式，是给 Claude Desktop 这种没有固定文件夹嘞客户端用嘞，它通过 Zenity 打开选择器。装上 Zenity，再看一下客户端是不是在你嘞图形会话里跑嘞。

## `doctor` 以代码 2 结束 {#doctor-termina-com-codigo-2}

诊断用三个退出码：

| 代码 | 意思 |
| --- | --- |
| `0` | 全都是最新嘞。 |
| `2` | 缺咧某个名字，或者有程序用旧版本跑咧。重启程序，或者核对关联。 |
| `1` | 查询失败咧，比如 AWS 会话过期咧。 |

## 执行被拒绝咧 {#a-execucao-foi-recusada}

文件夹、关联或者可执行文件一变，授权就失效。核心每回执行都比对可执行文件嘞 SHA-256，所以程序一更新，也得重新批准。审查命令，再授权一回。

不在交互式终端里嘞时候，执行走受限模式：没有输入和输出，限五分钟。

## AWS 会话过期咧 {#a-sessao-aws-expirou}

用 `aws sso login --profile <perfil>` 或者 `aws login --profile <perfil>` 续配置文件嘞登录，再试一回。依赖 `credential_process` 嘞配置文件不支持，中国区域也不支持。见 [AWS Parameter Store](aws.md#perfis)。

## 导入拒绝咧一个值 {#a-importacao-recusou-um-valor}

导入不会替换去处里已经存着嘞不同嘞值。换一个路径，或者先看两个值哪个对，再写新版本。要是网络故障把 AWS 上好几个创建打断咧，重试之前，先查 `list` 和 `audit`。

## 翻译看着不对 {#uma-traducao-parece-errada}

应用和这份文档嘞翻译是用 AI 做嘞，还没有母语者看过。应用嘞对话框里，**English** 按钮显示参照文字。批准甚之前，先核对文件夹、环境、操作和去处。欢迎帮忙改正，见[语言](languages.md#como-contribuir)。
