---
title: Afẹyinti sí S3
---

# Àwọn afẹyinti tí a lè gbé kiri sí S3 láti Linux

Iṣẹ́ náà ń tẹ̀lé àpótí ààbò lórí ẹ̀rọ níwọ̀n ìgbà tí olùlò bá ti wọlé. Lẹ́yìn ìkọ̀wé nínú SQLite, ó ń dúró ìṣẹ́jú-àáyá méjì, ó ń fi ipò wé ìfiránṣẹ́ tó kẹ́yìn tí a jẹ́rìí, ó sì ń ṣẹ̀dá ẹ̀dà nígbà tí ìyípadà bá wà. Ìṣàyẹ̀wò náà tún ń ṣiṣẹ́ lẹ́yìn ìwọlé àti ní nǹkan bí ìṣẹ́jú márùn-ún kọ̀ọ̀kan. Àwọn ìyípadà kíákíá lè ṣẹ̀dá ẹ̀dà kan ṣoṣo pẹ̀lú ọ̀pọ̀ ẹ̀yà àwọn kọ́kọ́rọ́.

Fáìlì náà ṣì wà ní ìgbékalẹ̀ `VCBACK01`. Lo gbólóhùn ìgbàpadà kan náà ti ẹ̀dà tí o yàn nígbà tí o mú ìtẹ̀léra náà ṣiṣẹ́. Láti mú padà, gba ẹ̀yà tí o fẹ́ kí o sì ṣí **Ṣe àtúnṣe sí ìdìbò** nínú àpótí ààbò òfìfo. Ẹ̀dà náà ní àwọn ìtọ́kasí, àwọn iye àti ìtàn àwọn ẹ̀yà. Àwọn àkọsílẹ̀ iṣẹ́ àkànṣe àti àwọn àṣẹ ìṣiṣẹ́ wà lọ́tọ̀. Iṣẹ́ náà kì í ṣẹ̀dà ibi ìpamọ́ dátà SQLite, dátà ìfìdí múlẹ̀ tàbí àwọn àkọsílẹ̀ ibi ìpamọ́ kọ́kọ́rọ́ sí AWS.

## Fífi sórí ẹ̀rọ àkọ́kọ́ {#primeira-instalacao}

