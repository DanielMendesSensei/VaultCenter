# 故障排查

常见个问题、伊拉个意思搭应该哪能办。要是侬碰着个情况勿勒搿里，用虚构数据勒 [GitHub 上提一个 issue](https://github.com/DanielMendesSensei/VaultCenter/issues)。安全漏洞，用 [私有渠道](security.md#comunicar-problemas)。

## 密钥环勿可用 {#chaveiro-indisponivel}

本机密钥库拿加密密钥存勒系统密钥环里。勒 Linux 浪，要有带 Secret Service 个图形会话，比如 GNOME Keyring。

1. 确认侬是通过图形会话登录个，勿只是用 SSH。
2. 解锁密钥环，再试一趟。
3. 要是密钥环里个条目勿见哉，勿要删目录，也勿要重装应用：搿样恢复勿了密钥。保留旧个文件夹，勒另外一个安装里恢复备份，做法见 [本机密钥库指南](local-vault.md#recuperar-em-outro-computador)。

## 应用打勿开：glibc 版本 {#o-app-nao-abre-versao-da-glibc}

发布个构建要求 glibc 2.39 或者更新。更老个发行版会显示带 `GLIBC_2.39 not found` 个错误。升级发行版，或者 [从源码编译](install.md#compilar)。

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

RPM 搭 DEB 包拿 CLI 放勒 `/usr/lib/vaultcenter/bin`，勿勒 `PATH` 里。勒 `~/.local/bin` 里建一个链接，做法见 [安装](install.md#instalar)。

## 智能体看勿到 VaultCenter 个工具 {#o-agente-nao-ve-as-ferramentas}

用私有个项目映射个辰光，MCP 服务器只有勒进程从一个登记过个文件夹里启动个辰光，才提供工具。勿勒映射里个，伊故意呒没工具。

- 核对客户端是勿是勒项目文件夹里打开个会话。
- 核对文件夹勒勿勒 `~/.config/vaultcenter/projects.json` 里。
- 改仔关联之后，重启 MCP 会话。旧会话仍旧用之前个版本。

详细内容见 [智能体搭 MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao)。

## AI 个请求勿见哉 {#o-pedido-da-ia-sumiu}

待处理个请求 15 分钟后过期。让智能体再请求一趟，然后勒对应个密钥库里打开 **AI 个请求**。要是审核卡片勿出现勒聊天里，用 **本机密钥库 → AI 个请求 → 整批审核**。

## 卡片显示出来呒没按钮 {#o-cartao-aparece-sem-botoes}

勒 0.6.0 搭 0.7.0 版里，MCP App 个卡片停勒 "Review in VaultCenter"，呒没 **勒搿台电脑浪审核**。客户端拦牢仔卡片个脚本，因为伊勒卡片个内容安全策略（CSP）里个哈希，勒搿两个版本里过期哉。0.7.1 版修复哉搿个缺陷：更新 VaultCenter，再重启 AI 客户端。更新之前，请求仍旧有效：勒应用里打开 **本机密钥库 → AI 个请求**，勒搿搭批准。

## 项目选择器勿出来 {#o-seletor-de-projeto-nao-aparece}

模式 `--choose-project` 用勒呒没固定文件夹个客户端（比如 Claude Desktop），通过 Zenity 打开选择器。装 Zenity，并且确认客户端勒侬个图形会话里运行。

## `doctor` 以代码 2 结束 {#doctor-termina-com-codigo-2}

诊断用三个退出码：

| 代码 | 意思 |
| --- | --- |
| `0` | 一切正常。 |
| `2` | 缺脱一些名字，或者有程序用个是旧版本运行个。重启程序，或者核对关联。 |
| `1` | 查询失败，比如 AWS 会话过期。 |

## 执行被拒绝 {#a-execucao-foi-recusada}

文件夹、关联或者可执行文件一变，授权就失效。核心每趟执行侪会比较可执行文件个 SHA-256，所以程序更新也要重新批准。检查命令，再重新授权。

勿勒交互终端里个辰光，执行用受限模式：呒没输入，呒没输出，限制五分钟。

## AWS 会话过期哉 {#a-sessao-aws-expirou}

用 `aws sso login --profile <perfil>` 或者 `aws login --profile <perfil>` 续配置文件个登录，再试一趟。依赖 `credential_process` 个配置文件勿支持，中国区域也勿支持。见 [AWS Parameter Store](aws.md#perfis)。

## 导入拒绝仔一个值 {#a-importacao-recusou-um-valor}

导入勿会替换目标里已经存勒个勿一样个值。选另外一个路径，或者勒写入新版本之前，先核对两个里头阿里个是对个。要是网络故障打断仔 AWS 里个好几次创建，重试之前先查 `list` 搭 `audit`。

## 翻译看上去勿对 {#uma-traducao-parece-errada}

应用搭搿份文档个翻译是用 AI 做个，还朆经过母语者审校。勒应用个对话框里，按钮 **English** 会显示参考文本。批准任何东西之前，先核对文件夹、环境、操作搭目标。欢迎提出修正；见 [语言](languages.md#como-contribuir)。
