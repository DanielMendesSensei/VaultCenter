---
title: Local programs
---

# Local programs for Linux

Di optional `vaultcenter-app` binary dey start programs wey dem link to development projects of di local vault. Di owner of di vault dey do di review for terminal. Dis permission no depend on di approvals of commands for MCP and e no dey add tools to di MCP server.

## Before you use am {#antes-de-usar}

Use am only for personal session and with adapter wey you don check di code. Each adapter na local Python program. E dey receive di values of di variables through di environment. Di code of di application and di child processes fit get access to di credentials. Choose only di names wey you need and remove di variables from di environment of subprocesses wey no dey use dem. Any process of di same user wey fit run di launcher fit request approved profile. Protect dat system account too.

Di launcher dey check di path, di identity of di folder, di links, di interpreter, di adapter and di files wey di profile list. Di check no dey automatically cover all dependencies and e no dey stop another process of di same account from swapping files at di same time. Use private folders and avoid projects wey dey run code of third parties without review. Network isolation must dey implemented inside di verifier of each project. Di `check` option dey close standard input and e dey throw away di outputs.

## Prepare profile {#preparar-um-perfil}

Compile with `cargo build --release --locked -p vaultcenter --bin vaultcenter-app`. Install di binary inside protected personal folder. Create private folder for `~/.local/lib/vaultcenter/consumers/` for your adapters. Each file must get `0600` or `0700` permission. Di system Python dey run di file with `-I -B`. No command interpreter dey between di launcher and di adapter.

Keep di plan inside private JSON, outside di repository. Use real full paths. Di example assume say di project don already register for di `dev` environment.

```json
[
  {
    "id": "exemplo-check",
    "project": "exemplo",
    "dir": "/home/usuario/projeto",
    "source": ".env",
    "script": "/home/usuario/.local/lib/vaultcenter/consumers/conferir.py",
    "args": [],
    "files": ["/home/usuario/projeto/carregador.py"],
    "forward": false,
    "check": true,
    "names": ["EXAMPLE_TOKEN"]
  }
]
```

If di `names` field no dey or e empty, e go include all di links. Di `source` field dey show di file wey dem use for di first comparison. If `forward` dey on, di adapter must validate di arguments before e use dem. No ever accept arbitrary program, shell command, plugins directory or configuration file wey di caller choose. No put credentials inside di arguments.

## Check and approve {#conferir-e-autorizar}

For di local approval, type `ATIVAR` and use di VaultCenter password. Di typing dey hidden. You fit try up to three times for each review or press Enter with empty field to cancel.

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

Di `--compare` option dey check di values wey you link inside di vault and inside di original file before e register di approvals. If difference dey, di batch go cancel. Useful test must open di loader of di application with private copy of di configuration without di lines wey you don move. Check di result before you remove dis lines from di original. Keep encrypted copy and repeat di test after di change.

To include di profiles for normal use, check di same plan and approve without `--checks-only`. Di default validity na 24 hours. Di clear `--until-revoked` option dey keep di profiles approved until you cancel dem or di links change. After you clean di files, leave out `--compare` wen you dey renew. If pinned file change, e go stop di run until new review.

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

Di cancel dey affect new runs. Processes wey dey run already fit continue with di earlier credentials until dem restart. Di profiles no dey travel inside di portable copy of di vault. Keep di plan and di adapters separately and check di permissions wen you dey recover installation.

## Add identifiers after di move {#acrescentar-identificadores-depois-da-migracao}

If public identifier get di same text as test credential, keep different references. Dat way, if you change di credential, di identifier no go change. Prepare plan with all di profiles of one single project, di same folder and di same source file. Use `review` before `approve` with di option `--add-id=EXAMPLE_CLIENT_ID`. You fit repeat di option for names wey end with `_CLIENT_ID` or `_ACCESS_KEY_ID`. Each variable go get im own reference inside `/local/<projeto>/dev/`.

Di review dey show di names and di destinations. Di file must remain di same until di confirmation. Di new revision of di project dey cancel di earlier approvals and e dey register only di profiles wey you approve. Di operation no dey remove lines from di source file. Repeat di tests with di clean configuration before you edit di file. Update di manifests and di copies after di change.
