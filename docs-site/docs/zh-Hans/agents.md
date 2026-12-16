---
title: 智能体与 MCP
---

# 通过 MCP 为智能体使用 VaultCenter

服务器使用 [基于 stdio 的 MCP](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports)。你在客户端配置中固定工作区、项目、环境，必要时还可以固定唯一的一个任务。AI 可以请求修改关联，批准则在应用中完成。切勿通过聊天发送任何凭据。

[轮换](rotation.md)和 [STS 会话](temporary-sessions.md)需要在 MCP 之外进行本地批准。智能体无法配置计划任务、签发 AWS 会话，也无法获得管理密钥。已事先授权的任务在下一次运行时会使用当前版本。允许这种访问之前，请审查该程序及其依赖。

## 用一份配置使用多个本地项目 {#usar-varios-projetos-locais-com-uma-configuracao}

如果客户端在项目文件夹中启动 MCP 进程，请用 `vaultcenter mcp --project-map /caminho/absoluto/projetos.json` 注册一个服务器。这种模式只使用 `dev` 环境中的本地密钥库，不执行命令。服务器会拒绝 `-w`、`-p`、其他环境，以及 `--` 之后的任务。

请把映射文件放在代码仓库之外的私有文件夹中。在 Unix 上，该文件必须属于你的用户，权限为 `0600`，并且是不含链接的普通文件。请使用规范的绝对路径（如 `pwd -P` 的输出），并为每个文件夹指定唯一的标识符。只写入你想授权的根目录。文件大小上限为 1 MiB。

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

对于带有 `mcpServers` 部分的客户端，配置如下。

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

进程在启动时选择最具体的根目录。在这个示例中，`editor/api/src` 使用 `editor-api`，`editor/docs` 使用 `editor`，而 `editor-old` 不在映射中。没有匹配项时，MCP 会以空的工具列表连接，不会打开目录。仓库内的任何文件都无法选择范围，智能体也不能通过参数修改它。如果在另一个文件夹中登记了相同标识的项目，连接就会中断。

默认情况下，每个条目都包含其子文件夹。对于包含相互独立项目的文件夹，请使用 `"exact": true`。在这个示例中，`site` 被授权，而 `site/cliente` 没有任何工具，即便映射中有更宽泛的根目录。更深层的显式条目依然有效。如果删除了某个文件夹，其他路由仍然可用。请删除旧条目，避免该路径再被使用。

范围取决于进程启动时所在的文件夹。切换项目或编辑映射文件后，请结束进程并重新连接。如果客户端总是在固定文件夹中启动，或者在不同项目之间复用同一个进程，请使用本地选择器，或者为每个项目配置一个显式的服务器。

### 在 Linux 上每次请求时选择项目 {#escolher-o-projeto-a-cada-pedido-no-linux}

对于没有可靠工作文件夹的客户端，例如 Claude Desktop，请用下面的参数代替前面的参数。

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

选择器会忽略当前文件夹。对于每一次生成、注册密钥、导入或关联的请求，VaultCenter 都会通过 `/usr/bin/zenity` 打开一个本地项目列表。请核对项目和文件夹。选择目标只是把请求放入队列，批准仍在应用中进行。取消、让窗口开着超过 45 秒，或者在没有图形界面时尝试，都会中断请求。

客户端会收到标识符、状态和期限。批准之后，卡片还会显示计数。映射和关联不会出现在响应中。查询只接受同一连接最近签发的 50 个标识符。重新连接会结束这种查询。在这种模式下，没有通用诊断、单独的访问请求，也不能执行任务。

## MCP App 与批量审核 {#widget-e-revisao-em-lote}

