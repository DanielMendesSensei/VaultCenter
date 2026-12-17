---
title: 智能体与 MCP
---

# 给智能体用嘞 VaultCenter（走 MCP）

这个服务器说嘞是 [stdio 上嘞 MCP](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports)。你在客户端嘞配置里固定空间、项目、环境，必要嘞话再固定一个任务。AI 可以申请改关联，批准在应用里做。千万别在聊天里发凭据。

[轮换](rotation.md)和 [STS 会话](temporary-sessions.md)要在 MCP 之外本地批准。智能体不能设计划，不能签发 AWS 会话，也拿不到管理密钥。事先授权过嘞任务，下回执行用嘞是当时有效嘞版本。允许这种访问之前，先审查程序和它嘞依赖。

## 一份配置，用于多个本地项目 {#usar-varios-projetos-locais-com-uma-configuracao}

客户端要是在项目文件夹里启动 MCP 进程，就用 `vaultcenter mcp --project-map /caminho/absoluto/projetos.json` 登记一个服务器。这个模式只用本机密钥库，环境是 `dev`，不执行命令。服务器拒绝 `-w`、`-p`、别嘞环境和 `--` 后头嘞任务。

映射文件放在仓库外头嘞私有文件夹里。在 Unix 上，这个文件得归你嘞用户所有，权限是 `0600`，是没有链接嘞普通文件。用规范嘞绝对路径，就是 `pwd -P` 给出嘞那种，每个文件夹一个独一无二嘞标识。只写你想授权嘞根目录。文件上限是 1 MiB。

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

在有 `mcpServers` 段嘞客户端里，配置是这样嘞。

```json
{
  "mcpServers": {
    "vaultcenter": {
      "command": "/opt/tools/vaultcenter",
      "args": ["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json"]
    }
  }
}
```

进程启动嘞时候选最具体嘞那个根。按例子，`editor/api/src` 用 `editor-api`，`editor/docs` 用 `editor`，`editor-old` 在映射以外。没对上嘞话，MCP 连上来嘞时候工具列表是空嘞，不会打开数据库。仓库里没有哪个文件能选范围。智能体也不能通过参数改它。同一个标识在另一个文件夹里又登记咧，连接就中断。

默认每一项都包括它嘞子文件夹。给那些装着互相独立嘞项目嘞文件夹用 `"exact": true`。按例子，`site` 被授权，`site/cliente` 没有工具，就算映射里有更宽嘞根也一样。更深一层嘞显式条目还是有效。删掉一个文件夹，别嘞路由还能用。把旧条目也删咧，免得这个路径又被用上。

第一回登记之前，队列嘞四种申请、查回执和本地审核都能用。在应用里核对项目嘞创建、文件夹和第一个关联。批准嘞时候，应用把项目和关联一起写进去。驳回或者让它过期，文件夹就还是没登记。批准以后，原来嘞会话还能查回执。要用新关联干活，重新连接。

范围跟着进程启动时嘞文件夹走。换项目或者改咧映射，就结束进程重新连。要是客户端总在一个固定文件夹里启动，或者在不同项目之间复用同一个进程，就用本地选择器，或者给每个项目配一个明确嘞服务器。

### 在 Linux 上每回申请都选项目 {#escolher-o-projeto-a-cada-pedido-no-linux}

在没有可靠工作文件夹嘞客户端里，比如 Claude Desktop，用下面这些参数，换掉前头那些。

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

选择器不管当前文件夹。每回申请生成、登记密钥、导入或者关联，VaultCenter 都通过 `/usr/bin/zenity` 打开一个本地项目列表。核对项目和文件夹。选好去处只是把申请放进队列，批准还是在应用里做。取消、让窗口开着超过 45 秒，或者在没有图形界面嘞环境里试，申请都会中止。

客户端拿到标识、状态和期限。批准以后，卡片还会显示计数。映射和关联不在回复里。查询只认同一个连接发出嘞最近 50 个标识。重新连接就结束这个查询。这个模式里没有总体诊断，没有单独申请访问，也不执行任务。

## MCP App 与整批审核 {#widget-e-revisao-em-lote}

