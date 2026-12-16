---
title: Usalama
---

# Usalama wa VaultCenter

VaultCenter haina cheti huru cha usalama. Jaribu urejeshaji kwa data ya kubuni kabla ya kuamini hazina. Kwa AWS ya hiari, tumia utambulisho wa uundaji wenye haki za chini kabisa na utenganishe akaunti, mazingira na timu.

## Mipaka ya uaminifu {#limites-de-confianca}

- Tumia mtumiaji wako mwenyewe wa mfumo, kufunga skrini, usimbaji wa diski na kipindi cha muda cha AWS. Epuka akaunti ya mzizi. Programu inategemea mfumo wa uendeshaji, faili zilizosakinishwa, wasifu wa AWS na uadilifu wa folda ya miradi.
- Kiolesura na terminali hutumia kithibitishi kilekile cha Argon2id chenye salt nasibu na nenosiri la angalau herufi 12. Dirisha hujifunga baada ya dakika tano bila shughuli na hupunguza majaribio yasiyo sahihi. CLI inahitaji uthibitishaji shirikishi kwa uandishi, idhini, ulinganisho na usafirishaji. Metadata, maombi ya ufikiaji na utekelezaji ulioidhinishwa tayari vinaendelea kupatikana. Kufunga dirisha hakubatilishi ruhusa hizi.
- Kwenye [hazina ya ndani](local-vault.md), mfumo huhifadhi ufunguo wa usimbaji. Programu nyingine yenye ruhusa zilezile za mtumiaji inaweza kufikia kiweka funguo, faili au kipindi cha AWS. Kwa mawakala wasioaminika, tenganisha watumiaji na vitambulisho na upunguze ufikiaji wa mfumo wa faili. Itifaki ya MCP na mazingira yaliyopunguzwa ya mchakato si sandbox.
- Katalogi ina metadata ambazo huenda ni nyeti, ikiwemo hoja kamili za kazi. Usiweke tokeni, nenosiri wala thamani za mazingira kwenye majina, njia au hoja kamwe. Linda pia nakala za akiba na faharasa.
- Seva ya MCP inaweza kuendesha kazi moja isiyobadilika iliyoidhinishwa awali tu. Wakala akiwa na ufikiaji huru wa terminali, wasifu wa AWS au faili za mtumiaji, ufikiaji huo unaendelea kuwepo nje ya MCP.
- Kwenye Linux, [kizinduzi cha hiari cha programu za ndani](local-apps.md) kina idhini zake, za saa 24 kwa chaguo-msingi au hadi kubatilishwa kwa chaguo wazi la mmiliki. Haziwezeshi zana za MCP. Mchakato wa akaunti ileile unaweza kuita wasifu ulioidhinishwa. Viambatanishi vinavyopokea hoja lazima vizihakiki kabla ya kuanzisha programu. Faili zilizofungwa hukaguliwa kwa njia na heshi kabla ya utekelezaji, bila hakikisho la kutobadilika kati ya ukaguzi na ufunguzi na kikalimani.
- Kila idhini hutambulisha hazina, marekebisho ya mradi, mazingira, viungo, folda, programu, SHA-256 yake na hoja. Kiini hutupa uthibitisho uliobadilishwa, uliorudiwa au wenye zaidi ya dakika tano. Ruhusa hudumu dakika 1 hadi 1440, ikiwa 60 ndiyo chaguo-msingi. Kubadilisha ufunguo hudumisha kiungo na kuruhusu kazi isome toleo jipya katika utekelezaji unaofuata. Kubadilisha folda au viungo hubatilisha idhini.
- Ukaguzi wa faili inayotekelezwa haufunika kila kitu inachopakia. Kagua hati, msimbo wa mradi, maktaba na vitegemezi. Programu na watoto wake wanaweza kusambaza thamani. Kubatilisha kazi huzuia utekelezaji mpya, bila kuondoa thamani zilizokwisha kabidhiwa. Kwenye Linux, faili za ELF huanzishwa kupitia kielezi kilichokaguliwa. Hati bado zinategemea uadilifu wa njia.
- Onyesho linapatikana kabla ya kufungua. Usitumie majina au data nyingine za faragha ndani yake.

## Ubadilishaji wa funguo na vipindi vya muda {#rotacao-e-sessoes-temporarias}

