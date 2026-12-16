---
title: S3 backup
---

# Portable backups to S3 from Linux

The service watches the local vault while the user is signed in. After a write to SQLite, it waits two seconds, compares the state with the last confirmed upload and creates a copy when something has changed. The check also runs after sign-in and roughly every five minutes. Rapid changes may produce a single copy containing several key versions.

The file keeps the `VCBACK01` format. Use the same recovery phrase as the copy you chose when you enabled the series. To restore, download the version you want and open **Restore backup** in an empty vault. The copy contains references, values and version history. Project manifests and run permissions are kept separately. The service does not copy the SQLite database, authentication data or keyring entries to AWS.

## First installation {#primeira-instalacao}

This setup is optional. The installer does not create accounts, buckets or IAM users. It uses the default local vault in a Linux graphical session with user systemd and an unlocked Secret Service. If the machine already has the service, check its state in the [Operation](#operacao-no-computador-configurado) section. Do not repeat the installation over the existing configuration.

1. In VaultCenter, create a current portable copy and verify that it restores into an empty vault. Keep the phrase separately. Until the setup is finished, avoid editing keys.
2. In the destination AWS account, prepare a private general purpose S3 bucket, with ACLs disabled, all public access blocks turned on, SSE-S3 and [versioning enabled](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html). Wait 15 minutes after enabling versioning for the first time. Use a name without dots. The `portable/VaultCenter.vcbackup` object must not exist yet. Use a different bucket for each vault.
3. Create an IAM user dedicated to uploads, with no custom path, console sign-in, groups or other permissions. Replace `meu-bucket-de-backup` below with the name you chose and attach the policy to the user. Create a dedicated access key and be ready to type it in the terminal. Do not use an administrative credential.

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

4. Make sure you have Python 3.11 or later, `/usr/bin/secret-tool`, `/usr/bin/systemctl` and AWS CLI v2 at `~/.local/bin/aws`. If you already use AWS CLI v2 from another path, create a symlink to that executable at the expected location. Use the same Linux account that owns the vault, without `sudo`.
5. With the RPM or DEB installed, go to `/usr/lib/vaultcenter`. With the full `.tar.gz` package, go to the extracted folder that contains `bin/` and `scripts/`. Run the command below in Bash. The first four fields identify the destination. None of them is the access key ID.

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

Check the destination, type `ATIVAR` and enter the local password and the copy's phrase in the hidden fields. Then type the IAM access key ID and secret access key into the installer's two hidden fields. Never put these values on the command line. The first upload uses the verified copy itself. The monitor is enabled only after S3 confirms the write.

If the installer says the setup can be resumed, repeat the command with the same parameters plus `--resume`, from the same package. If the object already exists without a local receipt, check the version and the file in AWS before trying again. The first upload never replaces an existing object.

## Authorization and limits {#autorizacao-e-limites}

- The authorization is local and independent of MCP. The `vaultcenter-backup enable` command asks for a confirmation in the terminal, the local password and the phrase of a backup you have already tested. It authenticates the file and compares its contents with the vault before authorizing.
- The series uses a new Argon2id salt. VaultCenter stores only the salt and the series' derived key, encrypted with the system key and bound to the vault identity and the S3 destination. Each file uses a random 192-bit nonce and XChaCha20-Poly1305. The password and the recovery phrase are not stored in the configuration.
- The derived key can open the automatic copies of that series. Protect the local session and the keyring. The process that creates the files needs to access the values in memory. The S3 integration receives the encrypted file.
- The authorization lasts until it is revoked. Making a new manual backup or changing the local password does not change the phrase of the automatic series. To replace the phrase, revoke access and authorize a new series with a recent copy of the same vault. Older versions still require the phrase they were created with.
- The uploader uses a dedicated credential in Secret Service and a sealed anonymous file descriptor for the AWS CLI. It does not use the machine's administrative profile. The required IAM permission is `s3:PutObject` on the `portable/VaultCenter.vcbackup` object, with HTTPS and SSE-S3 AES256. Do not grant the uploader read, list or delete access. Recovery requires a separate sign-in with read permission.
- Use a private bucket, with ACLs disabled, versioning enabled and public access blocked. The system checks the account and the user through STS, the expected bucket owner, the SHA-256 checksum in the response and the version ID. The local file and receipt are updated only after S3 confirms the upload. A lost response may lead to a new version when the upload is sent again.
- Versioning preserves earlier generations. Someone with administrative power can still delete them. The service does not use Object Lock and does not set expiration or automatic deletion.

## Operation on the configured computer {#operacao-no-computador-configurado}

The `vaultcenter-backup` helper command is built separately on Linux. Installing the service is optional and local. The standard app does not activate an AWS account or create cloud resources.

| Component | Location |
| --- | --- |
| Authorization command | `~/.local/bin/vaultcenter-backup` |
| Generator and uploader | `~/.local/libexec/vaultcenter-backup` and `~/.local/libexec/vaultcenter-s3.py` |
| Private configuration | `~/.config/vaultcenter-s3/config.json` |
| Last confirmed copy | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| S3 receipt | `~/.local/state/vaultcenter-s3/latest.json` |
| User units | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

The receipt records the UTC date, counts, the S3 version ID, the destination and the digest of the encrypted file. The `~/.local/state/vaultcenter-s3/pending` marker means the last attempt failed. While the session is open, the service shows a failure notification at most once an hour. A copy with no changes generates no traffic to AWS.

To check the monitor and the recent attempts, use

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

To pause uploads, use

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

To resume while the authorization is still valid, use

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

To cancel the series, pause uploads and run `vaultcenter-backup revoke` in the local terminal. The command removes the encrypted authorization. Earlier backups remain. When you retire the machine for good, also deactivate the dedicated credential in IAM and remove the Secret Service entry. Revoking local access does not invalidate network credentials.

## Isolated test {#teste-isolado}

The test uses a temporary in-memory folder, a separate keyring and a simulated S3 API with no network connection. It requires Linux, Bubblewrap, GNOME Secret Service, D-Bus, Python 3 and pexpect.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
