---
title: Terminali
---

# VaultCenter kwenye terminali

Faili `vaultcenter` hutumia katalogi, nenosiri na viungo vilevile vya desktop. Bila `-w`, lengo ni hazina ya ndani. Kwa shughuli zilizolindwa, nenosiri husomwa kupitia terminali bila kuonyeshwa. Matumizi ya kwanza yaliyolindwa hukuwezesha kuweka nenosiri. Metadata na utekelezaji wa kazi zenye idhini inayotumika zinaendelea kupatikana dirisha likiwa limefungwa.

Kifurushi kamili kinajumuisha programu mbili za hiari. Tumia [`vaultcenter-rotate`](rotation.md) kuchakata sera zilizokwisha idhinishwa na kusimamia akaunti ya huduma ya OpenAI. Tumia [`vaultcenter-session`](temporary-sessions.md) kuidhinisha kazi kwa vitambulisho vya muda vya AWS. Kwenye vifurushi vya RPM na DEB, programu hizi ziko kwenye `/usr/lib/vaultcenter/bin`.

## Hazina ya ndani {#cofre-local}

Endesha kwenye folda ya mradi. Nakala inajumuisha matoleo yote ya funguo za ndani. Chagua faili mpya nje ya mradi.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

Kwenye usakinishaji wenye hazina tupu, tumia `vaultcenter recover "$HOME/VaultCenter.vcbackup"`. Rejea [mwongozo wa urejeshaji](local-vault.md) kabla ya kubadilisha kompyuta.

## Jaribio bila akaunti ya AWS {#teste-sem-conta-aws}

Kwenye mzizi wa hazina ya msimbo, sakinisha CLI kwa Rust thabiti.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

Wasifu wa `demo` huhifadhi matoleo na data za kubuni tu. Amri `simular` husasisha toleo linalotumika bila kuanzisha mchakato. Onyesho hupuuza ingizo la `save` na hukataa kusoma na kusafirisha faili za siri.

Kila amri inakubali `--help`. Tumia `--json` kwa mstari mmoja wa JSON kwa kila matokeo. Mazingira ya chaguo-msingi ni `dev`. Chagua akaunti za AWS na onyesho waziwazi kwa `-w` na mradi kwa `-p`. Saraka ya sasa haiamui akaunti yenyewe kamwe.

## Kuunganisha akaunti {#conectar-uma-conta}

Mifano ifuatayo hutumia majina ya kubuni. Sanidi wasifu kwenye AWS CLI v2 wenye ruhusa za chini kabisa kwa kiambishi chako. Tumia `--sso` na IAM Identity Center. Ondoa chaguo hilo ikiwa wasifu unatumia `aws login`. Weka `ACCOUNT_ID` kwa tarakimu 12 za akaunti inayotarajiwa na ulinganishe na matokeo ya `identify` kabla ya kuunganisha.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter huthibitisha utambulisho kwenye STS na hupunguza marejeleo kwenye kiambishi kilichochaguliwa. Wasifu wa AWS na sera ya IAM lazima zifuate utengano huo pia. Tumia nafasi tofauti kwa akaunti binafsi, kampuni na mazingira yanayohitaji viwango tofauti vya ufikiaji.

## Kuunda na kushiriki ufunguo {#criar-e-compartilhar-uma-chave}

Amri `save` huomba thamani bila kuionyesha. Usiweke siri kwenye hoja. Kwa `--stdin`, toa thamani moja kwa moja kupitia njia ya faragha ya mchakato mwingine. Kisomaji huondoa mstari mpya wa mwisho na hukubali hadi baiti 4096. Uundaji wa kawaida hushindwa ikiwa njia tayari ipo.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

Ndani ya folda ya kila mradi, tumia `init` mara moja kwa kila mazingira. Hapa chini, kizuizi cha kwanza kinatumika kwenye folda ya kihariri na cha pili kwenye ya kiorodheshaji.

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

Programu zinaweza kutumia majina tofauti kwa kigezo kimoja. `bind` huunganisha marejeleo. Ili kubadilisha njia ya kiungo kilichopo, kagua chanzo na utumie `bind --replace NOME=/caminho`. Ili kuondoa kiungo cha ndani pekee, tumia `unbind NOME`. Kubadilisha folda au viungo hubatilisha idhini za utekelezaji za mazingira hayo.

