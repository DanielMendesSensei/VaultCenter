---
title: Agents and MCP
---

# VaultCenter for agents through MCP

The server speaks [MCP over stdio](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports). In the client configuration, you pin the workspace, the project, the environment and, if needed, a single task. The AI can request changes to the links. Approval happens in the app. Never send a credential through the chat.

[Rotation](rotation.md) and [STS sessions](temporary-sessions.md) require local approval outside MCP. The agent cannot configure schedules, issue an AWS session or receive the administrative key. A task authorized in advance uses the current version on its next run. Review the program and its dependencies before allowing this access.

## Use several local projects with one configuration {#usar-varios-projetos-locais-com-uma-configuracao}

If the client starts the MCP process in the project folder, register a server with `vaultcenter mcp --project-map /caminho/absoluto/projetos.json`. This mode uses only the local vault, in the `dev` environment, and does not run commands. The server refuses `-w`, `-p`, any other environment, and tasks after `--`.

Keep the map in a private folder outside your repositories. On Unix, the file must belong to your user, have `0600` permissions and be a regular file, not a symlink. Use canonical absolute paths, such as those printed by `pwd -P`, and a unique identifier per folder. Include only the roots you want to authorize. The file limit is 1 MiB.

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

In clients with an `mcpServers` section, the configuration looks like this.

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

At startup, the process picks the most specific root. In the example, `editor/api/src` uses `editor-api`, `editor/docs` uses `editor` and `editor-old` falls outside the map. With no match, MCP connects with an empty tool list, without opening the catalog. No file inside the repository chooses the scope. The agent cannot change it through arguments. A project registered with the same identity in a different folder stops the connection.

By default, each entry includes its subfolders. Use `"exact": true` for folders that group independent projects. In the example, `site` is authorized and `site/cliente` gets no tools, even if there is a broader root in the map. A deeper explicit entry still applies. If a folder is removed, the other routes stay available. Remove the old entry so the path cannot be used again.

Before the first registration, the queue's four request types, the receipt lookup and the local review are available. In the app, check the project creation, the folder and the first link. When you approve, the app saves the project and the links together. Rejecting the request or letting it expire leaves the folder unregistered. After approval, the original session can still look up the receipt. Reconnect to work with the new links.

The scope follows the process's folder at startup. When you switch projects or edit the map, stop the process and reconnect. If the client always starts in a fixed folder or reuses the same process across projects, use the local picker or configure an explicit server per project.

### Choose the project for each request on Linux {#escolher-o-projeto-a-cada-pedido-no-linux}

In a client without a reliable working folder, such as Claude Desktop, use the following arguments instead of the previous ones.

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

The picker ignores the current folder. For each request to generate a key, register a key, import or link, VaultCenter opens a local list of projects through `/usr/bin/zenity`. Check the project and the folder. Choosing the destination only puts the request in the queue. Approval still happens in the app. Canceling, leaving the window open for 45 seconds or trying without a graphical interface stops the request.

The client receives the identifier, the state and the deadline. The card also shows the count after approval. The map and the links are left out of the response. The lookup accepts only the 50 most recent identifiers issued on the same connection. Reconnecting ends that lookup. In this mode there are no general diagnostics, no standalone access requests and no task execution.

## MCP App and batch review {#widget-e-revisao-em-lote}