自 0.5.0 版起，VaultCenter 在本地服务器中提供一个 [MCP App](https://modelcontextprotocol.io/extensions/apps/overview)：一张显示在对话中的审核卡片。更早的版本称它为 widget。资源 `ui://vaultcenter/review.html` 使用 MCP Apps 协议，并支持 OpenAI 的 widget 桥接，所以同一张卡片可用于 Claude 和 Codex。它不需要 HTTP 服务器、隧道或云账户。能否显示取决于客户端及其版本：在终端中，请求以文本形式出现。基于 `stdio` 的本地配置必须位于持有密钥库的电脑上，它无法把远程聊天连接到这台电脑。

卡片使用应用的颜色、字体和图标，并跟随客户端的浅色或深色主题。它显示请求的状态、期限和已批准的数量，绝不显示变量名、路径或值。

![MCP App 卡片，显示一个虚构的待处理请求和“在此电脑上审核”按钮](../assets/images/review-widget.png)

1. 请求按项目导入，或关联一个已有的引用。请求 15 分钟后过期。让 AI 指向 VaultCenter，并要求它不要打开文件，也不要显示文件内容。
2. 在卡片中点击 **在此电脑上审核**。如果客户端只显示文本，请让它用请求的标识符调用 `vaultcenter_review`，或者打开 **本地密钥库 → AI 请求 → 批量审核**。在原生窗口中解锁密钥库。核对突出显示的项目和其他一并包含的请求。
3. 审核最多汇总 20 个不同的 `dev` 本地项目。对于每次导入，应用会先尝试根目录的 `.env`，没有的话，再找唯一一个以 `.env` 结尾的文件。有疑问时，请在应用中选择文件。使用 **选择建议项** 并核对名称。带有显式引用的关联，需要你勾选项目或变量的复选框。要选择不同的引用，或在密钥库中查找相同的密钥，请使用单项审核。
4. 点击 **审核**，核对被排除在外的项目、文件和目标。勾选确认项，输入本地密码，再选择 **批量批准**。请核对系统对话框。操作在第一次写入失败时停止，并保留已批准的内容。选择之外的请求会留在队列中，直到被处理或过期。
5. 刷新卡片以查询该请求。工具 `vaultcenter_review_status` 只返回标识符、状态、期限和已批准的数量。对固定项目的通用查询 `vaultcenter_request_status` 还可能返回已批准的名称和引用。这些工具都不会提供值，也不会授权命令。

![应用中的审核界面，三个虚构项目中选中了一个](../assets/images/review-batch.png)

### 在本地客户端中安装 {#instalar-nos-clientes-locais}

- **Codex 和 Claude Code** 可以使用上文所述的按文件夹映射。更新二进制文件后，请重启 MCP 进程。要自动打开，请把相同版本的 `vaultcenter` 和 `vaultcenter-desktop` 安装在同一个受信任的文件夹中。
- **Claude Desktop** 通过 `mcpServers` 配置和上面的 Linux 选择器显示卡片。在 Linux 上，文件是 `~/.config/Claude/claude_desktop_config.json`。它可能保存着其他服务器的密钥，因此请自己编辑，不要把内容贴进对话。如果客户端重启了连接，请直接在 VaultCenter 中跟踪之前的请求。
- 支持[本地插件](https://developers.openai.com/plugins/deploy/desktop-only)的 **ChatGPT Desktop 和 Codex** 使用发布页面中的 `vaultcenter-widget` 包，它把 MCP App 作为插件提供。每次请求时，它都会通过 Zenity 询问项目。请先在 `~/.config/vaultcenter/projects.json` 创建权限为 `0600` 的映射，并用 `SHA256SUMS` 核对这个包。

```sh
tar -xzf vaultcenter-widget-0.7.1-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.1"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

重新打开客户端，确认插件已启用。如果已经有按文件夹的服务器，每个请求只选择其中一个来发送。这个包含有二进制文件和插件的公开配置，请把映射文件保存在包之外，并保持私有。每个版本都要安装新包。要从源代码生成这个包，请按[编译指南](install.md#compilar)编译两个可执行文件，并在仓库之外的一个新文件夹中运行 `bash scripts/package-widget.sh`。

## 连接本地项目 {#conectar-um-projeto-local}

在应用中登记项目和环境，或在项目文件夹中运行 `vaultcenter -p editor -e dev init`。在 MCP 客户端中，使用已安装二进制文件的绝对路径进行配置。示例使用默认的本地密钥库，不访问任何任务。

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

请使用与应用相同的用户和数据目录。对于已登记的 AWS 工作区，请在 `"-p"` 之前加入 `"-w", "equipe"`。每个项目和环境对应一份配置。

## 批准请求 {#aprovar-um-pedido}

例如，让 AI 通过 VaultCenter 生成 `JWT_SECRET` 并等待你的批准。对于由其他服务签发的凭据，请让它按名称请求注册该变量。

1. AI 会收到一个标识符、请求状态和以 Unix 秒表示的期限。请求可以在应用关闭时到达。
2. 在应用中打开对应的工作区，进入 **AI 请求**，核对操作、项目、文件夹、环境和关联。要拒绝，请使用 **拒绝**。
3. 要保存外部凭据，请在应用的受保护字段中输入值。要导入，请选择项目内的一个文件，并在预览中选择变量。要关联，请选择一个已有的密钥，或核对建议的引用。
4. 检查目标，并用你的密码和系统对话框确认批准。AI 可以通过标识符查询回执。只有在固定项目的会话中，对已批准请求的查询才会包含已授权关联的名称和路径。

| 工具 | 示例输入 | 批准后的效果 |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | 在 VaultCenter 中生成 32 个随机字节，保存为 64 个十六进制字符，并关联该变量。 |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | 保存你在应用中输入的值，并关联。 |
| `vaultcenter_import` | `{}` | 导入并关联你在应用中所做的选择。智能体不提供文件路径，也收不到预览。 |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | 关联同一工作区中的一个密钥。AI 可以建议一个已知的引用，例如 `{"name":"API_KEY","reference":"/local/shared/api"}`。 |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | 在同一工作区、项目和环境中查询请求。不会批准，也不会续期请求。 |

要生成、保存或关联密钥，请选择环境中尚未使用的变量名。导入会保留现有关联，并允许复用值相同的引用。在本地密钥库中，预览最多比较 60 个密钥来提示重复项。在 AWS 工作区中，预览不会遍历密钥库去查找相同的值。

在下面的界面中，第一个变量复用了已有的密钥，第二个创建了新密钥，第三个不参与导入。批准之后，MCP 客户端只会收到所选的两个关联。

![应用中的导入预览，包含一个虚构项目和被隐藏的值](../assets/images/pedidos-da-ia.png)

请求可能处于待处理（`pending`）、执行中（`processing`）、已批准（`approved`）、已拒绝（`rejected`）、已过期（`expired`）、已过时（`stale`）或失败（`failed`）状态。待处理的请求 15 分钟后过期。每个工作区最多可有 50 个未完成的请求。回执在创建后最长保留 24 小时。如果失败，请先检查密钥库，再重复操作。

修改关联会撤销该环境中的命令授权。请重启 MCP 服务器以使用新的修订。之前的会话仍可通过标识符查询回执。这些请求不允许读取值、批准、列出密钥、选择文件，也不允许写入通过协议收到的值。

## 用虚构数据测试 {#testar-com-dados-ficticios}

安装 [CLI](cli.md)，运行一次 `vaultcenter demo`，然后在 MCP 客户端中注册一个本地服务器。下面的示例使用带有 `mcpServers` 部分的客户端格式。请使用受信任安装中二进制文件的绝对路径。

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

让智能体调用 `vaultcenter_status`。演示从一个变量开始。在一个全新的演示配置文件中运行 `vaultcenter -w demo save /demo/shared/openai --expected-version 1`，即可模拟一次更换。下一次诊断会找出已过时的引用。`vaultcenter_run` 会更新合成的版本。批准队列的五个工具只在本地或 AWS 工作区中出现。

## 其他工具 {#outras-ferramentas}

| 工具 | 输入 | 效果 |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | 返回 `ok`、数量，以及缺失或已过时的变量名。 |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | 在本地活动中记录一条具名请求。不授予访问权限，也不发送消息。 |
| `vaultcenter_run` | `{}` | 只有配置中存在固定任务时才会出现。返回成功或失败，不含进程输出。 |

请求中请使用 `MODEL_KEY` 这样的标识符。旧工具 `vaultcenter_request_access` 只会在活动中创建一条记录。若要请求需要在应用中批准的修改，请使用队列工具。

## 关联任务 {#vincular-uma-tarefa}

请选择一个运行时间有限、没有交互输入的程序。检查仓库、可执行文件、脚本和依赖。命令通过环境接收值，继承这些值的子进程也一样。它仍可按照操作系统的权限访问文件和网络。

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

然后，在服务器配置中使用同样的参数。

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

每次运行时，核心都会检查项目修订、文件夹标识、可执行文件及其 SHA-256、参数、变量和期限。批准默认有效 60 分钟。可以用 `approve --ttl-minutes 15 -- ...` 设置 1 到 1440 之间的时长。锁定窗口不会取消仍有效的授权。服务器在启动时固定修订。如果关联发生变化，请重启 MCP 并重新审核权限。

进程以干净的环境启动，只带有已授权的变量，在 Unix 上还使用固定的 `PATH`。智能体模式会拒绝控制变量，丢弃进程的三个数据流，并把运行时间限制在五分钟以内。智能体只会收到结果。该操作会记录在本地目录中。

要阻止新的运行，请执行 `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check`。撤销不会终止已经拿到变量的进程。修改关联同样会使之前的批准失效。

## 信任边界 {#fronteira-de-confianca}

- 请把服务器配置在由所有者控制的位置，不要放在第三方仓库中。每个环境使用一个进程，并使用权限最小的 AWS 身份。
- 如果智能体还能不受限制地访问终端、AWS 配置文件或用户文件，它就可以在协议的限制之外行动。只要风险在此，就应把智能体与持有凭据的用户隔离开。
- 只对可信任务使用 `vaultcenter_run`。服务器一次处理一个请求，并等待任务结束或达到五分钟的上限。
- 通信使用每行一条 JSON-RPC 消息，每条收到的消息上限为 64 KiB。客户端以 `initialize` 和 `notifications/initialized` 开始。服务器不会打开网络端口。
