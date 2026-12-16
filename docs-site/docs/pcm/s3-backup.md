---
title: Backup for S3
---

# Portable backups for S3 from Linux

Di service dey follow di local vault as long as di user don log in. After write for SQLite, e dey wait two seconds, compare di state with di last upload wey dem confirm and create copy if changes dey. Di check dey run after login too and about every five minutes. Quick changes fit produce one single copy wey get many versions of di keys.

Di file still dey di `VCBACK01` format. Use di same recovery phrase of di copy wey you choose wen you turn on di series. To restore, download di version wey you want and open **Restore di backup** inside empty vault. Di copy contain references, values and history of versions. Project manifests and run permissions dey separate. Di service no dey copy di SQLite database, authentication data or keyring entries go AWS.

## First installation {#primeira-instalacao}

Dis setup na optional. Di installer no dey create accounts, buckets or IAM users. E dey use di default local vault for graphical Linux session with user systemd and Secret Service wey dey unlocked. If di machine already get di service, check im state for di section [Operation](#operacao-no-computador-configurado). No repeat di installation on top of di configuration wey already dey.

1. For VaultCenter, create current portable copy and check di recovery inside empty vault. Keep di phrase separate. Until you finish di setup, avoid to edit di keys.
2. For di destination AWS account, prepare private general-purpose S3 bucket, with ACLs turned off, all di public access blocks, SSE-S3 and [versioning on](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html). Wait 15 minutes after you turn on versioning for di first time. Use name without dots. Di object `portable/VaultCenter.vcbackup` must dey free. Use different bucket for each vault.
3. Create IAM user wey be only for upload, without custom path, console login, groups or other permissions. Replace `meu-bucket-de-backup` below with di name wey you choose and attach di policy to di user. Create access key wey be only for dis user and prepare to type am for terminal. No use admin credential.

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

4. Check say you get Python 3.11 or higher, `/usr/bin/secret-tool`, `/usr/bin/systemctl` and AWS CLI v2 for `~/.local/bin/aws`. If you already dey use AWS CLI v2 for another path, create link to dat executable file for di place wey dem expect. Use di same Linux account wey own di vault, without `sudo`.
5. If you install di RPM or DEB, enter `/usr/lib/vaultcenter`. If you use di complete `.tar.gz` package, enter di extracted folder wey get `bin/` and `scripts/`. Run di command below for Bash. Di first four fields dey identify di destination. None of dem na di ID of di access key.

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

Check di destination, type `ATIVAR` and give di local password and di phrase of di copy inside di hidden fields. After dat, type di ID and di secret access key of di IAM user inside di two hidden fields of di installer. No ever put dis values for di command line. Di first upload dey use di copy wey you don check. Di monitor go turn on only after S3 confirm say di write happen.

If di installer say you fit continue, repeat di command with di same parameters and `--resume` inside di same distribution. If di object already dey without local receipt, check di version and di file for AWS before you try again. Di first upload no dey ever replace object wey already dey.

## Permission and limits {#autorizacao-e-limites}

- Di permission na local and e no depend on MCP. Di command `vaultcenter-backup enable` dey ask for confirmation for terminal, di local password and di phrase of backup wey you don already test. E dey authenticate di file and compare im content with di vault before e approve.
- Di series dey use new Argon2id salt. VaultCenter dey keep only di salt and di key wey dem derive for di series, wey di system key encrypt and wey dem tie to di identity of di vault and di S3 destination. Each file dey use random 192-bit nonce and XChaCha20-Poly1305. Di password and di recovery phrase no dey inside di configuration.
- Di derived key dey allow you open di automatic copies of dat series. Protect di local session and di keyring. Di process wey dey generate di files must access di values inside memory. Di S3 integration dey receive di encrypted file.
- Di permission dey last until you cancel am. If you make new manual backup or change di local password, e no dey change di phrase of di automatic series. To replace di phrase, cancel di access and approve new series with recent copy of di same vault. Di old versions still need di phrase wey create dem.
- Di sender dey use dedicated credential inside Secret Service and sealed anonymous descriptor for di AWS CLI. E no dey use di admin profile of di machine. Di IAM permission wey you need na `s3:PutObject` for di object `portable/VaultCenter.vcbackup`, with HTTPS and SSE-S3 AES256. No give read, list or delete permission to di sender. To recover, you need separate login wey get read permission.
- Use private bucket, with ACLs turned off, versioning on and public access blocked. Di system dey check di account and di user through STS, di expected owner of di bucket, di SHA-256 checksum answer and di version identifier. Dem dey update di local file and receipt only after S3 confirm. If answer lost, e fit create new version wen you send am again.
- Versioning dey keep earlier generations. Person wey get admin power still fit remove dem. Di service no dey use Object Lock and e no dey set expiry or automatic deletion.

## Operation for di computer wey you don set up {#operacao-no-computador-configurado}

Di helper command `vaultcenter-backup` dem dey compile separately for Linux. To install di service na optional and e dey happen locally. Di default application no dey turn on AWS account or create resources for di cloud.

| Part | Where e dey |
| --- | --- |
| Command for permission | `~/.local/bin/vaultcenter-backup` |
| Generator and sender | `~/.local/libexec/vaultcenter-backup` and `~/.local/libexec/vaultcenter-s3.py` |
| Private configuration | `~/.config/vaultcenter-s3/config.json` |
| Last copy wey dem confirm | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| S3 receipt | `~/.local/state/vaultcenter-s3/latest.json` |
| User units | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

Di receipt dey record UTC date, counts, di S3 version identifier, di destination and di digest of di encrypted file. Di marker `~/.local/state/vaultcenter-s3/pending` dey show say di last attempt fail. When di session dey open, di service dey show failure notification at most once every hour. Copy wey no get changes no dey produce traffic to AWS.

To check di monitor and di recent attempts, use

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

To pause di uploads, use

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

To continue while di permission still dey valid, use

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

To cancel di series, pause di uploads and run `vaultcenter-backup revoke` for di local terminal. Di command dey remove di encrypted permission. Di earlier backups go remain. If you dey remove di machine for good, turn off di dedicated credential for IAM too and remove di entry from Secret Service. If you cancel di local access, e no dey cancel network credentials.

## Isolated test {#teste-isolado}

Di test dey use temporary folder inside memory, another keyring and simulation of di S3 API without network connection. E need Linux, Bubblewrap, GNOME Secret Service, D-Bus, Python 3 and pexpect.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