Ili kuchunguza nakala mbili zilizokwisha hifadhiwa kwenye njia tofauti, tumia `vaultcenter -w equipe compare --confirm`. Uthibitisho unaidhinisha kusoma bila usimbaji hadi vigezo 60 vilivyounganishwa kwenye akaunti hiyo. Ulinganisho hufanyika kwenye kumbukumbu na hurudisha vikundi vya njia zinazofanana tu. Hakuna marejeleo yanayobadilishwa kiotomatiki.

## Kuingiza na kusafirisha {#importar-e-exportar}

Kwenye mzizi wa mradi, tumia `scan` kuorodhesha majina ya faili za ndani na `import` bila `--apply` kusoma hakikisho. Kagua majina, dalili za data nyeti na nakala mbili. Uainishaji kwa jina ni msaada wa ukaguzi.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- Kisomaji hukubali faili za kawaida za UTF-8 za hadi MiB 1, zenye hadi vigeu 512, kwenye miundo `.env`, `.env.sufixo` na `nome.env`. Uingizaji unahitaji faili ndani ya mradi. Hakuna utekelezaji wa shell wala upanuzi wa vigeu.
- Rudia `--map` ili kuchagua vigeu kadhaa. Kwa `--apply`, CLI husoma faili tena, hukagua uthabiti wa usomaji huo wakati wa kuandika na hutumia thamani zilizopo kwenye utekelezaji huo. Hakikisho la awali halihifadhi toleo la faili.
- Thamani sawa kwenye lengo inaweza kutumika tena. Thamani tofauti huzuia uingizaji. Hitilafu ya mtandao katikati ya uundaji kadhaa inaweza kuacha baadhi ya vigezo kwenye SSM. Kagua `list` na `audit` kabla ya kurudia. Faili ya asili inabaki salama.
- Safirisha tu ikiwa programu inahitaji data kwenye diski. `vaultcenter -w equipe -p editor export .env.local --confirm` huunda faili mpya ya maandishi matupu kwenye folda ya mradi, yenye hali `0600` kwenye Unix. Faili zilizopo hazibadilishwi. Kagua ruhusa za saraka na kanuni za kuwatenga za Git.

## Kuidhinisha na kuendesha {#autorizar-e-executar}

Kagua faili inayotekelezwa, saraka, hati na vitegemezi. Tumia njia kamili inapowezekana. Kuidhinisha kidhibiti cha vifurushi pia kunatoa ufikiaji wa msimbo ambao kitauanzisha. Hoja ni sehemu ya usajili wa ndani na hazipaswi kuwa na siri kamwe.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

Idhini huomba nenosiri na uthibitisho kwenye terminali. Ni halali kwa dakika 60 kwa chaguo-msingi, kuanzia dakika 1 hadi 1440. Mwito lazima urudie amri na hoja kamili baada ya `--`. Kiini hukagua marekebisho, folda, viungo na SHA-256 ya faili inayotekelezwa. Hati zinazopakiwa na kikalimani na vitegemezi vinabaki kuwa jukumu lako.

Mitiririko mitatu ikiwa imeunganishwa na terminali shirikishi, programu hupokea terminali hiyo. Mtiririko wowote ukielekezwa kwingine, hali yenye vikwazo ya [mawakala](agents.md) inatumika, bila ingizo wala pato na kwa kikomo cha dakika tano. Amri `run` hurudisha msimbo wa kutoka wa programu unapokuwa kati ya 0 na 255.

## Kubadilisha ufunguo na kupata watumiaji {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

Tumia nambari halisi za historia. Urejeshaji huunda toleo lingine kwenye SSM. Huduma haitoi ubadilishaji wa masharti wa atomiki kati ya ukaguzi na uandishi. Ukiona tofauti au hitilafu, rejea historia kabla ya kurudia. Kusasisha kigezo hakuundi wala hakubatilishi kitambulisho kwa mtoa huduma wa nje.

Uchunguzi hulinganisha vigezo vinavyopatikana na utekelezaji wa mwisho uliorekodiwa na VaultCenter. Ufunguo mpya hufika kwa programu katika kuanzishwa kunakofuata tu. `doctor` hutoka na 0 kila kitu kikiwa sawa, 2 kukiwa na majina yanayokosekana au matoleo ya zamani na 1 uulizaji ukishindwa.

## Kusafirisha marejeleo pekee {#transportar-apenas-referencias}

Ili kuunda `vault.toml` mpya kwenye folda ya sasa, endesha `vaultcenter -w equipe -p editor manifest write`. Faharasa inajumuisha mazingira yaliyosajiliwa ya mradi. Kwa mradi wenye mazingira moja, faili inaweza kuwa hivi.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

