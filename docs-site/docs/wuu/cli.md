---
title: 终端
---

# 终端里个 VaultCenter

二进制文件 `vaultcenter` 搭桌面应用用同样个目录、密码搭关联。勿写 `-w`，目标就是本机密钥库。碰着受保护个操作，密码由终端无回显读取。第一趟用受保护个操作个辰光，好以设置密码。元数据，搭有有效授权个任务个执行，窗口锁住个辰光仍旧可用。

完整个包里有两个可选程序。用 [`vaultcenter-rotate`](rotation.md) 处理已经批准个策略，并且管理一个 OpenAI 服务账号。用 [`vaultcenter-session`](temporary-sessions.md) 给一个任务授权临时个 AWS 凭据。勒 RPM 搭 DEB 包里，搿些程序放勒 `/usr/lib/vaultcenter/bin`。

## 本机密钥库 {#cofre-local}

勒项目文件夹里运行。备份包括所有本机密钥个全部版本。选一个勒项目外头个新文件。

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

勒密钥库是空个安装里，用 `vaultcenter recover "$HOME/VaultCenter.vcbackup"`。换电脑之前，先看 [恢复指南](local-vault.md)。

## 勿用 AWS 账号个测试 {#teste-sem-conta-aws}

勒仓库根目录里，用稳定版 Rust 安装 CLI。

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

配置文件 `demo` 里只有虚构个版本搭数据。命令 `simular` 更新被使用个版本，但是勿启动进程。演示会忽略 `save` 个输入，也拒绝读取搭导出密钥文件。

每条命令侪接受 `--help`。用 `--json`，每个结果输出一行 JSON。默认环境是 `dev`。AWS 账户搭演示要用 `-w` 明确选择，项目用 `-p` 选择。当前目录从来勿会自家决定一个账户。

## 连接一个账户 {#conectar-uma-conta}

下头个例子用个是虚构个名字。勒 AWS CLI v2 里配置一个配置文件，给侬个前缀最小个权限。用 IAM Identity Center 个话，加 `--sso`。要是配置文件用 `aws login`，就去脱搿个选项。拿 `ACCOUNT_ID` 设成预期账户个 12 位数字，连接之前，拿伊搭 `identify` 个结果比对一下。

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter 通过 STS 验证身份，并且拿引用限制勒选定个前缀里。AWS 配置文件搭 IAM 策略也要遵守搿个隔离。个人账户、公司，搭需要勿同访问级别个环境，用勿同个空间。

## 创建搭共享密钥 {#criar-e-compartilhar-uma-chave}

命令 `save` 无回显地问侬要值。勿要拿秘密放勒参数里。用 `--stdin`，由另外一个进程通过私有通道直接提供值。读取器会去脱结尾个一个换行，最多接受 4096 字节。普通个创建，要是路径已经存在，就会失败。

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

勒每个项目个文件夹里，每个环境用一趟 `init`。下头，第一段用勒编辑器个文件夹，第二段用勒索引器个文件夹。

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

同一个参数，勿同个应用好以用勿同个名字。`bind` 会合并引用。要改一个已有关联个路径，先检查来源，再用 `bind --replace NOME=/caminho`。只想删脱本机个关联，用 `unbind NOME`。文件夹或者关联一变，搿个环境个执行授权就会失效。

要排查已经存勒勿同路径里个重复项，用 `vaultcenter -w equipe compare --confirm`。确认之后，允许解密读取搿个账户里最多 60 个已关联个参数。比较勒内存里进行，只返回路径相同个分组。勿会自动替换任何引用。

## 导入搭导出 {#importar-e-exportar}

勒项目根目录，用 `scan` 列出本机文件个名字，用勿带 `--apply` 个 `import` 读取预览。检查名字、敏感数据个迹象搭重复项。按名字个分类只是审核个辅助。

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- 读取器接受 UTF-8 个普通文件，最大 1 MiB，最多 512 个变量，格式是 `.env`、`.env.sufixo` 搭 `nome.env`。导入要求文件勒项目里头。勿执行 shell，也勿展开变量。
- 要选多个变量，重复写 `--map`。带 `--apply` 个辰光，CLI 会重新读文件，勒写入个辰光核对搿次读取个一致性，并且用搿趟运行里个值。之前个预览勿会预留文件个版本。
- 目标里值相同，可以复用。值勿一样，就阻止导入。多次创建个中间碰着网络故障，可能会让一部分参数留勒 SSM 里。重试之前，先查 `list` 搭 `audit`。原来个文件勿会被改动。
- 只有程序要求磁盘浪有数据个辰光才导出。`vaultcenter -w equipe -p editor export .env.local --confirm` 会勒项目文件夹里创建一个新个纯文本文件，勒 Unix 浪权限是 `0600`。已有个文件勿会被替换。检查目录个权限搭 Git 个排除规则。

## 授权搭执行 {#autorizar-e-executar}

检查可执行文件、目录、脚本搭依赖。可以个话用绝对路径。批准一个包管理器，同时也就批准仔伊启动个代码。参数是本机登记个一部分，永远勿应该含有秘密。

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

