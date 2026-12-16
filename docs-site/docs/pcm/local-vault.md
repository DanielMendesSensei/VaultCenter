---
title: Local vault
---

# Local vault and how to recover am

To link development programs for Linux, see [local permissions for applications](local-apps.md).

## Di first time you open am {#primeira-abertura}

Open VaultCenter for your graphical session. Di local password, wey get at least 12 characters, dey control di unlock and di protected actions. Di operating system dey keep one random encryption key for each installation. Di app no need registration, server or AWS profile. Di first time wey you access di vault, e fit ask you to unlock di keyring of di session.

| System | Keyring service | Validation |
| --- | --- | --- |
| Linux | Secret Service through di D-Bus session, like GNOME Keyring | We test am for Fedora |
| macOS | Keychain | Integration don set, native test still dey wait |
| Windows | Credential Manager | Integration don set, native test still dey wait |

If di keyring no dey available, check di login for di graphical session, unlock di keyring and try again. Di app dey refuse to save values wey no get protection. If di original entry of di keyring don disappear, keep di old folder safe and use backup for another installation. If you delete di catalogue or reinstall di app, e no go recover di key.

## Make copy {#criar-uma-copia}

1. Choose **Local vault** and open **Settings → Make backup**.
2. Confirm di local password. Choose long recovery phrase wey be only for dis one, wey get at least 16 characters, and confirm am.
3. Choose new file wey get di extension `.vcbackup`. Keep di copy for another device and keep di phrase separate. Update di copy after you change keys.
4. To test am, restore di copy inside empty vault. Check how many keys dey and check di versions for di history.

Di file contain paths, values, version numbers and dates of all di local versions. Wetin no dey inside di backup na AWS profiles, SSM parameters, di system key, di password verifier, events, folders, projects, links and commands wey you approve. Use di [manifest of references](cli.md#transportar-apenas-referencias) if you need to carry links too. Check each project before you approve commands again.

## Recover am for another computer {#recuperar-em-outro-computador}

Set di password of di new installation. For di screen of di empty local vault, choose **Restore di backup**. Type di password of dis installation and di phrase wey protect di copy. Choose di file and confirm. Di restore dey check say di file na original, e dey encrypt all di versions again with di key of di destination and e dey save everything inside one transaction. If di phrase no correct, di file don spoil or di vault already get keys, di action go stop.

If di original computer don lose access to di keyring, keep di old files safe. You fit open another installation without writing over dem. For Linux, choose new directory and always use di same full path wen you dey come back to dat installation.

```sh
install -d -m 700 "$HOME/.local/share/vaultcenter-recovery"
VAULTCENTER_HOME="$HOME/.local/share/vaultcenter-recovery" vaultcenter-desktop
```

Di VaultCenter password, di database file or one copy without di phrase no dey enough to recover di values. No publish di backup even if e dey encrypted.

## Automatic copies for Linux {#copias-automaticas-no-linux}

Di [optional service for S3](s3-backup.md) dey make copies wey you fit recover with di same phrase of di series. To turn am on, you need recent copy, di local password and separate permission for terminal. You must install and set up di service separately.

## Update from version 0.1 {#atualizar-da-versao-0-1}

Di app dey keep di account registrations, di projects, di references and di password. Di local vault go start empty. If `local` don already be di name of one AWS account, di app go choose di next free name, like `local-2`. For di CLI, if you no put `-w`, e always choose di vault of di device. Di local paths dey start with `/local/`.

Di first time wey di catalogue open, e go remove old approvals of real commands and e go limit di history to di last 200 events for each vault. Di permissions of di synthetic database of di demo fit reduce from 0644 to 0600. For real catalogue wey you restore for Linux, di app need private folder of di user, normally 0700, and private files, normally 0600. Check who own di backup and where e come from before you correct permissions. We no accept links to dis files.

## Format of version 1 {#formato-da-versao-1}

Di values inside SQLite dey use XChaCha20-Poly1305 with 256-bit key and random 192-bit nonce for each write. Di authentication dey tie each value to di identity of di installation, di path, di version and di date. Names, versions and dates dey visible inside di local database. Di verification dey protect di records wey dem read, but e no stop person wey control di disk from deleting file or putting back one earlier version of di whole database.

Di backup of up to 64 MiB dey start with `VCBACK01`, 16-byte salt and 24-byte nonce. Dem dey pick di salt at random for each manual backup and once for each automatic series. Each file dey get new random nonce. Di Argon2id v19 profile dey use 64 MiB, three iterations, one lane and 32-byte output. XChaCha20-Poly1305 dey authenticate di whole content. Di application dey open di file inside memory and e no dey write temporary plain text file.