Kagua unyeti wa majina na njia kabla ya kushiriki faili. Haina thamani, njia za utekelezaji za ndani wala idhini. Kwenye mashine nyingine, sajili nafasi, ingia kwenye folda ya mradi na ufanye ukaguzi.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

Mstari wa pili hubadilisha viungo vya ndani **vya mazingira hayo** kwa vile vilivyo kwenye faili wakati huo. Hakuna amri inayosoma faharasa kiotomatiki. Kagua tena kazi kabla ya kuidhinisha utekelezaji.

## Marejeleo ya amri {#referencia-de-comandos}

Chaguo zinazotumika kwa amri zote:

| Chaguo | Athari |
| --- | --- |
| `-w`, `--workspace` | Huchagua hazina. Bila hiyo, hazina ya ndani inatumika. Kwa AWS na onyesho, uchaguzi ni wa wazi kila mara. |
| `-p`, `--project` | Mradi uliosajiliwa kwenye VaultCenter. |
| `-e`, `--env` | Mazingira ya mradi. Chaguo-msingi ni `dev`. |
| `--json` | Mstari mmoja wa JSON kwa kila matokeo, kwa hati. |

| Amri | Inafanya nini |
| --- | --- |
| `demo` | Huandaa onyesho lililotengwa, bila kufikia AWS. |
| `profiles` | Huorodhesha wasifu wa ndani wa AWS CLI. |
| `login --profile P --region R [--sso]` | Hufungua uthibitishaji wa wasifu kwenye kivinjari. |
| `identify --profile P --region R` | Hukagua akaunti ya wasifu kupitia STS. |
| `workspaces` | Huorodhesha hazina zilizosajiliwa. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | Huunganisha hazina ya `-w` na akaunti, eneo na kiambishi, baada ya kuthibitisha kipindi. |
| `list` | Huorodhesha metadata za funguo pekee. |
| `compare --confirm` | Hulinganisha kwenye kumbukumbu hadi funguo 60 zilizounganishwa na kuonyesha njia zilizorudiwa tu. |
| `save CAMINHO [--expected-version N] [--stdin]` | Huunda ufunguo au kuandika toleo jipya. Husoma thamani bila kuionyesha. |
| `history CAMINHO` | Huorodhesha matoleo, bila thamani. |
| `restore CAMINHO --version N --expected-version M --confirm` | Hunakili toleo la zamani kama toleo jipya. |
| `projects` | Huorodhesha miradi na viungo. |
| `init` | Husajili folda ya sasa kwa `-w`, `-p` na `-e`. |
| `bind NOME=/caminho... [--replace]` | Huongeza viungo. Mabadiliko hubatilisha idhini za mazingira. |
| `unbind NOME...` | Huondoa kiungo cha ndani bila kufuta ufunguo. |
| `manifest write` / `manifest apply [--confirm]` | Huandika au kutumia `vault.toml` ya folda ya sasa. |
| `scan` | Huorodhesha faili za `.env` za folda ya sasa, bila kuzifungua. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | Huonyesha hakikisho la uingizaji. Huandika tu kwa `--map` na `--apply`. |
| `doctor` | Huonyesha majina yanayokosekana na matoleo ya zamani. Hutoka na 2 kukiwa na mambo yanayosubiri. |
| `export ARQUIVO --confirm` | Huandika thamani kama maandishi matupu kwenye faili mpya, yenye ruhusa zilizopunguzwa. |
| `backup ARQUIVO` | Huunda nakala iliyosimbwa ya matoleo yote ya hazina ya ndani. |
| `recover ARQUIVO` | Hurejesha nakala kwenye hazina ya ndani tupu. |
| `approve [--ttl-minutes N] -- COMANDO...` | Huidhinisha amri mahususi, kuanzia dakika 1 hadi 1440 (60 kwa chaguo-msingi). |
| `revoke -- COMANDO...` | Hubatilisha idhini ya amri mahususi. |
| `run -- COMANDO...` | Huendesha kazi iliyoidhinishwa. |
| `audit` | Huonyesha matukio ya ndani, bila thamani. |
| `request NOME` | Husajili ombi kwenye shughuli za ndani, bila kutoa ufikiaji. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | Huanzisha seva ya MCP kupitia stdio. Tazama [Mawakala na MCP](agents.md). |

Kila amri inakubali `--help` yenye maelezo kamili ya chaguo.
