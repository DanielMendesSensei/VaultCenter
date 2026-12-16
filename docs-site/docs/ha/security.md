---
title: Tsaro
---

# Tsaron VaultCenter

VaultCenter ba shi da shaidar tsaro mai zaman kanta. Gwada dawowa da bayanan ƙirƙira kafin ka amince da ma'ajiya. Ga AWS na zaɓi, yi amfani da asalin ci gaba mai mafi ƙarancin izini ka raba asusu, muhalli da ƙungiyoyi.

## Iyakokin amana {#limites-de-confianca}

- Yi amfani da mai amfani na tsarinka, kulle allo, ɓoye faifai da zaman AWS na wucin gadi. Ka guji asusun tushe. Manhajar tana amincewa da tsarin aiki, binaries da aka shigar, bayanan martaba na AWS da amincin babban fayil ɗin ayyuka.
- Hanyar sadarwa da tasha suna amfani da mai tabbatarwa Argon2id ɗaya da salt bazuwar da kalmar sirri mai haruffa 12 ko fiye. Taga tana kullewa bayan minti biyar ba tare da aiki ba kuma tana iyakance ƙoƙari marasa daidai. CLI tana buƙatar tabbatarwa ta hulɗa don rubuta, amincewa, kwatantawa da fitarwa. Bayanan siffa, buƙatun samun dama da gudanarwa da aka riga aka ba izini suna nan. Kulle taga ba ya soke waɗannan izini.
- A [ma'ajiyar gida](local-vault.md), tsarin yana adana maɓallin ɓoyewa. Wata manhaja mai izinin mai amfani ɗaya na iya samun damar zuwa keyring, fayiloli ko zaman AWS. Ga wakilai marasa amana, raba masu amfani da shaidar shiga ka taƙaita damar tsarin fayiloli. Yarjejeniyar MCP da rage muhallin tsari ba sandbox ba ne.
- Kundin bayanai yana ɗauke da bayanan siffa masu yiwuwar muhimmanci, har da hujjojin ayyuka daidai. Kada ka taɓa sanya tokens, kalmomin sirri ko ƙimomin muhalli a sunaye, hanyoyi ko hujjoji. Kare kwafin tsaro da manifest ma.
- Sabar MCP za ta iya gudanar da tabbataccen aiki da aka amince da shi tun da farko kaɗai. Idan wakili yana da damar tasha, bayanin martaba na AWS ko fayilolin mai amfani mai zaman kanta, waɗannan damar suna nan a wajen MCP.
- A Linux, [mai ƙaddamar da shirye-shiryen gida na zaɓi](local-apps.md) yana da amincewarsa, na awa 24 a asali ko har sai an soke bisa zaɓin mai shi a bayyane. Ba sa kunna kayan aikin MCP. Tsari na asusu ɗaya zai iya kiran bayanin martaba da aka amince da shi. Adaftoci masu karɓar hujjoji dole su tabbatar da su kafin fara manhajar. Ana tabbatar da fayilolin da aka kafa da hanya da hash kafin gudanarwa, ba tare da tabbacin rashin canzawa tsakanin dubawa da buɗewa ta mai fassara ba.
- Kowane izini yana gano ma'ajiya, bitar aiki, muhalli, haɗe-haɗe, babban fayil, shirin, SHA-256 ɗinsa da hujjoji. Cibiyar tana watsar da tabbatarwar da aka canza, aka maimaita ko ta wuce minti biyar. Izini yana ɗaukar minti 1 zuwa 1440, da 60 a asali. Canza maɓalli yana kiyaye haɗin kuma yana ba aikin damar karanta sabuwar sigar a gudanarwa ta gaba. Canza babban fayil ko haɗe-haɗe yana ɓata amincewa.
- Tabbatar da fayil mai gudana ba ya rufe duk abin da yake ɗauka. Duba rubutun, lambar aiki, ɗakunan karatu da dogaro. Shirin da ƴaƴansa za su iya aika ƙimomin. Soke aiki yana toshe sababbin gudanarwa, ba tare da janye ƙimomin da aka riga aka bayar ba. A Linux, ana fara binaries ELF da mai bayyanawa da aka tabbatar. Rubutun suna dogara da amincin hanya.
- Demo yana samuwa kafin buɗewa. Kada ka yi amfani da sunaye ko wasu bayanai na sirri a ciki.

## Sauya maɓalli da zama na wucin gadi {#rotacao-e-sessoes-temporarias}

[Sauya maɓalli](rotation.md) yana ci gaba da taga a kulle idan akwai izini da damar keyring. Ma'ajiya tana tabbatar da manufa, sigar kuma, ga sirran ciki, rukunin haɗe-haɗe da aka amince. Sunan da ya cancanta ba ya tabbatar da cewa manhaja tana karɓar canji. Shirya sake kunna dukkan masu amfani. Ana ƙididdige shekarun gida tun rubutu na ƙarshe a ma'ajiya, wanda zai iya zama bayan bayarwa ta asali.

Haɗin OpenAI na zaɓi yana adana shaidar gudanarwa da aka ɓoye a wajen sigogin ayyuka da madadin mai ɗaukuwa. Tana iya ba da damar faɗi ga ƙungiya. Yi amfani da mafi ƙarancin izini da ake da shi ka fi son asali na wucin gadi idan zai yiwu. Sigogin da aka bayar ga manhaja suna shiga madadin. Rajistar nasara ta gida ce kuma tana nuna fitar umarni ɗaya ga kowane aiki da muhalli. Ba sa tabbatar da amfani daidai na kowane izini ko ƙaurar tsare-tsare masu zaman kansu. Gazawa da sakamako na nesa mara tabbas suna buƙatar daidaitawa a mai samarwa.

[Zaman AWS na wucin gadi](temporary-sessions.md) yana gado izini daga asali a IAM. Prefix na Parameter Store ba ya taƙaita zaman da aka ba wa shirin. Tsarin da zuriyarsa za su iya kwafar shaidar shiga har ƙarewa. Yi amfani da rawar da ta dace da aikin ka duba fayil mai gudana, lambar da aka ɗauka da hujjoji.

## Ajiyar madadin ta atomatik na zaɓi {#backup-automatico-opcional}

Lokacin kunna [jerin madadin a S3](s3-backup.md), kana ba da izini ga tsarin gida ya karanta ya ɓoye abin da ke cikin dukan ma'ajiya, har da sigogin da suka gabata, muddin keyring yana nan. Izinin yana zaman kansa daga MCP kuma yana aiki har sai an soke shi. Shirin da yake da damar keyring da fayilolin mai amfani zai iya samun maɓallin da aka samo na jerin.

Aikawa tana amfani da shaidar shiga ta IAM ta musamman, da aka adana a Secret Service. Ba da rubutu a abin makoma kaɗai ka kiyaye bucket ɗin a sirri da versioning. Kowane aikawa yana tabbatar da asusu da babban mai riƙewa a STS, mai bucket, checksum na fayil da sigar da S3 ya dawo. Wanda ya sami shaidar aikawa zai iya rubuta sabbin sigogi ya haifar da kuɗi. Duba madadin lokaci-lokaci ka kashe shaidar shiga a IAM lokacin da kake ritaya shigarwar.

## Buƙatun AI {#pedidos-da-ia}

[MCP](agents.md) yana karɓar buƙatun ƙirƙira, rajista, shigowa da haɗi ga aikin da muhallin da aka saita. Babu kayan aikin da yake karɓar ƙimar sirri ko fayil a matsayin shigarwa. Abokin ciniki zai iya ba da shawarar nassi a cikin ma'ajiya. Ɗauki buƙatu a matsayin shawarwari daga tushe da ba a tabbatar da shi ba. Duba kowace makoma a taga ta asali, ko da ka gane sunan mai canjin.

- Layin yana adana bayanan siffa a SQLite, har da mai ganowa, babban fayil, bita, wa'adi, aiki da nassin da aka ba da shawara. Binciken ta MCP yana buƙatar mai ganowa da ma'ajiya, aiki da muhalli ɗaya. Rasidin amincewa yana ɗauke da haɗe-haɗen da aka zaɓa kaɗai. Shigarwa suna daina samuwa bayan awa 24 kuma ana tsabtace su a shiga layi ta gaba. Ayyuka suna da riƙewa daban.
- Samfotin shigowa na ɗaiɗaiku da amincewa suna buƙatar buɗewa, kalmar sirri da tabbatarwa ta asali. Cibiyar tana tabbatar da asalin babban fayil da bita kafin rubutu. Ƙin ko soke tabbatarwa ba ya ƙirƙirar maɓallai. Idan aka soke, buƙatar tana nan a jira har sai an ƙi, an amince ko ta ƙare.
- Shigowa tana buƙatar fayil a cikin aikin. Manhajar tana tabbatar a ƙwaƙwalwa ko fayil ɗin ya canza tun samfoti. Ta hanyar ba da izinin samfoti na ɗaiɗaiku na gida, kana ba da damar kwatantawa da maɓallai har 60. Samfotin AWS yana kwatanta ƙimomin fayil ne kaɗai. A shigowa, manhajar tana tabbatar da rikice-rikice a hanyoyin da aka zaɓa kuma tana duba sabbin ƙimomi bayan rubutu.
- Katin MCP Apps yana karɓar mai ganowar buƙata, yanayi, wa'adi kuma, bayan amincewa, adadi. Sabar tana tabbatar da zama da makoma kafin ta sanar da taga. Sigina na gida yana ɗauke da UUID kaɗai, yana ƙarewa cikin minti ɗaya kuma ba ya buɗe manhajar. Taga tana sake duba layi. Ɗauki kowace buƙata da ba a tsammata a matsayin marar amana.
- A rukuni, taga a buɗe tana iya karanta fayilolin ayyukan da ke cikin bita don nuna sunaye da makoma. Cibiyar tana ƙididdige shawarwari a gida, ba tare da kwatanta ƙimomi da ma'ajiya ba. Tabbatarwa tana buƙatar kalmar sirri da maganar tsarin ga dukan zaɓin. Tana karɓar ayyukan gida daban-daban har 20 a muhallin `dev`. Duba kowane layi, har na wasu buƙatu masu jira. Rarraba ta suna na iya yin kuskure kuma ba ya maye gurbin dubawar ɗan adam.
- Masu ganowar samfotin rukuni na wucin gadi ne kuma na amfani ɗaya. Zaɓin zai iya ɗaukar makomar da samfoti ya bayar kaɗai. Cibiyar tana sake tabbatar da buƙatu, fayiloli da sigogi kafin ta rubuta. Gazawa yayin rubutu na iya barin ayyukan da suka gabata an amince. Sauran ayyuka suna tsayawa. Duba sakamako ga kowane aiki da maɓallan da aka riga aka ƙirƙira kafin ka sake gwadawa.
- Buƙatar ba ta maye gurbin maɓallai ko karkatar da haɗe-haɗe. Don hana samun dama a kaikaice, VaultCenter yana hana ƙirƙirar nassi da ya ɓace wanda ayyukan kundin bayanai suka riga suka yi nuni zuwa gare shi ta wannan hanya. Ba ya san masu amfani a wajen kundin bayanai. Haɗin da aka ba izini zai iya ba wa aikin maɓallin a gudanarwa mai izini ta gaba.
- Buƙatar tana ƙarewa cikin minti 15 idan tana jira. Aikin da ya riga ya fara zai iya ƙarewa bayan wa'adi. Bayan katsewa, manhajar ba ta maimaita rubuce-rubuce da kanta. Duba ma'ajiya da haɗe-haɗe kafin ka yi wata buƙata.

## Ayyuka da ƙimomi na gaske {#operacoes-com-valores-reais}

- Ma'ajiyar gida ba ta kiran AWS. Kowane sarari na AWS yana ɗaure da bayanin martaba, asusun da ake tsammani, yanki da prefix. STS da SSM suna karɓar shaidar shiga ɗaya da SDK ya warware a kowane aiki. Izinin IAM su ne shingen gaske. Duba [AWS da IAM](aws.md).
- Lissafi yana amfani da bayanan siffa. Karanta ƙimomi yana faruwa a ayyukan da suke buƙatarsu, har da kwatantawa, gudanarwa, fitarwa, dawowa, tabbatar da rubutu da duba rikice-rikice a shigowa. Ƙimomi suna wucewa ta ƙwaƙwalwar ɓangarorin da abin ya shafa. Babu tabbacin tsabtace kwafin da ɗakunan karatu, tsarin aiki ko WebView suka yi.
- Bayyanawa da kwafi suna sake neman kalmar sirrin taga. Bayyanawa tana ɗaukar har daƙiƙa 15 kuma ana ɓoye ta idan an rasa hankali. Manhajar tana ƙoƙarin share kwafi bayan daƙiƙa 30 ko lokacin kullewa da fita, idan abin ya kasance iri ɗaya. Sauran masu sarrafawa na iya adana tarihi.
- Fitarwa tana ƙirƙirar sabon fayil na rubutu fili a babban fayil ɗin aikin, da izinin `0600` a Unix. Ka kiyaye shi a wajen Git da masu daidaitawa. Shigowa ba ta share fayil ɗin asali. Duba tsarin ƙididdiga da tserewa na mai karantawa na makoma. Kada ka taɓa gudanar da fayil na masu canji a matsayin rubutun shirye-shirye.
- Shigowar gida tana rubuta rukunin ƙimomi a aiki ɗaya. Rajistar haɗe-haɗe mataki ne daban. Idan wannan matakin ya gaza, duba maɓallan da aka riga aka rubuta ka sake yin samfoti.
- A SSM, ƙirƙira tana amfani da `Overwrite=false`. Don canza maɓalli, manhajar tana duba sigar kafin ta rubuta, tana kiyaye mai gano KMS kuma tana tabbatar da sigar da aka rubuta ta sake karantawa. SSM ba ya ba da aikin kwatantawa da musanya na atomatik. Ka guji gyare-gyare a lokaci guda. Bayan gazawa, duba tarihi kafin ka sake gwadawa. Shigowar maɓallai da yawa na iya ƙarewa wani sashe kaɗai.
- Dawowa tana ƙirƙirar wata sigar sigar. Ingancin shaidar shiga yana dogara da wanda ya bayar da ita. Idan ana zargin bayyanawa, soke ta a asali, bayar da wadda za ta maye gurbinta ka sake kunna masu amfani. Gargaɗin kwana 90 tunatarwa ce kaɗai.
- Ayyuka suna adana abubuwa 200 na ƙarshe ga kowace ma'ajiya kuma mai amfani da tsarin zai iya canza su. Yi amfani da sarrafa bincike na asusun AWS don bincike mai zaman kansa.

## Rarrabawa {#distribuicao}

A binciken gida na sigar 0.7.0 ranar 15/12/2026, `cargo audit` ya rubuta gargaɗin kulawa uku a `Cargo.lock` ga `zbus_names`, `zvariant` da `zvariant_derive`. Bishiyar dogaro ta ginin Linux x86-64 tana amfani da `dbus-secret-service` kuma ba ta ɗauke da waɗannan ɗakunan karatu uku. Sake duba idan ka canza dandamali ko ka kunna bayan fage mara aiki tare na keyring.

Ana haɗa fakitin hukuma a gida kuma ana gwada su a gida. Wallafa tag ko pull request ba ya jawo gini. Fayil ɗin `SHA256SUMS` yana tare da rarrabawa don Linux. Sauke shi tare da fakitin ka gudanar `sha256sum --check --ignore-missing SHA256SUMS` a babban fayil ɗin abubuwan da aka sauke. Kwatanta suna da sakamakon kowane fayil da aka sauke.

Ga wanda yake kula da fork da GitHub Actions ke akwai, tsarin `checks.yml` na zaɓi yana karɓar jawowa da hannu kaɗai. Yana kafa ayyuka da commit, yana bincika npm da RustSec kuma yana gwada keyring da ake zubarwa. Gudanarwa da hannu a tag na sigar na iya samar da shaida ma. Wallafa ta gida ba ta karɓar wannan shaida. Duba asalin da aka bayyana a bayanan sigar.

Don fakiti da aka rarraba da shaida, duba fayil da tag da ake tsammani da GitHub CLI. Maye gurbin filaye da na sigar da ka sauke.

```sh
gh attestation verify ARQUIVO --repo DanielMendesSensei/VaultCenter --source-ref refs/tags/vVERSAO --signer-workflow DanielMendesSensei/VaultCenter/.github/workflows/checks.yml
```

Kwatanta commit da aka tabbatar da bitar da kake niyyar shigarwa. Checksum shi kaɗai yana tabbatar da amincin kwafi, ba tare da gano wanda ya samar da shi ba.

## Bayar da rahoton matsaloli {#comunicar-problemas}

Yi amfani da [tasha ta sirri ta tsaro ta GitHub](https://github.com/DanielMendesSensei/VaultCenter/security/advisories/new) don bayyana sigar, tasiri da sake haifar da matsala da bayanan ƙirƙira. Kada ka wallafa maɓallai, masu ganowar asusu na gaske, fayilolin saiti, kundin bayanai na gida, cikakkun rajista ko hotunan allo na bayanan martaba na kai a issues.
