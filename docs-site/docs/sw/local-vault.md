---
title: Hazina ya ndani
---

# Hazina ya ndani na urejeshaji

Ili kuunganisha programu za uundaji kwenye Linux, tazama [idhini za ndani za programu](local-apps.md).

## Kufungua kwa mara ya kwanza {#primeira-abertura}

Fungua VaultCenter kwenye kipindi chako cha kielelezo. Nenosiri la ndani, lenye angalau herufi 12, hudhibiti ufunguzi na shughuli zilizolindwa. Mfumo wa uendeshaji huhifadhi ufunguo nasibu wa usimbaji kwa kila usakinishaji. Programu haihitaji usajili, seva wala wasifu wa AWS. Ufikiaji wa kwanza wa hazina unaweza kukuomba ufungue kiweka funguo cha kipindi.

| Mfumo | Huduma ya kiweka funguo | Uthibitisho |
| --- | --- | --- |
| Linux | Secret Service kupitia kipindi cha D-Bus, kama GNOME Keyring | Imejaribiwa kwenye Fedora |
| macOS | Keychain | Muunganisho umewekwa, jaribio la asili linasubiri |
| Windows | Kidhibiti cha Vitambulisho | Muunganisho umewekwa, jaribio la asili linasubiri |

Kiweka funguo kikiwa hakipatikani, kagua kuingia kwenye kipindi cha kielelezo, kifungue na ujaribu tena. Programu inakataa kuhifadhi thamani bila ulinzi. Kipengee cha asili cha kiweka funguo kikipotea, hifadhi folda ya zamani na utumie nakala rudufu kwenye usakinishaji mwingine. Kufuta katalogi au kusakinisha upya programu hakurejeshi ufunguo.

## Kuunda nakala {#criar-uma-copia}

1. Chagua **Hazina ya ndani** na ufungue **Mipangilio → Unda nakala rudufu**.
2. Thibitisha nenosiri la ndani. Chagua msemo mrefu wa urejeshaji usiotumika popote pengine, wenye angalau herufi 16, na uuthibitishe.
3. Chagua faili mpya yenye kiendelezi `.vcbackup`. Hifadhi nakala kwenye kifaa kingine na msemo tofauti. Sasisha nakala baada ya kubadilisha funguo.
4. Ili kujaribu, rejesha nakala kwenye hazina tupu. Kagua idadi ya funguo na matoleo kupitia historia.

Faili ina njia, thamani, nambari za toleo na tarehe za matoleo yote ya ndani. Nje ya nakala rudufu kunabaki wasifu wa AWS, vigezo vya SSM, ufunguo wa mfumo, kithibitishi cha nenosiri, matukio, folda, miradi, viungo na amri zilizoidhinishwa. Tumia [faharasa ya marejeleo](cli.md#transportar-apenas-referencias) ukihitaji kubeba pia viungo. Kagua kila mradi kabla ya kuidhinisha amri tena.

## Kurejesha kwenye kompyuta nyingine {#recuperar-em-outro-computador}

Weka nenosiri la usakinishaji mpya. Kwenye skrini ya hazina ya ndani tupu, chagua **Rejesha nakala rudufu**. Andika nenosiri la usakinishaji huu na msemo uliolinda nakala. Chagua faili na uthibitishe. Urejeshaji hukagua uhalali wa faili, husimba upya matoleo yote kwa ufunguo wa mahali pa kwenda na kuandika seti nzima kwa muamala mmoja. Msemo usio sahihi, faili iliyoharibika au hazina yenye funguo husimamisha shughuli.

Kompyuta ya awali ikipoteza ufikiaji wa kiweka funguo, hifadhi faili za zamani. Unaweza kufungua usakinishaji mwingine bila kuziandika upya. Kwenye Linux, chagua saraka mpya na utumie kila mara njia kamili ileile unaporudi kwenye usakinishaji huo.

```sh
install -d -m 700 "$HOME/.local/share/vaultcenter-recovery"
VAULTCENTER_HOME="$HOME/.local/share/vaultcenter-recovery" vaultcenter-desktop
```

Nenosiri la VaultCenter, faili ya hifadhidata au nakala isiyo na msemo havitoshi kurejesha thamani. Usichapishe nakala rudufu hata ikiwa imesimbwa.

## Nakala za kiotomatiki kwenye Linux {#copias-automaticas-no-linux}

[Huduma ya hiari ya S3](s3-backup.md) hutengeneza nakala zinazoweza kurejeshwa kwa msemo uleule wa mfululizo. Kuiwasha kunahitaji nakala ya hivi karibuni, nenosiri la ndani na idhini huru kwenye terminali. Huduma lazima isakinishwe na kusanidiwa kando.

## Kusasisha kutoka toleo la 0.1 {#atualizar-da-versao-0-1}

Programu hudumisha usajili wa akaunti, miradi, marejeleo na nenosiri. Hazina ya ndani huanza ikiwa tupu. Ikiwa `local` ilikuwa tayari jina la akaunti ya AWS, programu huchagua jina huru linalofuata, kama `local-2`. Kwenye CLI, kuacha `-w` kila mara huchagua hazina ya kifaa. Njia za ndani huanza na `/local/`.

Kufungua katalogi kwa mara ya kwanza huondoa idhini za zamani za amri halisi na kupunguza historia hadi matukio 200 ya mwisho kwa kila hazina. Hifadhidata ya kubuni ya onyesho inaweza kupunguzwa ruhusa zake kutoka 0644 hadi 0600. Kwa katalogi halisi iliyorejeshwa kwenye Linux, programu inahitaji folda ya faragha ya mtumiaji, kwa kawaida 0700, na faili za faragha, kwa kawaida 0600. Kagua mmiliki na asili ya nakala rudufu kabla ya kusahihisha ruhusa. Viungo vya faili hizo havikubaliwi.

## Muundo wa toleo la 1 {#formato-da-versao-1}

Thamani kwenye SQLite hutumia XChaCha20-Poly1305 yenye ufunguo wa biti 256 na nonce nasibu ya biti 192 kwa kila uandishi. Uthibitishaji huhusisha kila thamani na utambulisho wa usakinishaji, njia, toleo na tarehe. Majina, matoleo na tarehe huonekana kwenye hifadhidata ya ndani. Ukaguzi hulinda rekodi zinazosomwa, bila kumzuia mtu anayedhibiti diski kufuta faili au kurudisha toleo la awali la hifadhidata nzima.

Nakala rudufu ya hadi MiB 64 huanza na `VCBACK01`, salt ya baiti 16 na nonce ya baiti 24. Salt huchaguliwa nasibu kwa kila nakala ya mkono na mara moja kwa kila mfululizo wa kiotomatiki. Kila faili hupata nonce nasibu mpya. Wasifu wa Argon2id v19 hutumia MiB 64, marudio matatu, njia moja na pato la baiti 32. Maudhui yote huthibitishwa na XChaCha20-Poly1305. Programu hufungua faili kwenye kumbukumbu na haiandiki faili ya muda ya maandishi matupu.
