---
title: Terminal
---

# VaultCenter in the terminal

The `vaultcenter` binary uses the same catalog, password and links as the desktop app. Without `-w`, the target is the local vault. For protected operations, the password is read from the terminal without echo. The first protected use lets you set the password. Metadata, and running tasks that have an active authorization, remain available while the window is locked.

The full package includes two optional programs. Use [`vaultcenter-rotate`](rotation.md) to process policies that are already approved and to manage an OpenAI service account. Use [`vaultcenter-session`](temporary-sessions.md) to authorize a task with temporary AWS credentials. In the RPM and DEB packages, these programs live in `/usr/lib/vaultcenter/bin`.

## Local vault {#cofre-local}

Run these commands in the project folder. The copy includes every version of the local keys. Choose a new file outside the project.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

On an installation with an empty vault, use `vaultcenter recover "$HOME/VaultCenter.vcbackup"`. Read the [recovery guide](local-vault.md) before switching computers.

## Test without an AWS account {#teste-sem-conta-aws}

From the repository root, install the CLI with stable Rust.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

The `demo` profile stores only fictitious versions and data. The `simular` command updates the consumed version without starting a process. The demo ignores input to `save` and refuses to read or export secret files.

Every command accepts `--help`. Use `--json` for one line of JSON per result. The default environment is `dev`. Select AWS accounts and the demo explicitly with `-w`, and the project with `-p`. The current directory never selects an account on its own.

## Connect an account {#conectar-uma-conta}

The following examples use fictitious names. Configure an AWS CLI v2 profile with the minimum permissions for your prefix. Use `--sso` with IAM Identity Center. Remove that option if the profile uses `aws login`. Set `ACCOUNT_ID` to the 12 digits of the expected account and compare it with the output of `identify` before connecting.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter validates the identity with STS and restricts references to the chosen prefix. The AWS profile and the IAM policy must follow the same separation. Use different workspaces for personal accounts, companies and environments that require different levels of access.

## Create and share a key {#criar-e-compartilhar-uma-chave}

The `save` command asks for the value without echo. Do not put the secret in the arguments. With `--stdin`, pass the value directly through a private channel from another process. The reader strips one trailing newline and accepts up to 4096 bytes. A regular create fails if the path already exists.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

Inside each project's folder, run `init` once per environment. Below, the first block applies to the editor's folder and the second to the indexer's folder.

```sh
vaultcenter -w equipe -p editor init
vaultcenter -w equipe -p editor bind MODEL_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p editor doctor
```

```sh
vaultcenter -w equipe -p indexador init
vaultcenter -w equipe -p indexador bind API_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p indexador doctor
```

Applications can use different names for the same parameter. `bind` merges references. To change the path of an existing link, review the source and use `bind --replace NOME=/caminho`. To remove only the local link, use `unbind NOME`. A change to the folder or the links invalidates the run authorizations for that environment.

To look for duplicates already saved at different paths, use `vaultcenter -w equipe compare --confirm`. The confirmation authorizes decrypted reads of up to 60 linked parameters in that account. The comparison happens in memory and returns only the groups of paths that hold the same value. No reference is changed automatically.

## Import and export {#importar-e-exportar}

At the project root, use `scan` to list the names of local files and `import` without `--apply` to read the preview. Review the names, the signs of sensitive data and the duplicates. The classification by name is an aid to your review.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- The reader accepts regular UTF-8 files of up to 1 MiB, with up to 512 variables, in the `.env`, `.env.sufixo` and `nome.env` formats. Import requires a file inside the project. There is no shell execution and no variable expansion.
- Repeat `--map` to select several variables. With `--apply`, the CLI reads the file again, checks that this read stays consistent during the write and uses the values present in that run. An earlier preview does not reserve the file's version.
- An identical value at the destination can be reused. A different value blocks the import. A network failure in the middle of several creates can leave some of the parameters in SSM. Check `list` and `audit` before repeating. The original file stays intact.
- Export only if the program requires the data on disk. `vaultcenter -w equipe -p editor export .env.local --confirm` creates a new plain text file in the project folder, with mode `0600` on Unix. Existing files are not replaced. Check the directory permissions and the Git ignore rules.

## Authorize and run {#autorizar-e-executar}

Review the executable, the directory, the scripts and the dependencies. Use an absolute path when possible. Approving a package manager also grants access to any code it starts. The arguments are part of the local record and must never contain secrets.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

