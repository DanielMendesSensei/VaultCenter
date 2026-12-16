---
title: Esika ya kobomba bafungola
---

# Esika ya kobomba bafungola mpe kozongisa

Mpo na kokangisa baprogramɛ ya développement na Linux, tala [bandingisa ya baapp ya local](local-apps.md).

## Kofungola ya liboso {#primeira-abertura}

Fungolá VaultCenter na session na yo ya graphique. Mot de passe ya local, ya bilembo 12 soko koleka, ekambaka kofungola mpe misala ya ntina. Système ya mosala ebombaka fungola ya kobomba mabombi ya mbalakaka mpo na installation moko na moko. App esɛngi kokomisa nkombo, serveur to profil AWS te. Mbala ya liboso ya kokɔta na kofre, ekoki kosɛnga ete ofungola chaveiro ya session.

| Système | Service ya chaveiro | Botali |
| --- | --- | --- |
| Linux | Secret Service na session D-Bus, lokola GNOME Keyring | Etalelami na Fedora |
| macOS | Keychain | Boyokani etiami, botali ya natif ezali naino te |
| Windows | Gestionnaire ya ba identifiants | Boyokani etiami, botali ya natif ezali naino te |

Soki chaveiro ezali te, talá login na session ya graphique, fungolá chaveiro mpe meká lisusu. App ekoboya kobomba ntalo na libateli te. Soki eloko ya ebandeli na chaveiro ebungi, batelá folda ya kala mpe salelá sauvegarde na installation mosusu. Kolongola katalogi to kotia app lisusu ekozongisa fungola te.

## Salá kopi {#criar-uma-copia}

1. Poná **Esika ya kobomba bafungola** mpe fungolá **Bobongisi → Kobongisa ba sauvegarde**.
2. Ndimá mot de passe ya local. Poná liloba ya kozongisa ya molai, moko kaka, ya bilembo 16 soko koleka, mpe ndimá yango.
3. Poná fichier ya sika na ekoki `.vcbackup`. Bombá kopi na esaleli mosusu mpe liloba na esika mosusu. Bongisá kopi nsima ya kobongola bafungola.
4. Mpo na komeka, zongisá kopi na kofre oyo ezali na eloko te. Talá motángo ya bafungola mpe bakopi na lisolo.

Fichier ezali na banzela, ntalo, motángo ya bakopi mpe badati ya bakopi nyonso ya local. Bizali na sauvegarde te: ba profil AWS, ba paramètre ya SSM, fungola ya système, mokambi ya mot de passe, makambo oyo esalemaki, bafolda, misala, baliyanganisi mpe ba commande oyo endimami. Salelá [manifeste ya ba référence](cli.md#transportar-apenas-referencias) soki osengeli mpe komema baliyanganisi. Talá mosala na mosala liboso ya kondima lisusu ba commande.

## Zongisá na komputɛr mosusu {#recuperar-em-outro-computador}

Bongisá mot de passe ya installation ya sika. Na ecran ya esika ya kobomba bafungola oyo ezali na eloko te, poná **Zongisá moboko**. Komá mot de passe ya installation oyo mpe liloba oyo ebatelaki kopi. Poná fichier mpe ndimá. Kozongisa etalaka soki fichier ezali ya solo, ebombaka lisusu na kobomba mabombi bakopi nyonso na fungola ya esika ekoki, mpe ekomaka yango nyonso na mbala moko. Liloba ya mabe, fichier oyo ebebi to kofre oyo ezali na bafungola ekangaka mosala.

Soki komputɛr ya ebandeli ebungisi nzela ya chaveiro, batelá bafichier ya kala. Okoki kofungola installation mosusu, kokoma likolo na yango te. Na Linux, poná folda ya sika mpe salelá ntango nyonso nzela mobimba moko soki ozongi na installation yango.

```sh
install -d -m 700 "$HOME/.local/share/vaultcenter-recovery"
VAULTCENTER_HOME="$HOME/.local/share/vaultcenter-recovery" vaultcenter-desktop
```

Mot de passe ya VaultCenter, fichier ya base de données to kopi na liloba te ekoki te mpo na kozongisa ntalo. Bimisá sauvegarde na polele te, ata ebombami na kobomba mabombi.

## Bakopi ya otomatikɛ na Linux {#copias-automaticas-no-linux}

[Service ya soki olingi mpo na S3](s3-backup.md) esalaka bakopi oyo ekoki kozongisama na liloba moko ya série. Kobandisa esɛngi kopi ya sika, mot de passe ya local mpe ndingisa ya komipesa na terminal. Service esengeli kotiama mpe kobongisama na boye moko.

## Kobongisa uta na kopi 0.1 {#atualizar-da-versao-0-1}

App etikaka bakomi ya ba compte, misala, ba référence mpe mot de passe. Esika ya kobomba bafungola ebandi na eloko te. Soki `local` ezalaki nkombo ya compte ya AWS, app epesaka nkombo oyo ezali na nsima, lokola `local-2`. Na CLI, soki otiki `-w`, ezali kopona kofre ya esaleli ntango nyonso. Banzela ya local ebandaka na `/local/`.

Kofungola ya liboso ya katalogi elongolaka bandimisi ya kala ya ba commande ya solo mpe ekitisaka lisolo na makambo 200 ya suka mpo na kofre moko na moko. Base ya démo ya lokuta ekoki kozwa bandingisa moke uta na 0644 kino 0600. Mpo na katalogi ya solo ezongisami na Linux, app esɛngi folda ya moko ya mosaleli, mbala mingi 0700, mpe bafichier ya moko, mbala mingi 0600. Talá nani azali mokonzi mpe esika sauvegarde euti liboso ya kobongisa bandingisa. Liens ya symbolique na bafichier yango endimami te.

## Ndenge ya kopi 1 {#formato-da-versao-1}

Ntalo na SQLite esalelaka XChaCha20-Poly1305 na fungola ya bits 256 mpe nonce ya mbalakaka ya bits 192 na kokoma nyonso. Botali ekangisaka ntalo moko na moko na lolenge ya installation, nzela, kopi mpe dati. Bankombo, bakopi mpe badati emonanaka na base ya local. Botali ebatelaka bakomi oyo etángami, kasi ekangi te ete moto oyo azali na nguya na disque alongola fichier to azongisa kopi ya kala ya base mobimba.

Sauvegarde ya kino 64 MiB ebandi na `VCBACK01`, salt ya bytes 16 mpe nonce ya bytes 24. Salt ekomaka na mbalakaka na sauvegarde moko na moko ya maboko mpe mbala moko mpo na série ya otomatikɛ. Fichier moko na moko ezwi nonce ya sika ya mbalakaka. Profil Argon2id v19 esalelaka 64 MiB, mbala misato, nzela moko mpe sorti ya bytes 32. Contenu mobimba ezali na botali ya XChaCha20-Poly1305. Application efungoli fichier na mémoire mpe ekomi fichier ya mokomi ya pɛtɛ ya mwa ntango te.
