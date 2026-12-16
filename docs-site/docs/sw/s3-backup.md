---
title: Nakala rudufu kwenye S3
---

# Nakala rudufu zinazohamishika kwenye S3 kupitia Linux

Huduma hufuatilia hazina ya ndani mtumiaji akiwa ameingia. Baada ya uandishi kwenye SQLite, husubiri sekunde mbili, hulinganisha hali na upakiaji wa mwisho uliothibitishwa na kuunda nakala kukiwa na mabadiliko. Ukaguzi pia hufanyika baada ya kuingia na takriban kila dakika tano. Mabadiliko ya haraka yanaweza kutoa nakala moja yenye matoleo kadhaa ya funguo.

Faili inabaki katika muundo wa `VCBACK01`. Tumia msemo uleule wa urejeshaji wa nakala uliouchagua ulipowasha mfululizo. Ili kurejesha, pakua toleo unalotaka na ufungue **Rejesha nakala rudufu** kwenye hazina tupu. Nakala ina marejeleo, thamani na historia ya matoleo. Faharasa za miradi na ruhusa za utekelezaji hubaki kando. Huduma hainakili hifadhidata ya SQLite, data ya uthibitishaji wala vipengee vya kiweka funguo kwenda AWS.

## Usakinishaji wa kwanza {#primeira-instalacao}

