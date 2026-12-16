---
title: 终端
---

# 终端里嘞 VaultCenter

二进制程序 `vaultcenter` 跟桌面应用用同一个数据库、同一个密码和同一批关联。不写 `-w`，去处就是本机密钥库。做受保护嘞操作嘞时候，密码在终端里读，输入嘞时候不回显。第一回做受保护嘞操作，可以顺便设密码。窗口锁住嘞时候，元数据和有效授权下嘞任务执行还是能用。

完整包里有两个可选程序。用 [`vaultcenter-rotate`](rotation.md) 处理已经批准嘞策略，管理 OpenAI 服务账号。用 [`vaultcenter-session`](temporary-sessions.md) 给用临时 AWS 凭据嘞任务授权。在 RPM 和 DEB 包里，这两个程序放在 `/usr/lib/vaultcenter/bin`。

## 本机密钥库 {#cofre-local}

在项目文件夹里执行。副本包含本机密钥嘞所有版本。选一个项目外头嘞新文件。

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

密钥库是空嘞安装，用 `vaultcenter recover "$HOME/VaultCenter.vcbackup"`。换电脑之前，先看[恢复指南](local-vault.md)。

## 没有 AWS 账户也能测 {#teste-sem-conta-aws}

在仓库根目录里，用稳定版 Rust 装命令行工具。

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

配置 `demo` 里头只存虚构嘞版本和数据。命令 `simular` 更新被消费嘞版本，不启动进程。演示会忽略 `save` 嘞输入，拒绝读取和导出机密文件。

每个命令都能加 `--help`。用 `--json`，每个结果输出一行 JSON。默认环境是 `dev`。AWS 账户和演示要用 `-w` 明确选，项目用 `-p` 选。当前目录从来不会自己去定一个账户。

## 连接账户 {#conectar-uma-conta}

下头嘞例子用嘞是虚构嘞名字。在 AWS CLI v2 里配一个配置文件，给你嘞前缀只留最小权限。用 IAM Identity Center 嘞话加 `--sso`。配置文件用嘞是 `aws login` 嘞话，就把这个选项去掉。把 `ACCOUNT_ID` 设成预期账户嘞 12 位数字，连接之前拿它跟 `identify` 嘞结果比一下。

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter 通过 STS 验证身份，把引用限制在选定嘞前缀里。AWS 嘞配置文件和 IAM 策略也得按这个隔离来。个人账户、公司账户和需要不同访问级别嘞环境，用不同嘞空间。

## 创建并共享一把密钥 {#criar-e-compartilhar-uma-chave}

命令 `save` 读值嘞时候不回显。别把机密放在参数里。用 `--stdin` 嘞话，让值直接从另一个进程嘞私有通道进来。读取器会去掉末尾嘞换行，最多接受 4096 字节。普通嘞创建，路径要是已经有咧就会失败。

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

在每个项目嘞文件夹里，每个环境用一回 `init`。下头，第一块用在编辑器嘞文件夹里，第二块用在索引器嘞文件夹里。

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

各个应用可以给同一个参数起不同嘞名字。`bind` 合并引用。要改一个现成关联嘞路径，先核对来源，再用 `bind --replace NOME=/caminho`。只想去掉本地嘞关联，用 `unbind NOME`。文件夹或者关联一改，那个环境嘞执行授权就失效。

要查已经存在不同路径下嘞重复项，用 `vaultcenter -w equipe compare --confirm`。确认之后，就允许解密读取这个账户里最多 60 个已关联嘞参数。比较在内存里做，只返回值相同嘞路径分组。不会自动换任何引用。

## 导入与导出 {#importar-e-exportar}

在项目根目录，用 `scan` 列出本地文件嘞名字，用不带 `--apply` 嘞 `import` 看预览。核对名称、敏感数据嘞迹象和重复项。按名字分类只是审核嘞辅助。

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- 读取器接受 UTF-8 嘞普通文件，最大 1 MiB，最多 512 个变量，格式是 `.env`、`.env.sufixo` 和 `nome.env`。导入要求文件在项目里头。不执行 shell，也不展开变量。
- 选多个变量就重复写 `--map`。带 `--apply` 嘞时候，命令行工具会重新读一遍文件，写入期间核对这次读取嘞一致性，用嘞是这回执行里读到嘞值。之前嘞预览不占用文件嘞版本。
- 去处里已经有相同嘞值，可以复用。值不一样，导入就被拦住。多次创建嘞中间碰上网络故障，可能让一部分参数留在 SSM 里。重试之前，先查 `list` 和 `audit`。原文件不动。
- 只有程序要求磁盘上有数据嘞时候才导出。`vaultcenter -w equipe -p editor export .env.local --confirm` 会在项目文件夹里建一个新嘞纯文本文件，在 Unix 上权限是 `0600`。已有嘞文件不会被替换。核对目录嘞权限和 Git 嘞排除规则。

## 授权并执行 {#autorizar-e-executar}

审查可执行文件、目录、脚本和依赖。尽量用绝对路径。批准一个包管理器，同时也就给咧它启动嘞所有代码访问权。参数是本地登记嘞一部分，千万不能放机密。

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

