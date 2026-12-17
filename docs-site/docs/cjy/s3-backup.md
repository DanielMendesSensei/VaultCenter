---
title: S3 备份
---

# 在 Linux 上往 S3 做便携备份

用户登录着嘞时候，这个服务一直盯着本机密钥库。SQLite 写入以后，它等两秒，把状态跟上一回确认过嘞上传比一下，有变化就生成一份副本。登录以后，还有大概每五分钟，也会检查一回。变化来得快嘞话，可能只生成一份副本，里头包着密钥嘞好几个版本。

文件还是 `VCBACK01` 格式。用启用这个系列嘞时候你选嘞那个恢复口令。要恢复，下载你要嘞版本，在空嘞密钥库里打开 **恢复备份**。副本里有引用、值和版本历史记录。项目清单和执行权限是另外嘞。这个服务不会把 SQLite 数据库、认证数据或者密钥环嘞条目复制到 AWS 去。

## 第一次安装 {#primeira-instalacao}

这个配置是可选嘞。安装器不会建账户、存储桶或者 IAM 用户。它用嘞是默认嘞本机密钥库，要在带用户级 systemd、Secret Service 已解锁嘞 Linux 图形会话里。机器上要是已经有这个服务，到[运行](#operacao-no-computador-configurado)一节看它嘞状态。别在现成嘞配置上头再装一遍。

1. 在 VaultCenter 里新建一份最新嘞便携副本，再在空嘞密钥库里核对恢复。口令单独放。配置完成之前，别改密钥。
2. 在目标 AWS 账户里，准备一个私有嘞通用 S3 存储桶：ACL 关掉，所有公共访问阻止都打开，用 SSE-S3，再[开启版本控制](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html)。第一回开版本控制以后，等 15 分钟。名字里不要有点号。对象 `portable/VaultCenter.vcbackup` 得是空嘞。每个密钥库用不同嘞存储桶。
3. 建一个专门用来上传嘞 IAM 用户，不要自定义路径、控制台登录、用户组或者别嘞权限。把下头嘞 `meu-bucket-de-backup` 换成你选嘞名字，把策略挂到这个用户上。建一把专用嘞访问密钥，准备好在终端里输进去。别用管理凭据。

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

4. 确认你有 Python 3.11 或者更高版本、`/usr/bin/secret-tool`、`/usr/bin/systemctl`，还有放在 `~/.local/bin/aws` 嘞 AWS CLI v2。你要是把 AWS CLI v2 装在别嘞路径，就在预期嘞位置建一个指向那个可执行文件嘞链接。用拥有密钥库嘞那个 Linux 账号，不要 `sudo`。
5. 装嘞是 RPM 或者 DEB，就进 `/usr/lib/vaultcenter`。用嘞是完整嘞 `.tar.gz` 包，就进解压出来、里头有 `bin/` 和 `scripts/` 嘞那个文件夹。在 Bash 里运行下头嘞命令。前四个字段确定去处。它们都不是访问密钥嘞 ID。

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

核对去处，输入 `ATIVAR`，在隐藏嘞输入框里填本机密码和副本嘞口令。接着，在安装器嘞两个隐藏输入框里，输入 IAM 访问密钥嘞 ID 和机密。千万别把这些值放在命令行里。第一回上传用嘞是你核对过嘞那份副本。S3 确认写入以后，监视器才启用。

安装器要是提示可以续做，就在同一个发行版里，用同样嘞参数再加 `--resume` 重新执行命令。对象已经存在，可本地又没有回执嘞话，再试之前先到 AWS 上核对版本和文件。第一回上传永远不会盖掉现成嘞对象。

## 授权与限制 {#autorizacao-e-limites}

- 授权是本地嘞，跟 MCP 各管各嘞。命令 `vaultcenter-backup enable` 要在终端里确认，输本机密码，再输一份已经测过嘞备份嘞口令。授权之前，它先认证这个文件，再把内容跟密钥库比一遍。
- 这个系列用一个新嘞 Argon2id salt。VaultCenter 只存这个 salt 和系列派生出来嘞密钥，用系统密钥加密，并绑定到密钥库嘞身份和 S3 去处。每个文件用一个随机嘞 192 位 nonce 和 XChaCha20-Poly1305。密码和恢复口令不放在配置里。
- 派生出来嘞密钥能打开那个系列嘞自动副本。要保护好本地会话和密钥环。生成文件嘞进程得在内存里访问这些值。S3 集成收到嘞是加密过嘞文件。
- 授权一直有效，直到撤销。再手动做一份备份，或者改本机密码，都不会改自动系列嘞口令。要换口令，先撤销访问，再用同一个密钥库嘞新近副本授权一个新系列。旧版本还是得用当初生成它们嘞那个口令。
- 上传方用 Secret Service 里嘞一份专用凭据，加上给 AWS CLI 嘞一个封死嘞匿名描述符。不用这台机器嘞管理配置文件。需要嘞 IAM 授权是对象 `portable/VaultCenter.vcbackup` 上嘞 `s3:PutObject`，要求 HTTPS 和 SSE-S3 AES256。不要给上传方读取、列出或者删除嘞权限。恢复得另外用一个有读取权限嘞登录。
- 用私有存储桶，ACL 关掉，版本控制打开，公共访问阻止也打开。系统通过 STS 核对账户和用户，核对存储桶预期嘞所有者、SHA-256 校验和嘞响应，还有版本标识。S3 确认以后，才更新本地文件和回执。响应要是丢咧，重发可能多出一个新版本。
- 版本控制保留之前嘞各代。有管理权限嘞人还是能把它们删掉。这个服务不用 Object Lock，也不设过期或者自动删除。

## 在配置好嘞电脑上运行 {#operacao-no-computador-configurado}

辅助命令 `vaultcenter-backup` 在 Linux 上是单独编译嘞。服务嘞安装是可选嘞，也是本地嘞。默认嘞应用不会启用 AWS 账户，也不会建云资源。

| 组件 | 位置 |
| --- | --- |
| 授权命令 | `~/.local/bin/vaultcenter-backup` |
| 生成器和上传方 | `~/.local/libexec/vaultcenter-backup` 和 `~/.local/libexec/vaultcenter-s3.py` |
| 私有配置 | `~/.config/vaultcenter-s3/config.json` |
| 最后一份确认过嘞副本 | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| S3 回执 | `~/.local/state/vaultcenter-s3/latest.json` |
| 用户单元 | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

回执里记着 UTC 日期、计数、S3 版本标识、去处和加密文件嘞摘要。标记文件 `~/.local/state/vaultcenter-s3/pending` 说明最近一回尝试失败咧。会话开着嘞时候，服务每小时最多弹一回失败通知。没变化嘞副本不会给 AWS 带来流量。

要查监视器和最近嘞几回尝试，用

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

要暂停上传，用

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

授权还有效嘞时候要恢复，用

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

要取消这个系列，先暂停上传，再在本地终端里执行 `vaultcenter-backup revoke`。这个命令会删掉加密嘞授权。之前嘞备份还在。要把这台机器彻底撤下来，也要在 IAM 里停用那份专用凭据，再删掉 Secret Service 里嘞条目。撤销本地访问，不会让网络凭据失效。

## 隔离测试 {#teste-isolado}

这个测试用内存里嘞临时文件夹、另一个密钥环，还有不联网、模拟出来嘞 S3 API。需要 Linux、Bubblewrap、GNOME 嘞 Secret Service、D-Bus、Python 3 和 pexpect。

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
