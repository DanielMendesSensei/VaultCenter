---
title: 终端
---

# 终端里个 VaultCenter

二进制文件 `vaultcenter` 用个目录、密码跟关联，跟桌面应用是同一套。不写 `-w`，目标就是本地密钥库。受保护个操作，密码在终端里读，不回显。第一次做受保护个操作个时候，可以设置密码。元数据，还有授权在有效期内个任务，窗口锁哒也照样能用。

完整包里带两个可选程序。用 [`vaultcenter-rotate`](rotation.md) 处理已经批准个策略，也管理一个 OpenAI 服务账号。用 [`vaultcenter-session`](temporary-sessions.md) 授权一个带 AWS 临时凭据个任务。在 RPM 跟 DEB 包里，这些程序放得 `/usr/lib/vaultcenter/bin`。

## 本地密钥库 {#cofre-local}

在项目文件夹里运行。副本包含本地所有密钥个全部版本。选一个项目外头个新文件。

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

在密钥库是空个个安装里，用 `vaultcenter recover "$HOME/VaultCenter.vcbackup"`。换电脑之前，先看[恢复指南](local-vault.md)。

## 不用 AWS 账户个测试 {#teste-sem-conta-aws}

在仓库根目录里，用稳定版 Rust 装 CLI。

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

配置文件 `demo` 只存版本跟虚构个数据。命令 `simular` 更新被用到个版本，但不启动进程。演示会忽略 `save` 个输入，还拒绝读取跟导出机密文件。

每个命令都接受 `--help`。用 `--json`，每个结果输出一行 JSON。默认环境是 `dev`。AWS 账户跟演示要用 `-w` 明确选，项目用 `-p` 选。当前目录从来不会自己决定用哪个账户。

## 连接账户 {#conectar-uma-conta}

下面个例子用个是虚构个名称。在 AWS CLI v2 里给你个前缀配一个权限最小个配置文件。用 IAM Identity Center 个话，加 `--sso`。要是配置文件用个是 `aws login`，就去掉这个选项。把 `ACCOUNT_ID` 设成预期账户个 12 位数字，连接之前拿它跟 `identify` 个结果比一下。

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter 通过 STS 验证身份，并把引用限制在选定个前缀里。AWS 配置文件跟 IAM 策略也要照这个隔离来。个人账户、公司账户，还有要求不同访问级别个环境，用不同个空间。

## 新建并共享一个密钥 {#criar-e-compartilhar-uma-chave}

命令 `save` 个时候，值不回显。莫把机密放进参数里。用 `--stdin` 个话，要通过另一个进程个私有通道直接给值。读取时会去掉末尾个一个换行，最多接受 4096 字节。普通个新建，路径要是已经存在就会失败。

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

在每个项目个文件夹里，每个环境用一次 `init`。下面，第一块用在编辑器个文件夹，第二块用在索引器个文件夹。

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

各个应用可以给同一个参数用不同个名字。`bind` 是合并引用。要改一个已有关联个路径，先审查来源，再用 `bind --replace NOME=/caminho`。只想去掉本地个关联，用 `unbind NOME`。文件夹或者关联一改，那个环境个运行授权就失效。

要查已经存得不同路径下个重复项，用 `vaultcenter -w equipe compare --confirm`。这个确认授权解密读取这个账户里最多 60 个已关联个参数。比较在内存里做，只返回值一样个路径分组。不会自动换掉哪个引用。

## 导入跟导出 {#importar-e-exportar}

在项目根目录，用 `scan` 列出本地文件名，用不带 `--apply` 个 `import` 来读预览。审查名称、敏感数据个迹象跟重复项。按名称个分类只是帮审核个参考。

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- 读取器接受 UTF-8 个普通文件，最大 1 MiB、最多 512 个变量，格式是 `.env`、`.env.sufixo` 跟 `nome.env`。导入要求文件在项目里头。不执行 shell，也不展开变量。
- 要选多个变量，就重复写 `--map`。有 `--apply` 个时候，CLI 会重新读文件，在写入个过程中检查这次读取个一致性，用这次运行时看到个值。之前个预览不锁定文件个版本。
- 目标里值一样个，可以复用。值不一样，就不能导入。要是网络在好几个新建个中间出故障，可能有一部分参数已经留得 SSM 里。重做之前，先核对 `list` 跟 `audit`。原文件不动。
- 只有程序要求数据在磁盘上个时候才导出。`vaultcenter -w equipe -p editor export .env.local --confirm` 在项目文件夹里新建一个明文个新文件，在 Unix 上权限是 `0600`。已有个文件不会被替换。核对目录个权限跟 Git 个排除规则。

## 授权并运行 {#autorizar-e-executar}

审查可执行文件、目录、脚本跟依赖。可以个话用绝对路径。批准一个包管理器，也就等于让它启动个代码都有了访问权。参数是本地登记个一部分，里头绝对莫放机密。

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

