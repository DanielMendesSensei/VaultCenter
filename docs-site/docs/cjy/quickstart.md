# 快速上手

这篇指南带你从第一次解锁走到程序拿到正确嘞密钥，大概十分钟。要是想先看看应用跑起来啥样，就从[示例数据演示](#experimentar-com-dados-de-exemplo)开始。

## 创建本机密码 {#criar-a-senha-local}

在图形会话里打开 VaultCenter，创建一个至少 12 个字符嘞密码。它用来解锁窗口，也保护应用和终端里嘞敏感操作。用过 0.1 版嘞人，还是用原来嘞密码登录。

第一次打开嘞时候，语言跟系统保持一致。要换嘞话，在登录界面用语言选择器，或者以后到 **设置** 里改。

## 存第一把密钥 {#guardar-a-primeira-chave}

1. 在 **本机密钥库** 里打开 **密钥**，点 **新建密钥**。密钥库还是空嘞时候，按钮也叫 **新建密钥**。
2. 在 **密钥库路径** 里起个能说明这把密钥用途嘞名字，比如 `/local/shared/model`。把值粘贴到 **密钥值** 里。
3. 保存。这把密钥会出现在列表里，版本是 `v1`。

以后想核对值嘞话，**查看密钥** 会显示内容 15 秒，**复制密钥** 会在 30 秒后尝试清空剪贴板里嘞副本。这两个操作都要输入本机密码。

要整个文件导进来，用 **导入 .env 文件**。应用会列出变量名，标出重复嘞，让你给每个变量选去处。原文件还留在原地，导入时要是遇到已存着嘞不同值，会拒绝覆盖。

!!! warning "密钥环得能用"
    在 Linux 上，密钥库用嘞是会话里嘞 Secret Service，比如 GNOME Keyring。要是应用提示密钥环用不了，先解锁密钥环再试一遍。见[问题排查](troubleshooting.md#chaveiro-indisponivel)。

## 把密钥关联到项目 {#ligar-a-chave-a-um-projeto}

1. 在 **项目** 里登记项目文件夹和环境，一般是 `dev`。
2. 点 **关联**，把程序要嘞名字（比如 `MODEL_KEY`）跟路径 `/local/shared/model` 对上。
3. 想嘞话，在另一个项目里再做一遍。同一把密钥，每个项目可以用不同嘞名字。

| 项目 | 收到嘞变量 | 来源 |
| --- | --- | --- |
| 编辑器 | `MODEL_KEY` | `/local/shared/model` |
| 索引器 | `API_KEY` | `/local/shared/model` |

## 授权并执行 {#autorizar-e-executar}

VaultCenter 只把值交给你审查过嘞命令。授权前先核对可执行文件、文件夹和参数。授权有时限，你一改文件夹或者项目嘞关联，它就自己失效咧。

在终端里嘞流程是这样嘞：

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

程序通过环境变量拿到这些值。密钥有咧新版本，程序下回执行就拿到新版本。命令 `vaultcenter -p editor doctor` 会指出哪个还在用旧版本。详细说明见[终端里嘞 VaultCenter](cli.md#autorizar-e-executar)。

## 创建第一份备份 {#criar-o-primeiro-backup}

打开 **设置 → 创建备份**，确认密码，再选一个至少 16 个字符嘞恢复口令。把 `.vcbackup` 文件存在另一台设备上，口令放在别嘞地方。

!!! danger "光有密码恢复不了任何东西"
    这些值靠存在系统密钥环里嘞密钥。要是原来嘞密钥环丢咧，又没有能恢复嘞备份，VaultCenter 嘞密码也找不回这些值。怎么测试恢复，见[本机密钥库指南](local-vault.md#criar-uma-copia)。

## 用示例数据试用 {#experimentar-com-dados-de-exemplo}

在第一个界面选 **使用示例数据试用**。演示用嘞是合成嘞值，不调用 AWS，不打开机密文件，也不启动程序。

1. 选 **OpenAI**。两个项目用同一把密钥，只是名字不一样。
2. 点 **模拟轮换**。密钥嘞版本往前走一版，两个项目都被标成已过期。
3. 只在一个项目上点 **重新启动**。对比版本，再打开 **历史记录** 模拟一回恢复。

演示会在会话之间保留状态。终端里也有同样嘞场景：

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## 接下来 {#proximos-passos}

- 在[基本概念](concepts.md)里弄清应用里用嘞词。
- 连上 AWS 账户，跟团队共用密钥，见 [AWS Parameter Store](aws.md)。
- 让 AI 智能体申请密钥但看不到值，见[智能体与 MCP](agents.md)。
- 设置到期提醒，见[轮换与提醒](rotation.md)。
