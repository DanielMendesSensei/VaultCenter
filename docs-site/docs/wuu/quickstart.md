# 快速上手

搿份指南带侬从第一趟解锁，一直到程序拿到对个密钥，大概十分钟。要是侬想先看看应用实际个样子，可以先从 [使用示例数据个演示](#experimentar-com-dados-de-exemplo) 开始。

## 创建本机密码 {#criar-a-senha-local}

勒图形会话里打开 VaultCenter，创建一个至少 12 个字符个密码。伊用来解锁窗口，也保护应用搭终端里个敏感操作。以前用 0.1 版个人，用原来个密码登录就可以。

第一趟打开个辰光，语言跟牢系统走。要换个话，用登录界面浪个语言选择器，或者之后勒 **设置** 里改。

## 保存第一把密钥 {#guardar-a-primeira-chave}

1. 勒 **本机密钥库** 里，打开 **密钥**，点 **新建密钥**。密钥库空个辰光，搿只按钮个名字也是 **新建密钥**。
2. 勒 **密钥库路径** 里，起一个讲得清楚密钥用处个名字，比如 `/local/shared/model`。拿值粘贴到 **密钥值** 里。
3. 保存。密钥就会出现勒列表里，版本是 `v1`。

后头要核对值个话，**显示密钥** 会拿内容显示 15 秒，**拷贝密钥** 会勒 30 秒之后试着清脱剪贴板里个拷贝。搿两个操作侪要输入本机密码。

要整个文件一道导入，用 **导入 .env 文件**。应用会列出变量名，标出重复个，让侬自家决定每个变量放到阿里。原来个文件原地勿动，而且如果密钥库里已经存仔勿一样个值，导入会拒绝覆盖。

!!! warning "密钥环一定要可用"
    勒 Linux 浪，密钥库用会话里个 Secret Service，比如 GNOME Keyring。要是应用提示密钥环勿可用，先拿密钥环解锁，再重试。见 [故障排查](troubleshooting.md#chaveiro-indisponivel)。

## 拿密钥关联到项目 {#ligar-a-chave-a-um-projeto}

1. 勒 **项目** 里，登记项目个文件夹搭环境，一般是 `dev`。
2. 点 **关联**，拿程序要个名字（比如 `MODEL_KEY`）搭路径 `/local/shared/model` 连起来。
3. 要个话，勒别个项目里再做一趟。同一把密钥，每个项目好以用勿同个名字。

| 项目 | 收到个变量 | 来源 |
| --- | --- | --- |
| 编辑器 | `MODEL_KEY` | `/local/shared/model` |
| 索引器 | `API_KEY` | `/local/shared/model` |

## 授权搭运行 {#autorizar-e-executar}

VaultCenter 只拿值交拨侬检查过个命令。授权之前，先核对可执行文件、文件夹搭参数。授权有时间限制；侬一旦改了项目个文件夹或者关联，授权就会自动失效。

勒终端里，流程是搿能个：

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

程序从环境变量里拿到变量。密钥有仔新版本之后，下趟运行个辰光，程序就会拿到新版本。命令 `vaultcenter -p editor doctor` 会指出啥人还勒用旧版本。详细内容见 [终端里个 VaultCenter](cli.md#autorizar-e-executar)。

## 创建第一份备份 {#criar-o-primeiro-backup}

打开 **设置 → 创建备份**，确认密码，再设一个至少 16 个字符个恢复口令。拿 `.vcbackup` 文件放勒另外一台设备浪，口令放勒别个地方。

!!! danger "光有密码是恢复勿了任何东西个"
    值依赖存勒系统密钥环里个密钥。要是原来个密钥环丢脱哉，又呒没可以恢复个备份，VaultCenter 个密码是拿勿回值个。[本机密钥库指南](local-vault.md#criar-uma-copia) 讲仔哪能测试恢复。

## 使用示例数据试用 {#experimentar-com-dados-de-exemplo}

勒第一个界面，选 **使用示例数据试用**。演示用个是合成个值，勿调用 AWS，勿打开密钥文件，也勿启动程序。

1. 选 **OpenAI**。两个项目用同一把密钥，只是变量名勿一样。
2. 点 **模拟轮换**。密钥个版本往前走一版，两个项目侪被标成过期。
3. 只勒其中一个项目里点 **重新启动**。比较两边个版本，再打开 **历史记录** 模拟一趟恢复。

演示会勒两趟会话之间保留状态。终端里也有同样个场景：

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## 下一步 {#proximos-passos}

- 勒 [基本概念](concepts.md) 里了解应用里用个术语。
- 勒 [AWS Parameter Store](aws.md) 里连接 AWS 账户，搭团队一道共用密钥。
- 勒 [智能体搭 MCP](agents.md) 里，让 AI 智能体请求密钥，但是看勿到值。
- 勒 [轮换搭提醒](rotation.md) 里设置到期提醒。
