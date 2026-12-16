---
title: 本地程序
---

# Linux 上嘞本地程序

可选嘞二进制程序 `vaultcenter-app` 启动跟本机密钥库里开发项目挂着嘞程序。审核由密钥库嘞主人在终端里做。这个权限跟 MCP 嘞命令批准各管各嘞，也不会给 MCP 服务器添工具。

## 用之前 {#antes-de-usar}

只在个人会话里用，而且适配器嘞代码得是你自己审查过嘞。每个适配器都是一个本地嘞 Python 程序，通过环境变量拿到变量嘞值。应用嘞代码和子进程都有可能接触到凭据。只选必要嘞名字，不用这些变量嘞子进程，要把它们从环境里去掉。同一个用户下，任何能执行启动器嘞进程，都可以申请一个已授权嘞配置。这个系统账户也要保护好。

启动器会核对路径、文件夹嘞身份、关联、解释器、适配器，还有配置里列出嘞文件。这个核对不会自动覆盖所有依赖，也拦不住同一账户下嘞别嘞进程同时换文件。用私有文件夹，别用会执行没审查过嘞第三方代码嘞项目。网络隔离得在每个项目嘞校验器里自己实现。`check` 选项会关掉标准输入，丢掉输出。

## 准备配置 {#preparar-um-perfil}

用 `cargo build --release --locked -p vaultcenter --bin vaultcenter-app` 编译。把二进制程序装到你个人受保护嘞文件夹里。在 `~/.local/lib/vaultcenter/consumers/` 里建一个私有文件夹，放你嘞适配器。每个文件嘞权限都得是 `0600` 或者 `0700`。系统嘞 Python 用 `-I -B` 来执行这个文件。启动器和适配器之间没有命令解释器。

把方案存在一个私有嘞 JSON 里，放在仓库外头。用真实嘞绝对路径。这个例子假定项目已经登记在 `dev` 环境里。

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

`names` 字段没有或者是空嘞，就包括所有关联。`source` 字段指明第一次比较用嘞文件。`forward` 开着嘞时候，适配器用参数之前必须先校验。千万别接受任意程序、shell 命令、插件目录，或者调用方指定嘞配置文件。参数里不要放凭据。

## 核对并授权 {#conferir-e-autorizar}

在本地批准嘞时候，输入 `ATIVAR`，再输 VaultCenter 嘞密码。输入嘞时候不显示。每次审核最多试三回，也可以让输入框空着按 Enter 取消。

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

`--compare` 选项会在登记授权之前，比对密钥库里和原文件里关联嘞值。只要有一处不一样，整批就取消。一个有用嘞测试，是用一份私有嘞配置副本（去掉已迁移嘞那些行）打开应用嘞加载器。把这些行从原文件里删掉之前，先核对结果。留一份加密嘞副本，换咧密钥以后再测一回。

要把日常用嘞配置也包括进来，审核同一份方案，批准嘞时候不带 `--checks-only`。默认有效期是 24 小时。显式嘞 `--until-revoked` 选项让这些配置一直保持授权，直到撤销或者关联变咧。文件清理完以后，续期嘞时候不带 `--compare`。已固定嘞文件一改，就不能执行，得重新审核。

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

撤销只影响新嘞执行。已经在跑嘞进程可能还带着原来嘞凭据，直到重启。这些配置不会跟着密钥库嘞便携副本走。方案和适配器分开保管，恢复一套安装嘞时候要重新审核权限。

## 迁移以后补加标识符 {#acrescentar-identificadores-depois-da-migracao}

一个公开嘞标识符，要是跟测试凭据嘞文字一模一样，就让引用保持分开。这样换凭据嘞时候，标识符不会跟着变。准备一份方案，包含同一个项目嘞所有配置、同一个文件夹和同一个来源文件。先 `review`，再用 `--add-id=EXAMPLE_CLIENT_ID` 选项 `approve`。这个选项可以重复用，匹配以 `_CLIENT_ID` 或者 `_ACCESS_KEY_ID` 结尾嘞名字。每个变量在 `/local/<projeto>/dev/` 下得到自己嘞引用。

审核会显示名称和去处。确认之前，文件得保持不变。项目嘞新审核会让先前嘞授权失效，只登记批准过嘞配置。这个操作不会从来源文件里删行。编辑文件之前，用干净嘞配置把测试再跑一遍。改完以后，更新清单和副本。