Approval asks for the password and a confirmation in the terminal. It lasts 60 minutes by default, and can be set from 1 to 1440 minutes. The call must repeat the exact command and arguments after `--`. The core checks the revision, the folder, the links and the executable's SHA-256. Scripts loaded by an interpreter, and dependencies, remain your responsibility.

When all three standard streams are connected to an interactive terminal, the program gets that terminal. If any stream is redirected, the restricted mode used for [agents](agents.md) applies, with no input or output and a five-minute limit. The `run` command returns the program's exit code when it is between 0 and 255.

## Rotate the key and find its consumers {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

Use the actual numbers from the history. A restore creates another version in SSM. The service does not provide an atomic conditional swap between the check and the write. If there is a mismatch or a failure, check the history before repeating. Updating the parameter does not create or revoke the credential at the external provider.

The diagnostics compare the available parameters with the last run recorded by VaultCenter. A new key only reaches the program the next time it starts. `doctor` exits with 0 when everything is up to date, 2 if there are missing names or old versions, and 1 if the lookup fails.

## Carry references only {#transportar-apenas-referencias}

To create a new `vault.toml` in the current folder, run `vaultcenter -w equipe -p editor manifest write`. The manifest includes the project's registered environments. For a project with a single environment, the file can look like this.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

Consider how sensitive the names and paths are before sharing the file. It does not include values, local run paths or authorizations. On another machine, register the workspace, go to the project folder and run the check.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

The second line replaces the local links **for that environment** with the ones in the file at that moment. No command reads the manifest automatically. Review the task again before authorizing it to run.

## Command reference {#referencia-de-comandos}

Options that apply to every command:

| Option | Effect |
| --- | --- |
| `-w`, `--workspace` | Selects the vault. Without it, the local vault is used. For AWS and the demo, the choice is always explicit. |
| `-p`, `--project` | Project registered in VaultCenter. |
| `-e`, `--env` | Project environment. The default is `dev`. |
| `--json` | One line of JSON per result, for scripts. |

| Command | What it does |
| --- | --- |
| `demo` | Prepares the isolated demo, without accessing AWS. |
| `profiles` | Lists the local AWS CLI profiles. |
| `login --profile P --region R [--sso]` | Opens the profile's authentication in the browser. |
| `identify --profile P --region R` | Checks the profile's account through STS. |
| `workspaces` | Lists the registered vaults. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | Connects the `-w` vault to an account, region and prefix, after validating the session. |
| `list` | Lists key metadata only. |
| `compare --confirm` | Compares up to 60 linked keys in memory and shows only the duplicate paths. |
| `save CAMINHO [--expected-version N] [--stdin]` | Creates a key or writes a new version. Reads the value without echo. |
| `history CAMINHO` | Lists the versions, without the values. |
| `restore CAMINHO --version N --expected-version M --confirm` | Copies an old version as a new version. |
| `projects` | Lists the projects and their links. |
| `init` | Registers the current folder for `-w`, `-p` and `-e`. |
| `bind NOME=/caminho... [--replace]` | Adds links. Changes revoke the environment's authorizations. |
| `unbind NOME...` | Removes the local link without deleting the key. |
| `manifest write` / `manifest apply [--confirm]` | Writes or applies the `vault.toml` in the current folder. |
| `scan` | Lists the `.env` files in the current folder, without opening them. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | Shows the import preview. Writes only with `--map` and `--apply`. |
| `doctor` | Reports missing names and old versions. Exits with 2 if anything is pending. |
| `export ARQUIVO --confirm` | Writes the values in plain text to a new file, with restricted permissions. |
| `backup ARQUIVO` | Creates an encrypted copy of every version in the local vault. |
| `recover ARQUIVO` | Restores a copy into an empty local vault. |
| `approve [--ttl-minutes N] -- COMANDO...` | Authorizes an exact command, from 1 to 1440 minutes (60 by default). |
| `revoke -- COMANDO...` | Revokes the authorization of an exact command. |
| `run -- COMANDO...` | Runs an authorized task. |
| `audit` | Shows the local events, without values. |
| `request NOME` | Records a request in the local activity log, without granting access. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | Starts the MCP server over stdio. See [Agents and MCP](agents.md). |

Every command accepts `--help`, which describes all of its options.
