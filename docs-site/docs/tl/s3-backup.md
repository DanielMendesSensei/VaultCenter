---
title: Backup sa S3
---

# Mga portable na backup sa S3 mula sa Linux

Sinusubaybayan ng serbisyo ang lokal na vault habang nakakonekta ang user. Pagkatapos ng pagsulat sa SQLite, naghihintay ito ng dalawang segundo, inihahambing ang estado sa huling kumpirmadong padala at gumagawa ng kopya kapag may mga pagbabago. Tumatakbo rin ang pagsusuri pagkatapos ng login at humigit-kumulang kada limang minuto. Ang mabibilis na pagbabago ay maaaring magresulta sa iisang kopya na may maraming bersyon ng mga key.

Nananatili ang file sa format na `VCBACK01`. Gamitin ang parehong recovery phrase ng kopyang pinili mo sa pag-activate ng serye. Para magbawi, i-download ang gustong bersyon at buksan ang **Ibalik ang backup** sa walang laman na vault. Naglalaman ang kopya ng mga reference, halaga at talaan ng mga bersyon. Hiwalay ang mga manifest ng proyekto at ang mga pahintulot sa pagpapatakbo. Hindi kinokopya ng serbisyo sa AWS ang SQLite database, ang data ng authentication o ang mga entry ng keyring.

## Unang pag-install {#primeira-instalacao}