Usanidi huu ni wa hiari. Kisakinishi hakiundi akaunti, bucket wala watumiaji wa IAM. Kinatumia hazina ya ndani ya chaguo-msingi kwenye kipindi cha kielelezo cha Linux chenye systemd ya mtumiaji na Secret Service iliyofunguliwa. Mashine ikiwa tayari na huduma, kagua hali yake kwenye sehemu ya [Uendeshaji](#operacao-no-computador-configurado). Usirudie usakinishaji juu ya usanidi uliopo.

1. Kwenye VaultCenter, tengeneza nakala mpya inayohamishika na ukague urejeshaji kwenye hazina tupu. Hifadhi msemo kando. Hadi usanidi ukamilike, epuka kuhariri funguo.
2. Kwenye akaunti ya AWS ya lengo, andaa bucket ya S3 ya faragha ya matumizi ya jumla, yenye ACL zimezimwa, vizuizi vyote vya ufikiaji wa umma, SSE-S3 na [uhifadhi wa matoleo umewashwa](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html). Subiri dakika 15 baada ya kuwasha uhifadhi wa matoleo kwa mara ya kwanza. Tumia jina lisilo na nukta. Kitu `portable/VaultCenter.vcbackup` lazima kiwe huru. Tumia bucket tofauti kwa kila hazina.
3. Unda mtumiaji wa IAM wa kipekee kwa kupakia, bila njia maalum, kuingia kwenye konsoli, vikundi wala ruhusa nyingine. Badilisha `meu-bucket-de-backup` hapa chini kwa jina ulilochagua na umpe mtumiaji sera. Unda ufunguo wa ufikiaji wa kipekee na uwe tayari kuuandika kwenye terminali. Usitumie kitambulisho cha msimamizi.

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

4. Hakikisha una Python 3.11 au mpya zaidi, `/usr/bin/secret-tool`, `/usr/bin/systemctl` na AWS CLI v2 kwenye `~/.local/bin/aws`. Ikiwa tayari unatumia AWS CLI v2 kwenye njia nyingine, tengeneza kiungo cha faili hiyo inayotekelezwa mahali panapotarajiwa. Tumia akaunti ileile ya Linux inayomiliki hazina, bila `sudo`.
5. RPM au DEB ikiwa imesakinishwa, ingia `/usr/lib/vaultcenter`. Kwa kifurushi kamili cha `.tar.gz`, ingia kwenye folda iliyotolewa yenye `bin/` na `scripts/`. Endesha amri ifuatayo kwenye Bash. Sehemu nne za kwanza zinatambulisha lengo. Hakuna hata moja ni kitambulisho cha ufunguo wa ufikiaji.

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

Kagua lengo, andika `ATIVAR` na uweke nenosiri la ndani na msemo wa nakala kwenye sehemu zilizofichwa. Kisha andika kitambulisho na ufunguo wa siri wa ufikiaji wa IAM kwenye sehemu mbili zilizofichwa za kisakinishi. Usiweke thamani hizi kwenye mstari wa amri kamwe. Upakiaji wa kwanza hutumia nakala ileile iliyokaguliwa. Kifuatiliaji huwashwa tu baada ya S3 kuthibitisha uandishi.

Kisakinishi kikionyesha kwamba unaweza kuendelea, rudia amri kwa vigezo vilevile na `--resume` kwenye usambazaji uleule. Kitu kikiwa tayari kipo bila risiti ya ndani, kagua toleo na faili kwenye AWS kabla ya jaribio lolote jipya. Upakiaji wa kwanza hauchukui kamwe nafasi ya kitu kilichopo.

## Idhini na mipaka {#autorizacao-e-limites}

- Idhini ni ya ndani na huru kutoka MCP. Amri `vaultcenter-backup enable` huomba uthibitisho kwenye terminali, nenosiri la ndani na msemo wa nakala rudufu iliyokwisha jaribiwa. Hukagua uhalali wa faili na kulinganisha maudhui yake na hazina kabla ya kuidhinisha.
- Mfululizo hutumia salt mpya ya Argon2id. VaultCenter huhifadhi salt na ufunguo uliotokana wa mfululizo pekee, vikiwa vimesimbwa kwa ufunguo wa mfumo na kufungwa kwa utambulisho wa hazina na lengo la S3. Kila faili hutumia nonce nasibu ya biti 192 na XChaCha20-Poly1305. Nenosiri na msemo wa urejeshaji havikai kwenye usanidi.
- Ufunguo uliotokana huwezesha kufungua nakala za kiotomatiki za mfululizo huo. Linda kipindi cha ndani na kiweka funguo. Mchakato unaotengeneza faili lazima ufikie thamani kwenye kumbukumbu. Muunganisho wa S3 hupokea faili iliyosimbwa.
- Idhini hudumu hadi ibatilishwe. Kutengeneza nakala mpya ya mkono au kubadilisha nenosiri la ndani hakubadilishi msemo wa mfululizo wa kiotomatiki. Ili kubadilisha msemo, batilisha ufikiaji na uidhinishe mfululizo mpya kwa nakala ya hivi karibuni ya hazina ileile. Matoleo ya zamani yanaendelea kuhitaji msemo uliyazalisha.
- Mtumaji hutumia kitambulisho maalum kwenye Secret Service na kielezi kisichojulikana kilichofungwa kwa AWS CLI. Hatumii wasifu wa msimamizi wa mashine. Ruhusa ya IAM inayohitajika ni `s3:PutObject` kwenye kitu `portable/VaultCenter.vcbackup`, kwa HTTPS na SSE-S3 AES256. Usimpe mtumaji ruhusa ya kusoma, kuorodhesha wala kufuta. Urejeshaji unahitaji kuingia tofauti kwa ruhusa ya kusoma.
- Tumia bucket ya faragha, ACL zikiwa zimezimwa, uhifadhi wa matoleo ukiwa umewashwa na ufikiaji wa umma umezuiwa. Mfumo hukagua akaunti na mtumiaji kupitia STS, mmiliki anayetarajiwa wa bucket, jibu la checksum ya SHA-256 na kitambulisho cha toleo. Faili na risiti za ndani husasishwa tu baada ya uthibitisho wa S3. Jibu lililopotea linaweza kusababisha toleo jipya wakati wa kutuma tena.
- Uhifadhi wa matoleo huweka vizazi vya awali. Mtu mwenye mamlaka ya usimamizi bado anaweza kuviondoa. Huduma haitumii Object Lock na haiwekei kikomo cha muda wala kufuta kiotomatiki.

## Uendeshaji kwenye kompyuta iliyosanidiwa {#operacao-no-computador-configurado}

Amri msaidizi `vaultcenter-backup` hukusanywa kando kwenye Linux. Usakinishaji wa huduma ni wa hiari na wa ndani. Programu ya chaguo-msingi haiwashi akaunti ya AWS wala haiundi rasilimali kwenye wingu.

| Kijenzi | Mahali |
| --- | --- |
| Amri ya idhini | `~/.local/bin/vaultcenter-backup` |
| Kizalishaji na mtumaji | `~/.local/libexec/vaultcenter-backup` na `~/.local/libexec/vaultcenter-s3.py` |
| Usanidi wa faragha | `~/.config/vaultcenter-s3/config.json` |
| Nakala ya mwisho iliyothibitishwa | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| Risiti ya S3 | `~/.local/state/vaultcenter-s3/latest.json` |
| Vipengele vya mtumiaji | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

Risiti hurekodi tarehe ya UTC, hesabu, kitambulisho cha toleo la S3, lengo na digest ya faili iliyosimbwa. Alama `~/.local/state/vaultcenter-s3/pending` inaonyesha jaribio la mwisho lilishindwa. Kipindi kikiwa wazi, huduma huonyesha arifa ya kushindwa mara moja kwa saa kwa kiwango cha juu. Nakala isiyo na mabadiliko haizalishi trafiki kwenda AWS.

Ili kukagua kifuatiliaji na majaribio ya hivi karibuni, tumia

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

Ili kusitisha upakiaji, tumia

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

Ili kuendelea idhini ikiwa bado halali, tumia

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

Ili kughairi mfululizo, sitisha upakiaji na uendeshe `vaultcenter-backup revoke` kwenye terminali ya ndani. Amri huondoa idhini iliyosimbwa. Nakala rudufu za awali zinabaki. Unapoiondoa mashine kabisa, zima pia kitambulisho maalum kwenye IAM na uondoe kipengee cha Secret Service. Kubatilisha ufikiaji wa ndani hakubatilishi vitambulisho vya mtandao.

## Jaribio lililotengwa {#teste-isolado}

Jaribio hutumia folda ya muda kwenye kumbukumbu, kiweka funguo kingine na uigaji wa API ya S3 bila muunganisho wa mtandao. Linahitaji Linux, Bubblewrap, Secret Service ya GNOME, D-Bus, Python 3 na pexpect.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
