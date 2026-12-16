---
title: 终端
---

# 在终端使用 VaultCenter

二进制文件 `vaultcenter` 与桌面版共用同一个目录、密码和关联。不带 `-w` 时，目标是本地密钥库。对于受保护的操作，密码在终端中无回显地读取。首次使用受保护的功能时，可以设置密码。窗口锁定时，元数据以及有有效授权的任务仍可使用。

完整包中含有两个可选程序。使用 [`vaultcenter-rotate`](rotation.md) 处理已批准的策略并管理一个 OpenAI 服务账户。使用 [`vaultcenter-session`](temporary-sessions.md) 为任务授权临时 AWS 凭据。在 RPM 和 DEB 包中，这些程序位于 `/usr/lib/vaultcenter/bin`。

## 本地密钥库 {#cofre-local}

在项目文件夹中执行。副本包含本地密钥的所有版本。请在项目之外选择一个新文件。

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

在密钥库为空的安装中，使用 `vaultcenter recover "$HOME/VaultCenter.vcbackup"`。更换电脑之前，请参阅[恢复指南](local-vault.md)。

## 无需 AWS 账户的测试 {#teste-sem-conta-aws}

在仓库根目录，用稳定版 Rust 安装命令行工具。

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

配置文件 `demo` 只保存虚构的版本和数据。命令 `simular` 会更新被使用的版本，而不会启动进程。演示会忽略 `save` 的输入，并拒绝读取和导出密钥文件。

每条命令都接受 `--help`。使用 `--json` 时，每个结果输出一行 JSON。默认环境是 `dev`。请用 `-w` 显式选择 AWS 账户和演示，用 `-p` 选择项目。当前目录绝不会自行决定账户。

## 连接账户 {#conectar-uma-conta}

下面的示例使用虚构名称。请在 AWS CLI v2 中为你的前缀配置一个具有最小权限的配置文件。使用 IAM Identity Center 时加 `--sso`。如果配置文件使用 `aws login`，请去掉这个选项。把 `ACCOUNT_ID` 设为预期账户的 12 位数字，并在连接之前与 `identify` 的结果比对。

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter 通过 STS 验证身份，并把引用限制在所选前缀内。AWS 配置文件和 IAM 策略也必须遵循这种隔离。个人账户、公司账户，以及需要不同访问级别的环境，请使用不同的工作区。

## 创建并共享密钥 {#criar-e-compartilhar-uma-chave}

命令 `save` 会无回显地索要值。不要把密钥放在参数里。使用 `--stdin` 时，请通过另一个进程的私有通道直接提供值。读取器会去掉末尾的换行符，最多接受 4096 字节。如果路径已存在，普通的创建会失败。

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

在每个项目的文件夹中，每个环境使用一次 `init`。下面第一组命令适用于编辑器的文件夹，第二组适用于索引器的文件夹。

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

各个应用可以用不同的名称指代同一个参数。`bind` 会合并引用。要更改现有关联的路径，请先检查来源，再使用 `bind --replace NOME=/caminho`。若只想移除本地关联，请使用 `unbind NOME`。修改文件夹或关联会使该环境的执行授权失效。

要查找已保存在不同路径下的重复项，请使用 `vaultcenter -w equipe compare --confirm`。确认意味着允许解密读取该账户中最多 60 个已关联的参数。比较在内存中进行，只返回路径相同的分组。不会自动更换任何引用。

## 导入和导出 {#importar-e-exportar}

在项目根目录，用 `scan` 列出本地文件的名称，并用不带 `--apply` 的 `import` 读取预览。检查名称、敏感数据的迹象和重复项。按名称分类只是辅助检查的手段。

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- 读取器接受最大 1 MiB、最多 512 个变量的 UTF-8 普通文件，格式为 `.env`、`.env.sufixo` 和 `nome.env`。导入要求文件位于项目内。不会执行 shell，也不会展开变量。
- 要选择多个变量，请重复使用 `--map`。使用 `--apply` 时，命令行会重新读取文件，在写入期间核对这次读取的一致性，并使用本次执行时的值。之前的预览不会锁定文件的版本。
- 目标中相同的值可以复用，不同的值会阻止导入。在多次创建的中途发生网络故障，可能会在 SSM 中留下一部分参数。重复之前，请检查 `list` 和 `audit`。原文件保持不变。
- 只有程序要求磁盘上有数据时才导出。`vaultcenter -w equipe -p editor export .env.local --confirm` 会在项目文件夹中创建一个新的纯文本文件，在 Unix 上权限为 `0600`。已有的文件不会被替换。请检查目录的权限和 Git 的忽略规则。

## 授权并运行 {#autorizar-e-executar}

检查可执行文件、目录、脚本和依赖。尽可能使用绝对路径。批准一个包管理器，也等于允许它启动的代码访问这些值。参数是本地登记的一部分，绝不应包含密钥。

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

