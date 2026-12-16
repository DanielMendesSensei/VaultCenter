---
title: Tasha
---

# VaultCenter a tasha

Binary `vaultcenter` yana amfani da kundin bayanai, kalmar sirri da haɗe-haɗe iri ɗaya da na tebur. Ba tare da `-w` ba, makoma ita ce ma'ajiyar gida. Don ayyuka masu kariya, ana karanta kalmar sirri a tasha ba tare da nuna ta ba. Amfani na farko mai kariya yana ba da damar saita kalmar sirri. Bayanan siffa da gudanar da ayyuka masu izini mai aiki suna nan ko da taga a kulle.

Cikakken fakitin yana ɗauke da shirye-shirye biyu na zaɓi. Yi amfani da [`vaultcenter-rotate`](rotation.md) don sarrafa manufofin da aka riga aka amince da su da kuma kula da asusun sabis na OpenAI. Yi amfani da [`vaultcenter-session`](temporary-sessions.md) don ba da izini ga aiki da shaidar shiga ta AWS ta wucin gadi. A fakitin RPM da DEB, waɗannan shirye-shirye suna a `/usr/lib/vaultcenter/bin`.

## Ma'ajiyar gida {#cofre-local}

Gudanar a babban fayil ɗin aikin. Kwafin yana ɗauke da dukkan sigogin maɓallan gida. Zaɓi sabon fayil a wajen aikin.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

A shigarwa da ma'ajiya mara komai, yi amfani da `vaultcenter recover "$HOME/VaultCenter.vcbackup"`. Duba [jagorar dawowa](local-vault.md) kafin ka canza kwamfuta.

## Gwaji ba tare da asusun AWS ba {#teste-sem-conta-aws}

A tushen wurin ajiyar lamba, shigar da CLI da Rust mai karko.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

Bayanin martaba `demo` yana adana sigogi da bayanan ƙirƙira kaɗai. Umarnin `simular` yana sabunta sigar da ake amfani da ita ba tare da fara tsari ba. Demo yana yin watsi da shigarwar `save` kuma yana ƙin karantawa da fitar da fayilolin sirri.

Kowane umarni yana karɓar `--help`. Yi amfani da `--json` don layin JSON ɗaya ga kowane sakamako. Muhalli na asali shi ne `dev`. Zaɓi asusun AWS da demo a bayyane da `-w` da aiki da `-p`. Babban fayil na yanzu ba ya taɓa ƙayyade asusu da kansa.

## Haɗa asusu {#conectar-uma-conta}

Misalan da ke biye suna amfani da sunayen ƙirƙira. Saita bayanin martaba a AWS CLI v2 da mafi ƙarancin izini ga prefix ɗinka. Yi amfani da `--sso` da IAM Identity Center. Cire wannan zaɓi idan bayanin martaba yana amfani da `aws login`. Saita `ACCOUNT_ID` da lambobi 12 na asusun da ake tsammani ka kwatanta da sakamakon `identify` kafin ka haɗa.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter yana tabbatar da asali a STS kuma yana taƙaita nassoshi ga prefix da aka zaɓa. Bayanin martaba na AWS da manufar IAM dole su bi wannan rabuwa ma. Yi amfani da sarari daban-daban don asusun kai, kamfanoni da muhalli da suke buƙatar matakan dama daban-daban.

## Ƙirƙira da raba maɓalli {#criar-e-compartilhar-uma-chave}

Umarnin `save` yana neman ƙimar ba tare da nuna ta ba. Kada ka sanya sirri a hujjoji. Da `--stdin`, ba da ƙimar kai tsaye ta tashar sirri ta wani tsari. Mai karantawa yana cire sabon layi na ƙarshe kuma yana karɓar har bytes 4096. Ƙirƙira ta yau da kullun tana gazawa idan hanyar ta riga ta wanzu.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

A cikin babban fayil na kowane aiki, yi amfani da `init` sau ɗaya ga kowane muhalli. A ƙasa, toshe na farko yana amfani da babban fayil ɗin edita, na biyu kuma na mai ƙididdiga.

```sh
vaultcenter -w equipe -p editor init
vaultcenter -w equipe -p editor bind MODEL_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p editor doctor
```

```sh
vaultcenter -w equipe -p indexador init
vaultcenter -w equipe -p indexador bind API_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p indexador doctor
```

Manhajoji za su iya amfani da sunaye daban-daban don sigar guda. `bind` yana haɗa nassoshi. Don canza hanyar haɗi da ke akwai, duba asali ka yi amfani da `bind --replace NOME=/caminho`. Don cire haɗin gida kaɗai, yi amfani da `unbind NOME`. Canjin babban fayil ko haɗe-haɗe yana ɓata izinin gudanarwa na wannan muhalli.

