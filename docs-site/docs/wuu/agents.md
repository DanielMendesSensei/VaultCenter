---
title: 智能体搭 MCP
---

# 通过 MCP 给智能体用个 VaultCenter

服务器用 [stdio 上个 MCP](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports) 通信。侬勒客户端个配置里固定空间、项目、环境，需要个话还有一个唯一个任务。AI 好以请求修改关联，但是批准要勒应用里做。千万勿要通过聊天发送凭据。

[轮换](rotation.md) 搭 [STS 会话](temporary-sessions.md) 要勒 MCP 外头做本机批准。智能体勿能配置计划、签发 AWS 会话，也拿勿到管理密钥。事先授权过个任务，下趟运行个辰光用当前版本。允许搿种访问之前，先检查程序搭伊个依赖。

## 用一份配置支持多个本机项目 {#usar-varios-projetos-locais-com-uma-configuracao}

要是客户端勒项目文件夹里启动 MCP 进程，就用 `vaultcenter mcp --project-map /caminho/absoluto/projetos.json` 注册一个服务器。搿种模式只用本机密钥库，环境固定是 `dev`，勿执行命令。服务器会拒绝 `-w`、`-p`、别个环境，搭 `--` 后头个任务。

拿映射文件放勒仓库外头个私有文件夹里。勒 Unix 浪，文件要属于侬个用户，权限是 `0600`，而且是勿带链接个普通文件。用规范个绝对路径，比如 `pwd -P` 个输出，每个文件夹用一个唯一个标识符。只列侬想授权个根目录。文件大小上限是 1 MiB。

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

勒有 `mcpServers` 段个客户端里，配置是搿能个。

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

进程启动个辰光选最具体个根目录。勒例子里，`editor/api/src` 用 `editor-api`，`editor/docs` 用 `editor`，`editor-old` 勿勒映射里。要是呒没匹配，MCP 连上去之后工具列表是空个，也勿会打开目录。仓库里个任何文件勿能决定范围。智能体也勿好通过参数修改范围。要是勒别个文件夹里有同样身份个登记，连接会被中断。

默认情况下，每一条记录包括伊个子文件夹。对于里头放着互相独立个项目个文件夹，用 `"exact": true`。勒例子里，`site` 被授权，`site/cliente` 呒没工具，即使映射里有范围更大个根目录也一样。更深一层个显式条目仍旧有效。要是某个文件夹被删脱，别个路由仍旧可用。旧个条目要删脱，免得搿个路径又被用起来。

第一趟登记之前，队列里个四种请求、回执查询搭本机审核是可以用个。勒应用里核对项目个创建、文件夹搭第一个关联。批准个辰光，应用会拿项目搭关联一道写入。拒绝或者让伊过期，文件夹就保持勿登记。批准之后，原来个会话仍旧好查询回执。要用新个关联工作，需要重新连接。

范围跟牢进程启动个辰光所勒个文件夹。切换项目或者改仔映射之后，要结束进程再重新连接。要是客户端永远勒一个固定个文件夹里启动，或者勒多个项目之间复用同一个进程，就用本机选择器，或者为每个项目配置一个明确个服务器。

### 勒 Linux 浪每趟请求选项目 {#escolher-o-projeto-a-cada-pedido-no-linux}

勒没有可靠工作文件夹个客户端里（比如 Claude Desktop），用下面个参数代替前头个。

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

选择器勿看当前文件夹。每趟生成、登记密钥、导入或者关联个请求，VaultCenter 侪会通过 `/usr/bin/zenity` 打开一个本机项目列表。核对项目搭文件夹。选好目标只是拿请求放进队列，批准还是勒应用里做。取消、窗口开仔 45 秒勿处理，或者勒呒没图形界面个环境里尝试，请求侪会中断。

客户端收到标识符、状态搭期限。批准之后，卡片还会显示计数。映射搭关联勿勒回复里。查询只接受搿个连接最近签发个 50 个标识符。重新连接会结束搿个查询。搿种模式里呒没通用诊断、单独个访问请求，也勿执行任务。

## MCP App 搭批量审核 {#widget-e-revisao-em-lote}

