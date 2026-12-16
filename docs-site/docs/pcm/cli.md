---
title: Terminal
---

# VaultCenter for terminal

Di `vaultcenter` binary dey use di same catalogue, password and links as di desktop app. If you no put `-w`, di destination na di local vault. For protected actions, di terminal dey read di password without echo. Di first protected use go let you set di password. Metadata and di running of tasks wey get permission wey still dey valid still dey available even when di window dey locked.

Di complete package get two optional programs. Use [`vaultcenter-rotate`](rotation.md) to process policies wey you don already approve and to manage OpenAI service account. Use [`vaultcenter-session`](temporary-sessions.md) to approve task with temporary AWS credentials. For RPM and DEB packages, dis programs dey inside `/usr/lib/vaultcenter/bin`.

## Local vault {#cofre-local}

Run am inside di project folder. Di copy dey include all di versions of di local keys. Choose new file outside di project.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

For installation wey get empty vault, use `vaultcenter recover "$HOME/VaultCenter.vcbackup"`. Read di [recovery guide](local-vault.md) before you change computer.

## Test am without AWS account {#teste-sem-conta-aws}

For di root of di repository, install di CLI with stable Rust.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

Di `demo` profile dey keep only sample versions and data. Di command `simular` dey update di version wey dem consume without e start process. Di demo dey ignore di input of `save` and e dey refuse to read and export secret files.

Each command dey accept `--help`. Use `--json` for one line of JSON for each result. Di default environment na `dev`. Choose AWS accounts and di demo clearly with `-w` and di project with `-p`. Di current directory no dey ever decide account by itself.

## Connect account {#conectar-uma-conta}

Di examples wey follow dey use sample names. Set up profile for AWS CLI v2 with di minimum permissions for your prefix. Use `--sso` with IAM Identity Center. Remove dis option if di profile dey use `aws login`. Set `ACCOUNT_ID` with di 12 digits of di account wey you expect and compare am with di result of `identify` before you connect.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter dey validate di identity for STS and e dey limit di references to di prefix wey you choose. Di AWS profile and di IAM policy must follow dis separation too. Use different workspaces for personal accounts, companies and environments wey need different levels of access.

## Create and share key {#criar-e-compartilhar-uma-chave}

Di command `save` dey ask for di value without echo. No put di secret inside di arguments. With `--stdin`, give di value directly through private channel from another process. Di reader dey remove one final line break and e dey accept up to 4096 bytes. Normal creation go fail if di path already dey.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

Inside di folder of each project, use `init` once for each environment. For below, di first block na for di editor folder and di second one na for di indexer folder.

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

Di applications fit use different names for one parameter. `bind` dey merge references. To change di path of link wey already dey, check di origin and use `bind --replace NOME=/caminho`. To remove only di local link, use `unbind NOME`. If you change folder or links, e go cancel di run permissions of dat environment.

To investigate duplicates wey you don already save for different paths, use `vaultcenter -w equipe compare --confirm`. Di confirmation dey allow decrypted reading of up to 60 parameters wey you link for dat account. Di comparison dey happen inside memory and e dey return only di groups of paths wey be di same. Dem no dey change any reference automatically.

## Import and export {#importar-e-exportar}

For di root of di project, use `scan` to list di names of local files and `import` without `--apply` to read di preview. Check di names, di signs of sensitive data and di duplicates. Classification by name na help for di review.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- Di reader dey accept regular UTF-8 files of up to 1 MiB, with up to 512 variables, for di formats `.env`, `.env.sufixo` and `nome.env`. Di import need file wey dey inside di project. No shell execution and no expansion of variables dey.
- Repeat `--map` to choose many variables. With `--apply`, di CLI dey read di file again, e dey check say di reading consistent while e dey save and e dey use di values wey dey for dat run. Earlier preview no dey reserve di version of di file.
- Same value for di destination fit dey reused. Different value dey stop di import. If network fail for middle of many creations, e fit leave part of di parameters inside SSM. Check `list` and `audit` before you repeat am. Di original file go remain intact.
- Export only if di program need data for disk. `vaultcenter -w equipe -p editor export .env.local --confirm` dey create new plain text file inside di project folder, with mode `0600` for Unix. Dem no dey replace files wey already dey. Check di permissions of di directory and di exclusion rules of Git.

## Approve and run {#autorizar-e-executar}

Check di executable file, di directory, di scripts and di dependencies. Use full path when you fit. If you approve package manager, you don also give access to di code wey e start. Di arguments na part of di local registration and dem must never contain secrets.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

