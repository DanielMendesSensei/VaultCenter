---
title: S3 备份
---

# 在 Linux 上把便携备份传到 S3

用户登录着个时候，这个服务一直盯着本地密钥库。SQLite 有一次写入之后，等两秒，把状态跟最近一次确认上传个比一下，有变化就做一份副本。登录之后还会检查，之后大概每五分钟一次。很快个几次改动，可能只做一份副本，里头带着好几个版本个密钥。

文件还是 `VCBACK01` 格式。用启用系列时你选个那份副本个恢复口令。要恢复，下载想要个版本，在空个密钥库里打开 **恢复备份**。副本里有引用、值跟版本历史。项目清单跟运行权限是分开个。这个服务不会把 SQLite 数据库、认证数据或者密钥环条目复制到 AWS。

## 第一次安装 {#primeira-instalacao}

这个配置是可选个。安装程序不会新建账户、存储桶或者 IAM 用户。它用默认个本地密钥库，要在有用户级 systemd、Secret Service 已解锁个 Linux 图形会话里。要是机器上已经有这个服务，到[运行](#operacao-no-computador-configurado)一节看它个状态。莫在已有配置上重复安装。

1. 在 VaultCenter 里新做一份最新个便携副本，并在空密钥库里核对恢复。口令另外存。配置做完之前，莫改密钥。
2. 在目标 AWS 账户里，准备一个私有个通用 S3 存储桶：关掉 ACL，全部开启阻止公开访问，用 SSE-S3，并且[开启版本控制](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html)。第一次开版本控制之后，等 15 分钟。名字里莫带点。对象 `portable/VaultCenter.vcbackup` 必须是空着个。每个密钥库用一个不同个存储桶。
3. 专门给上传新建一个 IAM 用户，不带自定义路径、控制台登录、组或者别个权限。把下面个 `meu-bucket-de-backup` 换成你选个名字，再把策略附到这个用户上。新建一个专用个访问密钥，准备好在终端里输。莫用管理凭据。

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

4. 核对有 Python 3.11 或者更高版本、`/usr/bin/secret-tool`、`/usr/bin/systemctl`，还有 `~/.local/bin/aws` 里个 AWS CLI v2。要是你个 AWS CLI v2 在别个路径，就在预期个位置建一个指向那个可执行文件个链接。用拥有这个密钥库个同一个 Linux 账户，不用 `sudo`。
5. 装个是 RPM 或者 DEB，就进 `/usr/lib/vaultcenter`。用完整个 `.tar.gz` 包，就进含 `bin/` 跟 `scripts/` 个解压文件夹。在 Bash 里运行下面个命令。前四个字段标明目标，它们里头没得哪个是访问密钥个 ID。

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

核对目标，输入 `ATIVAR`，在隐藏字段里填本地密码跟副本个口令。接着，在安装程序个两个隐藏字段里，输 IAM 访问密钥个 ID 跟机密访问密钥。千万莫把这些值放在命令行里。第一次上传用个是你核对过个那份副本。S3 确认写入之后，监视才会启用。

要是安装程序提示可以接着做，就在同一个发行版里，用同样个参数加 `--resume` 再运行一次。要是对象已经存在，但没得本地回执，再试之前，先到 AWS 里核对版本跟文件。第一次上传从不替换已有个对象。

## 授权跟限制 {#autorizacao-e-limites}

- 授权是本地个，独立于 MCP。命令 `vaultcenter-backup enable` 要在终端里确认、本地密码，还有一份测试过个备份个口令。它先认证文件，再把内容跟密钥库比对，然后才授权。
- 这个系列用一个新个 Argon2id salt。VaultCenter 只存这个系列个 salt 跟派生密钥，用系统密钥加密，并绑定到密钥库个标识跟 S3 目标上。每个文件用一个随机个 192 位 nonce 跟 XChaCha20-Poly1305。密码跟恢复口令不放在配置里。
- 派生密钥能打开那个系列个自动副本。保护好本地会话跟密钥环。生成文件个进程，要能在内存里访问值。给 S3 个集成，收到个是加密文件。
- 授权一直有效，到撤销为止。再做一份手动备份，或者换本地密码，都不会改自动系列个口令。要换口令，就撤销访问，再用同一个密钥库个新副本授权一个新系列。旧版本还是要原来那个口令。
- 上传方在 Secret Service 里用一份专用凭据，给 AWS CLI 用个是一个封好个匿名描述符。它不用机器上个管理配置文件。需要个 IAM 授权是对象 `portable/VaultCenter.vcbackup` 上个 `s3:PutObject`，要 HTTPS 跟 SSE-S3 AES256。莫给上传方读取、列出或者删除个权限。恢复要另外用一个有读权限个登录。
- 用私有存储桶，关掉 ACL，开版本控制，并阻止公开访问。系统通过 STS 核对账户跟用户，核对存储桶个预期所有者、SHA-256 校验和个响应，还有版本标识。本地文件跟回执，要等 S3 确认之后才更新。要是响应丢哒，重传可能产生一个新版本。
- 版本控制保留以前个各代。有管理权力个人，还是可以删掉它们。这个服务不用 Object Lock，也不设过期或者自动删除。

## 在已配好个电脑上运行 {#operacao-no-computador-configurado}

辅助命令 `vaultcenter-backup` 在 Linux 上是单独编译个。安装这个服务是可选个，而且是本地个。默认个应用不会启用 AWS 账户，也不会在云上建资源。

| 组件 | 位置 |
| --- | --- |
| 授权命令 | `~/.local/bin/vaultcenter-backup` |
| 生成器跟上传方 | `~/.local/libexec/vaultcenter-backup` 跟 `~/.local/libexec/vaultcenter-s3.py` |
| 私有配置 | `~/.config/vaultcenter-s3/config.json` |
| 最近一份确认过个副本 | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| S3 回执 | `~/.local/state/vaultcenter-s3/latest.json` |
| 用户单元 | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

回执记着 UTC 日期、计数、S3 版本标识、目标，还有加密文件个摘要。标记 `~/.local/state/vaultcenter-s3/pending` 表示最近一次尝试失败哒。会话开着个时候，服务每小时最多弹一次失败通知。没得变化个副本，不会给 AWS 产生流量。

要核对监视跟最近个几次尝试，用

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

要暂停上传，用

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

授权还有效个时候要恢复，用

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

要取消这个系列，先暂停上传，再在本地终端里运行 `vaultcenter-backup revoke`。这个命令会移除加密个授权。以前个备份都还在。要把这台机器彻底退役，也要在 IAM 里停用那个专用凭据，并移除 Secret Service 里个条目。撤销本地访问，不会让网络凭据失效。

## 隔离测试 {#teste-isolado}

测试用内存里个临时文件夹、另一个密钥环，还有一个不联网个 S3 API 模拟。需要 Linux、Bubblewrap、GNOME 个 Secret Service、D-Bus、Python 3 跟 pexpect。

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