批准个辰光，终端里要输入密码搭确认。默认有效 60 分钟，范围是 1 到 1440 分钟。调用个辰光，`--` 后头要重复写一模一样个命令搭参数。核心会检查版本、文件夹、关联，搭可执行文件个 SHA-256。解释器加载个脚本搭依赖，仍旧由侬自家负责。

要是三条数据流侪连勒交互终端浪，程序就拿到搿个终端。要是有一条被重定向，就用 [智能体](agents.md) 个受限模式：呒没输入输出，限制五分钟。程序个退出码勒 0 到 255 之间个辰光，命令 `run` 返回搿个退出码。

## 换密钥，找出使用方 {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

用历史记录里真实个编号。恢复会勒 SSM 里创建另外一个版本。服务勿提供勒检查搭写入之间个原子条件替换。碰着勿一致或者失败，重试之前先查历史记录。更新参数勿会勒外部服务商搿面创建或者撤销凭据。

诊断拿可用个参数搭 VaultCenter 记录个最近一趟执行作比较。新个密钥要到下趟启动程序个辰光，才会到程序手里。一切正常个辰光，`doctor` 退出码是 0；有缺失个名字或者旧版本，退出码是 2；查询失败，退出码是 1。

## 只搬运引用 {#transportar-apenas-referencias}

要勒当前文件夹里创建一个新个 `vault.toml`，运行 `vaultcenter -w equipe -p editor manifest write`。清单包括项目已登记个环境。只有一个环境个项目，文件可能是搿能个。

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

分享文件之前，先检查名字搭路径个敏感程度。文件里勿含值、本机个执行路径或者授权。勒另外一台机器浪，登记空间，进项目文件夹，再核对。

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

第二行会用文件当时个内容，替换 **搿个环境** 个本机关联。呒没任何命令会自动读取清单。批准执行之前，再检查一趟任务。

## 命令参考 {#referencia-de-comandos}

对所有命令侪有效个选项：

| 选项 | 作用 |
| --- | --- |
| `-w`, `--workspace` | 选密钥库。勿写个话，就是本机密钥库。AWS 搭演示一定要明确选择。 |
| `-p`, `--project` | 已经勒 VaultCenter 里登记个项目。 |
| `-e`, `--env` | 项目个环境。默认是 `dev`。 |
| `--json` | 每个结果一行 JSON，给脚本用。 |

| 命令 | 作用 |
| --- | --- |
| `demo` | 准备隔离个演示，勿访问 AWS。 |
| `profiles` | 列出本机 AWS CLI 个配置文件。 |
| `login --profile P --region R [--sso]` | 勒浏览器里打开配置文件个登录。 |
| `identify --profile P --region R` | 通过 STS 核对配置文件个账户。 |
| `workspaces` | 列出已登记个密钥库。 |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | 验证会话之后，拿 `-w` 个密钥库连到一个账户、区域搭前缀。 |
| `list` | 只列出密钥个元数据。 |
| `compare --confirm` | 勒内存里比较最多 60 把已关联个密钥，只显示重复个路径。 |
| `save CAMINHO [--expected-version N] [--stdin]` | 创建密钥或者写入新版本。无回显读取值。 |
| `history CAMINHO` | 列出版本，勿含值。 |
| `restore CAMINHO --version N --expected-version M --confirm` | 拿旧版本拷贝成新版本。 |
| `projects` | 列出项目搭关联。 |
| `init` | 为 `-w`、`-p` 搭 `-e` 登记当前文件夹。 |
| `bind NOME=/caminho... [--replace]` | 增加关联。修改会撤销搿个环境个授权。 |
| `unbind NOME...` | 删脱本机关联，勿删密钥。 |
| `manifest write` / `manifest apply [--confirm]` | 写入或者应用当前文件夹个 `vault.toml`。 |
| `scan` | 列出当前文件夹里个 `.env` 文件，勿打开伊拉。 |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | 显示导入预览。只有带 `--map` 搭 `--apply` 才会写入。 |
| `doctor` | 指出缺失个名字搭旧版本。有待处理个事体，退出码是 2。 |
| `export ARQUIVO --confirm` | 拿值以纯文本写进一个新文件，权限受限。 |
| `backup ARQUIVO` | 创建本机密钥库所有版本个加密备份。 |
| `recover ARQUIVO` | 拿备份恢复到空个本机密钥库。 |
| `approve [--ttl-minutes N] -- COMANDO...` | 授权一条确切个命令，1 到 1440 分钟（默认 60）。 |
| `revoke -- COMANDO...` | 撤销一条确切命令个授权。 |
| `run -- COMANDO...` | 执行已授权个任务。 |
| `audit` | 显示本机事件，勿含值。 |
| `request NOME` | 勒本机活动里登记一个请求，勿授予访问权限。 |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | 通过 stdio 启动 MCP 服务器。见 [智能体搭 MCP](agents.md)。 |

每条命令侪接受 `--help`，里头有选项个完整说明。
