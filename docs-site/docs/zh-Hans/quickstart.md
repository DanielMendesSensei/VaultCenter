# 快速入门

本指南带你从第一次解锁一直走到程序拿到正确的密钥，大约十分钟。如果想先看看应用的实际效果，可以从[示例数据演示](#experimentar-com-dados-de-exemplo)开始。

## 创建本地密码 {#criar-a-senha-local}

在图形会话中打开 VaultCenter，创建一个至少 12 个字符的密码。它用来解锁窗口，并保护应用和终端中的敏感操作。之前用过 0.1 版的用户，继续使用原来的密码即可。

首次打开时，语言跟随系统。要更改语言，可以在登录界面使用语言选择器，之后也可以在 **设置** 中更改。

## 保存第一个密钥 {#guardar-a-primeira-chave}

1. 在 **本地密钥库** 中打开 **密钥**，点击 **新建密钥**。密钥库为空时，这个按钮叫 **创建密钥**。
2. 在 **密钥库路径** 中选一个能说明密钥用途的名称，例如 `/local/shared/model`，然后把值粘贴到 **密钥值**。
3. 保存。密钥会以版本 `v1` 出现在列表中。

之后要核对值时，**显示密钥** 会展示内容 15 秒，**复制密钥** 会在 30 秒后尝试清除剪贴板中的副本。这两个操作都需要本地密码。

要导入整个文件，请使用 **导入 .env 文件**。应用会列出变量名、标出重复项，并让你为每个变量选择目标。原文件保持不变，而且如果目标中已有不同的值，导入会拒绝覆盖。

!!! warning "密钥环必须可用"
    在 Linux 上，密钥库使用会话中的 Secret Service，例如 GNOME Keyring。如果应用提示密钥环不可用，请先解锁密钥环再重试。参见[故障排除](troubleshooting.md#chaveiro-indisponivel)。

## 把密钥关联到项目 {#ligar-a-chave-a-um-projeto}

1. 在 **项目** 中登记项目文件夹和环境，通常是 `dev`。
2. 点击 **关联**，把程序期望的名称（例如 `MODEL_KEY`）与路径 `/local/shared/model` 关联起来。
3. 如有需要，在另一个项目中重复这一步。同一个密钥在不同项目中可以使用不同的名称。

| 项目 | 收到的变量 | 来源 |
| --- | --- | --- |
| 编辑器 | `MODEL_KEY` | `/local/shared/model` |
| 索引器 | `API_KEY` | `/local/shared/model` |

## 授权并运行 {#autorizar-e-executar}

VaultCenter 只把值交给你审查过的命令。授权之前，请检查可执行文件、文件夹和参数。授权有时限，并且在项目的文件夹或关联发生变化时自动失效。

在终端中的流程如下：

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

程序通过环境变量接收这些值。密钥有了新版本后，程序在下一次运行时就会拿到新版本。命令 `vaultcenter -p editor doctor` 会指出哪些程序仍在使用旧版本。详细说明见[在终端使用 VaultCenter](cli.md#autorizar-e-executar)。

## 创建第一个备份 {#criar-o-primeiro-backup}

打开 **设置 → 创建备份**，确认密码，并选择一个至少 16 个字符的恢复口令。把 `.vcbackup` 文件保存在另一台设备上，把口令保存在别的地方。

!!! danger "只有密码无法恢复任何内容"
    这些值依赖保存在系统密钥环中的密钥。如果原来的密钥环丢失，又没有可恢复的备份，VaultCenter 的密码无法把值找回来。[本地密钥库指南](local-vault.md#criar-uma-copia)说明了如何测试恢复。

## 使用示例数据试用 {#experimentar-com-dados-de-exemplo}

在第一个界面选择 **使用示例数据试用**。演示使用合成的值，不会调用 AWS，不会打开密钥文件，也不会启动程序。

1. 选择 **OpenAI**。两个项目以不同的名称使用同一个密钥。
2. 点击 **模拟轮换**。密钥的版本前进，两个项目都被标记为已过时。
3. 只在其中一个项目上点击 **重新启动**。比较版本，再打开 **历史记录** 来模拟一次恢复。

演示会在多次会话之间保留状态。终端里也有同样的场景：

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## 下一步 {#proximos-passos}

- 在[概念](concepts.md)中了解应用里的术语。
- 在 [AWS Parameter Store](aws.md) 中连接 AWS 账户，与团队共享密钥。
- 在[智能体与 MCP](agents.md) 中让 AI 智能体在看不到值的情况下请求密钥。
- 在[轮换与提醒](rotation.md)中设置到期提醒。