[Ubadilishaji wa funguo](rotation.md) unaendelea dirisha likiwa limefungwa kukiwa na idhini na ufikiaji wa kiweka funguo. Hazina huthibitisha sera, toleo na, kwa siri za ndani, seti ya viungo iliyoidhinishwa. Jina linalostahili halithibitishi kwamba programu inakubali ubadilishaji. Panga kuanzisha upya watumiaji wote. Umri wa ndani huhesabiwa tangu uandishi wa mwisho kwenye hazina, ambao unaweza kuwa baada ya utoaji wa awali.

Muunganisho wa hiari na OpenAI huhifadhi kitambulisho cha kiusimamizi kilichosimbwa nje ya matoleo ya miradi na nakala rudufu inayohamishika. Kinaweza kutoa ufikiaji mpana wa shirika. Tumia haki za chini kabisa zinazopatikana na upendelee utambulisho wa muda inapowezekana. Matoleo yaliyotolewa kwa programu huingia kwenye nakala rudufu. Rekodi za mafanikio ni za ndani na zinaonyesha kutoka kwa amri moja kwa kila mradi na mazingira. Hazithibitishi matumizi sahihi ya kila ruhusa wala uhamishaji wa michakato huru. Hitilafu zenye matokeo ya mbali yasiyo na uhakika zinahitaji upatanisho kwa mtoa huduma.

[Kipindi cha muda cha AWS](temporary-sessions.md) hurithi ruhusa za utambulisho kwenye IAM. Kiambishi cha Parameter Store hakizuii kipindi kinachokabidhiwa programu. Mchakato na vizazi vyake vinaweza kunakili vitambulisho hadi muda uishe. Tumia jukumu mahususi kwa kazi na kagua faili inayotekelezwa, msimbo uliopakiwa na hoja.

## Nakala rudufu ya kiotomatiki ya hiari {#backup-automatico-opcional}

Unapowasha [mfululizo wa nakala rudufu kwenye S3](s3-backup.md), unaidhinisha mchakato wa ndani kusoma na kusimba maudhui ya hazina nzima, ikiwemo matoleo ya awali, kiweka funguo kikipatikana. Idhini ni huru kutoka MCP na inabaki hai hadi ibatilishwe. Programu yenye ufikiaji wa kiweka funguo na faili za mtumiaji inaweza kupata ufunguo uliotokana wa mfululizo.

Upakiaji hutumia kitambulisho maalum cha IAM kilichohifadhiwa kwenye Secret Service. Toa ruhusa ya kuandika kwenye kitu lengwa tu na uweke bucket kuwa ya faragha na yenye matoleo. Kila upakiaji hukagua akaunti na mhusika kwenye STS, mmiliki wa bucket, checksum ya faili na toleo lililorudishwa na S3. Atakayepata kitambulisho cha upakiaji ataweza kuandika matoleo mapya na kusababisha gharama. Kagua nakala rudufu mara kwa mara na uzime kitambulisho kwenye IAM unapostaafisha usakinishaji.

## Maombi ya AI {#pedidos-da-ia}

[MCP](agents.md) hukubali maombi ya kuzalisha, kusajili, kuingiza na kuunganisha kwa mradi na mazingira yaliyosanidiwa. Hakuna zana inayokubali thamani ya siri au faili kama ingizo. Mteja anaweza kupendekeza marejeleo ndani ya hazina. Chukulia maombi kama mapendekezo ya asili isiyothibitishwa. Kagua kila lengo kwenye dirisha la asili, hata ukilitambua jina la kigeu.