Di approval dey ask for di password and one confirmation for terminal. E dey last 60 minutes by default, from 1 to 1440 minutes. Di call must repeat di exact command and arguments wey dey after `--`. Di core dey check di revision, di folder, di links and di SHA-256 of di executable file. Scripts wey interpreter load and dependencies still dey under your responsibility.

If di three streams connect to interactive terminal, di program go receive dat terminal. If any stream dey redirected, di restricted mode of di [agents](agents.md) go apply, without input or output and with limit of five minutes. Di command `run` dey return di exit code of di program wen e dey between 0 and 255.

## Change di key and find di consumers {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

Use di real numbers from di history. Restore dey create another version for SSM. Di service no dey provide atomic conditional change between di check and di write. If something no match or e fail, check di history before you repeat am. If you update di parameter, e no dey create or cancel di credential for di external provider.

Di diagnostic dey compare di parameters wey dey available with di last run wey VaultCenter record. New key go reach di program only for di next start. `doctor` dey exit with 0 wen everything dey up to date, 2 if names no dey or versions don old and 1 if di query fail.

## Carry only references {#transportar-apenas-referencias}

To create new `vault.toml` inside di current folder, run `vaultcenter -w equipe -p editor manifest write`. Di manifest dey include di environments wey you register for di project. For project wey get only one environment, di file fit look like dis.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

Check how sensitive di names and paths be before you share di file. E no dey include values, local execution paths or permissions. For another machine, register di workspace, enter di project folder and check am.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

Di second line dey replace di local links **of dat environment** with di ones wey dey inside di file at dat moment. No command dey read di manifest automatically. Check di task again before you approve di run.

## Command reference {#referencia-de-comandos}

Options wey work for all commands:

| Option | Wetin e dey do |
| --- | --- |
| `-w`, `--workspace` | E dey choose di vault. Without am, di local vault dey apply. For AWS and di demo, di choice must always dey clear. |
| `-p`, `--project` | Project wey you register for VaultCenter. |
| `-e`, `--env` | Environment of di project. Di default na `dev`. |
| `--json` | One line of JSON for each result, for scripts. |

| Command | Wetin e dey do |
| --- | --- |
| `demo` | E dey prepare di separate demo, without e access AWS. |
| `profiles` | E dey list di local profiles of di AWS CLI. |
| `login --profile P --region R [--sso]` | E dey open di authentication of di profile for browser. |
| `identify --profile P --region R` | E dey check di account of di profile through STS. |
| `workspaces` | E dey list di vaults wey you register. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | E dey link di vault of `-w` to account, region and prefix, after e validate di session. |
| `list` | E dey list only di metadata of di keys. |
| `compare --confirm` | E dey compare up to 60 keys wey you link inside memory and e dey show only di duplicate paths. |
| `save CAMINHO [--expected-version N] [--stdin]` | E dey create key or save new version. E dey read di value without echo. |
| `history CAMINHO` | E dey list di versions, without di values. |
| `restore CAMINHO --version N --expected-version M --confirm` | E dey copy old version as new version. |
| `projects` | E dey list di projects and di links. |
| `init` | E dey register di current folder for `-w`, `-p` and `-e`. |
| `bind NOME=/caminho... [--replace]` | E dey add links. Changes dey cancel di permissions of di environment. |
| `unbind NOME...` | E dey remove di local link without e delete di key. |
| `manifest write` / `manifest apply [--confirm]` | E dey write or apply di `vault.toml` of di current folder. |
| `scan` | E dey list di `.env` files of di current folder, without e open dem. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | E dey show di preview of di import. E dey save only with `--map` and `--apply`. |
| `doctor` | E dey show names wey no dey and versions wey don old. E dey exit with 2 if something dey pending. |
| `export ARQUIVO --confirm` | E dey write di values as plain text inside new file, with restricted permission. |
| `backup ARQUIVO` | E dey create encrypted copy of all di versions of di local vault. |
| `recover ARQUIVO` | E dey restore copy inside empty local vault. |
| `approve [--ttl-minutes N] -- COMANDO...` | E dey approve one exact command, from 1 to 1440 minutes (60 by default). |
| `revoke -- COMANDO...` | E dey cancel di permission of one exact command. |
| `run -- COMANDO...` | E dey run task wey you approve. |
| `audit` | E dey show di local events, without values. |
| `request NOME` | E dey register request inside di local activity, without e give access. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | E dey start di MCP server through stdio. See [Agents and MCP](agents.md). |

Each command dey accept `--help` with di full description of di options.
