---
title: 智能体跟 MCP
---

# 通过 MCP 给智能体用个 VaultCenter

服务器讲个是 [基于 stdio 个 MCP](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports)。你在客户端个配置里固定好空间、项目、环境，要个话再固定唯一一个任务。AI 可以请求改关联，批准在应用里做。莫通过聊天发凭据。

[轮换](rotation.md)跟 [STS 会话](temporary-sessions.md)要在 MCP 外头做本地批准。智能体不能设置计划、签发 AWS 会话，也拿不到管理员密钥。事先授权过个任务，下次运行用个是当前个版本。允许这种访问之前，先审查程序跟它个依赖。

## 用一份配置管多个本地项目 {#usar-varios-projetos-locais-com-uma-configuracao}

要是客户端是在项目文件夹里启动 MCP 进程个，就用 `vaultcenter mcp --project-map /caminho/absoluto/projetos.json` 注册一个服务器。这种模式只用本地密钥库，环境是 `dev`，不执行命令。服务器会拒绝 `-w`、`-p`、别个环境，还有 `--` 后头个任务。

把映射文件存得仓库外头个私有文件夹里。在 Unix 上，文件必须属于你个用户，权限是 `0600`，而且是不带链接个普通文件。用规范个绝对路径，比如 `pwd -P` 给个，每个文件夹一个独一个标识。只放你要授权个根目录。文件上限是 1 MiB。

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

在有 `mcpServers` 段个客户端里，配置是这样个。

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

进程启动个时候选最具体个那个根目录。在例子里，`editor/api/src` 用 `editor-api`，`editor/docs` 用 `editor`，`editor-old` 在映射外头。对不上个话，MCP 连上来是工具列表为空，也不打开目录。仓库里哪个文件都选不了范围。智能体不能通过参数改它。要是别个文件夹里有同样标识个登记，连接会中断。

默认情况下，每一条把它个子文件夹也包括进去。对于把互相独立个项目归在一起个文件夹，用 `"exact": true`。在例子里，`site` 被授权，`site/cliente` 没得工具，就算映射里有更宽个根目录也一样。更深一层、明确写出来个条目还是有效。要是删哒一个文件夹，别个路由还照样可用。把旧条目删掉，免得这个路径又被用上。

第一次登记之前，队列个四种请求、查回执跟本地审核都能用。在应用里核对项目个创建、文件夹跟第一个关联。批准个时候，应用把项目跟关联一起写进去。拒绝或者让它过期，文件夹就保持没登记。批准之后，原来个会话还能查回执。重新连接，才能用新个关联工作。

范围跟到进程启动时个文件夹走。换项目或者改映射个时候，结束进程再重新连。要是客户端总是在一个固定文件夹里启动，或者在不同项目之间复用同一个进程，就用本地选择器，或者给每个项目配一个明确个服务器。

### 在 Linux 上每次请求选项目 {#escolher-o-projeto-a-cada-pedido-no-linux}

在没得可靠工作文件夹个客户端里，比如 Claude Desktop，用下面这些参数代替前面个。

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

选择器不管当前文件夹。每次生成、登记密钥、导入或者关联个请求，VaultCenter 都通过 `/usr/bin/zenity` 打开一个本地项目列表。核对项目跟文件夹。选好目标，只是把请求放进队列。批准还是要在应用里做。取消、让窗口开着 45 秒，或者在没得图形界面个时候尝试，请求都会中断。

客户端拿到标识、状态跟期限。批准之后，卡片还会显示计数。映射跟关联不放进响应里。查询只认同一个连接签发个最近 50 个标识。重新连接就结束这个查询。这种模式下没得全局诊断、单独个访问请求，也不执行任务。

## MCP App 跟批量审核 {#widget-e-revisao-em-lote}