Ìṣètò yìí jẹ́ àṣàyàn. Olùfisórí kì í ṣẹ̀dá àwọn àkáǹtì, bọ́kẹ́ẹ̀tì tàbí àwọn olùlò IAM. Ó ń lo àpótí ààbò lórí ẹ̀rọ àtìlẹ̀yìn nínú àkókò iṣẹ́ onírísí àwòrán ti Linux pẹ̀lú systemd olùlò àti Secret Service tí a ti ṣí. Tí ẹ̀rọ náà bá ti ní iṣẹ́ náà, ṣàyẹ̀wò ipò rẹ̀ nínú abala [Iṣẹ́](#operacao-no-computador-configurado). Má ṣe tún fífi sórí ẹ̀rọ ṣe lórí ìṣètò tó wà.

1. Nínú VaultCenter, ṣẹ̀dá ẹ̀dà tí a lè gbé kiri tuntun kí o sì ṣàyẹ̀wò ìgbàpadà nínú àpótí ààbò òfìfo. Fi gbólóhùn náà pamọ́ lọ́tọ̀. Títí tí o ó fi parí ìṣètò, yẹra fún ṣíṣàtúnṣe àwọn kọ́kọ́rọ́.
2. Nínú àkáǹtì AWS ibi tí a ń lọ, múra bọ́kẹ́ẹ̀tì S3 aládàáni fún lílò gbogbogbò sílẹ̀, pẹ̀lú ACL tí a pa, gbogbo ìdènà ìwọlé gbogbo ènìyàn, SSE-S3 àti [ìṣàkóso ẹ̀yà tí a ti tan](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html). Dúró ìṣẹ́jú 15 lẹ́yìn títan ìṣàkóso ẹ̀yà fún ìgbà àkọ́kọ́. Lo orúkọ láìsí àmì ìdánudúró. Ohun `portable/VaultCenter.vcbackup` gbọ́dọ̀ wà láìní onítọ̀hún. Lo bọ́kẹ́ẹ̀tì yàtọ̀ fún àpótí ààbò kọ̀ọ̀kan.
3. Ṣẹ̀dá olùlò IAM àdáni fún fífiránṣẹ́, láìsí ọ̀nà àdáni, ìwọlé console, ẹgbẹ́ tàbí àwọn àṣẹ mìíràn. Fi orúkọ tí o yàn rọ́pò `meu-bucket-de-backup` nísàlẹ̀ kí o sì fi ìlànà náà fún olùlò náà. Ṣẹ̀dá kọ́kọ́rọ́ ìwọlé àdáni kí o sì múra láti tẹ̀ ẹ́ sínú tẹ́mínà. Má ṣe lo ẹ̀rí ìwọlé olùṣàkóso.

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

4. Ṣàyẹ̀wò pé o ní Python 3.11 tàbí tó ga jù, `/usr/bin/secret-tool`, `/usr/bin/systemctl` àti AWS CLI v2 ní `~/.local/bin/aws`. Tí o bá ti ń lo AWS CLI v2 ní ọ̀nà mìíràn, ṣẹ̀dá ìsopọ̀ sí fáìlì ìṣiṣẹ́ yẹn ní ibi tí a ń retí. Lo àkáǹtì Linux kan náà tí ó ní àpótí ààbò, láìsí `sudo`.
5. Pẹ̀lú RPM tàbí DEB tí a ti fi sórí ẹ̀rọ, wọ `/usr/lib/vaultcenter`. Pẹ̀lú àpò kíkún `.tar.gz`, wọ àpò tí a yọ jáde tí ó ní `bin/` àti `scripts/`. Ṣe àṣẹ tó wà nísàlẹ̀ nínú Bash. Àwọn pápá mẹ́rin àkọ́kọ́ ń dámọ̀ ibi tí a ń lọ. Kò sí èyí tí ó jẹ́ ID kọ́kọ́rọ́ ìwọlé.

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

Ṣàyẹ̀wò ibi tí a ń lọ, tẹ `ATIVAR` kí o sì fi ọ̀rọ̀ aṣínà ẹ̀rọ àti gbólóhùn ẹ̀dà náà sínú àwọn pápá tí a fi pamọ́. Lẹ́yìn náà, tẹ ID àti kọ́kọ́rọ́ àṣírí ìwọlé IAM sínú àwọn pápá méjì tí a fi pamọ́ ti olùfisórí. Má ṣe fi àwọn iye wọ̀nyí sínú ìlà àṣẹ láé. Ìfiránṣẹ́ àkọ́kọ́ ń lo ẹ̀dà tí a ti ṣàyẹ̀wò fúnra rẹ̀. A kì í tan olùṣàbójútó títí S3 yóò fi jẹ́rìí ìkọ̀wé.

Tí olùfisórí bá fi hàn pé a lè tẹ̀síwájú, tún àṣẹ náà ṣe pẹ̀lú àwọn pàrámítà kan náà àti `--resume` nínú ìpín kan náà. Tí ohun náà bá ti wà láìsí ìwé ẹ̀rí lórí ẹ̀rọ, ṣàyẹ̀wò ẹ̀yà àti fáìlì ní AWS kí o tó gbìyànjú mìíràn. Ìfiránṣẹ́ àkọ́kọ́ kì í rọ́pò ohun tó ti wà láé.

## Àṣẹ àti àwọn ààlà {#autorizacao-e-limites}

- Àṣẹ náà wà lórí ẹ̀rọ ó sì jẹ́ òmìnira kúrò lọ́wọ́ MCP. Àṣẹ `vaultcenter-backup enable` ń béèrè ìjẹ́rìí nínú tẹ́mínà, ọ̀rọ̀ aṣínà ẹ̀rọ àti gbólóhùn afẹyinti tí a ti dán wò. Ó ń jẹ́rìí fáìlì náà ó sì ń fi àkóónú rẹ̀ wé àpótí ààbò kí ó tó fàṣẹ sí i.
- Ìtẹ̀léra náà ń lo salt Argon2id tuntun. VaultCenter ń pa salt àti kọ́kọ́rọ́ tí a yọ jáde ti ìtẹ̀léra náà nìkan mọ́, tí kọ́kọ́rọ́ ẹ̀rọ fi pamọ́ tí a sì so mọ́ ìdánimọ̀ àpótí ààbò àti ibi tí a ń lọ ní S3. Fáìlì kọ̀ọ̀kan ń lo nonce aláìlétò 192-bit àti XChaCha20-Poly1305. Ọ̀rọ̀ aṣínà àti gbólóhùn ìgbàpadà wà lóde ìṣètò.
- Kọ́kọ́rọ́ tí a yọ jáde jẹ́ kí a lè ṣí àwọn ẹ̀dà àdáṣe ti ìtẹ̀léra yẹn. Dáàbò bo àkókò iṣẹ́ lórí ẹ̀rọ àti ibi ìpamọ́ kọ́kọ́rọ́. Ìlànà tí ó ń ṣẹ̀dá àwọn fáìlì gbọ́dọ̀ wọlé sí àwọn iye nínú ìrántí. Ìsopọ̀ S3 ń gba fáìlì tí a ti fi pamọ́.
- Àṣẹ náà wà títí a ó fi fagilé e. Ṣíṣe afẹyinti ọwọ́ tuntun tàbí yíyí ọ̀rọ̀ aṣínà ẹ̀rọ padà kò yí gbólóhùn ìtẹ̀léra àdáṣe padà. Láti rọ́pò gbólóhùn náà, fagilé ìwọlé kí o sì fàṣẹ sí ìtẹ̀léra tuntun pẹ̀lú ẹ̀dà tuntun ti àpótí ààbò kan náà. Àwọn ẹ̀yà àtijọ́ ṣì nílò gbólóhùn tí ó ṣẹ̀dá wọn.
- Olùfiránṣẹ́ ń lo ẹ̀rí ìwọlé àdáni nínú Secret Service àti olùdámọ̀ aláìlórúkọ tí a fi èdìdì dì fún AWS CLI. Kì í lo pròfáìlì olùṣàkóso ẹ̀rọ. Àṣẹ IAM tí a nílò ni `s3:PutObject` lórí ohun `portable/VaultCenter.vcbackup`, pẹ̀lú HTTPS àti SSE-S3 AES256. Má ṣe fún olùfiránṣẹ́ ní àṣẹ kíkà, àtòjọ tàbí píparẹ́. Ìgbàpadà nílò ìwọlé lọ́tọ̀ pẹ̀lú àṣẹ kíkà.
- Lo bọ́kẹ́ẹ̀tì aládàáni, pẹ̀lú ACL tí a pa, ìṣàkóso ẹ̀yà tí a ti tan àti ìdènà ìwọlé gbogbo ènìyàn. Ètò náà ń ṣàyẹ̀wò àkáǹtì àti olùlò nípasẹ̀ STS, olóhun bọ́kẹ́ẹ̀tì tí a ń retí, èsì checksum SHA-256 àti ìdánimọ̀ ẹ̀yà. A ń ṣe ìmúdójúìwọ̀n fáìlì àti ìwé ẹ̀rí lórí ẹ̀rọ lẹ́yìn ìjẹ́rìí S3 nìkan. Èsì tí ó sọnù lè fa ẹ̀yà tuntun nígbà ìfiránṣẹ́ padà.
- Ìṣàkóso ẹ̀yà ń pa àwọn ìran tẹ́lẹ̀ mọ́. Ẹni tí ó ní agbára olùṣàkóso ṣì lè yọ wọ́n kúrò. Iṣẹ́ náà kì í lo Object Lock, kì í sì í ṣàlàyé ìparí tàbí píparẹ́ àdáṣe.

## Iṣẹ́ lórí kọ̀ǹpútà tí a ti ṣètò {#operacao-no-computador-configurado}

Àṣẹ olùrànlọ́wọ́ `vaultcenter-backup` ni a kọ́ lọ́tọ̀ lórí Linux. Fífi iṣẹ́ náà sórí ẹ̀rọ jẹ́ àṣàyàn ó sì wà lórí ẹ̀rọ. Ohun èlò àtìlẹ̀yìn kì í mú àkáǹtì AWS ṣiṣẹ́ tàbí ṣẹ̀dá àwọn ohun àmúlò àwọsánmà.

| Èròjà | Ibi |
| --- | --- |
| Àṣẹ ìfàṣẹsí | `~/.local/bin/vaultcenter-backup` |
| Olùṣẹ̀dá àti olùfiránṣẹ́ | `~/.local/libexec/vaultcenter-backup` àti `~/.local/libexec/vaultcenter-s3.py` |
| Ìṣètò ìkọ̀kọ̀ | `~/.config/vaultcenter-s3/config.json` |
| Ẹ̀dà tó kẹ́yìn tí a jẹ́rìí | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| Ìwé ẹ̀rí S3 | `~/.local/state/vaultcenter-s3/latest.json` |
| Àwọn ẹyọ olùlò | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

Ìwé ẹ̀rí náà ń kọ déètì UTC, àwọn iye, ìdánimọ̀ ẹ̀yà S3, ibi tí a ń lọ àti digest fáìlì tí a fi pamọ́. Àmì `~/.local/state/vaultcenter-s3/pending` ń fi hàn pé ìgbìyànjú tó kẹ́yìn kùnà. Pẹ̀lú àkókò iṣẹ́ ní ṣíṣí, iṣẹ́ náà ń fi ìfitónilétí ìkùnà hàn lẹ́ẹ̀kan ní wákàtí kan ní ọ̀pọ̀jù. Ẹ̀dà láìsí ìyípadà kì í fa ìrìnnà sí AWS.

Láti ṣàyẹ̀wò olùṣàbójútó àti àwọn ìgbìyànjú àìpẹ́, lo

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

Láti dá àwọn ìfiránṣẹ́ dúró, lo

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

Láti tún bẹ̀rẹ̀ nígbà tí àṣẹ náà ṣì wà ní agbára, lo

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

Láti fagilé ìtẹ̀léra náà, dá àwọn ìfiránṣẹ́ dúró kí o sì ṣe `vaultcenter-backup revoke` nínú tẹ́mínà lórí ẹ̀rọ. Àṣẹ náà ń yọ àṣẹ tí a fi pamọ́ kúrò. Àwọn afẹyinti tẹ́lẹ̀ ń wà. Nígbà tí a bá ń yọ ẹ̀rọ kúrò pátápátá, pa ẹ̀rí ìwọlé àdáni náà nínú IAM pẹ̀lú kí o sì yọ ohun tí a kọ sínú Secret Service kúrò. Fífagilé ìwọlé lórí ẹ̀rọ kì í sọ ẹ̀rí ìwọlé nẹ́tíwọ́ọ̀kì di aláìwúlò.

## Ìdánwò tí a yà sọ́tọ̀ {#teste-isolado}

Ìdánwò náà ń lo àpò fún ìgbà díẹ̀ nínú ìrántí, ibi ìpamọ́ kọ́kọ́rọ́ mìíràn àti àfarawé API S3 láìsí ìsopọ̀ nẹ́tíwọ́ọ̀kì. Ó nílò Linux, Bubblewrap, GNOME Secret Service, D-Bus, Python 3 àti pexpect.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
