# Concepts

VaultCenter dey separate three things wey people dey mix together inside `.env`: di secret value, di name wey each program expect and di permission to use di value. Dis page explain di words wey dey show for di app, for di CLI and for MCP.

## Vault {#cofre}

Vault (for di CLI, e na workspace, wey you choose with `-w`) na di place wey di keys dey stay. Three types dey:

| Vault | Where di values dey | When to use am |
| --- | --- | --- |
| **Local vault** | Inside di file `local.sqlite3` for dis computer, encrypted with key wey dey inside di system keyring | Default. E dey work without internet. Paths dey start with `/local/`. |
| **AWS account** | Inside AWS Systems Manager Parameter Store, as `SecureString` | To share keys with team. Each AWS vault dey tie to one profile, one account, one region and one prefix. |
| **Demo** | Nowhere: di values na synthetic | To know di app without credentials. |

For di CLI, if you no put `-w`, e always choose di local vault. Di folder wey you dey no dey ever choose AWS account by itself.

## Key and version {#chave-e-versao}

Key na secret value wey dey saved for one path, like `/local/shared/model` or `/equipe/dev/shared/model`. Each time you save, e go create new version (`v1`, `v2`...). Di history dey keep di old versions, and when you restore, e go copy old version as new version, e no dey delete anything.

If you change di value for VaultCenter, e no dey issue or cancel di credential for di service wey e come from. Dat part dey depend on di provider; see [Providers](providers.md).

## Project, environment and link {#projeto-ambiente-e-vinculo}

- **Project** na folder wey you register with name, like `editor`.
- **Environment** dey separate di settings of di same project, like `dev` and `prod`. Di default na `dev`.
- **Link** dey connect di name of variable to di path of key, for example `MODEL_KEY=/local/shared/model`.

Many projects fit point to di same key with different names. Wen di key change, all of dem go receive di new version next time dem run, and di diagnostic go show who still run with di previous one.

## Permission {#autorizacao}

Permission dey allow one exact command (executable file, arguments and folder) to receive di values of one project and environment. E get time limit and e dey cancel wen di folder, di links or di executable file change. Di core dey check di SHA-256 of di executable file before every run.

Three permission tracks dey, and dem no dey depend on each other:

| Track | Who dey use am | Where dem dey approve am |
| --- | --- | --- |
| CLI tasks | `vaultcenter run` | Password and confirmation for terminal, from 1 to 1440 minutes |
| Fixed MCP task | AI agent, with `vaultcenter_run` | Approval of di same task through di CLI |
| Local programs | `vaultcenter-app` for Linux | Review for terminal, 24 hours by default |

## Requests from AI {#pedidos-da-ia}

Agent wey connect through MCP fit ask make e generate, save, import or link keys. Di request go enter di **Requests from AI** queue for di app and e go expire after 15 minutes. You go approve am with di local password and di system confirmation. Di agent go receive only di result: names and paths wey you approve, never values. See [Agents and MCP](agents.md).

## Portable backup and manifest {#backup-portatil-e-manifesto}

- Di **portable backup** (`.vcbackup`) dey carry all di versions of di local keys, and recovery phrase dey protect am. E no dey carry projects, links or permissions.
- Di **manifest** (`vault.toml`) dey carry only di references of one project: variable names and paths, without values. E dey help to create di links again for another machine.

## Where di data dey stay {#onde-ficam-os-dados}

- **Local vault:** each version dey inside `local.sqlite3`, and XChaCha20-Poly1305 dey encrypt di value. Di random 256-bit key dey inside di system keyring.
- **AWS:** di parameters dey inside Parameter Store as `SecureString`. VaultCenter dey check di account through STS before e access SSM. New parameters dey use di Standard tier and di KMS key wey you set for writing, or di SSM default one.
- **For dis computer:** SQLite dey keep profiles by name, account, region, paths, links, versions wey dem observe, permissions and events. Di history dey keep up to 200 events for each vault. For Linux, di default folder na `~/.local/share/vaultcenter`.
- **Di local password** dey protect di window and di privileged actions for terminal. Permissions wey still dey valid go continue to work even if di window dey locked.

Program wey you approve fit read and send di variables wey e receive. If you export am clearly, e go create plain text file. Di full limits dey for di [security model](security.md).
