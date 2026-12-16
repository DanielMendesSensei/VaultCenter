# 入门

这份指南带你从第一次解锁走到程序拿到正确个密钥，大概十分钟。要是想先看应用跑起来，就先看[示例数据演示](#experimentar-com-dados-de-exemplo)。

## 新建本地密码 {#criar-a-senha-local}

在你个图形会话里打开 VaultCenter，新建一个至少 12 个字符个密码。它用来解锁窗口，也保护应用跟终端里个敏感操作。用过 0.1 版个人，还是用原来个密码进。

第一次打开，语言跟到系统走。要换，就用登录界面上个语言选择器，或者以后到 **设置** 里换。

## 保存第一个密钥 {#guardar-a-primeira-chave}

1. 在 **本地密钥库** 里打开 **密钥**，点 **新建密钥**。密钥库还是空个时候，按钮叫 **新建密钥**。
2. 在 **密钥库路径** 里取一个看得出用途个名字，比如 `/local/shared/model`。把值粘到 **密钥值** 里。
3. 保存。密钥就出现在列表里，版本是 `v1`。

以后要核对值，**显示密钥** 会显示内容 15 秒，**复制密钥** 会在 30 秒后试着清掉剪贴板里个副本。这两个操作都要输本地密码。

要整个文件一起带进来，用 **导入 .env 文件**。应用会列出名称、标出重复项，让你给每个变量选去处。原文件原样留得原处，导入也不会覆盖目标里已经存个不同个值。

!!! warning "密钥环要能用"
    在 Linux 上，密钥库用会话里个 Secret Service，比如 GNOME Keyring。要是应用提示密钥环不可用，就先解锁密钥环再试。见[问题排查](troubleshooting.md#chaveiro-indisponivel)。

## 把密钥关联到项目 {#ligar-a-chave-a-um-projeto}

1. 在 **项目** 里登记项目个文件夹跟环境，一般是 `dev`。
2. 点 **关联**，把程序要个名字（比如 `MODEL_KEY`）跟路径 `/local/shared/model` 对起来。
3. 想个话，在别个项目里再来一遍。同一个密钥在各个项目里可以用不同个名字。

| 项目 | 收到个变量 | 来源 |
| --- | --- | --- |
| 编辑器 | `MODEL_KEY` | `/local/shared/model` |
| 索引器 | `API_KEY` | `/local/shared/model` |

## 授权并运行 {#autorizar-e-executar}

VaultCenter 只把值交把你审查过个命令。授权之前，先核对可执行文件、文件夹跟参数。授权有时限，你一改文件夹或者项目个关联，它就自动失效。

在终端里，流程是这样个：

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

程序通过环境变量拿到值。密钥出了新版本，程序下次运行就拿到新版本。命令 `vaultcenter -p editor doctor` 会指出哪些还在用旧版本。详情见[终端里个 VaultCenter](cli.md#autorizar-e-executar)。

## 做第一份备份 {#criar-o-primeiro-backup}

打开 **设置 → 新建备份**，确定密码，再取一个至少 16 个字符个恢复口令。把 `.vcbackup` 文件放得另一台设备上，口令放得另一个地方。

!!! danger "光有密码恢复不了么子"
    值要靠存得系统密钥环里个密钥才解得开。要是原来个密钥环丢哒，又没得可以恢复个备份，VaultCenter 个密码是找不回这些值个。[本地密钥库指南](local-vault.md#criar-uma-copia)讲哒怎么测试恢复。

## 用示例数据试一哈 {#experimentar-com-dados-de-exemplo}

在第一个界面选 **使用示例数据试用**。演示用个是合成值，不调用 AWS，不打开机密文件，也不启动程序。

1. 选 **OpenAI**。两个项目用同一个密钥，名字不一样。
2. 点 **模拟轮换**。密钥个版本往前走一版，两个项目都标成过期。
3. 只在一个项目上点 **重新启动**。比较两边个版本，再打开 **历史记录** 来模拟一次恢复。

演示会在会话之间保存状态。终端里也有同样个场景：

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## 接下来 {#proximos-passos}

- 到[概念](concepts.md)里弄清应用里个词汇。
- 到 [AWS Parameter Store](aws.md) 里连上 AWS 账户，跟团队共用密钥。
- 到[智能体跟 MCP](agents.md) 里让 AI 智能体请求密钥，但看不到值。
- 到[轮换与提醒](rotation.md)里设置到期提醒。
