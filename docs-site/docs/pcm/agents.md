---
title: Agents and MCP
---

# VaultCenter for agents through MCP

Di server dey talk [MCP through stdio](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports). You go fix di workspace, di project, di environment and, if need dey, one single task inside di configuration of di client. Di AI fit ask to change di links. You go approve am for di application. No ever send credential through di chat.

Di [rotation](rotation.md) and di [STS sessions](temporary-sessions.md) need local approval outside MCP. Di agent no fit set schedules, issue AWS session or receive di admin key. Task wey you don approve before go use di current version next time e run. Check di program and im dependencies before you allow dis access.

## Use many local projects with one configuration {#usar-varios-projetos-locais-com-uma-configuracao}

If di client dey start di MCP process inside di project folder, register one server with `vaultcenter mcp --project-map /caminho/absoluto/projetos.json`. Dis mode dey use only di local vault, for di `dev` environment, without running commands. Di server dey refuse `-w`, `-p`, another environment and tasks wey come after `--`.

Keep di map inside private folder outside di repositories. For Unix, di file must belong to your user, get `0600` permission and be regular file without links. Use canonical full paths, like di ones from `pwd -P`, and one ID wey be only for each folder. Include only di roots wey you want to approve. Di limit of di file na 1 MiB.

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

For clients wey get di `mcpServers` section, di configuration go look like dis.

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

Di process dey choose di most specific root wen e start. For di example, `editor/api/src` dey use `editor-api`, `editor/docs` dey use `editor` and `editor-old` no dey inside di map. If nothing match, MCP go connect with empty list of tools, without e open di catalogue. No file inside di repository dey choose di scope. Di agent no fit change am through arguments. If another folder get registration with di same identity, di connection go stop.

By default, each entry dey include im subfolders. Use `"exact": true` for folders wey dey group independent projects. For di example, `site` get permission and `site/cliente` no get tools, even if wider root dey inside di map. Deeper entry wey you write clearly still dey work. If you remove one folder, di other routes go still dey available. Remove di old entry make di path no come dey work again.

Before di first registration, di four types of request for di queue, di receipt check and di local review dey available. Check for di app di creation of di project, di folder and di first link. Wen you approve, di app go save di project and di links together. If you reject am or you let am expire, di folder go remain without registration. After you approve, di original session still fit check di receipt. Connect again to work with di new links.

Di scope dey follow di folder of di process wen e start. If you change project or edit di map, end di process and connect again. If di client always start for one fixed folder or e dey reuse di same process between projects, use di local picker or set up one clear server for each project.

### Choose di project for each request for Linux {#escolher-o-projeto-a-cada-pedido-no-linux}

For client wey no get trusted working folder, like Claude Desktop, use di arguments wey dey follow instead of di earlier ones.

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

Di picker dey ignore di current folder. For each request to generate, register key, import or link, VaultCenter dey open local list of projects through `/usr/bin/zenity`. Check di project and di folder. If you choose di destination, e just put di request inside di queue. Di approval still dey for di application. If you cancel, leave di window open for 45 seconds or try without graphical interface, di request go stop.

Di client dey receive di ID, di state and di deadline. Di card dey show di count after approval too. Di map and di links no dey inside di answer. Di check dey accept only di 50 most recent IDs wey di same connection issue. If you connect again, dis check go end. For dis mode, no general diagnostic, no separate access request and no running of tasks.

## MCP App and review of many requests together {#widget-e-revisao-em-lote}

