---
title: Local vault
---

# Local vault and recovery

To connect development programs on Linux, see [local application authorizations](local-apps.md).

## First launch {#primeira-abertura}

Open VaultCenter in your graphical session. The local password, at least 12 characters long, controls unlocking and protected operations. The operating system stores a random encryption key for each installation. The app requires no sign-up, server or AWS profile. The first access to the vault may ask you to unlock the session keyring.

| System | Keyring service | Validation |
| --- | --- | --- |
| Linux | Secret Service over the D-Bus session, such as GNOME Keyring | Tested on Fedora |
| macOS | Keychain | Integration configured, native testing pending |
| Windows | Credential Manager | Integration configured, native testing pending |

If the keyring is unavailable, check that you are signed in to the graphical session, unlock the keyring and try again. The app refuses to save values without protection. If the original keyring entry has disappeared, keep the old folder and use a backup in another installation. Deleting the catalog or reinstalling the app does not recover the key.

## Create a copy {#criar-uma-copia}

1. Select **Local vault** and open **Settings → Create backup**.
2. Confirm the local password. Choose a long, unique recovery phrase of at least 16 characters, and confirm it.
3. Choose a new file with the `.vcbackup` extension. Keep the copy on another device and the phrase separately. Update the copy after changing keys.
4. To test, restore the copy into an empty vault. Check the number of keys and the versions in the history.

The file contains the paths, values, version numbers and dates of every local version. The backup leaves out AWS profiles, SSM parameters, the system key, the password verifier, events, folders, projects, links and authorized commands. Use the [references manifest](cli.md#transportar-apenas-referencias) if you also need to carry links. Review each project before authorizing commands again.

## Restore on another computer {#recuperar-em-outro-computador}

Set up the password for the new installation. On the empty local vault screen, choose **Restore backup**. Enter this installation's password and the phrase that protected the copy. Select the file and confirm. The restore verifies the file's authenticity, re-encrypts every version with the destination key and writes the whole set in a single transaction. A wrong phrase, a damaged file or a vault that already has keys stops the operation.

If the original computer lost access to the keyring, keep the old files. You can open another installation without overwriting them. On Linux, choose a new directory and always use the same absolute path when you return to that installation.

```sh
install -d -m 700 "$HOME/.local/share/vaultcenter-recovery"
VAULTCENTER_HOME="$HOME/.local/share/vaultcenter-recovery" vaultcenter-desktop
```

The VaultCenter password, the database file or a copy without the phrase are not enough to recover the values. Do not publish the backup, even though it is encrypted.

## Automatic copies on Linux {#copias-automaticas-no-linux}

The [optional S3 service](s3-backup.md) creates copies that can all be restored with the same phrase for the series. Enabling it requires a recent copy, the local password and a separate authorization in the terminal. The service must be installed and configured separately.

## Upgrade from version 0.1 {#atualizar-da-versao-0-1}

The app keeps the account entries, the projects, the references and the password. The local vault starts empty. If `local` was already the name of an AWS account, the app picks the next free name, such as `local-2`. In the CLI, omitting `-w` always selects the device vault. Local paths start with `/local/`.

The first time the catalog is opened, it removes old approvals for real commands and limits the history to the last 200 events per vault. The demo's synthetic database may have its permissions reduced from 0644 to 0600. For a real catalog restored on Linux, the app requires a private user folder, usually 0700, and private files, usually 0600. Check the owner and origin of a backup before fixing permissions. Symlinks to these files are not accepted.

## Version 1 format {#formato-da-versao-1}

Values in SQLite use XChaCha20-Poly1305 with a 256-bit key and a random 192-bit nonce per write. Authentication binds each value to the installation identity, the path, the version and the date. Names, versions and dates are visible in the local database. Verification protects the records that are read, but does not stop someone with control of the disk from deleting a file or putting back an earlier version of the whole database.

The backup, up to 64 MiB, starts with `VCBACK01`, a 16-byte salt and a 24-byte nonce. The salt is drawn at random for each manual backup and once per automatic series. Each file gets a new random nonce. The Argon2id v19 profile uses 64 MiB, three iterations, one lane and a 32-byte output. The entire content is authenticated by XChaCha20-Poly1305. The app opens the file in memory and does not write a temporary plain text file.