批准要在终端里输密码跟确认。默认有效 60 分钟，范围 1 到 1440 分钟。调用时要原样重复 `--` 后头个命令跟参数。核心核对修订、文件夹、关联跟可执行文件个 SHA-256。由解释器加载个脚本跟依赖，还是归你负责。

三个流都连着交互式终端个时候，程序拿到这个终端。要是有哪个流被重定向，就走[智能体](agents.md)个受限模式：没得输入输出，限时五分钟。命令 `run` 在程序退出码处于 0 到 255 之间个时候，返回这个退出码。

## 换密钥，找到用它个程序 {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

用历史记录里个真实数字。一次恢复会在 SSM 里新建另一个版本。这个服务没得核对跟写入之间个原子条件替换。碰到不一致或者失败，重做之前先查历史记录。更新参数不会在外部服务商那边新建或者撤销凭据。

诊断把可用个参数，跟 VaultCenter 登记个最近一次运行做比较。新密钥要等程序下次启动才到它手里。`doctor` 全部是最新个时候退出码是 0，有缺失个名称或者旧版本是 2，查询失败是 1。

## 只带引用走 {#transportar-apenas-referencias}

要在当前文件夹里新建一个 `vault.toml`，运行 `vaultcenter -w equipe -p editor manifest write`。清单包含这个项目已登记个环境。对于只有一个环境个项目，文件可以是这样个。

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

共享文件之前，先审查名称跟路径敏不敏感。它不含值、本地运行路径或者授权。在另一台机器上，登记空间，进项目文件夹，再核对。

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

第二行会用当时文件里有个内容，替换**那个环境**个本地关联。没得命令会自动读清单。授权运行之前，再审查一遍任务。

## 命令参考 {#referencia-de-comandos}

对所有命令都有效个选项：

| 选项 | 效果 |
| --- | --- |
| `-w`, `--workspace` | 选密钥库。不写就用本地密钥库。AWS 跟演示，一定要明确选。 |
| `-p`, `--project` | 在 VaultCenter 里登记过个项目。 |
| `-e`, `--env` | 项目个环境。默认是 `dev`。 |
| `--json` | 每个结果一行 JSON，给脚本用。 |

| 命令 | 做么子 |
| --- | --- |
| `demo` | 准备隔离个演示，不访问 AWS。 |
| `profiles` | 列出 AWS CLI 个本地配置文件。 |
| `login --profile P --region R [--sso]` | 在浏览器里打开配置文件个认证。 |
| `identify --profile P --region R` | 通过 STS 核对配置文件个账户。 |
| `workspaces` | 列出已登记个密钥库。 |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | 验证会话之后，把 `-w` 指个密钥库连到一个账户、区域跟前缀上。 |
| `list` | 只列密钥个元数据。 |
| `compare --confirm` | 在内存里比较最多 60 个已关联个密钥，只显示重复个路径。 |
| `save CAMINHO [--expected-version N] [--stdin]` | 新建一个密钥，或者写一个新版本。读值个时候不回显。 |
| `history CAMINHO` | 列出各版本，不带值。 |
| `restore CAMINHO --version N --expected-version M --confirm` | 把一个旧版本复制成新版本。 |
| `projects` | 列出项目跟关联。 |
| `init` | 为 `-w`、`-p` 跟 `-e` 登记当前文件夹。 |
| `bind NOME=/caminho... [--replace]` | 添加关联。变更会撤销这个环境个授权。 |
| `unbind NOME...` | 去掉本地关联，不删密钥。 |
| `manifest write` / `manifest apply [--confirm]` | 写入或者应用当前文件夹个 `vault.toml`。 |
| `scan` | 列出当前文件夹里个 `.env` 文件，不打开它们。 |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | 显示导入预览。只有带 `--map` 跟 `--apply` 才写入。 |
| `doctor` | 指出缺失个名称跟旧版本。有待处理个事，退出码是 2。 |
| `export ARQUIVO --confirm` | 把值以明文写进一个新文件，权限受限。 |
| `backup ARQUIVO` | 对本地密钥库个所有版本做一份加密副本。 |
| `recover ARQUIVO` | 把一份副本恢复到空个本地密钥库里。 |
| `approve [--ttl-minutes N] -- COMANDO...` | 授权一条确切个命令，1 到 1440 分钟（默认 60）。 |
| `revoke -- COMANDO...` | 撤销一条确切个命令个授权。 |
| `run -- COMANDO...` | 运行一个已授权个任务。 |
| `audit` | 显示本地事件，不带值。 |
| `request NOME` | 在本地活动里登记一个请求，不授予访问。 |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | 通过 stdio 启动 MCP 服务器。见[智能体跟 MCP](agents.md)。 |

每个命令都接受 `--help`，里头有选项个完整说明。