从 0.5.0 版起，VaultCenter 在本地服务器里带一个 [MCP App](https://modelcontextprotocol.io/extensions/apps/overview)：一张出现在对话里个审核卡片。早先个版本里它叫 widget。资源 `ui://vaultcenter/review.html` 用 MCP Apps 协议，也接受 OpenAI 个 widget 桥接，所以同一张卡片 Claude 跟 Codex 都能用。它不要 HTTP 服务器、隧道或者云账户。显示不显示要看客户端跟版本：在终端里，请求显示成文字。本地个 `stdio` 配置必须在有密钥库个那台电脑上。它不会把远程聊天连到你个电脑。

卡片用应用个颜色、字体跟图标，并且跟到客户端个浅色或者深色主题走。它显示请求个状态、期限跟已批准个计数，从来不显示变量名、路径或者值。

![MCP App 卡片：一个虚构个待处理请求，还有按钮“在这台计算机上审核”](../assets/images/review-widget.png)

1. 请求按项目导入，或者关联一个已有个引用。请求 15 分钟后过期。让 AI 指向 VaultCenter，叫它莫打开文件，也莫显示文件内容。
2. 在卡片里点 **在这台计算机上审核**。要是客户端只显示文字，就叫它用请求个标识调用 `vaultcenter_review`，或者打开 **本地密钥库 → AI 的请求 → 批量审核**。在原生窗口里解锁密钥库。核对高亮个项目，还有一起包含进来个其他请求。
3. 审核最多合并 20 个不同个本地 `dev` 项目。对每个导入，应用先试根目录个 `.env`，没得个话再找唯一一个以 `.env` 结尾个文件。要是拿不准，就在应用里自己选文件。用 **选建议项**，再核对名称。带明确引用个关联，要你自己勾项目或者变量个框。要选别个引用，或者在密钥库里找相同个密钥，就用单个审核。
4. 点 **审核**，核对被排除在外个项目、文件跟目标。勾上确认，输本地密码，选 **批量批准**。核对系统对话框。操作在第一个写入失败个地方停下，已经批准个保留。没选中个请求留得队列里，直到处理或者过期。
5. 刷新卡片，查那个请求。工具 `vaultcenter_review_status` 只返回标识、状态、期限跟已批准个计数。固定项目个全局查询 `vaultcenter_request_status` 也可能返回已批准个名称跟引用。这些工具都不提供值，也不授权命令。

![应用里个审核界面：三个虚构项目里选中哒一个](../assets/images/review-batch.png)

### 在本地客户端里安装 {#instalar-nos-clientes-locais}

- **Codex 跟 Claude Code** 可以用上头讲个按文件夹映射。更新二进制文件之后，重启 MCP 进程。要自动打开，就把同一个版本个 `vaultcenter` 跟 `vaultcenter-desktop` 装得同一个可信文件夹里。
- **Claude Desktop** 用 `mcpServers` 配置跟上头个 Linux 选择器来显示卡片。在 Linux 上，文件是 `~/.config/Claude/claude_desktop_config.json`。里头可能有别个服务器个机密，所以你自己编辑，莫把内容贴进对话。要是客户端重启哒连接，就直接在 VaultCenter 里跟踪以前个请求。
- **ChatGPT Desktop 跟 Codex**，只要支持[本地插件](https://developers.openai.com/plugins/deploy/desktop-only)，就用发布页上个 `vaultcenter-widget` 包，它把 MCP App 当插件带上。它每次请求都通过 Zenity 问你要哪个项目。先在 `~/.config/vaultcenter/projects.json` 里建好映射，权限 `0600`，再用 `SHA256SUMS` 核对安装包。

```sh
tar -xzf vaultcenter-widget-0.7.2-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.2"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

重新打开客户端，核对插件是不是启用哒。要是已经有按文件夹个服务器，每个请求只选其中一个来发。这个包里是二进制文件跟插件个公开配置。私有映射莫放得里头。每出一个版本就装一回新包。要从源码生成这个包，照[编译指南](install.md#compilar)编译两个可执行文件，再在仓库外头用一个新文件夹运行 `bash scripts/package-widget.sh`。

## 连接一个本地项目 {#conectar-um-projeto-local}

在应用里登记项目跟环境，或者在项目文件夹里运行 `vaultcenter -p editor -e dev init`。给 MCP 客户端配上已安装二进制文件个绝对路径。例子用个是默认个本地密钥库，不能访问任何任务。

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

用跟应用一样个用户跟数据目录。要用已经登记过个 AWS 空间，就在 `"-p"` 前头加上 `"-w", "equipe"`。每个项目、每个环境各建一份配置。

## 批准一个请求 {#aprovar-um-pedido}

比如，叫 AI 通过 VaultCenter 生成 `JWT_SECRET`，等你批准。要是凭据是别个服务签发个，就叫它按名称请求登记这个变量。

1. AI 拿到一个标识、请求个状态跟一个以 Unix 秒计个期限。应用关着个时候，请求也能发过来。
2. 在应用里打开对应个空间，进 **AI 的请求**，核对动作、项目、文件夹、环境跟关联。要拒绝，就点 **拒绝**。
3. 要保存外部凭据，在应用个受保护字段里输值。要导入，选项目里个一个文件，再在预览里选变量。要关联，选一个已有个密钥，或者核对建议个引用。
4. 审查目标，用你个密码跟系统对话框确认批准。AI 可以用标识查回执。只有在固定项目会话里查一个已批准个请求，才会带上已授权关联个名称跟路径。

| 工具 | 示例输入 | 批准之后个效果 |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | 在 VaultCenter 里生成 32 个随机字节，存成 64 个十六进制字符，并关联变量。 |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | 保存并关联你在应用里填个值。 |
| `vaultcenter_import` | `{}` | 导入并关联你在应用里做个选择。智能体不提供文件路径，也拿不到预览。 |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | 关联同一个空间里个一个密钥。AI 可以建议一个已知个引用，比如 `{"name":"API_KEY","reference":"/local/shared/api"}`。 |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | 在同一个空间、项目跟环境里查这个请求。不批准，也不给请求续期。 |

要生成、保存或者关联密钥，选一个环境里还没得人用个变量名。导入会保留已有个关联，允许复用值一样个引用。在本地密钥库里，预览最多比较 60 个密钥来建议重复项。在 AWS 空间里，预览不会遍历密钥库去找一样个值。

下面个界面里，第一个变量复用一个已有个密钥，第二个新建一个密钥，第三个没得导入。批准之后，MCP 客户端只收到选中个那两个关联。

![应用里个导入预览：一个虚构项目，值都隐藏着](../assets/images/pedidos-da-ia.png)

请求可以是待处理（`pending`）、执行中（`processing`）、已批准（`approved`）、已拒绝（`rejected`）、已过期（`expired`）、已过时（`stale`）或者失败（`failed`）。待处理个请求 15 分钟后过期。每个空间最多同时有 50 个未结请求。回执在创建之后最长保留 24 小时。要是失败哒，重做之前先核对密钥库。

改关联会撤销那个环境里命令个授权。重启 MCP 服务器，才能用新个修订。以前个会话还能用标识查回执。请求不允许读取值、批准、列出密钥、选文件，也不允许写通过协议收到个值。

## 用虚构数据测试 {#testar-com-dados-ficticios}

装好 [CLI](cli.md)，运行一次 `vaultcenter demo`，再在 MCP 客户端里注册一个本地服务器。下面个例子用个是有 `mcpServers` 段个客户端个格式。用可信安装里二进制文件个绝对路径。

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

叫智能体调用 `vaultcenter_status`。演示一开始有一个变量。在一个新个演示配置里运行 `vaultcenter -w demo save /demo/shared/openai --expected-version 1`，就能模拟一次换密钥。下一回诊断会认出过期个引用。`vaultcenter_run` 会更新合成个版本。批准队列个那五个工具，只在本地或者 AWS 空间里才出现。

## 其他工具 {#outras-ferramentas}

| 工具 | 输入 | 效果 |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | 返回 `ok`、数量，还有缺失或者过期个变量名。 |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | 在本地活动里登记一个按名称个请求。不授予访问，也不发消息。 |
| `vaultcenter_run` | `{}` | 只有配置里有固定任务个时候才出现。返回成功或者失败，不带进程输出。 |

请求里用 `MODEL_KEY` 这样个标识符。旧工具 `vaultcenter_request_access` 只在活动里建一条记录。要请求一个要在应用里批准个改动，就用队列个那些工具。

## 绑定一个任务 {#vincular-uma-tarefa}

选一个运行时间有限、不要交互输入个程序。核对仓库、可执行文件、脚本跟依赖。命令通过环境拿到值，继承它们个子进程也一样。它还是能按操作系统个权限访问文件跟网络。

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

然后，在服务器个配置里用同样个参数。

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

每次运行，核心都核对项目个修订、文件夹个标识、可执行文件跟它个 SHA-256、参数、变量跟期限。批准默认有效 60 分钟。用 `approve --ttl-minutes 15 -- ...` 设一个 1 到 1440 之间个时长。锁窗口不会取消生效中个授权。服务器在启动个时候固定修订。要是关联变哒，重启 MCP，再审查权限。

进程启动时是干净个环境，只有授权过个变量，在 Unix 上还有一个固定个 `PATH`。智能体模式拒绝控制变量，丢掉进程个三个流，把运行限制在五分钟内。智能体只拿到结果。这个操作记得本地目录里。

要阻止新个运行，运行 `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check`。撤销不会结束已经拿到变量个进程。改关联也会让以前个批准失效。

## 信任边界 {#fronteira-de-confianca}

- 把服务器配得所有者控制个位置，莫放在第三方仓库里。每个环境一个进程，用最小访问权限个 AWS 身份。
- 要是智能体还能不受限制地访问终端、AWS 配置文件或者用户个文件，它就可以在协议个限制之外行动。只要风险在这里，就把智能体跟持有凭据个用户隔开。
- `vaultcenter_run` 只用于可信个任务。服务器一次处理一个请求，等任务结束或者到五分钟上限。
- 通信用每行一条 JSON-RPC 消息，收到个每条消息上限是 64 KiB。客户端先发 `initialize` 跟 `notifications/initialized`。服务器不打开网络端口。