从 0.5.0 版开始，VaultCenter 勒本机服务器里带仔一个 [MCP App](https://modelcontextprotocol.io/extensions/apps/overview)：一张出现勒对话里个审核卡片。早先个版本里伊叫 widget。资源 `ui://vaultcenter/review.html` 用 MCP Apps 协议，也接受 OpenAI 个 widget 桥接，所以同一张卡片 Claude 搭 Codex 侪好以用。伊勿需要 HTTP 服务器、隧道或者云账号。显示出来呒没，要看客户端搭版本：勒终端里，请求显示成文字。本机 `stdio` 配置必须勒有密钥库个电脑浪。伊勿会拿远程聊天连到搿台电脑浪。

卡片用应用个颜色、字体搭图标，并且跟牢客户端个浅色或深色主题。伊显示请求个状态、期限搭已批准个数量，永远勿显示变量名、路径或者值。

![MCP App 卡片：一个虚构个待处理请求，搭「勒搿台电脑浪审核」按钮](../assets/images/review-widget.png)

1. 请求按项目导入，或者关联一个已有个引用。请求 15 分钟后过期。让 AI 指向 VaultCenter，并且要求伊勿要打开文件，也勿要显示文件个内容。
2. 勒卡片里点 **勒搿台电脑浪审核**。要是客户端只显示文字，让伊用请求个标识符调用 `vaultcenter_review`，或者打开 **本机密钥库 → AI 个请求 → 整批审核**。勒原生窗口里解锁密钥库。核对高亮个项目，搭一道包含进来个别个请求。
3. 一次审核最多汇集 20 个互相勿同个本机 `dev` 项目。对每个导入，应用先试根目录个 `.env`，呒没个话就试唯一一个以 `.env` 结尾个文件。有疑问个话，勒应用里自家选文件。用 **选建议项**，再核对名字。带显式引用个关联，需要侬自家勾上项目或者变量个复选框。要选另外一个引用，或者勒密钥库里找相同个密钥，用单个审核。
4. 点 **审核**，核对被排除勒外头个项目、文件搭目标。勾上确认，输入本机密码，再选 **整批批准**。核对系统对话框。操作碰着第一个写入失败就会停下来，已经批准个部分保留。选择之外个请求仍旧留勒队列里，直到被处理或者过期。
5. 刷新卡片来查询搿个请求。工具 `vaultcenter_review_status` 只返回标识符、状态、期限搭已批准个数量。固定项目个通用查询 `vaultcenter_request_status` 还可能返回已批准个名字搭引用。搿些工具侪勿提供值，也勿授权命令。

![应用里个审核界面，三个虚构项目里选中仔一个](../assets/images/review-batch.png)

### 勒本机客户端里安装 {#instalar-nos-clientes-locais}

- **Codex 搭 Claude Code** 好以用上头讲个按文件夹个映射。更新二进制文件之后，重启 MCP 进程。要自动打开，拿同一个版本个 `vaultcenter` 搭 `vaultcenter-desktop` 装勒同一个可信文件夹里。
- **Claude Desktop** 用 `mcpServers` 配置搭上头个 Linux 选择器来显示卡片。勒 Linux 浪，文件是 `~/.config/Claude/claude_desktop_config.json`。里向可能存着别个服务器个密钥，所以要侬自家编辑，勿要拿内容粘贴到对话里。要是客户端重启了连接，直接勒 VaultCenter 里跟进之前个请求。
- 支持 [本机插件](https://developers.openai.com/plugins/deploy/desktop-only) 个 **ChatGPT Desktop 搭 Codex**，用版本页里个 `vaultcenter-widget` 包，里头带着作为插件个 MCP App。每趟请求，伊都会通过 Zenity 问侬要用阿里个项目。先勒 `~/.config/vaultcenter/projects.json` 里创建映射，权限设成 `0600`，再用 `SHA256SUMS` 核对安装包。

```sh
tar -xzf vaultcenter-widget-0.7.1-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.1"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

重新打开客户端，确认插件已启用。要是已经有按文件夹配置个服务器，每个请求只选其中一个发送。安装包里有二进制文件搭插件个公开配置。私有映射勿要放进去。每个版本侪要重新装新个包。要从源码生成安装包，按 [编译指南](install.md#compilar) 编译两个可执行文件，再勒仓库外头用一个新文件夹运行 `bash scripts/package-widget.sh`。

## 连接本机项目 {#conectar-um-projeto-local}

勒应用里登记项目搭环境，或者勒项目文件夹里运行 `vaultcenter -p editor -e dev init`。用已安装二进制文件个绝对路径配置 MCP 客户端。例子用默认个本机密钥库，勿能访问任何任务。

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

用搭应用相同个用户搭数据目录。要用已经登记过个 AWS 空间，勒 `"-p"` 之前加 `"-w", "equipe"`。每个项目搭环境各建一份配置。

## 批准一个请求 {#aprovar-um-pedido}

比如，让 AI 通过 VaultCenter 生成 `JWT_SECRET`，然后等侬批准。要是凭据是别个服务签发个，就让伊按名字请求登记搿个变量。

1. AI 收到一个标识符、请求状态搭一个以 Unix 秒数表示个期限。应用关脱个辰光，请求也会到达。
2. 勒应用里打开对应个空间，进入 **AI 个请求**，核对操作、项目、文件夹、环境搭关联。要拒绝，点 **拒绝**。
3. 保存外部凭据个辰光，勒应用个受保护输入框里输入值。导入个辰光，选项目里个一个文件，再勒预览里选变量。关联个辰光，选一把已有个密钥，或者核对建议个引用。
4. 检查目标，用密码搭系统对话框确认批准。AI 好以用标识符查询回执。只有固定项目会话里已批准请求个查询，才会包含授权关联个名字搭路径。

| 工具 | 示例输入 | 批准之后个效果 |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | 勒 VaultCenter 里生成 32 个随机字节，保存成 64 个十六进制字符，并且关联变量。 |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | 保存侬勒应用里输入个值，并且关联。 |
| `vaultcenter_import` | `{}` | 导入并关联侬勒应用里做个选择。智能体勿提供文件路径，也收勿到预览。 |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | 关联同一个空间里个一把密钥。AI 好以建议一个已知个引用，比如 `{"name":"API_KEY","reference":"/local/shared/api"}`。 |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | 勒同一个空间、项目搭环境里查询请求。勿批准，也勿续期请求。 |

生成、保存或者关联一把密钥个辰光，选一个环境里还朆被用个变量名。导入会保留已有个关联，也允许复用值相同个引用。勒本机密钥库里，预览会比较最多 60 把密钥，来建议重复项。勒 AWS 空间里，预览勿会遍历密钥库去找相同个值。

勒下头个界面里，第一个变量复用仔一把已有个密钥，第二个创建仔一把密钥，第三个勿导入。批准之后，MCP 客户端只收到选中个两个关联。

![应用里个导入预览：一个虚构项目，值已隐藏](../assets/images/pedidos-da-ia.png)

请求个状态可能是待处理（`pending`）、执行中（`processing`）、已批准（`approved`）、已拒绝（`rejected`）、已过期（`expired`）、已过时（`stale`）或者失败（`failed`）。待处理个请求 15 分钟后过期。每个空间最多 50 个未结个请求。回执勒创建之后最多保留 24 小时。要是失败了，重试之前先检查密钥库。

修改关联会撤销搿个环境里命令个授权。要用新个版本工作，重启 MCP 服务器。之前个会话仍旧好以用标识符查询回执。请求勿允许读取值、批准、列出密钥、选择文件，也勿允许写入通过协议收到个值。

## 用虚构数据测试 {#testar-com-dados-ficticios}

装好 [CLI](cli.md)，运行一趟 `vaultcenter demo`，再勒 MCP 客户端里注册一个本机服务器。下头个例子用个是有 `mcpServers` 段个客户端个格式。用可信安装个二进制文件个绝对路径。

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

让智能体调用 `vaultcenter_status`。演示一开始有一个变量。勒一个新个演示配置里运行 `vaultcenter -w demo save /demo/shared/openai --expected-version 1`，模拟一趟换密钥。下一趟诊断就会找出过期个引用。`vaultcenter_run` 会更新合成个版本。审批队列个五个工具，只勒本机或者 AWS 空间里出现。

## 其他工具 {#outras-ferramentas}

| 工具 | 输入 | 效果 |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | 返回 `ok`、数量，搭缺失或者过期变量个名字。 |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | 勒本机活动里记录一条按名字个请求。勿授予访问权限，也勿发消息。 |
| `vaultcenter_run` | `{}` | 只有配置里有固定任务个辰光才会出现。返回成功或失败，勿带进程个输出。 |

请求里用 `MODEL_KEY` 搿种标识符。旧个工具 `vaultcenter_request_access` 只勒活动里建一条记录。要请求一个要勒应用里批准个修改，用队列个工具。

## 关联一个任务 {#vincular-uma-tarefa}

选一个运行时间有限、勿需要交互输入个程序。核对仓库、可执行文件、脚本搭依赖。命令勒环境里收到值，继承仔值个子进程也一样。伊仍旧好以按操作系统个权限访问文件搭网络。

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

然后勒服务器配置里用同样个参数。

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

每趟执行，核心会检查项目个版本、文件夹个身份、可执行文件搭伊个 SHA-256、参数、变量搭期限。批准默认有效 60 分钟。用 `approve --ttl-minutes 15 -- ...` 设一个 1 到 1440 之间个时间。窗口锁住勿会取消仍旧有效个授权。服务器勒启动个辰光固定版本。要是关联变了，重启 MCP，并且重新检查权限。

进程用干净个环境启动，只有授权过个变量，勒 Unix 浪还有一个固定个 `PATH`。智能体模式拒绝控制变量，丢弃进程个三条数据流，执行时间限制勒五分钟。智能体只收到结果。操作会记录勒本机目录里。

要阻止以后再执行，运行 `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check`。撤销勿会结束已经拿到变量个进程。修改关联也会让之前个批准失效。

## 信任边界 {#fronteira-de-confianca}

- 勒由所有者控制个位置配置服务器，勿要放勒第三方仓库里。每个环境用一个进程，AWS 身份只给最小个访问权限。
- 要是智能体还有勿受限制个终端、AWS 配置文件或者用户文件访问权限，伊就好以跳出协议个限制。只要有搿种风险，就拿智能体搭保管凭据个用户隔离开。
- `vaultcenter_run` 只配合可信个任务用。服务器一趟只处理一个请求，等任务结束或者到五分钟个上限。
- 通信用每行一条 JSON-RPC 消息，收到个每条消息最大 64 KiB。客户端先发 `initialize` 搭 `notifications/initialized`。服务器勿会打开网络端口。
