---
title: Seguridad
---

# Seguridad ng VaultCenter

Walang independiyenteng sertipikasyon sa seguridad ang VaultCenter. Subukan ang pagbawi gamit ang mga kathang-isip na data bago magtiwala sa vault. Para sa opsyonal na AWS, gumamit ng pagkakakilanlang pang-development na may pinakamababang pribilehiyo at paghiwalayin ang mga account, kapaligiran at team.

## Mga hangganan ng tiwala {#limites-de-confianca}

- Gamitin ang sarili mong user ng system, screen lock, disk encryption at isang pansamantalang session ng AWS. Iwasan ang root account. Nagtitiwala ang app sa operating system, sa mga naka-install na binary, sa mga AWS profile at sa integridad ng folder ng mga proyekto.
- Iisang Argon2id verifier na may random na salt at password na hindi bababa sa 12 character ang ginagamit ng interface at ng terminal. Nagla-lock ang window pagkalipas ng limang minutong walang aktibidad at nililimitahan ang mga maling pagsubok. Nangangailangan ang CLI ng interactive na authentication para sa mga pagsulat, pag-apruba, paghahambing at pag-export. Nananatiling available ang metadata, mga kahilingan ng access at mga takbong awtorisado na. Hindi binabawi ng pag-lock ng window ang mga pahintulot na ito.
- Sa [lokal na vault](local-vault.md), ang system ang nag-iingat ng encryption key. Maaaring magkaroon ng access sa keyring, sa mga file o sa AWS session ang ibang application na may parehong pahintulot ng user. Para sa mga ahenteng hindi pinagkakatiwalaan, paghiwalayin ang mga user at credential at limitahan ang access sa filesystem. Hindi sandbox ang MCP protocol at ang pinaliit na environment ng process.
- Naglalaman ang catalog ng metadata na posibleng sensitibo, kasama ang eksaktong mga argumento ng mga gawain. Huwag kailanman maglagay ng mga token, password o halaga ng environment sa mga pangalan, path o argumento. Protektahan din ang mga backup at manifest.
- Makakapagpatakbo lang ang MCP server ng isang nakapirming gawaing naaprubahan na. Kung may sariling access ang ahente sa terminal, sa AWS profile o sa mga file ng user, nananatiling available ang mga access na iyon sa labas ng MCP.
- Sa Linux, may sariling mga pag-apruba ang [opsyonal na launcher ng mga lokal na programa](local-apps.md), 24 oras bilang default o hanggang sa pagbawi sa tahasang pasya ng may-ari. Hindi nito ina-enable ang mga MCP tool. Maaaring mag-invoke ng naaprubahang profile ang isang process ng parehong account. Dapat patunayan ng mga adapter na tumatanggap ng mga argumento ang mga ito bago simulan ang application. Sinusuri ang mga nakapirming file ayon sa path at hash bago patakbuhin, nang walang garantiya ng pagiging di-nagbabago sa pagitan ng pagsusuri at ng pagbukas ng interpreter.
- Tinutukoy ng bawat pahintulot ang vault, ang rebisyon ng proyekto, ang kapaligiran, ang mga link, ang folder, ang programa, ang SHA-256 nito at ang mga argumento. Itinatapon ng core ang mga kumpirmasyong binago, inulit o mahigit limang minuto na. Tumatagal ang mga pahintulot nang 1 hanggang 1440 minuto, na 60 ang default. Ang pagpapalit ng key ay nagpapanatili sa link at pinapayagang basahin ng gawain ang bagong bersyon sa susunod na takbo. Pinapawalang-bisa ng pagpapalit ng folder o ng mga link ang pag-apruba.
- Hindi sinasaklaw ng pagsusuri sa executable ang lahat ng nilo-load nito. Suriin ang mga script, code ng proyekto, library at dependency. Maaaring ipasa ng programa at ng mga child nito ang mga halaga. Hinaharangan ng pagbawi sa isang gawain ang mga bagong takbo, nang hindi binabawi ang mga halagang naibigay na. Sa Linux, sinisimulan ang mga ELF binary sa pamamagitan ng nasuring descriptor. Umaasa pa rin sa integridad ng path ang mga script.
- Available ang demo bago ang pag-unlock. Huwag maglagay dito ng mga pangalan o iba pang pribadong data.

## Pagpapalit at mga pansamantalang session {#rotacao-e-sessoes-temporarias}