Since version 0.5.0, VaultCenter includes an [MCP App](https://modelcontextprotocol.io/extensions/apps/overview) in the local server: a review card that appears inside the conversation. Earlier versions called it the widget. The `ui://vaultcenter/review.html` resource uses the MCP Apps protocol and accepts the OpenAI widget bridge, so the same card works in Claude and in Codex. It works without an HTTP server, a tunnel or a cloud account. Whether it is displayed depends on the client and its version: in a terminal, the request appears as text. The local `stdio` configuration must be on the computer that holds the vault. It does not connect a remote chat to the computer.

The card uses the app's colors, font and icons, and follows the client's light or dark theme. It shows the request state, the deadline and the approved count, never variable names, paths or values.

![MCP App card with a fictitious pending request and the Review on this computer button](../assets/images/review-widget.png)

1. Request an import per project, or a link to an existing reference. The request expires in 15 minutes. Point the AI to VaultCenter and ask it not to open the file or show its contents.
2. On the card, click **Review on this computer**. If the client shows text only, ask it to call `vaultcenter_review` with the request identifier, or open **Local vault → AI requests → Review batch**. Unlock the vault in the native window. Check the highlighted project and the other requests included.
3. The review gathers up to 20 distinct local projects in `dev`. For each import, the app tries the `.env` file at the root and, if there is none, a single file whose name ends in `.env`. If in doubt, choose the file in the app. Use **Select suggestions** and check the names. A link with an explicit reference requires you to tick the checkbox for the project or the variable. To choose a different reference or look for identical keys in the vault, use the individual review.
4. Click **Review** and check the projects that will be left out, the files and the destinations. Tick the confirmation, type the local password and select **Approve batch**. Check the system dialog. The operation stops at the first write failure and keeps what has already been approved. Requests outside the selection stay in the queue until they are handled or expire.
5. Refresh the card to check on that request. The `vaultcenter_review_status` tool returns only the identifier, the state, the deadline and the approved count. The general `vaultcenter_request_status` lookup for a fixed project can also return the approved names and references. None of these tools provides values or authorizes commands.

![Review in the app with one of three fictitious projects selected](../assets/images/review-batch.png)

### Install in local clients {#instalar-nos-clientes-locais}

- **Codex and Claude Code** can use the per-folder map described above. Restart the MCP process after updating the binaries. For automatic opening, install `vaultcenter` and `vaultcenter-desktop` of the same version in the same trusted folder.
- **Claude Desktop** shows the card with the `mcpServers` configuration and the Linux picker above. On Linux, the file is `~/.config/Claude/claude_desktop_config.json`. It may hold secrets of other servers, so edit it yourself and do not paste its contents into a conversation. If the client restarts the connection, follow earlier requests directly in VaultCenter.
- **ChatGPT Desktop and Codex** with support for [local plugins](https://developers.openai.com/plugins/deploy/desktop-only) use the `vaultcenter-widget` package from the releases page, which ships the MCP App as a plugin. It asks for the project through Zenity on each request. First create the map at `~/.config/vaultcenter/projects.json` with `0600` permissions, and verify the package against `SHA256SUMS`.

```sh
tar -xzf vaultcenter-widget-0.7.2-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.2"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

Reopen the client and check that the plugin is enabled. If you already have a per-folder server, choose only one of them to send each request. The package contains the binaries and the plugin's public configuration. Keep the private map out of it. Install the new package with each release. To build the package from source, build both executables as described in the [build guide](install.md#compilar) and run `bash scripts/package-widget.sh` with a new folder, outside the repository.

## Connect a local project {#conectar-um-projeto-local}

Register the project and the environment in the app, or run `vaultcenter -p editor -e dev init` in the project folder. Configure the MCP client with the absolute path of the installed binary. The example uses the default local vault, without access to a task.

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

Use the same user and data directory as the app. For an AWS workspace that is already registered, add `"-w", "equipe"` before `"-p"`. Create one configuration per project and environment.

## Approve a request {#aprovar-um-pedido}

For example, ask the AI to generate `JWT_SECRET` through VaultCenter and wait for your approval. For a credential issued by another service, ask it to request registration of the variable by name.

1. The AI receives an identifier, the request state and a deadline in Unix seconds. The request can arrive while the app is closed.
2. Open the corresponding workspace in the app, go to **AI requests** and check the action, the project, the folder, the environment and the links. To decline, use **Reject**.
3. To save an external credential, type the value in the app's protected field. To import, choose a file inside the project and select the variables in the preview. To link, choose an existing key or check the suggested reference.
4. Review the destination and confirm the approval with your password and the system dialog. The AI can look up the receipt by identifier. Only the lookup of a request approved in a fixed-project session includes the names and paths of the authorized links.

| Tool | Example input | Effect after approval |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | Generates 32 random bytes in VaultCenter, saves them as 64 hexadecimal characters and links the variable. |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | Saves and links the value you enter in the app. |
| `vaultcenter_import` | `{}` | Imports and links the selection made in the app. The agent does not provide the file path and does not receive the preview. |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | Links a key from the same workspace. The AI can suggest a known reference, for example `{"name":"API_KEY","reference":"/local/shared/api"}`. |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | Looks up the request in the same workspace, project and environment. It does not approve or renew the request. |

To generate, save or link a key, choose a variable name that is still free in the environment. Import keeps the existing links and lets you reuse references that hold the same value. In the local vault, the preview compares up to 60 keys to suggest duplicates. In an AWS workspace, the preview does not scan the vault for identical values.

In the screen below, the first variable reuses an existing key, the second creates a key and the third is left out of the import. The MCP client receives only the two chosen links, after approval.

![Import preview in the app with a fictitious project and hidden values](../assets/images/pedidos-da-ia.png)

A request can be `pending`, `processing`, `approved`, `rejected`, `expired`, `stale` or `failed`. Pending requests expire in 15 minutes. The limit is 50 open requests per workspace. The receipt is available for up to 24 hours after creation. If something fails, check the vault before repeating the operation.

Changing links revokes command authorizations in that environment. Restart the MCP server to work with the new revision. The previous session can still look up the receipt by identifier. Requests cannot read values, approve, list keys, choose files or store values received through the protocol.

## Test with fictitious data {#testar-com-dados-ficticios}

Install the [CLI](cli.md), run `vaultcenter demo` once and register a local server in the MCP client. The example below uses the format of clients with an `mcpServers` section. Use the absolute path of the trusted installation of the binary.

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

Ask the agent to call `vaultcenter_status`. The demo starts with one variable. Run `vaultcenter -w demo save /demo/shared/openai --expected-version 1` in a new demo profile to simulate a rotation. The next diagnostics run identifies the outdated reference. `vaultcenter_run` updates the synthetic version. The five approval queue tools only appear in local or AWS workspaces.

## Other tools {#outras-ferramentas}

| Tool | Input | Effect |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | Returns `ok`, the count and the names of missing or outdated variables. |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | Records a request by name in the local activity log. It does not grant access or send messages. |
| `vaultcenter_run` | `{}` | Only appears when the configuration includes a fixed task. Returns success or failure, without the process output. |

Use identifiers such as `MODEL_KEY` in requests. The older `vaultcenter_request_access` tool only creates an entry in the activity log. To request a change with approval in the app, use the queue tools.

## Attach a task {#vincular-uma-tarefa}

Choose a program with a limited run time and no interactive input. Check the repository, the executable, the scripts and the dependencies. The command receives the values in its environment, as does any child process that inherits them. It can still access files and the network as the operating system's permissions allow.

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

Then use the same arguments in the server configuration.

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

On each run, the core checks the project revision, the folder identity, the executable and its SHA-256, the arguments, the variables and the deadline. Approval lasts 60 minutes by default. Set an interval from 1 to 1440 with `approve --ttl-minutes 15 -- ...`. Locking the window does not cancel an active authorization. The server pins the revision at startup. If the links change, restart MCP and review the permissions.

The process starts with a clean environment, only the authorized variables and, on Unix, a fixed `PATH`. Agent mode refuses control variables, discards the process's three standard streams and limits execution to five minutes. The agent receives only the result. The operation is recorded in the local catalog.

To block new runs, run `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check`. Revoking does not stop a process that has already received the variables. Changing the links also invalidates earlier approvals.

## Trust boundary {#fronteira-de-confianca}

- Configure the server in a location the owner controls, outside third-party repositories. Use one process per environment and an AWS identity with minimal access.
- If the agent also has unrestricted access to the terminal, the AWS profile or the user's files, it can act outside the limits of the protocol. Isolate the agent from the user that holds the credentials whenever that is a risk.
- Use `vaultcenter_run` only with trusted tasks. The server handles one request at a time and waits for the task to finish or for the five-minute limit.
- Communication uses one JSON-RPC message per line, with a 64 KiB limit per incoming message. The client starts with `initialize` and `notifications/initialized`. The server does not open a network port.
