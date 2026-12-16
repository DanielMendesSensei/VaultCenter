---
title: 本地程序
---

# Linux 上个本地程序

可选个二进制文件 `vaultcenter-app` 启动跟本地密钥库里开发项目挂钩个程序。审核由密钥库个所有者在终端里做。这个权限独立于 MCP 个命令批准，也不会给 MCP 服务器添新工具。

## 使用之前 {#antes-de-usar}

只在个人会话里用，适配器个代码要你审查过。每个适配器是一个本地 Python 程序。它通过环境拿到变量个值。应用个代码跟子进程都可能碰到凭据。只选必要个名称，对用不着它们个子进程，要把变量从环境里清掉。同一用户下任何能运行启动器个进程，都可以请求一个已授权个配置。这个系统账户也要保护好。

启动器核对路径、文件夹个标识、关联、解释器、适配器，还有配置里列个文件。这个核对不会自动覆盖所有依赖，也防不了同一账户个别个进程同时换文件。用私有文件夹，不要用会运行没审查过个第三方代码个项目。网络隔离要在每个项目个校验器里自己实现。选项 `check` 会关掉标准输入、丢掉输出。

## 准备配置 {#preparar-um-perfil}

用 `cargo build --release --locked -p vaultcenter --bin vaultcenter-app` 编译。把二进制文件装到你个受保护个用户目录里。在 `~/.local/lib/vaultcenter/consumers/` 里建一个私有文件夹放你个适配器。每个文件个权限必须是 `0600` 或者 `0700`。系统个 Python 用 `-I -B` 运行这个文件。启动器跟适配器之间没得命令解释器。

把计划存得一个私有个 JSON 里，放得仓库外头。用真实个绝对路径。这个例子假定项目已经登记得 `dev` 环境里。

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

字段 `names` 缺了或者是空个，就包含所有关联。字段 `source` 指出初次比较用个文件。开着 `forward` 个时候，适配器用参数之前必须先校验。莫接受调用方选个任意程序、shell 命令、插件目录或者配置文件。参数里莫放凭据。

## 核对并授权 {#conferir-e-autorizar}

在本地批准个时候，输入 `ATIVAR`，再输 VaultCenter 个密码。输入个时候看不到字符。每次审核最多试三回，也可以让输入框留空，直接按 Enter 取消。

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

选项 `--compare` 会在登记授权之前，比对密钥库里跟原文件里关联个值。只要有一处不一样，整批都取消。一个有用个测试，是用一份私有个配置副本（去掉迁移过个行）来打开应用个加载器。确认结果之后，再把这些行从原文件里去掉。留一份加密副本，换哒之后再测一回。

要把平常用个配置也带上，就审核同一份计划，批准个时候不加 `--checks-only`。默认有效期是 24 小时。明确写上 `--until-revoked`，配置就一直授权到撤销或者关联变化为止。文件清理完哒，续期个时候就不用写 `--compare`。已固定个文件一有改动，运行就被拦住，要重新审核。

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

撤销只影响新个运行。已经在跑个进程可能还拿着以前个凭据，直到重启。这些配置不跟着密钥库个便携副本走。计划跟适配器要分开留着，恢复一份安装个时候要重新审查权限。

## 迁移之后补标识符 {#acrescentar-identificadores-depois-da-migracao}

要是一个公开个标识符跟测试凭据个文字一样，就保持不同个引用。这样换凭据个时候，标识符不会跟着变。准备一份计划，包含同一个项目、同一个文件夹、同一个源文件个全部配置。在 `approve` 之前用 `review`，并加选项 `--add-id=EXAMPLE_CLIENT_ID`。这个选项可以重复，用于以 `_CLIENT_ID` 或者 `_ACCESS_KEY_ID` 结尾个名称。每个变量在 `/local/<projeto>/dev/` 下得到一个自己个引用。

审核会显示名称跟目标。确认之前，文件必须保持不变。项目个新修订会让以前个授权失效，只登记批准过个配置。这个操作不会从源文件里删行。编辑文件之前，用干净个配置重复测试。改完哒，更新清单跟副本。