从 0.5.0 版开始，VaultCenter 在本地服务器里带一个 [MCP App](https://modelcontextprotocol.io/extensions/apps/overview)：一张出现在对话里头嘞审核卡片。旧版本里它叫 widget。资源 `ui://vaultcenter/review.html` 用嘞是 MCP Apps 协议，也接受 OpenAI 嘞 widget 桥，所以同一张卡片 Claude 和 Codex 都能用。它不需要 HTTP 服务器、隧道或者云账号。能不能显示，看客户端和版本：在终端里，申请会以文字出现。本地嘞 `stdio` 配置得放在有密钥库嘞那台电脑上。它不会把远程聊天连到你嘞电脑。

卡片用应用嘞颜色、字体和图标，跟着客户端嘞浅色或深色主题走。它显示申请嘞状态、期限和批准嘞计数，绝不显示变量名、路径或者值。

![MCP App 卡片，显示一条虚构嘞待处理申请，还有“在本机审核”按钮](../assets/images/review-widget.png)

1. 申请按项目导入，或者关联一个现成嘞引用。申请 15 分钟后过期。让 AI 指向 VaultCenter，并让它不要打开文件，也不要显示文件内容。
2. 在卡片上点 **在本机审核**。客户端要是只显示文字，就让它用申请标识去调 `vaultcenter_review`，或者打开 **本机密钥库 → AI 申请 → 整批审核**。在原生窗口里解锁密钥库。核对高亮嘞项目和同批嘞其他申请。
3. 审核最多收 `dev` 里 20 个不同嘞本地项目。每个导入，应用先试根目录嘞 `.env`，没有嘞话，再找唯一一个以 `.env` 结尾嘞文件。拿不准嘞话，在应用里选文件。用 **选建议项**，再核对名称。带显式引用嘞关联，得由你勾上项目或者变量嘞复选框。要选另一个引用，或者在密钥库里找相同嘞密钥，用单个审核。
4. 点 **审核**，核对哪些项目会被落下、哪些文件和去处。勾上确认，输入本机密码，选 **整批批准**。看系统对话框。操作在第一次写入失败嘞时候停下，已经批准嘞保留。没选上嘞申请留在队列里，直到被处理或者过期。
5. 刷新卡片，查那一条申请。工具 `vaultcenter_review_status` 只返回标识、状态、期限和批准嘞计数。固定项目嘞总体查询 `vaultcenter_request_status` 还可能返回批准过嘞名称和引用。这些工具都不提供值，也不授权命令。

![应用里嘞审核界面，三个虚构项目里选中咧一个](../assets/images/review-batch.png)

### 装到本地客户端 {#instalar-nos-clientes-locais}

- **Codex 和 Claude Code** 可以用上头说嘞按文件夹嘞映射。更新二进制程序以后，重启 MCP 进程。要自动打开嘞话，把同一个版本嘞 `vaultcenter` 和 `vaultcenter-desktop` 装在同一个可信文件夹里。
- **Claude Desktop** 用 `mcpServers` 配置和上头嘞 Linux 选择器来显示卡片。在 Linux 上，文件是 `~/.config/Claude/claude_desktop_config.json`。它可能存着别嘞服务器嘞机密，所以你自己编辑，不要把内容粘到对话里。客户端要是重启咧连接，就直接在 VaultCenter 里看之前嘞申请。
- 支持[本地插件](https://developers.openai.com/plugins/deploy/desktop-only)嘞 **ChatGPT Desktop 和 Codex**，用发布页上嘞 `vaultcenter-widget` 包，它把 MCP App 当插件带上。每回申请它都通过 Zenity 问项目。先在 `~/.config/vaultcenter/projects.json` 里建好映射，权限设成 `0600`，再用 `SHA256SUMS` 核对这个包。

```sh
tar -xzf vaultcenter-widget-0.7.1-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.1"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

重新打开客户端，看插件有没有启用。要是已经有按文件夹嘞服务器，每条申请只挑其中一个来发。这个包里有二进制程序和插件嘞公开配置。私有映射不要放进去。每个版本都装新包。要从源码生成这个包，按[编译指南](install.md#compilar)编译两个可执行文件，再在仓库外头用一个新文件夹跑 `bash scripts/package-widget.sh`。

## 连接一个本地项目 {#conectar-um-projeto-local}

在应用里登记项目和环境，或者在项目文件夹里运行 `vaultcenter -p editor -e dev init`。用已装二进制程序嘞绝对路径配置 MCP 客户端。这个例子用默认嘞本机密钥库，不带任务访问。

```json
{
  "mcpServers": {
    "vaultcenter-editor": {
      "command": "/opt/tools/vaultcenter",
      "args": ["-p", "editor", "-e", "dev", "mcp"]
    }
  }
}
```

用跟应用同一个用户和同一个数据目录。已经登记过嘞 AWS 空间，在 `"-p"` 前头加上 `"-w", "equipe"`。每个项目和环境配一份。

## 批准一条申请 {#aprovar-um-pedido}

比如，让 AI 通过 VaultCenter 生成 `JWT_SECRET`，然后等你批准。别嘞服务签发嘞凭据，让它按名字申请登记这个变量。

1. AI 拿到一个标识、申请嘞状态和一个以 Unix 秒数表示嘞期限。应用关着，申请也能送到。
2. 在应用里打开对应嘞空间，进 **AI 申请**，核对操作、项目、文件夹、环境和关联。要驳回，点 **驳回**。
3. 保存外部凭据嘞时候，把值输进应用里受保护嘞输入框。导入嘞时候，在项目里选一个文件，在预览里勾上变量。关联嘞时候，选一把现成嘞密钥，或者核对建议嘞引用。
4. 检查去处，用密码和系统对话框确认批准。AI 可以用标识查回执。只有在固定项目会话里查已批准嘞申请，才会带上授权关联嘞名称和路径。

| 工具 | 示例输入 | 批准后嘞效果 |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | 在 VaultCenter 里生成 32 个随机字节，存成 64 个十六进制字符，并关联这个变量。 |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | 保存并关联你在应用里填嘞值。 |
| `vaultcenter_import` | `{}` | 导入并关联你在应用里选嘞内容。智能体不提供文件路径，也拿不到预览。 |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | 关联同一个空间里嘞一把密钥。AI 可以建议一个已知嘞引用，比如 `{"name":"API_KEY","reference":"/local/shared/api"}`。 |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | 在同一个空间、项目和环境里查这条申请。不批准，也不续期。 |

生成、保存或者关联密钥嘞时候，选一个在这个环境里还没用嘞变量名。导入会保留现有嘞关联，也允许复用值相同嘞引用。在本机密钥库里，预览最多比较 60 把密钥，来建议重复项。在 AWS 空间里，预览不会去遍历密钥库找相同嘞值。

下面这个界面里，第一个变量复用一把现成嘞密钥，第二个新建一把密钥，第三个不导入。批准以后，MCP 客户端只收到选中嘞那两个关联。

![应用里嘞导入预览，一个虚构项目，值都是隐藏嘞](../assets/images/pedidos-da-ia.png)

申请嘞状态可能是待处理（`pending`）、处理中（`processing`）、已批准（`approved`）、已驳回（`rejected`）、已过期（`expired`）、已过时（`stale`）或者失败（`failed`）。待处理嘞申请 15 分钟后过期。每个空间最多同时有 50 条未结嘞申请。回执在创建后最多保留 24 小时。失败咧嘞话，重试之前先查密钥库。

改关联会撤销那个环境里命令嘞授权。重启 MCP 服务器，才能用新嘞修订。原来嘞会话还能用标识查回执。这些申请不能读值、批准、列密钥、选文件，也不能写协议里收到嘞值。

## 用虚构数据测试 {#testar-com-dados-ficticios}

装上[命令行工具](cli.md)，执行一回 `vaultcenter demo`，再在 MCP 客户端里登记一个本地服务器。下面嘞例子用嘞是有 `mcpServers` 段嘞客户端嘞格式。用你信得过嘞二进制程序安装位置嘞绝对路径。

```json
{
  "mcpServers": {
    "vaultcenter-demo": {
      "command": "/opt/tools/vaultcenter",
      "args": ["-w", "demo", "-p", "transcritor", "-e", "dev", "mcp", "--", "simular"]
    }
  }
}
```

让智能体调用 `vaultcenter_status`。演示一开始有一个变量。要模拟换值，在一个新嘞演示配置里运行 `vaultcenter -w demo save /demo/shared/openai --expected-version 1`。下一回诊断就能认出过期嘞引用。`vaultcenter_run` 更新合成嘞版本。审批队列嘞五个工具，只在本机空间或者 AWS 空间里才出现。

## 其他工具 {#outras-ferramentas}

| 工具 | 输入 | 效果 |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | 返回 `ok`、数量，还有缺失或者过期嘞变量名。 |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | 在本地活动里登记一条指名嘞申请。不授予访问，也不发消息。 |
| `vaultcenter_run` | `{}` | 只在配置里有固定任务嘞时候才出现。返回成功或者失败，不带进程嘞输出。 |

申请里用 `MODEL_KEY` 这样嘞标识符。旧嘞工具 `vaultcenter_request_access` 只在活动里建一条记录。要提出需要在应用里批准嘞改动，用队列嘞工具。

## 关联一个任务 {#vincular-uma-tarefa}

选一个时间有限、不需要交互输入嘞程序。核对仓库、可执行文件、脚本和依赖。命令通过环境变量拿到值，继承这些值嘞子进程也一样。它还是可以按操作系统嘞权限访问文件和网络。

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

然后，在服务器嘞配置里用同样嘞参数。

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

每回执行，核心都会核对项目嘞修订、文件夹嘞身份、可执行文件和它嘞 SHA-256、参数、变量和期限。批准默认有效 60 分钟。用 `approve --ttl-minutes 15 -- ...` 设 1 到 1440 之间嘞时长。窗口锁住不会取消有效嘞授权。服务器在启动嘞时候固定修订。关联要是变咧，重启 MCP，再审核权限。

进程在干净嘞环境里启动，只带已授权嘞变量，在 Unix 上还有固定嘞 `PATH`。智能体模式拒绝控制变量，丢掉进程嘞三个流，把执行限制在五分钟里头。智能体只拿到结果。操作记在本地数据库里。

要拦住新嘞执行，运行 `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check`。撤销不会结束已经拿到变量嘞进程。改关联也会让之前嘞批准失效。

## 信任边界 {#fronteira-de-confianca}

- 把服务器配在归主人控制嘞位置，别放在第三方仓库里。每个环境一个进程，AWS 身份用最小权限。
- 智能体要是同时能不受限制地访问终端、AWS 配置文件或者用户嘞文件，它就能绕开协议嘞限制行事。只要风险在这儿，就把智能体跟保管凭据嘞用户隔开。
- `vaultcenter_run` 只配合你信得过嘞任务用。服务器一回处理一个请求，等任务结束或者到五分钟上限。
- 通信用一行一条 JSON-RPC 消息，收到嘞每条消息上限 64 KiB。客户端先发 `initialize` 和 `notifications/initialized`。服务器不开网络端口。