Opsyonal ang configuration na ito. Hindi gumagawa ang installer ng mga account, bucket o IAM user. Ginagamit nito ang default na lokal na vault sa graphical session ng Linux na may user systemd at naka-unlock na Secret Service. Kung may serbisyo na ang makina, suriin ang estado nito sa seksyong [Operasyon](#operacao-no-computador-configurado). Huwag ulitin ang pag-install sa ibabaw ng umiiral na configuration.

1. Sa VaultCenter, gumawa ng kasalukuyang portable na kopya at subukan ang pagbawi sa walang laman na vault. Itabi nang hiwalay ang phrase. Hanggang matapos ang configuration, iwasang i-edit ang mga key.
2. Sa destinasyong AWS account, maghanda ng pribadong general-purpose na S3 bucket, na naka-disable ang mga ACL, naka-on ang lahat ng block sa pampublikong access, SSE-S3 at [naka-enable ang versioning](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html). Maghintay ng 15 minuto pagkatapos i-enable ang versioning sa unang pagkakataon. Gumamit ng pangalang walang tuldok. Dapat libre ang object na `portable/VaultCenter.vcbackup`. Gumamit ng ibang bucket para sa bawat vault.
3. Gumawa ng IAM user na eksklusibo para sa pagpapadala, walang custom na path, walang console login, walang grupo o ibang pahintulot. Palitan ang `meu-bucket-de-backup` sa ibaba ng napili mong pangalan at italaga ang patakaran sa user. Gumawa ng eksklusibong access key at maging handang i-type ito sa terminal. Huwag gumamit ng administrative credential.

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

4. Tiyaking may Python 3.11 o mas bago ka, `/usr/bin/secret-tool`, `/usr/bin/systemctl` at ang AWS CLI v2 sa `~/.local/bin/aws`. Kung gumagamit ka na ng AWS CLI v2 sa ibang path, gumawa ng link sa executable na iyon sa inaasahang lugar. Gamitin ang parehong Linux account na may-ari ng vault, nang walang `sudo`.
5. Kung naka-install ang RPM o DEB, pumasok sa `/usr/lib/vaultcenter`. Kung kumpletong `.tar.gz` na package, pumasok sa na-extract na folder na may `bin/` at `scripts/`. Patakbuhin ang command sa ibaba sa Bash. Tinutukoy ng unang apat na field ang destinasyon. Wala sa mga iyon ang ID ng access key.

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

Suriin ang destinasyon, i-type ang `ATIVAR` at ibigay ang lokal na password at ang phrase ng kopya sa mga nakatagong field. Pagkatapos, i-type ang ID at secret na access key ng IAM sa dalawang nakatagong field ng installer. Huwag kailanman ilagay ang mga halagang ito sa command line. Ginagamit ng unang padala ang mismong kopyang nasuri na. Ina-activate lang ang monitor pagkatapos kumpirmahin ng S3 ang pagsulat.

Kung ipahiwatig ng installer na posibleng magpatuloy, ulitin ang command gamit ang parehong mga parameter at `--resume` sa parehong distribusyon. Kung umiiral na ang object na walang lokal na resibo, suriin ang bersyon at ang file sa AWS bago ang anumang bagong pagsubok. Hindi kailanman pinapalitan ng unang padala ang umiiral na object.

## Pahintulot at mga limitasyon {#autorizacao-e-limites}

- Lokal ang pahintulot at hiwalay sa MCP. Humihingi ang command na `vaultcenter-backup enable` ng kumpirmasyon sa terminal, ng lokal na password at ng phrase ng backup na nasubukan na. Ina-authenticate nito ang file at inihahambing ang nilalaman sa vault bago magpahintulot.
- Gumagamit ang serye ng bagong Argon2id salt. Ang salt at ang derived key ng serye lang ang itinatago ng VaultCenter, naka-encrypt gamit ang key ng system at nakatali sa pagkakakilanlan ng vault at sa destinasyong S3. Gumagamit ang bawat file ng random na 192-bit na nonce at XChaCha20-Poly1305. Nasa labas ng configuration ang password at ang recovery phrase.
- Pinapayagan ng derived key na buksan ang mga awtomatikong kopya ng seryeng iyon. Protektahan ang lokal na session at ang keyring. Kailangang ma-access ng process na gumagawa ng mga file ang mga halaga sa memorya. Ang naka-encrypt na file ang natatanggap ng integration sa S3.
- Tumatagal ang pahintulot hanggang bawiin. Hindi binabago ng bagong manu-manong backup o ng pagpapalit ng lokal na password ang phrase ng awtomatikong serye. Para palitan ang phrase, bawiin ang access at magpahintulot ng bagong serye gamit ang kamakailang kopya ng parehong vault. Ang mga lumang bersyon ay nangangailangan pa rin ng phrase na pinagmulan nila.
- Gumagamit ang nagpapadala ng nakalaang credential sa Secret Service at ng selyadong anonymous descriptor para sa AWS CLI. Hindi nito ginagamit ang administrative profile ng makina. Ang kinakailangang pahintulot sa IAM ay `s3:PutObject` sa object na `portable/VaultCenter.vcbackup`, na may HTTPS at SSE-S3 AES256. Huwag magbigay sa nagpapadala ng pahintulot na magbasa, maglista o magbura. Nangangailangan ang pagbawi ng hiwalay na login na may pahintulot na magbasa.
- Gumamit ng pribadong bucket, na naka-disable ang mga ACL, naka-on ang versioning at naka-block ang pampublikong access. Sinusuri ng system ang account at user sa pamamagitan ng STS, ang inaasahang may-ari ng bucket, ang sagot ng SHA-256 checksum at ang identifier ng bersyon. Ina-update lang ang lokal na file at resibo pagkatapos ng kumpirmasyon ng S3. Ang nawalang sagot ay maaaring magdulot ng bagong bersyon sa muling pagpapadala.
- Pinapanatili ng versioning ang mga naunang henerasyon. Maaari pa rin silang alisin ng taong may kapangyarihang administratibo. Hindi gumagamit ng Object Lock ang serbisyo at hindi ito nagtatakda ng expiration o awtomatikong pagbura.

## Operasyon sa naka-configure na computer {#operacao-no-computador-configurado}

Hiwalay na kino-compile sa Linux ang pantulong na command na `vaultcenter-backup`. Opsyonal at lokal ang pag-install ng serbisyo. Hindi nag-a-activate ng AWS account o gumagawa ng mga cloud resource ang default na application.

| Bahagi | Lokasyon |
| --- | --- |
| Command ng pahintulot | `~/.local/bin/vaultcenter-backup` |
| Tagagawa at tagapagpadala | `~/.local/libexec/vaultcenter-backup` at `~/.local/libexec/vaultcenter-s3.py` |
| Pribadong configuration | `~/.config/vaultcenter-s3/config.json` |
| Huling kumpirmadong kopya | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| Resibo ng S3 | `~/.local/state/vaultcenter-s3/latest.json` |
| Mga unit ng user | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

Itinatala ng resibo ang petsa sa UTC, mga bilang, identifier ng bersyon ng S3, destinasyon at digest ng naka-encrypt na file. Ang marker na `~/.local/state/vaultcenter-s3/pending` ay nagpapahiwatig ng pagkabigo ng huling pagsubok. Kapag bukas ang session, nagpapakita ang serbisyo ng notification ng pagkabigo nang hindi hihigit sa isang beses kada oras. Ang kopyang walang pagbabago ay hindi lumilikha ng trapiko sa AWS.

Para suriin ang monitor at ang mga kamakailang pagsubok, gamitin ang

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

Para i-pause ang mga padala, gamitin ang

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

Para ipagpatuloy habang may bisa pa ang pahintulot, gamitin ang

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

Para kanselahin ang serye, i-pause ang mga padala at patakbuhin ang `vaultcenter-backup revoke` sa lokal na terminal. Inaalis ng command ang naka-encrypt na pahintulot. Nananatili ang mga naunang backup. Sa tuluyang pag-alis sa makina, i-disable din ang nakalaang credential sa IAM at alisin ang entry sa Secret Service. Hindi pinapawalang-bisa ng pagbawi ng lokal na access ang mga network credential.

## Hiwalay na pagsubok {#teste-isolado}

Gumagamit ang pagsubok ng pansamantalang folder sa memorya, ibang keyring at simulation ng S3 API na walang koneksyon sa network. Nangangailangan ng Linux, Bubblewrap, GNOME Secret Service, D-Bus, Python 3 at pexpect.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
