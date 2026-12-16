# 问题排查

常见个问题、它们是么子意思、该做么子。要是你个情况这里没得，就带着虚构数据在 [GitHub 上开一个 issue](https://github.com/DanielMendesSensei/VaultCenter/issues)。碰到安全漏洞，用[私密渠道](security.md#comunicar-problemas)。

## 密钥环不可用 {#chaveiro-indisponivel}

本地密钥库把加密密钥存得系统密钥环里。在 Linux 上，这要有带 Secret Service 个图形会话，比如 GNOME Keyring。

1. 核对你是不是通过图形会话登录个，不只是 SSH。
2. 解锁密钥环再试。
3. 要是密钥环里个条目不见哒，莫删目录，也莫重装应用：这样恢复不了密钥。把旧文件夹留好，在一份单独个安装里用备份恢复，做法见[本地密钥库指南](local-vault.md#recuperar-em-outro-computador)。

## 应用打不开：glibc 版本 {#o-app-nao-abre-versao-da-glibc}

发布个构建要 glibc 2.39 或者更新。更老个发行版会显示带 `GLIBC_2.39 not found` 个错误。升级发行版，或者[从源码编译](install.md#compilar)。

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

RPM 跟 DEB 包把 CLI 放得 `/usr/lib/vaultcenter/bin`，不在 `PATH` 里。在 `~/.local/bin` 里建一个链接，照[安装](install.md#instalar)里讲个做。

## 智能体看不到 VaultCenter 个工具 {#o-agente-nao-ve-as-ferramentas}

用私有个项目映射个时候，只有进程在一个登记过个文件夹里启动，MCP 服务器才提供工具。在映射外头，它没得工具，这是故意个。

- 核对客户端是不是在项目文件夹里开个会话。
- 核对文件夹在不在 `~/.config/vaultcenter/projects.json` 里。
- 改哒关联之后，重启 MCP 会话。旧会话还用着前一个修订。

详情见[智能体跟 MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao)。

## AI 个请求不见哒 {#o-pedido-da-ia-sumiu}

待处理个请求 15 分钟后过期。让智能体再请求一次，在对应个密钥库里打开 **AI 的请求**。要是聊天里没出现审核卡片，用 **本地密钥库 → AI 的请求 → 一批审核**。

## 卡片显示出来没得按钮 {#o-cartao-aparece-sem-botoes}

在 0.6.0 跟 0.7.0 版里，MCP App 个卡片停在“Review in VaultCenter”，没得 **在这台计算机上审核**。客户端把卡片个脚本拦哒，因为这两个版本里，卡片个安全策略（CSP）里脚本个哈希过期哒。0.7.1 版修好了这个缺陷：更新 VaultCenter，再重启 AI 客户端。更新之前，请求还是有效个：在应用里打开 **本地密钥库 → AI 的请求**，在那里批准。

## 项目选择器不出来 {#o-seletor-de-projeto-nao-aparece}

模式 `--choose-project` 用在没得固定文件夹个客户端上，比如 Claude Desktop，它通过 Zenity 打开选择器。装好 Zenity，再核对客户端是不是在你个图形会话里运行。

## `doctor` 以退出码 2 结束 {#doctor-termina-com-codigo-2}

诊断用三个退出码：

| 退出码 | 意思 |
| --- | --- |
| `0` | 全部是最新个。 |
| `2` | 缺哒某个名称，或者有程序是用旧版本跑个。重启程序，或者核对关联。 |
| `1` | 查询失败哒，比如 AWS 会话过期哒。 |

## 运行被拒绝哒 {#a-execucao-foi-recusada}

文件夹、关联或者可执行文件一变，授权就失效。核心每回运行都比较可执行文件个 SHA-256，所以程序一更新，也要重新批准。审查命令，再授权一回。

不在交互式终端里个时候，运行走受限模式：没得输入，没得输出，限时五分钟。

## AWS 会话过期哒 {#a-sessao-aws-expirou}

用 `aws sso login --profile <perfil>` 或者 `aws login --profile <perfil>` 续配置文件个登录，再试一回。依赖 `credential_process` 个配置文件不支持，中国区域也不支持。见 [AWS Parameter Store](aws.md#perfis)。

## 导入拒绝了一个值 {#a-importacao-recusou-um-valor}

导入不会替换目标里已经存着个不同个值。选另一个路径，或者先核对两个值哪个是对个，再写新版本。要是网络故障把 AWS 上好几个新建中断哒，重做之前，核对 `list` 跟 `audit`。

## 有个翻译看起来不对 {#uma-traducao-parece-errada}

应用跟这份文档个翻译是用 AI 做个，还没得母语者看过。在应用个对话框里，按钮 **English** 显示参考文字。批准任何东西之前，核对文件夹、环境、动作跟目标。欢迎提出修改；见[语言](languages.md#como-contribuir)。