Nagpapatuloy ang [pagpapalit](rotation.md) kahit naka-lock ang window kapag may pahintulot at access sa keyring. Pinapatunayan ng vault ang patakaran, ang bersyon at, para sa mga panloob na secret, ang naaprubahang set ng mga link. Hindi pinatutunayan ng karapat-dapat na pangalan na tatanggap ang application ng pagpapalit. Magplano ng pag-restart sa lahat ng gumagamit. Kinukuwenta ang lokal na edad mula sa huling pagsulat sa vault, na maaaring mas huli kaysa sa orihinal na pag-isyu.

Ang opsyonal na integration sa OpenAI ay nag-iimbak ng naka-encrypt na administrative credential sa labas ng mga bersyon ng mga proyekto at ng portable na backup. Maaari itong magbigay ng malawak na access sa organisasyon. Gamitin ang pinakamababang available na pribilehiyo at mas piliin ang mga pansamantalang pagkakakilanlan hangga't maaari. Kasama sa backup ang mga bersyong inisyu para sa application. Lokal ang mga tala ng tagumpay at nagsasaad ang mga ito ng exit ng isang command bawat proyekto at kapaligiran. Hindi nito pinatutunayan ang tamang paggamit ng bawat pahintulot o ang paglipat ng mga independiyenteng process. Ang mga pagkabigong may hindi tiyak na resulta sa remote ay nangangailangan ng reconciliation sa provider.

Namamana ng [pansamantalang AWS session](temporary-sessions.md) ang mga pahintulot ng pagkakakilanlan sa IAM. Hindi nililimitahan ng prefix ng Parameter Store ang session na ibinibigay sa programa. Maaaring kopyahin ng process at ng mga descendant nito ang mga credential hanggang mag-expire. Gumamit ng role na espesipiko sa gawain at suriin ang executable, ang nilo-load na code at ang mga argumento.

## Opsyonal na awtomatikong backup {#backup-automatico-opcional}

Sa pag-activate ng [serye ng mga backup sa S3](s3-backup.md), pinahihintulutan mo ang isang lokal na process na magbasa at mag-encrypt ng nilalaman ng buong vault, kasama ang mga naunang bersyon, hangga't available ang keyring. Hiwalay sa MCP ang pahintulot at nananatiling aktibo hanggang sa pagbawi. Ang programang may access sa keyring at sa mga file ng user ay maaaring makakuha ng derived key ng serye.

Gumagamit ang padala ng nakalaang IAM credential na nakaimbak sa Secret Service. Magbigay lang ng pahintulot na magsulat sa object ng destinasyon at panatilihing pribado at may versioning ang bucket. Sinusuri ng bawat padala ang account at principal sa STS, ang may-ari ng bucket, ang checksum ng file at ang bersyong ibinalik ng S3. Ang makakakuha ng credential ng pagpapadala ay makakasulat ng mga bagong bersyon at makakalikha ng gastos. Suriin nang pana-panahon ang mga backup at i-disable ang credential sa IAM kapag ihihinto na ang installation.

## Mga kahilingan ng AI {#pedidos-da-ia}

Tumatanggap ang [MCP](agents.md) ng mga kahilingan ng paggawa, pagrehistro, pag-import at pag-link para sa naka-configure na proyekto at kapaligiran. Walang tool na tumatanggap ng lihim na halaga o file bilang input. Maaaring magmungkahi ang client ng reference sa loob ng vault. Ituring ang mga kahilingan bilang mga panukalang hindi napatunayan ang pinagmulan. Suriin ang bawat destinasyon sa native na window, kahit kilala mo ang pangalan ng variable.