- Foleni huhifadhi metadata kwenye SQLite, ikiwemo kitambulisho, folda, marekebisho, muda wa mwisho, shughuli na marejeleo yaliyopendekezwa. Uulizaji kupitia MCP unahitaji kitambulisho na hazina, mradi na mazingira yaleyale. Risiti ya idhini ina viungo vilivyochaguliwa tu. Ingizo huacha kupatikana baada ya saa 24 na husafishwa katika ufikiaji unaofuata wa foleni. Shughuli ina uhifadhi wake tofauti.
- Hakikisho la mmoja mmoja la uingizaji na idhini vinahitaji kufungua, nenosiri na uthibitisho wa asili. Kiini hukagua utambulisho wa folda na marekebisho kabla ya kuandika. Kukataa au kughairi uthibitisho hakuundi funguo. Ukighairi, ombi linabaki likisubiri hadi kukataliwa, kuidhinishwa au kuisha.
- Uingizaji unahitaji faili ndani ya mradi. Programu hukagua kwenye kumbukumbu kama faili imebadilika tangu hakikisho. Unapoidhinisha hakikisho la ndani la mmoja mmoja, unaruhusu ulinganisho na hadi funguo 60. Hakikisho kwenye AWS hulinganisha thamani za faili pekee. Wakati wa kuingiza, programu hukagua migongano kwenye njia zilizochaguliwa na kuthibitisha thamani mpya baada ya kuandika.
- Kadi ya MCP Apps hupokea kitambulisho cha ombi, hali, muda wa kuisha na, baada ya idhini, hesabu. Seva huthibitisha kipindi na lengo kabla ya kuashiria dirisha. Ishara ya ndani ina UUID tu, huisha baada ya dakika moja na haifungui programu kamwe. Dirisha hukagua foleni tena. Chukulia ombi lolote lisilotarajiwa kuwa lisiloaminika.
- Kwenye ukaguzi wa pamoja, dirisha lililofunguliwa linaweza kusoma faili za miradi iliyojumuishwa kwenye ukaguzi ili kuonyesha majina na malengo. Kiini hukokotoa mapendekezo ndani ya kompyuta, bila kulinganisha thamani na hazina. Uthibitisho unahitaji nenosiri na kisanduku cha mfumo kwa uteuzi mzima. Hukubali hadi miradi 20 tofauti ya ndani kwenye mazingira ya `dev`. Kagua mistari yote, ikiwemo ya maombi mengine yanayosubiri. Uainishaji kwa jina unaweza kukosea na haubadilishi ukaguzi wa binadamu.
- Vitambulisho vya hakikisho za ukaguzi wa pamoja ni vya muda na vya matumizi moja. Uteuzi unaweza kuwa na malengo yaliyotolewa kwenye hakikisho tu. Kiini hukagua tena maombi, faili na matoleo kabla ya kuandika. Hitilafu wakati wa kuandika inaweza kuacha miradi ya awali ikiwa imeidhinishwa. Shughuli zilizobaki husimama. Kagua matokeo kwa kila mradi na funguo zilizokwisha undwa kabla ya kujaribu tena.
- Ombi halibadilishi funguo wala kuelekeza upya viungo. Ili kuepuka ufikiaji usio wa moja kwa moja, VaultCenter huzuia kuunda kupitia mtiririko huu njia isiyokuwepo ambayo tayari inarejelewa na miradi ya katalogi. Haijui watumiaji walio nje ya katalogi. Kiungo kilichoidhinishwa kitaweza kuupa mradi ufunguo katika utekelezaji unaofuata ulioidhinishwa.
- Ombi huisha baada ya dakika 15 likiwa linasubiri. Shughuli iliyokwisha anza inaweza kumalizika baada ya muda wa mwisho. Baada ya kukatizwa, programu haurudii uandishi yenyewe. Kagua hazina na viungo kabla ya kufanya ombi lingine.

## Shughuli zenye thamani halisi {#operacoes-com-valores-reais}

