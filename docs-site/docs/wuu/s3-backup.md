---
title: S3 备份
---

# Linux 浪个 S3 便携备份

用户登录个辰光，搿个服务会跟牢本机密钥库。SQLite 写入之后，伊等两秒钟，拿状态搭最近一趟确认过个上传作比较，有变化就生成一份备份。登录之后，搭大概每五分钟，也会检查一趟。变化快个辰光，可能只生成一份备份，里头带着密钥个好几个版本。

文件仍旧是 `VCBACK01` 格式。用侬启用搿个系列个辰光设个恢复口令。要恢复个话，下载要个版本，再勒空个密钥库里打开 **恢复备份**。备份里有引用、值搭版本历史记录。项目清单搭执行权限是分开个。搿个服务勿会拿 SQLite 数据库、认证数据或者密钥环个条目拷贝到 AWS。

## 第一趟安装 {#primeira-instalacao}

搿个配置是可选个。安装程序勿创建账号、存储桶或者 IAM 用户。伊用个是默认个本机密钥库，要求是 Linux 图形会话，有用户级 systemd，而且 Secret Service 已经解锁。要是搿台机器浪已经有搿个服务，勒 [运行](#operacao-no-computador-configurado) 搿一节里核对状态。勿要勒已有个配置浪头重新安装。

1. 勒 VaultCenter 里，创建一份最新个便携备份，并且勒空个密钥库里核对恢复。口令分开保存。配置完成之前，勿要编辑密钥。
2. 勒目标 AWS 账户里，准备一个私有个通用 S3 存储桶：关脱 ACL，打开所有公共访问阻止，用 SSE-S3，并且 [启用版本控制](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html)。第一趟启用版本控制之后，等 15 分钟。名字里勿要有点。对象 `portable/VaultCenter.vcbackup` 要是空个。每个密钥库用勿同个存储桶。
3. 创建一个只用来上传个 IAM 用户，勿带自定义路径、控制台登录、用户组或者别个权限。拿下头个 `meu-bucket-de-backup` 换成侬选个名字，再拿策略附加到搿个用户浪。创建一把专用个访问密钥，准备勒终端里输入。勿要用管理员凭据。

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

4. 确认侬有 Python 3.11 或者更新个版本、`/usr/bin/secret-tool`、`/usr/bin/systemctl`，搭勒 `~/.local/bin/aws` 个 AWS CLI v2。要是侬已经勒别个路径里用 AWS CLI v2，勒预期个位置建一个指向搿个可执行文件个链接。用拥有密钥库个同一个 Linux 账户，勿要用 `sudo`。
5. 装了 RPM 或者 DEB 个话，进 `/usr/lib/vaultcenter`。用完整个 `.tar.gz` 包个话，进解压出来、里头有 `bin/` 搭 `scripts/` 个文件夹。勒 Bash 里运行下头个命令。前四个字段说明目标。搿里头呒没一个是访问密钥个 ID。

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

核对目标，输入 `ATIVAR`，再勒隐藏个输入框里填本机密码搭备份个口令。接下来，勒安装程序个两个隐藏输入框里，输入 IAM 访问密钥个 ID 搭秘密密钥。千万勿要拿搿些值放勒命令行里。第一趟上传用个是已经核对过个备份本身。S3 确认写入之后，监视器才会启用。

要是安装程序提示好以继续，用同样个参数加上 `--resume`，勒同一个发行包里重新运行命令。要是对象已经存在，但是呒没本机回执，重新尝试之前，先勒 AWS 里核对版本搭文件。第一趟上传永远勿会替换已有个对象。

## 授权搭限制 {#autorizacao-e-limites}

- 授权是本机个，搭 MCP 无关。命令 `vaultcenter-backup enable` 勒终端里要求确认、本机密码，搭一份已经测试过个备份个口令。伊会认证文件，并且授权之前拿文件个内容搭密钥库比较。
- 搿个系列用一个新个 Argon2id salt。VaultCenter 只保存 salt 搭搿个系列派生出来个密钥，由系统密钥加密，并且绑定密钥库个身份搭 S3 目标。每个文件用一个随机个 192 位 nonce 搭 XChaCha20-Poly1305。密码搭恢复口令勿勒配置里。
- 派生出来个密钥，可以打开搿个系列个自动备份。保护好本机会话搭密钥环。生成文件个进程需要勒内存里访问值。S3 集成收到个是已经加密个文件。
- 授权一直有效，直到被撤销。再做一趟手动备份，或者改本机密码，侪勿会改变自动系列个口令。要换口令，先撤销访问，再用同一个密钥库个最新备份授权一个新系列。旧版本仍旧需要生成伊拉个口令。
- 上传方用 Secret Service 里个专用凭据，搭给 AWS CLI 用个密封匿名描述符。勿用机器浪个管理员配置文件。需要个 IAM 授权，是对对象 `portable/VaultCenter.vcbackup` 个 `s3:PutObject`，带 HTTPS 搭 SSE-S3 AES256。勿要给上传方读取、列出或者删除个权限。恢复需要另外一个有读取权限个登录。
- 用私有存储桶，关脱 ACL，启用版本控制，阻止公共访问。系统通过 STS 核对账户搭用户、预期个存储桶所有者、SHA-256 校验和响应，搭版本标识符。S3 确认之后，本机个文件搭回执才会更新。响应丢仔个话，重发可能会产生一个新版本。
- 版本控制会保留之前个几代。有管理权限个人仍旧好以删脱伊拉。搿个服务勿用 Object Lock，也勿设置过期或者自动删除。

## 勒配置好个电脑浪运行 {#operacao-no-computador-configurado}

辅助命令 `vaultcenter-backup` 勒 Linux 浪单独编译。服务个安装是可选个，也是本机个。默认个应用勿会启用 AWS 账户，也勿会勒云里创建资源。

| 组件 | 位置 |
| --- | --- |
| 授权命令 | `~/.local/bin/vaultcenter-backup` |
| 生成器搭上传方 | `~/.local/libexec/vaultcenter-backup` 搭 `~/.local/libexec/vaultcenter-s3.py` |
| 私有配置 | `~/.config/vaultcenter-s3/config.json` |
| 最近一份确认过个备份 | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| S3 回执 | `~/.local/state/vaultcenter-s3/latest.json` |
| 用户单元 | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

回执记录 UTC 日期、计数、S3 版本标识符、目标，搭加密文件个摘要。标记文件 `~/.local/state/vaultcenter-s3/pending` 表示最近一趟尝试失败哉。会话开着个辰光，服务每小时最多弹一趟失败通知。备份呒没变化，就勿会给 AWS 产生流量。

要检查监视器搭最近个尝试，用

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

要暂停上传，用

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

授权仍旧有效个辰光，要恢复，用

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

要取消搿个系列，先暂停上传，再勒本机终端里运行 `vaultcenter-backup revoke`。搿条命令会删脱加密个授权。之前个备份仍旧留勒。机器彻底退役个辰光，还要停用 IAM 里个专用凭据，并且删脱 Secret Service 里个条目。撤销本机访问，并勿会让网络凭据失效。

## 隔离测试 {#teste-isolado}

测试用内存里个临时文件夹、另外一个密钥环，搭勿联网个 S3 API 模拟。需要 Linux、Bubblewrap、GNOME Secret Service、D-Bus、Python 3 搭 pexpect。

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