Don bincika masu maimaituwa da aka riga aka adana a hanyoyi daban-daban, yi amfani da `vaultcenter -w equipe compare --confirm`. Tabbatarwar tana ba da izinin karanta ba tare da ɓoyewa ba har sigogi 60 da aka haɗa a wannan asusu. Kwatantawar tana faruwa a ƙwaƙwalwa kuma tana dawo da rukunin hanyoyi iri ɗaya kaɗai. Ba a canza wani nassi ta atomatik ba.

## Shigowa da fitarwa {#importar-e-exportar}

A tushen aikin, yi amfani da `scan` don lissafa sunayen fayilolin gida da `import` ba tare da `--apply` ba don karanta samfoti. Duba sunaye, alamun bayanai masu muhimmanci da masu maimaituwa. Rarraba ta suna taimako ne ga dubawa.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- Mai karantawa yana karɓar fayiloli na yau da kullun UTF-8 har 1 MiB, da masu canji har 512, a tsarin `.env`, `.env.sufixo` da `nome.env`. Shigowa tana buƙatar fayil a cikin aikin. Babu gudanar da shell ko faɗaɗa masu canji.
- Maimaita `--map` don zaɓar masu canji da yawa. Da `--apply`, CLI tana sake karanta fayil ɗin, tana tabbatar da daidaiton wannan karatu yayin rubutu kuma tana amfani da ƙimomin da ke wannan gudanarwa. Samfoti na baya ba ya tanadar sigar fayil.
- Ƙima iri ɗaya a makoma za a iya sake amfani da ita. Ƙima daban tana hana shigowa. Gazawar hanyar sadarwa a tsakiyar ƙirƙira da yawa na iya barin wasu sigogi a SSM. Duba `list` da `audit` kafin ka maimaita. Fayil ɗin asali yana nan lafiya.
- Fitar da kawai idan shirin yana buƙatar bayanai a faifai. `vaultcenter -w equipe -p editor export .env.local --confirm` yana ƙirƙirar sabon fayil na rubutu fili a babban fayil ɗin aikin, da yanayin `0600` a Unix. Ba a maye gurbin fayilolin da ke akwai. Duba izinin babban fayil da ƙa'idojin cirewa na Git.

## Ba da izini da gudanarwa {#autorizar-e-executar}

Duba fayil mai gudana, babban fayil, rubutun da dogaro. Yi amfani da cikakkiyar hanya idan zai yiwu. Amincewa da mai sarrafa fakiti yana ba da damar zuwa lambar da zai fara ma. Hujjoji suna cikin rajistar gida kuma kada su taɓa ɗauke da sirri.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

Amincewa tana neman kalmar sirri da tabbatarwa a tasha. Tana aiki minti 60 a asali, daga minti 1 zuwa 1440. Kiran dole ya maimaita umarni da hujjoji daidai bayan `--`. Cibiyar tana tabbatar da bita, babban fayil, haɗe-haɗe da SHA-256 na fayil mai gudana. Rubutun da mai fassara ke ɗauka da dogaro suna ƙarƙashin alhakinka.

Idan rafuka uku suna haɗe da tasha mai hulɗa, shirin yana karɓar wannan tasha. Idan wani rafi yana karkatacce, yanayin taƙaitacce na [wakilai](agents.md) yana aiki, ba tare da shigarwa ko fitarwa ba kuma da iyakar minti biyar. Umarnin `run` yana dawo da lambar fita ta shirin idan tana tsakanin 0 da 255.

## Canza maɓalli da gano masu amfani da shi {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

Yi amfani da lambobi na gaske daga tarihi. Dawowa tana ƙirƙirar wata sigar a SSM. Sabis ɗin ba ya ba da canji mai sharaɗi na atomatik tsakanin dubawa da rubutu. Idan akwai bambanci ko gazawa, duba tarihi kafin ka maimaita. Sabunta sigar ba ya ƙirƙira ko soke shaidar shiga a mai samarwa na waje.

Binciken yana kwatanta sigogin da ke akwai da gudanarwa ta ƙarshe da VaultCenter ya rubuta. Sabon maɓalli yana isa ga shirin a farawa ta gaba kaɗai. `doctor` yana fita da 0 idan komai yana daidai, 2 idan akwai sunayen da suka ɓace ko tsofaffin sigogi, da 1 idan bincike ya gaza.

## Ɗaukar nassoshi kaɗai {#transportar-apenas-referencias}

Don ƙirƙirar sabon `vault.toml` a babban fayil na yanzu, gudanar `vaultcenter -w equipe -p editor manifest write`. Manifest yana ɗauke da muhallin aikin da aka yi wa rajista. Ga aiki mai muhalli ɗaya, fayil ɗin zai iya kasancewa haka.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