- Nag-iimbak ang pila ng metadata sa SQLite, kasama ang identifier, folder, rebisyon, palugit, operasyon at iminumungkahing reference. Nangangailangan ang query sa pamamagitan ng MCP ng identifier at ng parehong vault, proyekto at kapaligiran. Ang mga napiling link lang ang laman ng resibo ng pag-apruba. Hindi na available ang mga entry pagkalipas ng 24 oras at nililinis ang mga ito sa susunod na access sa pila. Hiwalay ang retention ng aktibidad.
- Nangangailangan ng pag-unlock, password at native na kumpirmasyon ang indibidwal na preview ng pag-import at ang pag-apruba. Sinusuri ng core ang pagkakakilanlan ng folder at ang rebisyon bago magsulat. Ang pagtanggi o pagkansela ng kumpirmasyon ay hindi lumilikha ng mga key. Kapag kinansela, nananatiling nakabinbin ang kahilingan hanggang sa pagtanggi, pag-apruba o pag-expire.
- Nangangailangan ang pag-import ng file sa loob ng proyekto. Sinusuri ng application sa memorya kung nagbago ang file mula noong preview. Sa pagpapahintulot ng lokal na indibidwal na preview, pinapayagan mo ang paghahambing sa hanggang 60 key. Mga halaga lang ng file ang inihahambing ng preview sa AWS. Sa pag-import, sinusuri ng app ang mga conflict sa mga napiling path at pinapatunayan ang mga bagong halaga pagkatapos magsulat.
- Tumatanggap ang MCP Apps card ng identifier ng kahilingan, ang estado, ang pag-expire at, pagkatapos ng pag-apruba, ang bilang. Pinapatunayan ng server ang session at ang destinasyon bago senyasan ang window. Naglalaman lang ng UUID ang lokal na senyas, nag-e-expire sa isang minuto at hindi kailanman nag-a-unlock ng application. Muling sinusuri ng window ang pila. Ituring na hindi mapagkakatiwalaan ang anumang hindi inaasahang kahilingan.
- Sa pangkat, maaaring magbasa ang naka-unlock na window ng mga file ng mga proyektong kasama sa pagsusuri para ipakita ang mga pangalan at destinasyon. Lokal na kinukuwenta ng core ang mga mungkahi, nang hindi inihahambing ang mga halaga sa vault. Nangangailangan ang kumpirmasyon ng password at ng dialog ng system para sa buong napili. Tumatanggap ito ng hanggang 20 magkakaibang lokal na proyekto sa kapaligirang `dev`. Suriin ang lahat ng linya, pati ang sa ibang nakabinbing kahilingan. Maaaring magkamali ang klasipikasyon ayon sa pangalan at hindi nito pinapalitan ang pagsusuri ng tao.
- Pansamantala at minsanan lang magagamit ang mga identifier ng mga preview ng pangkat. Mga destinasyong inalok sa preview lang ang maaaring laman ng napili. Muling sinusuri ng core ang mga kahilingan, file at bersyon bago magsulat. Ang pagkabigo habang nagsusulat ay maaaring mag-iwan ng mga naunang proyektong naaprubahan. Humihinto ang mga natitirang operasyon. Suriin ang resulta bawat proyekto at ang mga key na nagawa na bago subukang muli.
- Hindi pinapalitan ng kahilingan ang mga key o inililihis ang mga link. Para maiwasan ang di-tuwirang access, pinipigilan ng VaultCenter na gumawa sa daloy na ito ng nawawalang path na nire-reference na ng mga proyekto sa catalog. Hindi nito kilala ang mga gumagamit sa labas ng catalog. Maaaring ibigay ng awtorisadong link ang key sa proyekto sa susunod na awtorisadong takbo.
- Nag-e-expire sa loob ng 15 minuto ang kahilingan kung nakabinbin. Ang operasyong nagsimula na ay maaaring matapos pagkatapos ng palugit. Pagkatapos ng pagkaantala, hindi inuulit ng application ang mga pagsulat nang kusa. Suriin ang vault at ang mga link bago gumawa ng bagong kahilingan.

## Mga operasyon na may totoong halaga {#operacoes-com-valores-reais}