- Hazina ya ndani haiiti AWS. Kila nafasi ya AWS imefungwa kwa wasifu, akaunti inayotarajiwa, eneo na kiambishi. STS na SSM hupokea kitambulisho kilekile kilichotatuliwa na SDK kwa kila shughuli. Ruhusa za IAM ndizo kizuizi halisi. Rejea [AWS na IAM](aws.md).
- Uorodheshaji hutumia metadata. Kusoma thamani hufanyika kwenye shughuli zinazozihitaji, ikiwemo ulinganisho, utekelezaji, usafirishaji, urejeshaji, ukaguzi wa uandishi na ukaguzi wa migongano wakati wa kuingiza. Thamani hupita kwenye kumbukumbu za vijenzi vinavyohusika. Hakuna hakikisho la kusafisha nakala zilizotengenezwa na maktaba, mfumo wa uendeshaji au WebView.
- Kuonyesha na kunakili huomba tena nenosiri la dirisha. Onyesho hudumu hadi sekunde 15 na hufichwa dirisha likipoteza umakini. Programu hujaribu kusafisha nakala baada ya sekunde 30 au wakati wa kufunga na kutoka, ikiwa maudhui bado ni yaleyale. Vidhibiti vingine vya ubao wa kunakili vinaweza kuhifadhi historia.
- Usafirishaji huunda faili mpya ya maandishi matupu kwenye folda ya mradi, yenye ruhusa `0600` kwenye Unix. Iweke nje ya Git na vifaa vya usawazishaji. Uingizaji hauifuti faili ya asili. Kagua muundo wa alama za nukuu na vitoroshi wa kisomaji lengwa. Usiendeshe faili ya vigeu kama hati kamwe.
- Uingizaji wa ndani huandika kundi la thamani kwa muamala mmoja. Usajili wa viungo ni hatua tofauti. Hatua hiyo ikishindwa, kagua funguo zilizokwisha andikwa na urudie hakikisho.
- Kwenye SSM, uundaji hutumia `Overwrite=false`. Ili kubadilisha ufunguo, programu huuliza toleo kabla ya kuandika, huhifadhi kitambulisho cha KMS na kuthibitisha toleo lililoandikwa kwa kusoma tena. SSM haitoi shughuli ya atomiki ya kulinganisha na kubadilisha. Epuka uhariri wa wakati mmoja. Baada ya hitilafu, rejea historia kabla ya kujaribu tena. Uingizaji wa funguo nyingi unaweza kukamilika kwa sehemu.
- Kurejesha huunda toleo lingine la kigezo. Uhalali wa kitambulisho unategemea aliyekitoa. Kukiwa na shaka ya kufichuka, kibatilishe kwenye chanzo, toa mbadala na uanzishe upya watumiaji. Tahadhari ya siku 90 ni kikumbusho tu.
- Shughuli huhifadhi matukio 200 ya mwisho kwa kila hazina na inaweza kubadilishwa na mtumiaji wa mfumo. Tumia vidhibiti vya ukaguzi vya akaunti ya AWS kwa uchunguzi huru.

## Usambazaji {#distribuicao}

Kwenye ukaguzi wa ndani wa toleo la 0.7.0 tarehe 15/12/2026, `cargo audit` ilirekodi tahadhari tatu za matengenezo kwenye `Cargo.lock` kwa `zbus_names`, `zvariant` na `zvariant_derive`. Mti wa vitegemezi wa ujenzi wa Linux x86-64 hutumia `dbus-secret-service` na hauna maktaba hizo tatu. Kagua tena unapobadilisha jukwaa au kuwezesha sehemu ya nyuma isiyolingana ya kiweka funguo.

Vifurushi rasmi vinakusanywa na kujaribiwa ndani ya kompyuta. Kuchapisha tagi au pull request hakuanzishi ujenzi. Faili ya `SHA256SUMS` inaambatana na usambazaji wa Linux. Ipakue pamoja na vifurushi na uendeshe `sha256sum --check --ignore-missing SHA256SUMS` kwenye folda ya vipakuliwa. Linganisha jina na matokeo ya kila faili iliyopakuliwa.

Kwa anayetunza fork yenye GitHub Actions, mtiririko wa hiari `checks.yml` hukubali kuanzishwa kwa mkono tu. Hufunga vitendo kwa commit, huuliza npm na RustSec na hujaribu kiweka funguo cha kutupwa. Utekelezaji wa mkono kwenye tagi ya toleo unaweza pia kutoa cheti cha uthibitisho. Uchapishaji wa ndani haupati cheti hicho. Kagua asili iliyoelezwa kwenye madokezo ya toleo.

Kwa kifurushi kinachosambazwa na cheti cha uthibitisho, kagua faili na tagi inayotarajiwa kwa GitHub CLI. Badilisha sehemu kwa zile za toleo ulilopakua.

```sh
gh attestation verify ARQUIVO --repo DanielMendesSensei/VaultCenter --source-ref refs/tags/vVERSAO --signer-workflow DanielMendesSensei/VaultCenter/.github/workflows/checks.yml
```

Linganisha commit iliyothibitishwa na marekebisho unayokusudia kusakinisha. Checksum peke yake inathibitisha uadilifu wa nakala, bila kutambua aliyeitengeneza.

## Kuripoti matatizo {#comunicar-problemas}

Tumia [njia ya faragha ya usalama ya GitHub](https://github.com/DanielMendesSensei/VaultCenter/security/advisories/new) kuelezea toleo, athari na uigaji kwa data ya kubuni. Usichapishe funguo, vitambulisho halisi vya akaunti, faili za usanidi, hifadhidata za ndani, kumbukumbu kamili wala picha za skrini za wasifu binafsi kwenye issues.
