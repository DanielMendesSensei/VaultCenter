---
title: የS3 ምትኬ
---

# በLinux ላይ ተንቀሳቃሽ ምትኬዎች በS3

አገልግሎቱ ተጠቃሚው እስከገባ ድረስ አካባቢያዊውን ማከማቻ ይከታተላል። በSQLite ውስጥ ጽሑፍ ከተከናወነ በኋላ ሁለት ሴኮንድ ይጠብቃል፣ ሁኔታውን ከመጨረሻው የተረጋገጠ ስርጭት ጋር ያወዳድራል፣ ለውጦች ካሉም ቅጂ ይፈጥራል። ማረጋገጫው ከመግባት በኋላና በግምት በየአምስት ደቂቃ ይሠራል። ፈጣን ለውጦች የቁልፎቹን በርካታ ስሪቶች የያዘ አንድ ቅጂ ብቻ ሊፈጥሩ ይችላሉ።

ፋይሉ በ`VCBACK01` ቅርጸት ይቆያል። ተከታታዩን ሲያነቁ በመረጡት ቅጂ ተመሳሳይ የመልሶ ማግኛ ሐረግ ይጠቀሙ። ለመመለስ የሚፈለገውን ስሪት ያውርዱና ባዶ በሆነ ማከማቻ ውስጥ **የመጠባበቂያ መልሶ ማቋቋም** ን ይክፈቱ። ቅጂው ማጣቀሻዎችን፣ እሴቶችን እና የስሪቶችን ታሪክ ይይዛል። የፕሮጀክት ማኒፌስቶች እና የማስኬድ ፈቃዶች ለየብቻ ይቆያሉ። አገልግሎቱ የSQLite የመረጃ ቋቱን፣ የማረጋገጫ ውሂብን ወይም የቁልፍ ማስቀመጫ መዝገቦችን ወደ AWS አይገለብጥም።

## የመጀመሪያ ጭነት {#primeira-instalacao}