From version 0.5.0, VaultCenter dey include [MCP App](https://modelcontextprotocol.io/extensions/apps/overview) inside di local server: review card wey dey show inside di conversation. For di earlier versions, dem dey call am widget. Di resource `ui://vaultcenter/review.html` dey use di MCP Apps protocol and e dey accept di OpenAI widgets bridge, so di same card dey work for Claude and for Codex. E dey work without HTTP server, tunnel or cloud account. How e go show dey depend on di client and di version: for terminal, di request go show as text. Di local configuration through `stdio` must dey di computer wey get di vault. E no dey connect remote chat to di computer.

Di card dey use di colours, di font and di icons of di application and e dey follow di light or dark theme of di client. E dey show di state of di request, di deadline and di approved count, never variable names, paths or values.

![MCP App card with one sample request wey dey wait and di button Review on dis computer](../assets/images/review-widget.png)

1. Ask for import by project or di link of one reference wey already dey. Di request dey expire after 15 minutes. Point di AI to VaultCenter and tell am make e no open di file or show di content.
2. For di card, click **Review on dis computer**. If di client show only text, tell am make e call `vaultcenter_review` with di ID of di request or open **Local vault → Requests from AI → Check group**. Unlock di vault for di native window. Check di project wey dem highlight and di other requests wey dem include.
3. Di review dey gather up to 20 different local projects for `dev`. For each import, di application dey try di `.env` for di root and, if e no dey, one single file wey end with `.env`. If doubt dey, choose di file for di application. Use **Choose suggestions** and check di names. Link wey get clear reference need make you tick di box of di project or di variable. To choose different reference or to look for keys wey be di same inside di vault, use di individual review.
4. Click **Check am**, check di projects wey go remain outside, di files and di destinations. Tick di confirmation, type di local password and choose **Approve all together**. Check di system dialog. Di action go stop for di first failure to save and e go keep wetin dem don already approve. Requests wey you no choose go remain inside di queue until dem get answer or dem expire.
5. Refresh di card to check dat request. Di tool `vaultcenter_review_status` dey return only di ID, di state, di deadline and di approved count. Di general check `vaultcenter_request_status` of fixed project fit return approved names and references too. None of dis tools dey give values or approve commands.

![Review for di application with one of three sample projects wey dem choose](../assets/images/review-batch.png)

### Install am for di local clients {#instalar-nos-clientes-locais}

- **Codex and Claude Code** fit use di map by folder wey we describe for top. Restart di MCP process after you update di binaries. For automatic opening, install `vaultcenter` and `vaultcenter-desktop` of di same version for di same trusted folder.
- **Claude Desktop** dey show di card with di `mcpServers` configuration and di Linux picker for top. For Linux, di file na `~/.config/Claude/claude_desktop_config.json`. E fit keep secrets of other servers, so edit am yourself and no paste di content inside conversation. If di client restart di connection, follow di earlier requests directly for VaultCenter.
- **ChatGPT Desktop and Codex** wey support [local plugins](https://developers.openai.com/plugins/deploy/desktop-only) dey use di `vaultcenter-widget` package from di releases page, wey carry di MCP App as plugin. E dey ask for di project through Zenity for each request. First create di map for `~/.config/vaultcenter/projects.json` with `0600` permission and check di package with `SHA256SUMS`.

```sh
tar -xzf vaultcenter-widget-0.7.2-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.2"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

Open di client again and check say di plugin don enable. If server for each folder already dey, choose only one of dem to send each request. Di package dey carry di binaries and di public settings of di plugin. Keep di map private, outside di package. Install di new package for each version. To generate di package from di source code, compile di two executable files with di [build guide](install.md#compilar) and run `bash scripts/package-widget.sh` with new folder, outside di repository.

## Connect local project {#conectar-um-projeto-local}

Register di project and di environment for di application or run `vaultcenter -p editor -e dev init` inside di project folder. Set up di MCP client with di full path of di binary wey you install. Di example dey use di default local vault, without access to task.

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

Use di same user and data directory as di application. For AWS workspace wey you don already register, add `"-w", "equipe"` before `"-p"`. Create one configuration for each project and environment.

## Approve request {#aprovar-um-pedido}

For example, ask di AI to generate `JWT_SECRET` through VaultCenter and wait for your approval. For credential wey another service issue, tell am make e request di registration of di variable by name.

1. Di AI go receive ID, di state of di request and deadline for Unix seconds. Di request fit arrive even when di application close.
2. Open di matching workspace for di application, enter **Requests from AI** and check di action, di project, di folder, di environment and di links. To reject am, use **Reject am**.
3. To save external credential, type di value for di protected field of di app. To import, choose file inside di project and choose di variables for di preview. To link, choose key wey already dey or check di reference wey dem suggest.
4. Check di destination and confirm di approval with your password and di system dialog. Di AI fit check di receipt with di ID. Only di check of request wey you approve inside fixed-project session dey include di names and paths of di links wey you approve.

| Tool | Example input | Wetin go happen after approval |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | E go generate 32 random bytes inside VaultCenter, save am as 64 hexadecimal characters and link di variable. |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | E go save and link di value wey you type for di app. |
| `vaultcenter_import` | `{}` | E go import and link wetin you choose for di app. Di agent no dey give di path of di file and e no dey receive di preview. |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | E go link key from di same workspace. Di AI fit suggest reference wey e know, for example `{"name":"API_KEY","reference":"/local/shared/api"}`. |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | E go check di request for di same workspace, project and environment. E no dey approve or renew di request. |

To generate, save or link key, choose variable name wey still free for di environment. Di import dey keep di links wey already dey and e dey allow you use again references wey get di same value. For di local vault, di preview dey compare up to 60 keys to suggest duplicates. For AWS workspace, di preview no dey go through di vault to look for same values.

For di screen below, di first variable dey reuse key wey already dey, di second one dey create key and di third one remain outside di import. Di MCP client go receive only di two links wey you choose after approval.

![Preview of di import for di application with one sample project and values wey dem hide](../assets/images/pedidos-da-ia.png)

Di request fit dey pending (`pending`), dey run (`processing`), approved (`approved`), rejected (`rejected`), expired (`expired`), out of date (`stale`) or failed (`failed`). Pending requests dey expire after 15 minutes. Di limit na 50 open requests for each workspace. Di receipt dey available up to 24 hours after dem create am. If e fail, check di vault before you repeat di action.

If you change links, e go cancel permissions of commands for dat environment. Restart di MCP server to work with di new revision. Di earlier session still fit check di receipt with di ID. Di requests no dey allow to read values, approve, list keys, choose files or save values wey di protocol receive.

## Test am with sample data {#testar-com-dados-ficticios}

Install di [CLI](cli.md), run `vaultcenter demo` once and register one local server for di MCP client. Di example below dey use di format of clients wey get di `mcpServers` section. Use di full path of di binary for di installation wey you trust.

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

Ask di agent make e call `vaultcenter_status`. Di demo dey start with one variable. Run `vaultcenter -w demo save /demo/shared/openai --expected-version 1` for new demo profile to simulate key change. Di next diagnostic go identify di reference wey don old. `vaultcenter_run` go update di synthetic version. Di five tools of di approval queue dey show only for local or AWS workspaces.

## Other tools {#outras-ferramentas}

| Tool | Input | Wetin e dey do |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | E dey return `ok`, di count and di names of variables wey no dey or wey don old. |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | E dey register request wey get name inside di local activity. E no dey give access and e no dey send messages. |
| `vaultcenter_run` | `{}` | E dey show only wen fixed task dey inside di configuration. E dey return success or failure, without output of di process. |

Use identifiers like `MODEL_KEY` for di requests. Di old tool `vaultcenter_request_access` dey only create record for di activity. To ask for change wey need approval for di application, use di tools of di queue.

## Link one task {#vincular-uma-tarefa}

Choose program wey get limited time to run, without interactive input. Check di repository, di executable file, di scripts and di dependencies. Di command dey receive di values inside im environment, same as any child process wey inherit dem. E still fit access files and network based on di permissions of di operating system.

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

After dat, use di same arguments inside di configuration of di server.

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

For each run, di core dey verify di revision of di project, di identity of di folder, di executable file and im SHA-256, di arguments, di variables and di deadline. Di approval dey last 60 minutes by default. Set interval from 1 to 1440 with `approve --ttl-minutes 15 -- ...`. If you lock di window, e no dey cancel permission wey still dey work. Di server dey fix di revision wen e start. If di links change, restart MCP and check di permissions.

Di process dey start with clean environment, only di variables wey you approve and, for Unix, one fixed `PATH`. Di agent mode dey refuse control variables, e dey throw away di three streams of di process and e dey limit di run to five minutes. Di agent dey receive only di result. Dem dey record di action inside di local catalogue.

To stop new runs, run `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check`. If you cancel am, e no dey end process wey don already receive di variables. If you change di links, e go cancel di earlier approvals too.

## Border of trust {#fronteira-de-confianca}

- Set up di server for location wey di owner control, outside repositories of other people. Use one process for each environment and AWS identity wey get minimum access.
- If di agent get unrestricted access to di terminal, di AWS profile or di files of di user too, e fit act outside di limits of di protocol. Separate di agent from di user wey dey keep di credentials any time dis na di risk.
- Use `vaultcenter_run` only with tasks wey you trust. Di server dey handle one request at a time and e dey wait until di task finish or until di five-minute limit.
- Di communication dey use one JSON-RPC message for each line, with limit of 64 KiB for each message wey e receive. Di client dey start with `initialize` and `notifications/initialized`. Di server no dey open network port.
