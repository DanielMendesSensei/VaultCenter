---
title: Lokal na vault
---

# Lokal na vault at pagbawi

Para i-link ang mga development program sa Linux, tingnan ang [mga lokal na pahintulot ng application](local-apps.md).

## Unang pagbukas {#primeira-abertura}

Buksan ang VaultCenter sa graphical session mo. Ang lokal na password, na hindi bababa sa 12 character, ang kumokontrol sa pag-unlock at sa mga protektadong operasyon. Ang operating system ang nag-iimbak ng random na encryption key para sa bawat installation. Hindi nangangailangan ang application ng rehistrasyon, server o AWS profile. Maaaring hilingin ng unang pag-access sa vault na i-unlock mo ang keyring ng session.

| System | Serbisyo ng keyring | Pagpapatunay |
| --- | --- | --- |
| Linux | Secret Service sa pamamagitan ng D-Bus session, tulad ng GNOME Keyring | Nasubukan sa Fedora |
| macOS | Keychain | Naka-configure ang integration, nakabinbin ang native na pagsubok |
| Windows | Credential Manager | Naka-configure ang integration, nakabinbin ang native na pagsubok |

Kung hindi available ang keyring, tingnan ang login sa graphical session, i-unlock ang keyring at subukan muli. Tumatanggi ang application na mag-save ng mga halaga nang walang proteksyon. Kung nawala ang orihinal na entry ng keyring, panatilihin ang lumang folder at gumamit ng backup sa ibang installation. Hindi nababawi ang key sa pagbura ng catalog o pag-reinstall ng application.

## Gumawa ng kopya {#criar-uma-copia}

1. Piliin ang **Lokal na vault** at buksan ang **Mga setting → Lumikha ng backup**.
2. Kumpirmahin ang lokal na password. Pumili ng mahaba at natatanging recovery phrase na hindi bababa sa 16 na character, at kumpirmahin ito.
3. Pumili ng bagong file na may extension na `.vcbackup`. Itabi ang kopya sa ibang device at ang phrase nang hiwalay. I-update ang kopya pagkatapos magpalit ng mga key.
4. Para subukan, bawiin ang kopya sa walang laman na vault. Suriin ang bilang ng mga key at ang mga bersyon sa talaan.

Naglalaman ang file ng mga path, halaga, numero ng bersyon at petsa ng lahat ng lokal na bersyon. Wala sa backup ang mga AWS profile, ang mga parameter ng SSM, ang key ng system, ang verifier ng password, mga event, folder, proyekto, link at mga awtorisadong command. Gamitin ang [manifest ng mga reference](cli.md#transportar-apenas-referencias) kung kailangan mo ring dalhin ang mga link. Suriin ang bawat proyekto bago muling magpahintulot ng mga command.

## Bawiin sa ibang computer {#recuperar-em-outro-computador}

I-set ang password ng bagong installation. Sa screen ng walang lamang lokal na vault, piliin ang **Ibalik ang backup**. I-type ang password ng installation na ito at ang phrase na nagprotekta sa kopya. Piliin ang file at kumpirmahin. Sinusuri ng pagbawi ang pagiging tunay ng file, ine-encrypt muli ang lahat ng bersyon gamit ang key ng destinasyon at isinusulat ang buong set sa isang transaksyon. Titigil ang operasyon kung mali ang phrase, sira ang file o may laman nang mga key ang vault.

Kung nawalan ng access sa keyring ang orihinal na computer, panatilihin ang mga lumang file. Posibleng magbukas ng ibang installation nang hindi ino-overwrite ang mga ito. Sa Linux, pumili ng bagong direktoryo at laging gamitin ang parehong absolute path kapag bumabalik sa installation na iyon.

```sh
install -d -m 700 "$HOME/.local/share/vaultcenter-recovery"
VAULTCENTER_HOME="$HOME/.local/share/vaultcenter-recovery" vaultcenter-desktop
```

Hindi sapat ang password ng VaultCenter, ang file ng database o ang kopyang walang phrase para mabawi ang mga halaga. Huwag i-publish ang backup kahit naka-encrypt.

## Mga awtomatikong kopya sa Linux {#copias-automaticas-no-linux}

Gumagawa ang [opsyonal na serbisyo para sa S3](s3-backup.md) ng mga kopyang mababawi gamit ang parehong phrase ng serye. Kailangan sa pag-activate ang kamakailang kopya, ang lokal na password at isang hiwalay na pahintulot sa terminal. Kailangang i-install at i-configure nang hiwalay ang serbisyo.

## Mag-update mula sa bersyon 0.1 {#atualizar-da-versao-0-1}

Pinapanatili ng app ang mga rehistro ng account, ang mga proyekto, ang mga reference at ang password. Walang laman ang lokal na vault sa simula. Kung ang `local` ay pangalan na ng isang AWS account, pipiliin ng application ang susunod na libreng pangalan, tulad ng `local-2`. Sa CLI, kapag hindi mo inilagay ang `-w`, laging vault ng device ang napipili. Nagsisimula sa `/local/` ang mga lokal na path.

Sa unang pagbukas ng catalog, inaalis ang mga lumang pag-apruba ng totoong command at nililimitahan ang talaan sa huling 200 event bawat vault. Maaaring bawasan mula 0644 tungong 0600 ang mga pahintulot ng sintetikong database ng demo. Para sa totoong catalog na naibalik sa Linux, humihingi ang app ng pribadong folder ng user, karaniwang 0700, at mga pribadong file, karaniwang 0600. Suriin ang may-ari at pinagmulan ng backup bago ayusin ang mga pahintulot. Hindi tinatanggap ang mga link sa mga file na ito.

## Format ng bersyon 1 {#formato-da-versao-1}

Gumagamit ang mga halaga sa SQLite ng XChaCha20-Poly1305 na may 256-bit na key at random na 192-bit na nonce sa bawat pagsulat. Iniuugnay ng authentication ang bawat halaga sa pagkakakilanlan ng installation, sa path, sa bersyon at sa petsa. Nakikita sa lokal na database ang mga pangalan, bersyon at petsa. Pinoprotektahan ng pagsusuri ang mga nabasang record, pero hindi nito napipigilan ang sinumang may kontrol sa disk na magbura ng file o magbalik ng naunang bersyon ng buong database.

Nagsisimula ang backup na hanggang 64 MiB sa `VCBACK01`, isang 16-byte na salt at isang 24-byte na nonce. Bawat manu-manong backup at minsan bawat awtomatikong serye ay may bagong sorteng salt. Bawat file ay tumatanggap ng bagong random na nonce. Gumagamit ang Argon2id v19 profile ng 64 MiB, tatlong iteration, isang lane at 32-byte na output. Ang buong nilalaman ay ino-authenticate ng XChaCha20-Poly1305. Binubuksan ng application ang file sa memorya at hindi nagsusulat ng pansamantalang plain-text na file.