ይህ ውቅር አማራጭ ነው። ጫኚው መለያዎችን፣ ባልዲዎችን ወይም የIAM ተጠቃሚዎችን አይፈጥርም። በተጠቃሚ systemd እና በተከፈተ Secret Service በLinux ግራፊክ ክፍለ ጊዜ ውስጥ ነባሪውን አካባቢያዊ ማከማቻ ይጠቀማል። ማሽኑ አገልግሎቱ አስቀድሞ ካለው ሁኔታውን በ[አሠራር](#operacao-no-computador-configurado) ክፍል ውስጥ ያመሳክሩ። በነባሩ ውቅር ላይ ጭነቱን አይድገሙ።

1. በVaultCenter ውስጥ የአሁኑን ተንቀሳቃሽ ቅጂ ይፍጠሩና መልሶ ማግኘቱን ባዶ በሆነ ማከማቻ ውስጥ ያመሳክሩ። ሐረጉን ለየብቻ ያስቀምጡ። ውቅሩ እስኪያልቅ ድረስ ቁልፎችን ከማርትዕ ይቆጠቡ።
2. በመድረሻው የAWS መለያ ውስጥ ACLs ያጠፋ፣ ሁሉም የይፋ መዳረሻ ማገጃዎች ያሉት፣ SSE-S3 ያለውና [ስሪት መያዝ የነቃበት](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html) የግል አጠቃላይ ዓላማ S3 ባልዲ ያዘጋጁ። ስሪት መያዝን ለመጀመሪያ ጊዜ ካነቁ በኋላ 15 ደቂቃ ይጠብቁ። ነጥብ የሌለው ስም ይጠቀሙ። የ`portable/VaultCenter.vcbackup` ነገር ነጻ መሆን አለበት። ለእያንዳንዱ ማከማቻ የተለየ ባልዲ ይጠቀሙ።
3. ለመላክ ብቻ የሚሆን፣ ብጁ መንገድ፣ የኮንሶል መግቢያ፣ ቡድኖች ወይም ሌላ ፈቃድ የሌለው የIAM ተጠቃሚ ይፍጠሩ። ከታች ያለውን `meu-bucket-de-backup` በመረጡት ስም ይተኩና ፖሊሲውን ለተጠቃሚው ይመድቡ። ልዩ የመዳረሻ ቁልፍ ይፍጠሩና በተርሚናሉ ውስጥ ለመተየብ ይዘጋጁ። የአስተዳደር የመግቢያ ማረጋገጫ አይጠቀሙ።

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

4. Python 3.11 ወይም ከዚያ በላይ፣ `/usr/bin/secret-tool`፣ `/usr/bin/systemctl` እና በ`~/.local/bin/aws` ውስጥ AWS CLI v2 እንዳለዎት ያረጋግጡ። AWS CLI v2 ን በሌላ መንገድ ከተጠቀሙ በሚጠበቀው ቦታ ወደዚያ ተፈጻሚ ፋይል አገናኝ ይፍጠሩ። ማከማቻውን የያዘውን ያንኑ የLinux መለያ ያለ `sudo` ይጠቀሙ።
5. RPM ወይም DEB ከተጫነ ወደ `/usr/lib/vaultcenter` ይግቡ። በሙሉው `.tar.gz` ጥቅል `bin/` እና `scripts/` ወደያዘው የተፈታ አቃፊ ይግቡ። ከታች ያለውን ትዕዛዝ በBash ውስጥ ያስኬዱ። የመጀመሪያዎቹ አራት መስኮች መድረሻውን ይለያሉ። አንዳቸውም የመዳረሻ ቁልፉ መታወቂያ አይደሉም።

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

መድረሻውን ያመሳክሩ፣ `ATIVAR` ብለው ይተይቡ፣ እና በተደበቁት መስኮች አካባቢያዊውን የይለፍ ቃል እና የቅጂውን ሐረግ ያስገቡ። ከዚያ የIAM መዳረሻ መታወቂያውንና ሚስጥራዊ ቁልፉን በጫኚው ሁለት በተደበቁ መስኮች ውስጥ ይተይቡ። እነዚህን እሴቶች በትዕዛዝ መስመር ላይ በጭራሽ አያስቀምጡ። የመጀመሪያው ስርጭት የተመረመረውን ቅጂ ራሱን ይጠቀማል። ተቆጣጣሪው S3 ጽሑፉን ካረጋገጠ በኋላ ብቻ ይነቃል።

ጫኚው መቀጠል እንደሚቻል ካመለከተ ትዕዛዙን በተመሳሳይ መለኪያዎችና በዚሁ ስርጭት `--resume` ጋር ይድገሙ። ነገሩ አካባቢያዊ ደረሰኝ ሳይኖረው አስቀድሞ ካለ ማንኛውንም አዲስ ሙከራ ከማድረግዎ በፊት ስሪቱንና ፋይሉን በAWS ላይ ያመሳክሩ። የመጀመሪያው ስርጭት ያለውን ነገር በጭራሽ አይተካም።

## ፈቃድ እና ገደቦች {#autorizacao-e-limites}

- ፈቃዱ አካባቢያዊ ሲሆን ከMCP ነጻ ነው። `vaultcenter-backup enable` ትዕዛዝ በተርሚናል ውስጥ ማረጋገጫ፣ አካባቢያዊውን የይለፍ ቃል እና አስቀድሞ የተፈተነ ምትኬ ሐረግ ይጠይቃል። ፈቃድ ከመስጠቱ በፊት ፋይሉን ያረጋግጣል፤ ይዘቱንም ከማከማቻው ጋር ያወዳድራል።
- ተከታታዩ አዲስ Argon2id salt ይጠቀማል። VaultCenter salt እና የተከታታዩን የተገኘ ቁልፍ ብቻ ያስቀምጣል፤ በስርዓቱ ቁልፍ ተመስጥረው ከማከማቻው ማንነትና ከS3 መድረሻ ጋር የተሳሰሩ ናቸው። እያንዳንዱ ፋይል ባለ192 ቢት የዘፈቀደ nonce እና XChaCha20-Poly1305 ይጠቀማል። የይለፍ ቃሉ እና የመልሶ ማግኛ ሐረጉ ከውቅሩ ውጭ ይቆያሉ።
- የተገኘው ቁልፍ የዚያን ተከታታይ ራስ-ሰር ቅጂዎች ለመክፈት ያስችላል። አካባቢያዊውን ክፍለ ጊዜና የቁልፍ ማስቀመጫውን ይጠብቁ። ፋይሎቹን የሚፈጥረው ሂደት እሴቶቹን በማስታወሻ ውስጥ መድረስ አለበት። የS3 ውህደት የተመሰጠረውን ፋይል ይቀበላል።
- ፈቃዱ እስኪሻር ድረስ ይቆያል። አዲስ በእጅ የሚሠራ ምትኬ መውሰድ ወይም አካባቢያዊውን የይለፍ ቃል መቀየር የራስ-ሰር ተከታታዩን ሐረግ አይቀይርም። ሐረጉን ለመተካት መዳረሻውን ይሰርዙና ከተመሳሳዩ ማከማቻ የቅርብ ጊዜ ቅጂ ጋር አዲስ ተከታታይ ያጽድቁ። የድሮዎቹ ስሪቶች አሁንም ያስገኛቸውን ሐረግ ይጠይቃሉ።
- ላኪው በSecret Service ውስጥ የተሰጠ የመግቢያ ማረጋገጫ እና ለAWS CLI የታሸገ ስም-አልባ ገላጭ ይጠቀማል። የማሽኑን የአስተዳደር መገለጫ አይጠቀምም። የሚያስፈልገው የIAM ፈቃድ በ`portable/VaultCenter.vcbackup` ነገር ላይ ከHTTPS እና ከSSE-S3 AES256 ጋር `s3:PutObject` ነው። ለላኪው የማንበብ፣ የመዘርዘር ወይም የመሰረዝ ፈቃድ አይስጡ። መልሶ ማግኘት የንባብ ፈቃድ ያለው የተለየ መግቢያ ይጠይቃል።
- የግል ባልዲ፣ ACLs የጠፉበት፣ ስሪት መያዝ የነቃበትና የይፋ መዳረሻ የታገደበት ይጠቀሙ። ስርዓቱ መለያውንና ተጠቃሚውን በSTS፣ የሚጠበቀውን የባልዲ ባለቤት፣ የSHA-256 ቼክሰም ምላሽ እና የስሪቱን መለያ ያረጋግጣል። አካባቢያዊው ፋይልና ደረሰኝ የሚዘምኑት S3 ካረጋገጠ በኋላ ብቻ ነው። የጠፋ ምላሽ በድጋሚ ሲላክ አዲስ ስሪት ሊፈጥር ይችላል።
- ስሪት መያዝ የቀደሙ ትውልዶችን ያቆያል። የአስተዳደር ሥልጣን ያለው ሰው አሁንም ሊያስወግዳቸው ይችላል። አገልግሎቱ Object Lock አይጠቀምም፤ ራስ-ሰር ማብቂያም ሆነ መሰረዝ አያዘጋጅም።

## በተዋቀረው ኮምፒውተር ላይ አሠራር {#operacao-no-computador-configurado}

ረዳቱ `vaultcenter-backup` ትዕዛዝ በLinux ላይ ለየብቻ ይገነባል። የአገልግሎቱ ጭነት አማራጭና አካባቢያዊ ነው። ነባሪው መተግበሪያ የAWS መለያ አያነቃም፣ በደመናም ውስጥ ሀብቶችን አይፈጥርም።

| አካል | ቦታ |
| --- | --- |
| የፈቃድ ትዕዛዝ | `~/.local/bin/vaultcenter-backup` |
| ማመንጫ እና ላኪ | `~/.local/libexec/vaultcenter-backup` እና `~/.local/libexec/vaultcenter-s3.py` |
| የግል ውቅር | `~/.config/vaultcenter-s3/config.json` |
| የመጨረሻው የተረጋገጠ ቅጂ | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| የS3 ደረሰኝ | `~/.local/state/vaultcenter-s3/latest.json` |
| የተጠቃሚ ክፍሎች | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

ደረሰኙ የUTC ቀንን፣ ቆጠራዎችን፣ የS3 ስሪት መለያን፣ መድረሻውንና የተመሰጠረውን ፋይል digest ይመዘግባል። `~/.local/state/vaultcenter-s3/pending` ምልክት የመጨረሻው ሙከራ እንደከሸፈ ያመለክታል። ክፍለ ጊዜው ክፍት ሲሆን አገልግሎቱ የውድቀት ማሳወቂያን በሰዓት ቢበዛ አንድ ጊዜ ያሳያል። ያልተቀየረ ቅጂ ወደ AWS ምንም ትራፊክ አይፈጥርም።

ተቆጣጣሪውን እና የቅርብ ጊዜ ሙከራዎችን ለማመሳከር ይህን ይጠቀሙ

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

መላክን ለማቆም ይህን ይጠቀሙ

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

ፈቃዱ አሁንም ልክ ሆኖ ሳለ ለመቀጠል ይህን ይጠቀሙ

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

ተከታታዩን ለመሰረዝ መላክን ያቁሙና በአካባቢያዊ ተርሚናል ውስጥ `vaultcenter-backup revoke` ን ያስኬዱ። ትዕዛዙ የተመሰጠረውን ፈቃድ ያስወግዳል። የቀደሙት ምትኬዎች ይቀራሉ። ማሽኑን በቋሚነት ሲያስወግዱ በIAM ውስጥ ያለውን የተሰጠ የመግቢያ ማረጋገጫ ያሰናክሉና የSecret Service መዝገቡን ያስወግዱ። አካባቢያዊውን መዳረሻ መሻር የአውታረ መረብ የመግቢያ ማረጋገጫዎችን ዋጋ አያሳጣም።

## የተገለለ ሙከራ {#teste-isolado}

ሙከራው በማስታወሻ ውስጥ ያለ ጊዜያዊ አቃፊ፣ ሌላ የቁልፍ ማስቀመጫ እና ያለ አውታረ መረብ ግንኙነት የS3 API ማስመሰል ይጠቀማል። Linux፣ Bubblewrap፣ GNOME Secret Service፣ D-Bus፣ Python 3 እና pexpect ይጠይቃል።

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
