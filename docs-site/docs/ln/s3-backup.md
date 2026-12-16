---
title: Sauvegarde na S3
---

# Sauvegarde oyo ekoki komema na S3 na Linux

Service elandaka esika ya kobomba bafungola ntango mosaleli akangani. Nsima ya kokoma na SQLite, ezelaka bisekondi mibale, ekokanisaka etat na kotinda ya suka endimami mpe esalaka kopi ntango ezali na mbongwana. Botali esalemaka mpe nsima ya login mpe na miniti mitano mpenza. Mbongwana ya noki ekoki kosala kopi moko na bakopi ebele ya bafungola.

Fichier etikali na ndenge `VCBACK01`. Salelá liloba ya kozongisa moko na kopi oyo oponaki ntango obandisaki série. Mpo na kozongisa, kitisá kopi olingi mpe fungolá **Zongisá moboko** na kofre oyo ezali na eloko te. Kopi ezali na ba référence, ntalo mpe lisolo ya bakopi. Bamanifeste ya mosala mpe ndingisa ya kosala ezali na bokabwani. Service ekopaka base SQLite, ba données ya botali to bikɔkɔ ya chaveiro na AWS te.

## Kotia ya liboso {#primeira-instalacao}

Bobongisi oyo ezali ya soki olingi. Installateur asalaka ba compte, ba bucket to bamosaleli IAM te. Esalelaka esika ya kobomba bafungola ya ebandeli na session ya graphique ya Linux na systemd ya mosaleli mpe Secret Service efungwami. Soki masini ezali na service já, talá etat na eteni [Mosala](#operacao-no-computador-configurado). Zongelá kotia likolo ya bobongisi oyo ezali já te.

1. Na VaultCenter, salá kopi ya sikoyo oyo ekoki komema mpe talá kozongisa na kofre oyo ezali na eloko te. Bombá liloba na esika mosusu. Kino osilisi bobongisi, kobongola bafungola te.
2. Na compte ya AWS ya esika ya kokende, bongisá bucket S3 ya moko ya mosaleli nyonso, na ACL ekangami, bokangami nyonso ya nzela ya bato nyonso, SSE-S3 mpe [versionnement efungwami](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html). Zelá miniti 15 nsima ya kobandisa versionnement mbala ya liboso. Salelá nkombo na mpɔtɔ te. Objet `portable/VaultCenter.vcbackup` esengeli kozala ya mpamba. Salelá bucket ekeseni mpo na kofre moko na moko.
3. Salá mosaleli IAM ya moko mpo na kotinda, na nzela ya yo moko te, login ya console te, bisanga to ndingisa mosusu te. Bongolá `meu-bucket-de-backup` na nsima na nkombo oyo oponi mpe pesá mosaleli politique. Salá fungola ya nzela ya moko mpe bongisá yo mpo na kokoma yango na terminal. Salelá elembo ya bokambi te.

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

4. Talá soki ozali na Python 3.11 to koleka, `/usr/bin/secret-tool`, `/usr/bin/systemctl` mpe AWS CLI v2 na `~/.local/bin/aws`. Soki osalelaka AWS CLI v2 na nzela mosusu, salá lien na fichier yango na esika oyo ezali kozelama. Salelá compte Linux moko oyo ezali na kofre, na `sudo` te.
5. Na RPM to DEB etiami, kɔtá na `/usr/lib/vaultcenter`. Na paki mobimba `.tar.gz`, kɔtá na folda oyo ebimisami oyo ezali na `bin/` mpe `scripts/`. Salá commande oyo na nsima na Bash. Bikolo minei ya liboso elakisi esika ya kokende. Moko na yango ezali ID ya fungola ya nzela te.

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

Talá esika ya kokende, komá `ATIVAR` mpe pesá mot de passe ya local mpe liloba ya kopi na bikolo ebombami. Na nsima, komá ID mpe fungola ya sekele ya nzela ya IAM na bikolo mibale ebombami ya installateur. Tiá ntalo yango na molɔngɔ ya commande ata mbala moko te. Kotinda ya liboso esalelaka kopi oyo etalami. Moniteur ebandi kaka nsima ya S3 ndimisi kokoma.

Soki installateur elakisi ete okoki kokoba, salá commande lisusu na ba paramètre moko mpe `--resume` na distribution moko. Soki objet ezali já na recu ya local te, talá kopi mpe fichier na AWS liboso ya komeka lisusu. Kotinda ya liboso ebongolaka objet oyo ezali já te.

## Ndingisa mpe bokangami {#autorizacao-e-limites}

- Ndingisa ezali ya local mpe ekabolami na MCP. Commande `vaultcenter-backup enable` esɛngi ndimisi na terminal, mot de passe ya local mpe liloba ya sauvegarde oyo etalami já. Etalaka fichier mpe ekokanisaka contenu na kofre liboso ya kondima.
- Série esalelaka salt ya sika ya Argon2id. VaultCenter ebombaka kaka salt mpe fungola oyo euti na série, ebombami na kobomba mabombi na fungola ya système mpe ekangani na identité ya kofre mpe na esika ya kokende ya S3. Fichier moko na moko esalelaka nonce ya mbalakaka ya bits 192 mpe XChaCha20-Poly1305. Mot de passe mpe liloba ya kozongisa ezali libanda ya bobongisi.
- Fungola oyo euti epesaka nzela ya kofungola bakopi ya otomatikɛ ya série yango. Batelá session ya local mpe chaveiro. Processus oyo esalaka bafichier esengeli kokɔta na ntalo na mémoire. Boyokani na S3 ezwaka fichier ebombami na kobomba mabombi.
- Ndingisa ezali kino ekolongolama. Kosala sauvegarde ya sika na maboko to kobongola mot de passe ya local ebongoli liloba ya série ya otomatikɛ te. Mpo na kobongola liloba, longolá nzela mpe ndimá série ya sika na kopi ya sika ya kofre moko. Bakopi ya kala esɛngaka naino liloba oyo esalaki yango.
- Motindi esalelaka elembo ya moko na Secret Service mpe descripteur ya mpamba ekangami mpo na AWS CLI. Esalelaka profil ya bokambi ya masini te. Ndingisa ya IAM oyo esengeli ezali `s3:PutObject` na objet `portable/VaultCenter.vcbackup`, na HTTPS mpe SSE-S3 AES256. Pesá motindi nzela ya kotanga, kotánga to kolongola te. Kozongisa esɛngi login mosusu na ndingisa ya kotanga.
- Salelá bucket ya moko, na ACL ekangami, versionnement efungwami mpe bokangami ya nzela ya bato nyonso. Système etalaka compte mpe mosaleli na STS, mokonzi ya bucket oyo ezali kozelama, eyano ya checksum SHA-256 mpe identifiant ya kopi. Fichier mpe recu ya local ebongisami kaka nsima ya ndimisi ya S3. Eyano oyo ebungi ekoki kosala kopi ya sika na kotinda lisusu.
- Versionnement ebatelaka bakopi ya liboso. Moto oyo azali na nguya ya bokambi akoki naino kolongola yango. Service esalelaka Object Lock te mpe etiaka ntango ya kosila to kolongola ya otomatikɛ te.

## Mosala na komputɛr oyo ebongisami {#operacao-no-computador-configurado}

Commande ya lisungi `vaultcenter-backup` esalemaka na bokabwani na Linux. Kotia service ezali ya soki olingi mpe ya local. Application ya ebandeli ebandisaka compte ya AWS te mpe esalaka biloko na nuage te.

| Eteni | Esika |
| --- | --- |
| Commande ya ndingisa | `~/.local/bin/vaultcenter-backup` |
| Mosali mpe motindi | `~/.local/libexec/vaultcenter-backup` mpe `~/.local/libexec/vaultcenter-s3.py` |
| Bobongisi ya moko | `~/.config/vaultcenter-s3/config.json` |
| Kopi ya suka endimami | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| Recu ya S3 | `~/.local/state/vaultcenter-s3/latest.json` |
| Ba unité ya mosaleli | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

Recu ekomaka dati ya UTC, motángo, identifiant ya kopi ya S3, esika ya kokende mpe digest ya fichier ebombami na kobomba mabombi. Elembo `~/.local/state/vaultcenter-s3/pending` elakisi libunga na komeka ya suka. Ntango session efungwami, service emonisaka mayebisi ya libunga mbala moko na ngonga mingi. Kopi na mbongwana te esalaka mpiko na AWS te.

Mpo na kotala moniteur mpe komeka ya sika, salelá

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

Mpo na kopema na kotinda, salelá

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

Mpo na kozonga ntango ndingisa ezali naino malamu, salelá

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

Mpo na kokanga série, pemá na kotinda mpe salá `vaultcenter-backup revoke` na terminal ya local. Commande elongolaka ndingisa ebombami na kobomba mabombi. Bakopi ya liboso etikalaka. Mpo na kolongola masini mobimba, kangá mpe elembo ya moko na IAM mpe longolá eloko na Secret Service. Kolongola nzela ya local ekangaka bilembo ya réseau te.

## Botali ya bokabwani {#teste-isolado}

Botali esalelaka folda ya mwa ntango na mémoire, chaveiro mosusu mpe lokuta ya API ya S3 na boyokani na réseau te. Esɛngi Linux, Bubblewrap, Secret Service ya GNOME, D-Bus, Python 3 mpe pexpect.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