Duba muhimmancin sunaye da hanyoyi kafin ka raba fayil ɗin. Ba ya ɗauke da ƙimomi, hanyoyin gudanarwa na gida ko izini. A wata na'ura, yi rajistar sarari, shiga babban fayil ɗin aikin ka yi dubawa.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

Layi na biyu yana maye gurbin haɗe-haɗen gida **na wannan muhalli** da waɗanda ke cikin fayil a wannan lokaci. Babu umarnin da yake karanta manifest ta atomatik. Sake duba aikin kafin ka ba da izinin gudanarwa.

## Bayanin umarni {#referencia-de-comandos}

Zaɓuɓɓukan da suke aiki ga dukkan umarni:

| Zaɓi | Tasiri |
| --- | --- |
| `-w`, `--workspace` | Yana zaɓar ma'ajiya. Ba tare da shi ba, ma'ajiyar gida tana aiki. Ga AWS da demo, zaɓi koyaushe a bayyane yake. |
| `-p`, `--project` | Aikin da aka yi wa rajista a VaultCenter. |
| `-e`, `--env` | Muhallin aikin. Na asali shi ne `dev`. |
| `--json` | Layin JSON ɗaya ga kowane sakamako, don rubutun shirye-shirye. |

| Umarni | Abin da yake yi |
| --- | --- |
| `demo` | Yana shirya demo keɓantacce, ba tare da samun AWS ba. |
| `profiles` | Yana lissafa bayanan martaba na gida na AWS CLI. |
| `login --profile P --region R [--sso]` | Yana buɗe tabbatarwar bayanin martaba a mai bincike. |
| `identify --profile P --region R` | Yana tabbatar da asusun bayanin martaba ta STS. |
| `workspaces` | Yana lissafa ma'ajiyoyin da aka yi wa rajista. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | Yana haɗa ma'ajiyar `-w` da asusu, yanki da prefix, bayan ya tabbatar da zaman. |
| `list` | Yana lissafa bayanan siffa na maɓallai kaɗai. |
| `compare --confirm` | Yana kwatanta a ƙwaƙwalwa har maɓallai 60 da aka haɗa kuma yana nuna hanyoyin da suke maimaituwa kaɗai. |
| `save CAMINHO [--expected-version N] [--stdin]` | Yana ƙirƙirar maɓalli ko rubuta sabuwar sigar. Yana karanta ƙimar ba tare da nuna ta ba. |
| `history CAMINHO` | Yana lissafa sigogi, ba tare da ƙimomi ba. |
| `restore CAMINHO --version N --expected-version M --confirm` | Yana kwafar tsohuwar sigar a matsayin sabuwa. |
| `projects` | Yana lissafa ayyuka da haɗe-haɗe. |
| `init` | Yana yi wa babban fayil na yanzu rajista don `-w`, `-p` da `-e`. |
| `bind NOME=/caminho... [--replace]` | Yana ƙara haɗe-haɗe. Canje-canje suna soke izinin muhalli. |
| `unbind NOME...` | Yana cire haɗin gida ba tare da share maɓallin ba. |
| `manifest write` / `manifest apply [--confirm]` | Yana rubuta ko aiwatar da `vault.toml` na babban fayil na yanzu. |
| `scan` | Yana lissafa fayilolin `.env` na babban fayil na yanzu, ba tare da buɗe su ba. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | Yana nuna samfotin shigowa. Yana rubutawa da `--map` da `--apply` kaɗai. |
| `doctor` | Yana nuna sunayen da suka ɓace da tsofaffin sigogi. Yana fita da 2 idan akwai abubuwan da ba a biya ba. |
| `export ARQUIVO --confirm` | Yana rubuta ƙimomi a rubutu fili a sabon fayil, da izini mai taƙaitawa. |
| `backup ARQUIVO` | Yana ƙirƙirar kwafi da aka ɓoye na dukkan sigogin ma'ajiyar gida. |
| `recover ARQUIVO` | Yana dawo da kwafi a ma'ajiyar gida mara komai. |
| `approve [--ttl-minutes N] -- COMANDO...` | Yana ba da izini ga takamaiman umarni, daga minti 1 zuwa 1440 (60 a asali). |
| `revoke -- COMANDO...` | Yana soke izinin takamaiman umarni. |
| `run -- COMANDO...` | Yana gudanar da aikin da aka ba izini. |
| `audit` | Yana nuna abubuwan da suka faru a gida, ba tare da ƙimomi ba. |
| `request NOME` | Yana rubuta buƙata a ayyukan gida, ba tare da ba da dama ba. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | Yana fara sabar MCP ta stdio. Duba [Wakilai da MCP](agents.md). |

Kowane umarni yana karɓar `--help` da cikakken bayanin zaɓuɓɓuka.
