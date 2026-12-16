---
title: 本地程序
---

# Linux 上的本地程序

可选的二进制文件 `vaultcenter-app` 会启动与本地密钥库中的开发项目相关联的程序。审核由密钥库的所有者在终端中完成。这项权限独立于 MCP 命令的批准，也不会给 MCP 服务器增加工具。

## 使用之前 {#antes-de-usar}

只在个人会话中使用，并且只配合你审查过代码的适配器。每个适配器都是一个本地 Python 程序，它通过环境变量接收这些变量的值。应用代码及其子进程都可能接触到凭据。请只选择必要的名称，并把这些变量从不需要它们的子进程环境中移除。同一用户下任何能运行启动器的进程，都可以请求一个已授权的配置。请同时保护好这个系统账户。

启动器会检查路径、文件夹标识、关联、解释器、适配器以及配置中列出的文件。这种检查不会自动覆盖所有依赖，也无法阻止同一账户下的其他进程同时更换文件。请使用私有文件夹，并避免运行未经审查的第三方代码的项目。网络隔离需要在每个项目的验证器中实现。选项 `check` 会关闭标准输入并丢弃输出。

## 准备配置 {#preparar-um-perfil}

用 `cargo build --release --locked -p vaultcenter --bin vaultcenter-app` 编译。把二进制文件安装在受保护的个人文件夹中。在 `~/.local/lib/vaultcenter/consumers/` 中为你的适配器创建一个私有文件夹。每个文件的权限必须是 `0600` 或 `0700`。系统的 Python 会用 `-I -B` 执行该文件。启动器与适配器之间没有命令解释器。

请把计划保存在仓库之外的私有 JSON 文件中。使用真实的绝对路径。示例假设项目已经在 `dev` 环境中登记。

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

缺少或为空的 `names` 字段表示包含所有关联。`source` 字段指明初次比较所用的文件。启用 `forward` 时，适配器在使用参数之前必须先验证它们。永远不要接受调用方选定的任意程序、shell 命令、插件目录或配置文件。参数中不要包含凭据。

## 检查并授权 {#conferir-e-autorizar}

在本地批准时，输入 `ATIVAR` 并使用 VaultCenter 的密码。输入内容是隐藏的。每次审核最多可以尝试三次，也可以在字段为空时按 Enter 取消。

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

选项 `--compare` 会在登记授权之前，核对密钥库和原文件中的已关联的值。只要有差异，整批就会被取消。一次有用的测试，应当用一份去掉了已迁移行的私有配置副本来打开应用的加载器。把这些行从原文件中删除之前，请先检查结果。保留一份加密副本，并在更换之后重复测试。

要纳入日常使用的配置，请审核同一个计划，并在不带 `--checks-only` 的情况下批准。默认有效期是 24 小时。显式选项 `--until-revoked` 会让这些配置一直保持授权，直到被撤销或关联发生变化。文件清理完成之后，续期时请省略 `--compare`。已固定的文件一旦改变，就无法执行，直到重新审核。

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

撤销只影响新的运行。现有的进程可能继续使用之前的凭据，直到重启。这些配置不会随密钥库的便携副本一起迁移。请把计划和适配器分开保存，并在恢复安装时检查权限。

## 迁移后添加标识符 {#acrescentar-identificadores-depois-da-migracao}

当一个公开标识符与测试凭据的文本相同时，请保持引用各自独立。这样更换凭据就不会改变标识符。请准备一个计划，包含同一个项目的所有配置、同一个文件夹和同一个源文件。在使用选项 `--add-id=EXAMPLE_CLIENT_ID` 的 `approve` 之前，先使用 `review`。该选项可以重复使用，适用于以 `_CLIENT_ID` 或 `_ACCESS_KEY_ID` 结尾的名称。每个变量都会在 `/local/<projeto>/dev/` 下获得自己的引用。

审核会显示名称和目标。在确认之前，文件必须保持不变。项目的新修订会使之前的授权失效，并且只登记已批准的配置。该操作不会从源文件中删除行。编辑文件之前，请用干净的配置重复测试。变更之后，请更新清单和副本。
