# Concepts

VaultCenter separates three things that tend to get mixed together in a `.env` file: the secret value, the name each program expects, and the permission to use the value. This page explains the terms you will see in the app, the CLI and MCP.

## Vault {#cofre}

A vault (in the CLI, a workspace, selected with `-w`) is where keys live. There are three kinds:

| Vault | Where the values live | When to use it |
| --- | --- | --- |
| **Local vault** | In the `local.sqlite3` file on this computer, encrypted with a key stored in the system keyring | Default. Works offline. Paths start with `/local/`. |
| **AWS account** | In AWS Systems Manager Parameter Store, as `SecureString` | To share keys with a team. Each AWS vault is tied to one profile, one account, one region and one prefix. |
| **Demo** | Nowhere: the values are synthetic | To explore the app without credentials. |

In the CLI, omitting `-w` always selects the local vault. The current folder never selects an AWS account on its own.

## Key and version {#chave-e-versao}

A key is a secret value stored at a path, such as `/local/shared/model` or `/equipe/dev/shared/model`. Each write creates a new version (`v1`, `v2`...). The history keeps earlier versions, and a restore copies an old version as a new version, without deleting anything.

Changing the value in VaultCenter does not issue or revoke the credential at the source service. That part depends on the provider; see [Providers](providers.md).

## Project, environment and link {#projeto-ambiente-e-vinculo}

- **Project** is a registered folder with a name, such as `editor`.
- **Environment** separates settings of the same project, such as `dev` and `prod`. The default is `dev`.
- **Link** maps a variable name to a key path, for example `MODEL_KEY=/local/shared/model`.

Several projects can point to the same key under different names. When the key changes, all of them receive the new version on their next run, and the diagnostics show which ones still ran with the previous version.

## Authorization {#autorizacao}

An authorization allows one exact command (executable, arguments and folder) to receive the values of a project and environment. It has an expiry and is dropped when the folder, the links or the executable change. The core checks the executable's SHA-256 before each run.

There are three authorization tracks, independent of each other:

| Track | Who uses it | Where it is approved |
| --- | --- | --- |
| CLI tasks | `vaultcenter run` | Password and confirmation in the terminal, from 1 to 1440 minutes |
| Fixed MCP task | An AI agent, with `vaultcenter_run` | Approval of the same task through the CLI |
| Local programs | `vaultcenter-app` on Linux | Review in the terminal, 24 hours by default |

## AI requests {#pedidos-da-ia}

An agent connected through MCP can ask to generate, save, import or link keys. The request goes into the app's **AI requests** queue and expires in 15 minutes. You approve it with the local password and the system confirmation. The agent receives only the result: the approved names and paths, never values. See [Agents and MCP](agents.md).

## Portable backup and manifest {#backup-portatil-e-manifesto}

- The **portable backup** (`.vcbackup`) carries every version of the local keys, protected by a recovery phrase. It does not carry projects, links or authorizations.
- The **manifest** (`vault.toml`) carries only a project's references: variable names and paths, without values. It is used to recreate the links on another machine.

## Where the data lives {#onde-ficam-os-dados}

- **Local vault:** each version is stored in `local.sqlite3`, with the value encrypted by XChaCha20-Poly1305. The random 256-bit key is stored in the system keyring.
- **AWS:** the parameters are stored in Parameter Store as `SecureString`. VaultCenter checks the account through STS before accessing SSM. New parameters use the Standard tier and the KMS key configured for writes, or the SSM default key.
- **On this computer:** SQLite stores profiles by name, account, region, paths, links, observed versions, authorizations and events. The history keeps up to 200 events per vault. On Linux, the default folder is `~/.local/share/vaultcenter`.
- **The local password** protects the window and privileged operations in the terminal. Active authorizations keep working while the window is locked.

An authorized program can read and transmit the variables it receives. An explicit export creates a plain text file. The full limits are in the [security model](security.md).