批准时会在终端中要求输入密码并确认。默认有效 60 分钟，可设为 1 到 1440 分钟。调用时必须在 `--` 之后重复完全相同的命令和参数。核心会检查修订、文件夹、关联和可执行文件的 SHA-256。由解释器加载的脚本和依赖仍由你负责。

当三个数据流都连接到交互式终端时，程序会得到这个终端。如果有任何一个数据流被重定向，则适用[智能体](agents.md)的受限模式：没有输入和输出，并有五分钟的上限。当程序的退出码在 0 到 255 之间时，`run` 命令会返回该退出码。

## 更换密钥并找出使用方 {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

请使用历史记录中的真实编号。恢复会在 SSM 中创建另一个版本。该服务不提供检查与写入之间的原子条件更换。遇到不一致或失败时，请先查看历史记录再重复。更新参数不会在外部提供方创建或撤销凭据。

诊断会把可用的参数与 VaultCenter 记录的最后一次运行相比较。新密钥只会在下次启动时到达程序。当一切正常时，`doctor` 以 0 退出；有缺失的名称或旧版本时以 2 退出；查询失败时以 1 退出。

## 只转移引用 {#transportar-apenas-referencias}

要在当前文件夹创建新的 `vault.toml`，请运行 `vaultcenter -w equipe -p editor manifest write`。清单包含项目已登记的各个环境。对于只有一个环境的项目，文件可以是这样的。

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

共享文件之前，请检查名称和路径的敏感程度。它不含值、本地执行路径或授权。在另一台机器上，登记工作区，进入项目文件夹，并进行核对。

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

第二行会用此刻文件中的关联来替换**该环境**的本地关联。没有任何命令会自动读取清单。授权执行之前，请再次检查任务。

## 命令参考 {#referencia-de-comandos}

适用于所有命令的选项：

| 选项 | 效果 |
| --- | --- |
| `-w`, `--workspace` | 选择密钥库。不带它时使用本地密钥库。对于 AWS 和演示，必须显式选择。 |
| `-p`, `--project` | 在 VaultCenter 中登记的项目。 |
| `-e`, `--env` | 项目的环境。默认是 `dev`。 |
| `--json` | 每个结果一行 JSON，供脚本使用。 |

| 命令 | 作用 |
| --- | --- |
| `demo` | 准备隔离的演示，不访问 AWS。 |
| `profiles` | 列出本地的 AWS CLI 配置文件。 |
| `login --profile P --region R [--sso]` | 在浏览器中打开配置文件的认证页面。 |
| `identify --profile P --region R` | 通过 STS 核对配置文件所属的账户。 |
| `workspaces` | 列出已登记的密钥库。 |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | 验证会话后，把 `-w` 指定的密钥库连接到某个账户、区域和前缀。 |
| `list` | 只列出密钥的元数据。 |
| `compare --confirm` | 在内存中比较最多 60 个已关联的密钥，只显示重复的路径。 |
| `save CAMINHO [--expected-version N] [--stdin]` | 创建密钥或写入新版本。无回显地读取值。 |
| `history CAMINHO` | 列出各个版本，不含值。 |
| `restore CAMINHO --version N --expected-version M --confirm` | 把旧版本复制成新版本。 |
| `projects` | 列出项目和关联。 |
| `init` | 为 `-w`、`-p` 和 `-e` 登记当前文件夹。 |
| `bind NOME=/caminho... [--replace]` | 添加关联。更改会撤销该环境的授权。 |
| `unbind NOME...` | 移除本地关联，但不删除密钥。 |
| `manifest write` / `manifest apply [--confirm]` | 写入或应用当前文件夹中的 `vault.toml`。 |
| `scan` | 列出当前文件夹中的 `.env` 文件，但不打开它们。 |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | 显示导入预览。只有带 `--map` 和 `--apply` 时才会写入。 |
| `doctor` | 指出缺失的名称和旧版本。有待处理项时以 2 退出。 |
| `export ARQUIVO --confirm` | 把值以纯文本写入一个新文件，并设置受限权限。 |
| `backup ARQUIVO` | 创建本地密钥库所有版本的加密副本。 |
| `recover ARQUIVO` | 把副本恢复到空的本地密钥库中。 |
| `approve [--ttl-minutes N] -- COMANDO...` | 授权一条确切的命令，1 到 1440 分钟（默认 60）。 |
| `revoke -- COMANDO...` | 撤销对一条确切命令的授权。 |
| `run -- COMANDO...` | 运行已授权的任务。 |
| `audit` | 显示本地事件，不含值。 |
| `request NOME` | 在本地活动中记录一条请求，不授予访问权限。 |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | 通过 stdio 启动 MCP 服务器。参见[智能体与 MCP](agents.md)。 |

每条命令都接受 `--help`，其中有对各个选项的完整说明。