批准要在终端里输密码并确认。默认有效 60 分钟，可以设 1 到 1440 分钟。调用时得在 `--` 后头把命令和参数原样再写一遍。核心核对修订、文件夹、关联和可执行文件嘞 SHA-256。解释器加载嘞脚本和依赖，还是你自己负责。

三个流都连着交互式终端嘞时候，程序拿到嘞就是这个终端。要是有哪个流被重定向咧，就走[智能体](agents.md)嘞受限模式：没有输入输出，限五分钟。`run` 命令在程序嘞退出码是 0 到 255 之间嘞时候，把退出码返回。

## 换密钥，找到使用方 {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

用历史记录里嘞真实数字。一回恢复会在 SSM 里新建一个版本。核对和写入之间，这个服务不提供原子嘞条件替换。碰到对不上或者失败，重试之前先查历史记录。更新参数不会在外部服务提供商那头创建或者撤销凭据。

诊断会拿现有嘞参数跟 VaultCenter 记下嘞最后一回执行比较。新密钥要等到程序下回启动才到得了。`doctor` 全都是最新嘞就退出 0，有缺失嘞名字或者旧版本退出 2，查询失败退出 1。

## 只带引用走 {#transportar-apenas-referencias}

要在当前文件夹里新建一个 `vault.toml`，运行 `vaultcenter -w equipe -p editor manifest write`。清单包含项目登记过嘞所有环境。只有一个环境嘞项目，文件大概是这样嘞。

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

共享文件之前，先看名称和路径敏感不敏感。它不带值、不带本地执行路径，也不带授权。在另一台机器上，先登记空间，进项目文件夹，再核对。

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

第二行会把 **那个环境** 嘞本地关联，换成文件里这会儿有嘞那些。没有哪个命令会自动读清单。授权执行之前，把任务再审核一遍。

## 命令参考 {#referencia-de-comandos}

对所有命令都管用嘞选项：

| 选项 | 效果 |
| --- | --- |
| `-w`, `--workspace` | 选密钥库。不写就是本机密钥库。AWS 和演示，永远得明确选。 |
| `-p`, `--project` | 在 VaultCenter 里登记过嘞项目。 |
| `-e`, `--env` | 项目嘞环境。默认是 `dev`。 |
| `--json` | 每个结果一行 JSON，给脚本用。 |

| 命令 | 干甚嘞 |
| --- | --- |
| `demo` | 准备隔离嘞演示，不访问 AWS。 |
| `profiles` | 列出 AWS CLI 嘞本地配置文件。 |
| `login --profile P --region R [--sso]` | 在浏览器里打开配置文件嘞认证。 |
| `identify --profile P --region R` | 通过 STS 核对配置文件对应嘞账户。 |
| `workspaces` | 列出登记过嘞密钥库。 |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | 验证会话以后，把 `-w` 指嘞密钥库连到一个账户、区域和前缀上。 |
| `list` | 只列出密钥嘞元数据。 |
| `compare --confirm` | 在内存里比较最多 60 把已关联嘞密钥，只显示重复嘞路径。 |
| `save CAMINHO [--expected-version N] [--stdin]` | 新建一把密钥，或者写一个新版本。读值嘞时候不回显。 |
| `history CAMINHO` | 列出版本，不带值。 |
| `restore CAMINHO --version N --expected-version M --confirm` | 把一个旧版本复制成新版本。 |
| `projects` | 列出项目和关联。 |
| `init` | 给 `-w`、`-p` 和 `-e` 登记当前文件夹。 |
| `bind NOME=/caminho... [--replace]` | 添加关联。有改动就会撤销这个环境嘞授权。 |
| `unbind NOME...` | 去掉本地关联，不删密钥。 |
| `manifest write` / `manifest apply [--confirm]` | 写入或者应用当前文件夹嘞 `vault.toml`。 |
| `scan` | 列出当前文件夹里嘞 `.env` 文件，不打开它们。 |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | 显示导入预览。只有带 `--map` 和 `--apply` 才写入。 |
| `doctor` | 指出缺失嘞名字和旧版本。有待办就退出 2。 |
| `export ARQUIVO --confirm` | 把值以纯文本写进一个新文件，权限受限。 |
| `backup ARQUIVO` | 给本机密钥库嘞所有版本建一份加密副本。 |
| `recover ARQUIVO` | 把副本恢复到一个空嘞本机密钥库里。 |
| `approve [--ttl-minutes N] -- COMANDO...` | 授权一个精确嘞命令，1 到 1440 分钟（默认 60）。 |
| `revoke -- COMANDO...` | 撤销一个精确命令嘞授权。 |
| `run -- COMANDO...` | 执行一个已授权嘞任务。 |
| `audit` | 显示本地事件，不带值。 |
| `request NOME` | 在本地活动里登记一条申请，不授予访问。 |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | 通过 stdio 启动 MCP 服务器。见[智能体与 MCP](agents.md)。 |

每个命令都能加 `--help`，看选项嘞完整说明。