- Hindi tumatawag sa AWS ang lokal na vault. Nakatali ang bawat AWS workspace sa profile, inaasahang account, region at prefix. Natatanggap ng STS at SSM ang parehong credential na nireresolba ng SDK sa bawat operasyon. Ang mga pahintulot sa IAM ang tunay na hadlang. Tingnan ang [AWS at IAM](aws.md).
- Gumagamit ng metadata ang paglilista. Nangyayari ang pagbasa ng mga halaga sa mga operasyong nangangailangan nito, kasama ang paghahambing, pagpapatakbo, pag-export, pagbabalik, pagsusuri ng pagsulat at pagsusuri ng mga conflict sa pag-import. Dumadaan sa memorya ng mga kasangkot na component ang mga halaga. Walang garantiya ng paglilinis ng mga kopyang ginawa ng mga library, operating system o WebView.
- Muling humihingi ng password ng window ang pagpapakita at pagkopya. Hanggang 15 segundo ang pagpapakita at itinatago ito kapag nawala ang focus. Sinusubukan ng app na burahin ang kopya pagkalipas ng 30 segundo o sa pag-lock at paglabas, kung hindi pa nagbabago ang nilalaman. Maaaring itago ng ibang manager ang kasaysayan.
- Gumagawa ang pag-export ng bagong plain-text na file sa folder ng proyekto, na may mga pahintulot na `0600` sa Unix. Ilayo ito sa Git at sa mga synchronizer. Hindi binubura ng pag-import ang orihinal na file. Suriin ang format ng mga quote at escape ng destinasyong reader. Huwag kailanman magpatakbo ng file ng mga variable bilang script.
- Isinusulat ng lokal na pag-import ang batch ng mga halaga sa isang transaksyon. Hiwalay na hakbang ang pagrehistro ng mga link. Kung mabigo ang hakbang na iyon, suriin ang mga key na naisulat na at gawing muli ang preview.
- Sa SSM, gumagamit ang paglikha ng `Overwrite=false`. Para magpalit ng key, kino-query ng app ang bersyon bago magsulat, pinapanatili ang identifier ng KMS at pinapatunayan ang naisulat na bersyon sa pamamagitan ng muling pagbasa. Walang atomic na compare-and-swap na operasyon ang SSM. Iwasan ang sabay na pag-edit. Pagkatapos ng pagkabigo, tingnan ang talaan bago subukang muli. Maaaring bahagya lang makumpleto ang pag-import ng maraming key.
- Gumagawa ng ibang bersyon ng parameter ang pagbabalik. Nakadepende sa nag-isyu ang bisa ng credential. Kung may hinala ng paglalantad, bawiin ito sa pinagmulan, mag-isyu ng kapalit at i-restart ang mga gumagamit. Paalala lang ang abiso sa 90 araw.
- Itinatago ng aktibidad ang huling 200 event bawat vault at maaaring baguhin ng user ng system. Gamitin ang mga kontrol sa audit ng AWS account para sa independiyenteng imbestigasyon.

## Distribusyon {#distribuicao}

Sa lokal na pagsusuri ng bersyon 0.7.0 noong 15/12/2026, nagtala ang `cargo audit` ng tatlong alerto sa maintenance sa `Cargo.lock` para sa `zbus_names`, `zvariant` at `zvariant_derive`. Gumagamit ang dependency tree ng build ng Linux x86-64 ng `dbus-secret-service` at hindi kasama ang tatlong library na iyon. Suriin muli kapag nagpalit ng platform o nag-enable ng asynchronous na backend ng keyring.

Lokal na kino-compile at sinusubok ang mga opisyal na package. Hindi nagti-trigger ng mga build ang paglalathala ng tag o ng pull request. Kasama ng distribusyon para sa Linux ang file na `SHA256SUMS`. I-download ito kasama ng mga package at patakbuhin ang `sha256sum --check --ignore-missing SHA256SUMS` sa folder ng mga download. Ihambing ang pangalan at ang resulta ng bawat na-download na file.

Para sa mga nagpapanatili ng fork na may available na GitHub Actions, manu-manong trigger lang ang tinatanggap ng opsyonal na workflow na `checks.yml`. Pinapako nito ang mga action ayon sa commit, kumukonsulta sa npm at RustSec at sumusubok ng disposable na keyring. Maaari ring makabuo ng attestation ang manu-manong takbo sa tag ng bersyon. Hindi nakatatanggap ng attestation na iyon ang lokal na paglalathala. Suriin ang pinagmulang inilalarawan sa mga tala ng bersyon.

Para sa package na ipinamamahaging may attestation, suriin ang file at ang tag na inaasahan ng GitHub CLI. Palitan ang mga field ng sa bersyong dinownload mo.

```sh
gh attestation verify ARQUIVO --repo DanielMendesSensei/VaultCenter --source-ref refs/tags/vVERSAO --signer-workflow DanielMendesSensei/VaultCenter/.github/workflows/checks.yml
```

Ihambing ang commit na may attestation sa rebisyong balak mong i-install. Kinukumpirma ng nag-iisang checksum ang integridad ng kopya, pero hindi nito tinutukoy kung sino ang gumawa.

## Mag-ulat ng mga problema {#comunicar-problemas}

Gamitin ang [pribadong channel ng seguridad ng GitHub](https://github.com/DanielMendesSensei/VaultCenter/security/advisories/new) para ilarawan ang bersyon, ang epekto at isang reproduction na may mga kathang-isip na data. Huwag mag-publish ng mga key, totoong identifier ng account, configuration file, lokal na database, kumpletong log o screenshot ng mga personal na profile sa mga issue.
