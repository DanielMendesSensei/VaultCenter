---
title: Madadin a S3
---

# Madadin mai ɗaukuwa a S3 daga Linux

Sabis ɗin yana bin ma'ajiyar gida muddin mai amfani yana shiga. Bayan rubutu a SQLite, yana jira daƙiƙa biyu, yana kwatanta yanayin da aika ta ƙarshe da aka tabbatar kuma yana ƙirƙirar kwafi idan akwai canje-canje. Binciken yana kuma gudana bayan shiga da kusan kowane minti biyar. Canje-canje masu sauri na iya haifar da kwafi ɗaya mai sigogin maɓallai da yawa.

Fayil ɗin yana nan a tsarin `VCBACK01`. Yi amfani da jimlar dawowa ɗaya da ta kwafin da ka zaɓa lokacin kunna jerin. Don dawowa, sauke sigar da kake so ka buɗe **Maido da goyon baya** a ma'ajiya mara komai. Kwafin yana ɗauke da nassoshi, ƙimomi da tarihin sigogi. Manifest na ayyuka da izinin gudanarwa suna nan daban. Sabis ɗin ba ya kwafar bayanan SQLite, bayanan tabbatarwa ko shigarwar keyring zuwa AWS.

## Shigarwa ta farko {#primeira-instalacao}

