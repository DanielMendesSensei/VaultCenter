---
title: S3 备份
---

# 在 Linux 上把便携备份发送到 S3

用户保持登录时，该服务会跟踪本地密钥库。在 SQLite 发生写入之后，它等待两秒，把状态与上一次已确认的发送相比较，有变化就创建一份副本。登录之后以及大约每五分钟也会进行一次检查。快速的连续修改可能只生成一份包含多个密钥版本的副本。

文件仍使用 `VCBACK01` 格式。请使用你在启用该系列时为副本所选的同一个恢复口令。要恢复，请下载所需的版本，并在空的密钥库中打开 **恢复备份**。副本包含引用、值和版本历史。项目清单和执行权限是分开的。该服务不会把 SQLite 数据库、认证数据或密钥环条目复制到 AWS。

## 首次安装 {#primeira-instalacao}

这项配置是可选的。安装程序不会创建账户、存储桶或 IAM 用户。它在带有用户级 systemd 并且已解锁 Secret Service 的 Linux 图形会话中，使用默认的本地密钥库。如果这台机器上已经有这项服务，请在[运行](#operacao-no-computador-configurado)一节中查看它的状态。不要在已有配置之上重复安装。

1. 在 VaultCenter 中创建一份最新的便携副本，并在空的密钥库中验证恢复。把口令分开保存。在配置完成之前，请避免编辑密钥。
2. 在目标 AWS 账户中，准备一个私有的通用 S3 存储桶，关闭 ACL，开启所有公共访问阻止，使用 SSE-S3，并[启用版本控制](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html)。首次启用版本控制后，请等待 15 分钟。名称中不要带点。对象 `portable/VaultCenter.vcbackup` 必须是空闲的。每个密钥库使用不同的存储桶。
3. 创建一个专用于上传的 IAM 用户，不带自定义路径、控制台登录、用户组或其他权限。把下面的 `meu-bucket-de-backup` 换成你选定的名称，并把该策略分配给这个用户。创建一个专用的访问密钥，并准备好在终端中输入它。不要使用管理员凭据。

```json
{
  "Version": "2012-10-17",
  "Statement": [{
    "Effect": "Allow",
    "Action": "s3:PutObject",
    "Resource": "arn:aws:s3:::meu-bucket-de-backup/portable/VaultCenter.vcbackup",
    "Condition": {
      "Bool": { "aws:SecureTransport": "true" },
      "StringEquals": { "s3:x-amz-server-side-encryption": "AES256" }
    }
  }]
}
```

4. 确认你有 Python 3.11 或更高版本、`/usr/bin/secret-tool`、`/usr/bin/systemctl`，以及位于 `~/.local/bin/aws` 的 AWS CLI v2。如果你的 AWS CLI v2 在别的路径，请在预期的位置为该可执行文件创建一个链接。使用拥有密钥库的同一个 Linux 账户，不要用 `sudo`。
5. 如果安装了 RPM 或 DEB，请进入 `/usr/lib/vaultcenter`。如果使用完整的 `.tar.gz` 包，请进入包含 `bin/` 和 `scripts/` 的解压文件夹。在 Bash 中运行下面的命令。前四个字段用来标识目标，其中没有一个是访问密钥的 ID。

```bash
read -r -p 'Nome do bucket S3: ' bucket
read -r -p 'Número da conta AWS (12 dígitos): ' account
read -r -p 'Região do bucket: ' region
read -r -p 'Nome do usuário IAM exclusivo: ' uploader
read -r -p 'Caminho absoluto do backup portátil: ' backup
python3 -I -B scripts/install-portable-s3.py \
  --bucket "$bucket" --account "$account" --region "$region" \
  --user "$uploader" --backup "$backup"
```

核对目标，输入 `ATIVAR`，并在隐藏字段中提供本地密码和副本的口令。接着，在安装程序的两个隐藏字段中输入 IAM 访问密钥的 ID 和私有密钥。切勿把这些值放进命令行。第一次发送使用已核对过的那份副本。只有在 S3 确认写入之后，监视器才会启用。

如果安装程序提示可以继续，请在同一个发行版中用相同的参数加上 `--resume` 重复该命令。如果对象已存在但没有本地回执，请在再次尝试之前，先到 AWS 核对版本和文件。第一次发送绝不会替换已有的对象。

## 授权与限制 {#autorizacao-e-limites}

- 授权是本地的，独立于 MCP。命令 `vaultcenter-backup enable` 会在终端中要求确认、本地密码，以及一份已测试过的备份的口令。它在授权之前会验证文件并把内容与密钥库比较。
- 该系列使用新的 Argon2id salt。VaultCenter 只保存 salt 和该系列派生出的密钥，它们由系统密钥加密，并绑定到密钥库的标识和 S3 目标。每个文件使用随机的 192 位 nonce 和 XChaCha20-Poly1305。密码和恢复口令不在配置之内。
- 派生密钥可以打开该系列的自动副本。请保护好本地会话和密钥环。生成文件的进程需要访问内存中的值。与 S3 的集成接收的是加密后的文件。
- 授权会持续到被撤销为止。再做一次手动备份或更改本地密码，都不会改变自动系列的口令。要更换口令，请撤销访问，并用同一个密钥库的一份新副本授权一个新的系列。旧版本仍需要生成它们时所用的口令。
- 发送程序在 Secret Service 中使用一个专用凭据，并为 AWS CLI 使用一个密封的匿名描述符。它不使用这台机器的管理配置文件。所需的 IAM 授权是对对象 `portable/VaultCenter.vcbackup` 的 `s3:PutObject`，并要求 HTTPS 和 SSE-S3 AES256。不要给发送程序读取、列出或删除权限。恢复需要另一个具有读取权限的登录。
- 请使用私有存储桶，关闭 ACL，启用版本控制并开启公共访问阻止。系统会通过 STS 核对账户和用户、预期的存储桶所有者、SHA-256 校验和响应以及版本标识符。只有在 S3 确认之后，才会更新本地文件和回执。响应丢失可能导致重发时产生新的版本。
- 版本控制会保留之前的各代。拥有管理权限的人仍可以删除它们。该服务不使用 Object Lock，也不设置过期或自动删除。

## 已配置电脑上的运行 {#operacao-no-computador-configurado}

辅助命令 `vaultcenter-backup` 在 Linux 上单独编译。服务的安装是可选的，并且是本地的。默认的应用不会启用 AWS 账户，也不会在云端创建资源。

| 组件 | 位置 |
| --- | --- |
| 授权命令 | `~/.local/bin/vaultcenter-backup` |
| 生成程序和发送程序 | `~/.local/libexec/vaultcenter-backup` 和 `~/.local/libexec/vaultcenter-s3.py` |
| 私有配置 | `~/.config/vaultcenter-s3/config.json` |
| 最后一份已确认的副本 | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| S3 回执 | `~/.local/state/vaultcenter-s3/latest.json` |
| 用户单元 | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

回执记录 UTC 日期、计数、S3 版本标识符、目标和加密文件的摘要。标记 `~/.local/state/vaultcenter-s3/pending` 表示上一次尝试失败。会话打开时，服务最多每小时显示一次失败通知。没有变化的副本不会产生到 AWS 的流量。

要检查监视器和最近的尝试，请使用

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

要暂停发送，请使用

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

要在授权仍有效时恢复，请使用

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

要取消该系列，请暂停发送，并在本地终端中执行 `vaultcenter-backup revoke`。该命令会移除加密的授权。之前的备份会保留。要把这台机器彻底退役时，还要在 IAM 中停用那个专用凭据，并移除 Secret Service 中的条目。撤销本地访问并不会使网络凭据失效。

## 隔离测试 {#teste-isolado}

该测试使用内存中的临时文件夹、另一个密钥环，以及一个不联网的 S3 API 模拟。需要 Linux、Bubblewrap、GNOME 的 Secret Service、D-Bus、Python 3 和 pexpect。

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
