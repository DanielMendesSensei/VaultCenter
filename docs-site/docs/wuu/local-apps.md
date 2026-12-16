---
title: 本机程序
---

# Linux 浪个本机程序

可选个二进制文件 `vaultcenter-app`，启动搭本机密钥库里开发项目关联个程序。审核由密钥库个所有者勒终端里做。搿个权限搭 MCP 个命令批准是互相独立个，也勿会给 MCP 服务器增加工具。

## 使用之前 {#antes-de-usar}

只勒个人会话里用，并且用侬检查过代码个适配器。每个适配器是一个本机个 Python 程序。伊通过环境收到变量个值。应用个代码搭子进程可能访问凭据。只选需要个名字，并且勒用勿着搿些变量个子进程环境里去脱伊拉。同一个用户下，任何能执行启动器个进程，侪好以请求一个已授权个配置。搿个系统账户也要保护好。

启动器核对路径、文件夹个身份、关联、解释器、适配器，搭配置里列出个文件。搿个核对勿会自动覆盖所有依赖，也勿会阻止同一个账户个另外一个进程同时替换文件。用私有文件夹，勿要用会执行未经检查个第三方代码个项目。网络隔离要勒每个项目个校验器里自家实现。选项 `check` 会关脱标准输入，并且丢弃输出。

## 准备一个配置 {#preparar-um-perfil}

用 `cargo build --release --locked -p vaultcenter --bin vaultcenter-app` 编译。拿二进制文件装勒受保护个个人文件夹里。勒 `~/.local/lib/vaultcenter/consumers/` 里建一个私有文件夹，放侬个适配器。每个文件个权限要是 `0600` 或者 `0700`。系统个 Python 用 `-I -B` 执行文件。启动器搭适配器之间呒没命令解释器。

拿计划存勒仓库外头个私有 JSON 里。用真实个绝对路径。例子假定项目已经登记勒 `dev` 环境里。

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

字段 `names` 缺失或者为空，就包括所有关联。字段 `source` 指定第一趟比较用个文件。打开 `forward` 个辰光，适配器勒用参数之前，必须先验证参数。勿要接受任意程序、shell 命令、插件目录，或者由调用方选个配置文件。参数里勿要放凭据。

## 核对搭授权 {#conferir-e-autorizar}

勒本机批准个辰光，输入 `ATIVAR`，再用 VaultCenter 个密码。输入内容是隐藏个。每趟审核好以试最多三趟，也好以勒输入框为空个辰光按 Enter 取消。

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

选项 `--compare` 勒登记授权之前，核对密钥库里搭原来个文件里已关联个值。有一点勿一样，整批就取消。一个有用个测试，应该用一份私有个配置拷贝（去脱已经迁移个行），打开应用个加载器。从原件里去脱搿些行之前，先核对结果。保存一份加密备份，换了之后再测一趟。

要包括日常使用个配置，检查同一份计划，勿带 `--checks-only` 批准。默认有效期是 24 小时。明确个选项 `--until-revoked` 让配置一直保持授权，直到被撤销或者关联变了。文件清理完之后，续期个辰光勿要带 `--compare`。固定个文件一变，就阻止执行，要重新审核。

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

撤销只影响新个执行。已经勒跑个进程，可能继续用之前个凭据，直到重启。配置勿跟牢密钥库个便携备份走。计划搭适配器要分开保存，恢复安装个辰光再检查权限。

## 迁移之后增加标识符 {#acrescentar-identificadores-depois-da-migracao}

要是一个公开个标识符，搭一个测试凭据个文本一样，保持两个引用勿同。搿能换凭据个辰光，标识符勿会变。准备一份计划，包括同一个项目个所有配置、同一个文件夹，搭同一个来源文件。先用 `review`，再用 `approve`，带选项 `--add-id=EXAMPLE_CLIENT_ID`。搿个选项好以重复写，用勒以 `_CLIENT_ID` 或者 `_ACCESS_KEY_ID` 结尾个名字。每个变量勒 `/local/<projeto>/dev/` 里得到自家个引用。

审核会显示名字搭目标。确认之前，文件要保持勿变。项目个新版本会让之前个授权失效，并且只登记已经批准个配置。搿个操作勿会从来源文件里删脱行。编辑文件之前，用清理过个配置再测一趟。变更之后，更新清单搭备份。