Wannan saiti na zaɓi ne. Mai shigarwa ba ya ƙirƙirar asusu, buckets ko masu amfani na IAM. Yana amfani da ma'ajiyar gida ta asali a zaman zane na Linux da systemd na mai amfani da Secret Service a buɗe. Idan na'urar ta riga ta da sabis ɗin, duba yanayinsa a sashen [Aiki](#operacao-no-computador-configurado). Kada ka maimaita shigarwa a kan saitin da ke akwai.

1. A VaultCenter, ƙirƙiri kwafi mai ɗaukuwa na yanzu ka tabbatar da dawowa a ma'ajiya mara komai. Ajiye jimlar daban. Har sai ka gama saitin, ka guji gyara maɓallai.
2. A asusun AWS na makoma, shirya bucket S3 na sirri na amfani na gaba ɗaya, da ACLs a kashe, dukkan toshe samun dama na jama'a, SSE-S3 da [versioning a kunne](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html). Jira minti 15 bayan kunna versioning a karon farko. Yi amfani da suna ba tare da digo ba. Abin `portable/VaultCenter.vcbackup` dole ya zama babu kowa. Yi amfani da bucket daban ga kowace ma'ajiya.
3. Ƙirƙiri mai amfani na IAM na musamman don aikawa, ba tare da hanya ta musamman, shiga na console, ƙungiyoyi ko wasu izini ba. Maye gurbin `meu-bucket-de-backup` da ke ƙasa da sunan da ka zaɓa ka ba mai amfani manufar. Ƙirƙiri maɓallin shiga na musamman ka shirya don rubuta shi a tasha. Kada ka yi amfani da shaidar gudanarwa.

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

4. Tabbatar kana da Python 3.11 ko sabo, `/usr/bin/secret-tool`, `/usr/bin/systemctl` da AWS CLI v2 a `~/.local/bin/aws`. Idan kana amfani da AWS CLI v2 a wata hanya, ƙirƙiri hanyar haɗi zuwa wannan fayil mai gudana a wurin da ake tsammani. Yi amfani da asusun Linux ɗaya da yake da ma'ajiya, ba tare da `sudo` ba.
5. Da RPM ko DEB a shigar, shiga `/usr/lib/vaultcenter`. Da cikakken fakitin `.tar.gz`, shiga babban fayil ɗin da aka cire mai ɗauke da `bin/` da `scripts/`. Gudanar da umarnin da ke ƙasa a Bash. Filaye huɗu na farko suna gano makoma. Babu ɗayansu ID na maɓallin shiga.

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

Duba makoma, rubuta `ATIVAR` ka bayar da kalmar sirri ta gida da jimlar kwafin a filaye ɓoyayyu. Bayan haka, rubuta ID da maɓallin sirri na shiga na IAM a filaye biyu ɓoyayyu na mai shigarwa. Kada ka taɓa sanya waɗannan ƙimomi a layin umarni. Aikawa ta farko tana amfani da kwafin da aka tabbatar da kansa. Ana kunna mai sa ido ne kawai bayan S3 ya tabbatar da rubutu.

Idan mai shigarwa ya nuna cewa za a iya ci gaba, maimaita umarnin da sigogi iri ɗaya da `--resume` a rarraba ɗaya. Idan abin ya riga ya wanzu ba tare da rasidi na gida ba, duba sigar da fayil a AWS kafin kowane sabon ƙoƙari. Aikawa ta farko ba ta taɓa maye gurbin abin da ke akwai ba.

## Izini da iyakoki {#autorizacao-e-limites}

- Izinin na gida ne kuma yana zaman kansa daga MCP. Umarnin `vaultcenter-backup enable` yana neman tabbatarwa a tasha, kalmar sirri ta gida da jimlar madadin da aka riga aka gwada. Yana tabbatar da fayil ɗin kuma yana kwatanta abin da ke ciki da ma'ajiya kafin ya ba da izini.
- Jerin yana amfani da sabon salt na Argon2id. VaultCenter yana adana salt da maɓallin da aka samo na jerin kaɗai, an ɓoye su da maɓallin tsarin kuma an haɗa su da asalin ma'ajiya da makomar S3. Kowane fayil yana amfani da nonce bazuwar na bit 192 da XChaCha20-Poly1305. Kalmar sirri da jimlar dawowa suna wajen saitin.
- Maɓallin da aka samo yana ba da damar buɗe kwafin atomatik na wannan jerin. Kare zaman gida da keyring. Tsarin da yake ƙirƙirar fayilolin dole ya sami damar zuwa ƙimomi a ƙwaƙwalwa. Haɗin S3 yana karɓar fayil da aka ɓoye.
- Izinin yana ɗaukar har sai an soke shi. Yin sabon madadin da hannu ko canza kalmar sirri ta gida ba ya canza jimlar jerin atomatik. Don maye gurbin jimlar, soke samun dama ka ba da izini ga sabon jeri da kwafi na kwanan nan na ma'ajiya ɗaya. Tsofaffin sigogi suna ci gaba da buƙatar jimlar da ta ƙirƙire su.
- Mai aikawa yana amfani da shaidar shiga ta musamman a Secret Service da maɓalli maras suna da aka rufe don AWS CLI. Ba ya amfani da bayanin martaba na gudanarwa na na'ura. Izinin IAM da ake buƙata shi ne `s3:PutObject` a abin `portable/VaultCenter.vcbackup`, da HTTPS da SSE-S3 AES256. Kada ka ba mai aikawa karantawa, lissafawa ko gogewa. Dawowa tana buƙatar shiga daban mai izinin karantawa.
- Yi amfani da bucket na sirri, da ACLs a kashe, versioning a kunne da toshe samun dama na jama'a. Tsarin yana tabbatar da asusu da mai amfani ta STS, mai bucket da ake tsammani, amsar checksum SHA-256 da mai ganowa na sigar. Ana sabunta fayil da rasidi na gida bayan tabbatarwar S3 kaɗai. Amsa da ta ɓace na iya haifar da sabuwar sigar a sake aikawa.
- Versioning yana kiyaye tsararrakin da suka gabata. Mutum mai ikon gudanarwa har yanzu zai iya cire su. Sabis ɗin ba ya amfani da Object Lock kuma ba ya ƙayyade ƙarewa ko gogewa ta atomatik.

## Aiki a kwamfutar da aka saita {#operacao-no-computador-configurado}

Umarnin taimako `vaultcenter-backup` ana haɗa shi daban a Linux. Shigar da sabis ɗin na zaɓi ne kuma na gida ne. Manhajar ta asali ba ta kunna asusun AWS ba kuma ba ta ƙirƙirar albarkatu a gajimare ba.

| Ɓangare | Wuri |
| --- | --- |
| Umarnin izini | `~/.local/bin/vaultcenter-backup` |
| Mai ƙirƙira da mai aikawa | `~/.local/libexec/vaultcenter-backup` da `~/.local/libexec/vaultcenter-s3.py` |
| Saitin sirri | `~/.config/vaultcenter-s3/config.json` |
| Kwafi na ƙarshe da aka tabbatar | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| Rasidin S3 | `~/.local/state/vaultcenter-s3/latest.json` |
| Rukunin mai amfani | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

Rasidin yana rubuta kwanan wata UTC, adadi, mai ganowa na sigar S3, makoma da digest na fayil da aka ɓoye. Alamar `~/.local/state/vaultcenter-s3/pending` tana nuna gazawar ƙoƙari na ƙarshe. Idan zaman a buɗe yake, sabis ɗin yana nuna sanarwar gazawa sau ɗaya a awa a mafi yawa. Kwafi mara canji ba ya haifar da zirga-zirga zuwa AWS.

Don duba mai sa ido da ƙoƙarin kwanan nan, yi amfani da

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

Don dakatar da aikawa, yi amfani da

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

Don ci gaba yayin da izinin yake aiki, yi amfani da

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

Don soke jerin, dakatar da aikawa ka gudanar `vaultcenter-backup revoke` a tashar gida. Umarnin yana cire izinin da aka ɓoye. Madadin da suka gabata suna nan. A cire na'ura na dindindin, kashe shaidar shiga ta musamman a IAM ka cire shigarwar Secret Service ma. Soke damar gida ba ya ɓata shaidar shiga ta hanyar sadarwa.

## Gwaji keɓantacce {#teste-isolado}

Gwajin yana amfani da babban fayil na wucin gadi a ƙwaƙwalwa, wani keyring da kwaikwayon API na S3 ba tare da haɗin hanyar sadarwa ba. Yana buƙatar Linux, Bubblewrap, Secret Service na GNOME, D-Bus, Python 3 da pexpect.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
