---
title: Tẹ́mínà
---

# VaultCenter nínú tẹ́mínà

Fáìlì ìṣiṣẹ́ `vaultcenter` ń lo àkójọ, ọ̀rọ̀ aṣínà àti àwọn ìsopọ̀ kan náà pẹ̀lú ẹ̀rọ orí tábìlì. Láìsí `-w`, ibi tí a ń lọ ni àpótí ààbò lórí ẹ̀rọ. Fún àwọn iṣẹ́ tí ó ní ààbò, a ń ka ọ̀rọ̀ aṣínà láti tẹ́mínà láìfi àwọn àmì hàn. Lílò ààbò àkọ́kọ́ jẹ́ kí o ṣètò ọ̀rọ̀ aṣínà. Metadata àti ṣíṣe àwọn iṣẹ́ pẹ̀lú àṣẹ tí ó wà ní agbára ṣì wà nígbà tí fèrèsé bá wà ní títì.

Àpò kíkún ní àwọn ètò àṣàyàn méjì. Lo [`vaultcenter-rotate`](rotation.md) láti ṣe àwọn ìlànà tí a ti fọwọ́ sí àti láti ṣàkóso àkáǹtì iṣẹ́ OpenAI. Lo [`vaultcenter-session`](temporary-sessions.md) láti fàṣẹ sí iṣẹ́ kan pẹ̀lú àwọn ẹ̀rí ìwọlé AWS fún ìgbà díẹ̀. Nínú àwọn àpò RPM àti DEB, àwọn ètò wọ̀nyí wà ní `/usr/lib/vaultcenter/bin`.

## Àpótí ààbò lórí ẹ̀rọ {#cofre-local}

Ṣe é nínú àpò iṣẹ́ àkànṣe. Ẹ̀dà náà ní gbogbo ẹ̀yà àwọn kọ́kọ́rọ́ lórí ẹ̀rọ. Yan fáìlì tuntun lóde iṣẹ́ àkànṣe náà.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

Nínú ìfisórí ẹ̀rọ pẹ̀lú àpótí ààbò òfìfo, lo `vaultcenter recover "$HOME/VaultCenter.vcbackup"`. Ṣàyẹ̀wò [ìtọ́sọ́nà ìgbàpadà](local-vault.md) kí o tó yí kọ̀ǹpútà padà.

## Ìdánwò láìsí àkáǹtì AWS {#teste-sem-conta-aws}

Ní gbòǹgbò ibi ìpamọ́ kóòdù, fi CLI sórí ẹ̀rọ pẹ̀lú Rust tó dúró ṣinṣin.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

Pròfáìlì `demo` ń pa àwọn ẹ̀yà àti dátà àgbéléwò nìkan mọ́. Àṣẹ `simular` ń sọ ẹ̀yà tí a lò di tuntun láìbẹ̀rẹ̀ ìlànà kan. Ìfihàn náà kò náání ìtẹ̀wọlé `save`, ó sì kọ kíkà àti kíkó àwọn fáìlì àṣírí jáde.

Àṣẹ kọ̀ọ̀kan gba `--help`. Lo `--json` fún ìlà JSON kan fún èsì kọ̀ọ̀kan. Àyíká àtìlẹ̀yìn ni `dev`. Yan àwọn àkáǹtì AWS àti ìfihàn ní kedere pẹ̀lú `-w` àti iṣẹ́ àkànṣe pẹ̀lú `-p`. Àpò lọ́wọ́lọ́wọ́ kì í pinnu àkáǹtì fúnra rẹ̀ láé.

## So àkáǹtì kan mọ́ {#conectar-uma-conta}

Àwọn àpẹẹrẹ tó tẹ̀lé ń lo àwọn orúkọ àgbéléwò. Ṣètò pròfáìlì kan nínú AWS CLI v2 pẹ̀lú àwọn àṣẹ tí ó kéré jù lọ fún ìṣáájú rẹ. Lo `--sso` pẹ̀lú IAM Identity Center. Yọ àṣàyàn yẹn kúrò tí pròfáìlì bá ń lo `aws login`. Ṣàlàyé `ACCOUNT_ID` pẹ̀lú àwọn nọ́ńbà 12 ti àkáǹtì tí a ń retí kí o sì fi wé èsì `identify` kí o tó so mọ́.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter ń fìdí ìdánimọ̀ múlẹ̀ nínú STS ó sì ń dín àwọn ìtọ́kasí mọ́ ìṣáájú tí a yàn. Pròfáìlì AWS àti ìlànà IAM gbọ́dọ̀ tẹ̀lé ìyàsọ́tọ̀ yìí pẹ̀lú. Lo àwọn àyè yàtọ̀ fún àwọn àkáǹtì ara ẹni, àwọn ilé-iṣẹ́ àti àwọn àyíká tí ó nílò ìpele ìwọlé yàtọ̀.

## Ṣẹ̀dá kí o sì pín kọ́kọ́rọ́ {#criar-e-compartilhar-uma-chave}

Àṣẹ `save` ń béèrè iye náà láìfi àwọn àmì hàn. Má ṣe fi àṣírí sínú àwọn àríyànjiyàn. Pẹ̀lú `--stdin`, fi iye náà ránṣẹ́ ní tààràtà nípasẹ̀ ọ̀nà ìkọ̀kọ̀ ti ìlànà mìíràn. Olùkà náà ń yọ ìlà tuntun tó kẹ́yìn kúrò ó sì gba títí dé báìtì 4096. Ìṣẹ̀dá déédé kùnà tí ọ̀nà náà bá ti wà.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

Nínú àpò iṣẹ́ àkànṣe kọ̀ọ̀kan, lo `init` lẹ́ẹ̀kan fún àyíká kọ̀ọ̀kan. Nísàlẹ̀, ìdìpọ̀ àkọ́kọ́ wà fún àpò olóòtú, ìkejì sì wà fún ti olùṣàkójọ.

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

Àwọn ohun èlò lè lo orúkọ yàtọ̀ fún pàrámítà kan náà. `bind` ń dà àwọn ìtọ́kasí pọ̀. Láti yí ọ̀nà ìsopọ̀ tó wà padà, ṣàyẹ̀wò orísun kí o sì lo `bind --replace NOME=/caminho`. Láti yọ ìsopọ̀ lórí ẹ̀rọ nìkan kúrò, lo `unbind NOME`. Ìyípadà àpò tàbí àwọn ìsopọ̀ ń sọ àwọn àṣẹ ìṣiṣẹ́ àyíká yẹn di aláìlágbára.

Láti ṣe ìwádìí àwọn tí ó tún ṣẹlẹ̀ tí a ti fi pamọ́ sí àwọn ọ̀nà yàtọ̀, lo `vaultcenter -w equipe compare --confirm`. Ìjẹ́rìí náà ń fàṣẹ sí kíkà láìfi pamọ́ ti àwọn pàrámítà tí a so mọ́ tó tó 60 nínú àkáǹtì yẹn. Ìfiwéra náà ń ṣẹlẹ̀ nínú ìrántí ó sì ń dá àwọn ẹgbẹ́ ọ̀nà tó dọ́gba padà nìkan. A kì í pààrọ̀ ìtọ́kasí kankan láìfọwọ́yí.

## Kó wọlé àti kó jáde {#importar-e-exportar}

Ní gbòǹgbò iṣẹ́ àkànṣe, lo `scan` láti ṣe àkójọ àwọn orúkọ fáìlì lórí ẹ̀rọ àti `import` láìsí `--apply` láti ka àfihàn. Ṣàyẹ̀wò àwọn orúkọ, àwọn àmì dátà onímọ̀lára àti àwọn tí ó tún ṣẹlẹ̀. Ìpín orúkọ jẹ́ ìrànlọ́wọ́ fún àyẹ̀wò nìkan.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- Olùkà náà gba àwọn fáìlì UTF-8 déédé tó tó 1 MiB, pẹ̀lú títí dé àyípadà 512, ní àwọn ìgbékalẹ̀ `.env`, `.env.sufixo` àti `nome.env`. Kíkó wọlé nílò fáìlì kan nínú iṣẹ́ àkànṣe. Kò sí ṣíṣe shell tàbí ìfẹ̀ àwọn àyípadà.
- Tún `--map` ṣe láti yan ọ̀pọ̀ àyípadà. Pẹ̀lú `--apply`, CLI tún ka fáìlì náà, ó ń ṣàyẹ̀wò ìbáramu kíkà yẹn nígbà ìkọ̀wé, ó sì ń lo àwọn iye tí ó wà nínú ìṣiṣẹ́ yẹn. Àfihàn tẹ́lẹ̀ kì í ṣètò ẹ̀yà fáìlì náà.
- A lè tún lo iye tó dọ́gba ní ibi tí a ń lọ. Iye yàtọ̀ ń dènà kíkó wọlé. Ìkùnà nẹ́tíwọ́ọ̀kì láàrín ọ̀pọ̀ ìṣẹ̀dá lè fi apá kan àwọn pàrámítà sílẹ̀ nínú SSM. Ṣàyẹ̀wò `list` àti `audit` kí o tó tún un ṣe. Fáìlì àtilẹ̀wá wà láìyípadà.
- Kó jáde nìkan tí ètò náà bá nílò dátà lórí disiki. `vaultcenter -w equipe -p editor export .env.local --confirm` ń ṣẹ̀dá fáìlì ọ̀rọ̀ lásán tuntun nínú àpò iṣẹ́ àkànṣe, pẹ̀lú ipò `0600` lórí Unix. A kì í rọ́pò àwọn fáìlì tó wà. Ṣàyẹ̀wò àwọn àṣẹ àpò àti àwọn òfin ìyọkúrò Git.

## Fàṣẹ sí i kí o sì ṣe é {#autorizar-e-executar}

Ṣàyẹ̀wò fáìlì ìṣiṣẹ́, àpò, àwọn àkọsílẹ̀ àti àwọn ìgbẹ́kẹ̀lé. Lo ọ̀nà pípé nígbà tí ó bá ṣeé ṣe. Fífọwọ́ sí olùṣàkóso àpò tún ń fúnni ní ìwọlé sí kóòdù tí ó bá bẹ̀rẹ̀. Àwọn àríyànjiyàn jẹ́ apá àkọsílẹ̀ lórí ẹ̀rọ, wọn kò sì gbọ́dọ̀ ní àṣírí láé.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

Ìfọwọ́sí ń béèrè ọ̀rọ̀ aṣínà àti ìjẹ́rìí nínú tẹ́mínà. Ó wà fún ìṣẹ́jú 60 ní àtìlẹ̀yìn, láti ìṣẹ́jú 1 sí 1440. Ìpè náà gbọ́dọ̀ tún àṣẹ àti àwọn àríyànjiyàn gangan ṣe lẹ́yìn `--`. Ọkàn ètò náà ń ṣàyẹ̀wò àtúnyẹ̀wò, àpò, àwọn ìsopọ̀ àti SHA-256 fáìlì ìṣiṣẹ́. Àwọn àkọsílẹ̀ tí atúmọ̀ ń kó wọlé àti àwọn ìgbẹ́kẹ̀lé ṣì wà ní ojúṣe rẹ.

Nígbà tí àwọn ìṣàn mẹ́ta bá so mọ́ tẹ́mínà alábáṣepọ̀, ètò náà ń gba tẹ́mínà yẹn. Tí ìṣàn kan bá darí sí ibòmíràn, ipò ìdínkù ti [àwọn aṣojú](agents.md) ń ṣiṣẹ́, láìsí ìtẹ̀wọlé tàbí ìjáde àti pẹ̀lú ààlà ìṣẹ́jú márùn-ún. Àṣẹ `run` ń dá koodu ìjáde ètò náà padà nígbà tí ó bá wà láàrín 0 àti 255.

## Pààrọ̀ kọ́kọ́rọ́ kí o sì wá àwọn tí ó ń lò ó {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

Lo àwọn nọ́ńbà gidi láti inú ìtàn. Ìmúpadàbọ̀sípò ń ṣẹ̀dá ẹ̀yà mìíràn nínú SSM. Iṣẹ́ náà kì í pèsè pàṣípààrọ̀ onípò kan ṣoṣo láàrín ìṣàyẹ̀wò àti ìkọ̀wé. Tí ìyàtọ̀ tàbí ìkùnà bá wà, ṣàyẹ̀wò ìtàn kí o tó tún un ṣe. Ṣíṣe ìmúdójúìwọ̀n pàrámítà kì í ṣẹ̀dá tàbí fagilé ẹ̀rí ìwọlé ní olùpèsè ìta.

Ìwádìí àìsàn ń fi àwọn pàrámítà tó wà wé ìṣiṣẹ́ tó kẹ́yìn tí VaultCenter forúkọ sílẹ̀. Kọ́kọ́rọ́ tuntun ń dé ètò náà ní ìbẹ̀rẹ̀ tó kàn nìkan. `doctor` ń jáde pẹ̀lú 0 nígbà tí ohun gbogbo bá wà ní ìmúdójúìwọ̀n, 2 tí àwọn orúkọ tí kò sí tàbí àwọn ẹ̀yà àtijọ́ bá wà, àti 1 tí ìwádìí bá kùnà.

## Gbé àwọn ìtọ́kasí nìkan {#transportar-apenas-referencias}

Láti ṣẹ̀dá `vault.toml` tuntun nínú àpò lọ́wọ́lọ́wọ́, ṣe `vaultcenter -w equipe -p editor manifest write`. Àkọsílẹ̀ náà ní àwọn àyíká tí a forúkọ sílẹ̀ ti iṣẹ́ àkànṣe náà. Fún iṣẹ́ àkànṣe pẹ̀lú àyíká kan ṣoṣo, fáìlì náà lè rí báyìí.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

Ṣàyẹ̀wò ìmọ̀lára àwọn orúkọ àti ọ̀nà kí o tó pín fáìlì náà. Kò ní àwọn iye, àwọn ọ̀nà ìṣiṣẹ́ lórí ẹ̀rọ tàbí àwọn àṣẹ nínú. Lórí ẹ̀rọ mìíràn, forúkọ àyè náà sílẹ̀, wọ àpò iṣẹ́ àkànṣe náà kí o sì ṣe ìṣàyẹ̀wò.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

Ìlà kejì ń rọ́pò àwọn ìsopọ̀ lórí ẹ̀rọ **ti àyíká yẹn** pẹ̀lú àwọn tí ó wà nínú fáìlì ní àkókò yẹn. Kò sí àṣẹ tí ó ń ka àkọsílẹ̀ náà láìfọwọ́yí. Tún iṣẹ́ náà yẹ̀ wò kí o tó fàṣẹ sí ṣíṣe é.

## Ìtọ́kasí àwọn àṣẹ {#referencia-de-comandos}

Àwọn àṣàyàn tí ó wúlò fún gbogbo àṣẹ:

| Àṣàyàn | Ipa |
| --- | --- |
| `-w`, `--workspace` | Ó yan àpótí ààbò. Láìsí rẹ̀, àpótí ààbò lórí ẹ̀rọ ni a ń lò. Fún AWS àti ìfihàn, yíyàn náà jẹ́ ti kedere nígbà gbogbo. |
| `-p`, `--project` | Iṣẹ́ àkànṣe tí a forúkọ sílẹ̀ nínú VaultCenter. |
| `-e`, `--env` | Àyíká iṣẹ́ àkànṣe. Àtìlẹ̀yìn ni `dev`. |
| `--json` | Ìlà JSON kan fún èsì kọ̀ọ̀kan, fún àwọn àkọsílẹ̀ àṣẹ. |

| Àṣẹ | Ohun tí ó ń ṣe |
| --- | --- |
| `demo` | Ó ń mú ìfihàn tí a yà sọ́tọ̀ múra, láìsí wíwọ AWS. |
| `profiles` | Ó ń ṣe àtòjọ àwọn pròfáìlì AWS CLI lórí ẹ̀rọ. |
| `login --profile P --region R [--sso]` | Ó ń ṣí ìfìdí múlẹ̀ pròfáìlì nínú aṣàwákiri. |
| `identify --profile P --region R` | Ó ń ṣàyẹ̀wò àkáǹtì pròfáìlì nípasẹ̀ STS. |
| `workspaces` | Ó ń ṣe àtòjọ àwọn àpótí ààbò tí a forúkọ sílẹ̀. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | Ó so àpótí ààbò `-w` mọ́ àkáǹtì, agbègbè àti ìṣáájú kan, lẹ́yìn ìfìdí àkókò múlẹ̀. |
| `list` | Ó ń ṣe àtòjọ metadata àwọn kọ́kọ́rọ́ nìkan. |
| `compare --confirm` | Ó ń fi wé títí dé kọ́kọ́rọ́ 60 tí a so mọ́ nínú ìrántí, ó sì ń fi àwọn ọ̀nà tí ó tún ṣẹlẹ̀ hàn nìkan. |
| `save CAMINHO [--expected-version N] [--stdin]` | Ó ń ṣẹ̀dá kọ́kọ́rọ́ tàbí kọ ẹ̀yà tuntun. Ó ń ka iye láìfi àwọn àmì hàn. |
| `history CAMINHO` | Ó ń ṣe àtòjọ àwọn ẹ̀yà, láìsí àwọn iye. |
| `restore CAMINHO --version N --expected-version M --confirm` | Ó ń ṣẹ̀dà ẹ̀yà àtijọ́ gẹ́gẹ́ bí ẹ̀yà tuntun. |
| `projects` | Ó ń ṣe àtòjọ àwọn iṣẹ́ àkànṣe àti àwọn ìsopọ̀. |
| `init` | Ó ń forúkọ àpò lọ́wọ́lọ́wọ́ sílẹ̀ fún `-w`, `-p` àti `-e`. |
| `bind NOME=/caminho... [--replace]` | Ó ń fi àwọn ìsopọ̀ kún un. Àwọn ìyípadà ń fagilé àwọn àṣẹ àyíká. |
| `unbind NOME...` | Ó ń yọ ìsopọ̀ lórí ẹ̀rọ kúrò láìpa kọ́kọ́rọ́. |
| `manifest write` / `manifest apply [--confirm]` | Ó ń kọ tàbí lo `vault.toml` ti àpò lọ́wọ́lọ́wọ́. |
| `scan` | Ó ń ṣe àtòjọ àwọn fáìlì `.env` ti àpò lọ́wọ́lọ́wọ́, láìṣí wọn. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | Ó ń fi àfihàn kíkó wọlé hàn. Ó ń kọ pẹ̀lú `--map` àti `--apply` nìkan. |
| `doctor` | Ó ń tọ́ka sí àwọn orúkọ tí kò sí àti àwọn ẹ̀yà àtijọ́. Ó ń jáde pẹ̀lú 2 tí ohun tí ó kù bá wà. |
| `export ARQUIVO --confirm` | Ó ń kọ àwọn iye ní ọ̀rọ̀ lásán sínú fáìlì tuntun, pẹ̀lú àṣẹ tí a dín kù. |
| `backup ARQUIVO` | Ó ń ṣẹ̀dá ẹ̀dà tí a fi pamọ́ ti gbogbo ẹ̀yà àpótí ààbò lórí ẹ̀rọ. |
| `recover ARQUIVO` | Ó ń mú ẹ̀dà padà sínú àpótí ààbò lórí ẹ̀rọ òfìfo. |
| `approve [--ttl-minutes N] -- COMANDO...` | Ó ń fàṣẹ sí àṣẹ gangan kan, láti ìṣẹ́jú 1 sí 1440 (60 ní àtìlẹ̀yìn). |
| `revoke -- COMANDO...` | Ó ń fagilé ìfàṣẹsí àṣẹ gangan kan. |
| `run -- COMANDO...` | Ó ń ṣe iṣẹ́ tí a ti fàṣẹ sí. |
| `audit` | Ó ń fi àwọn ìṣẹ̀lẹ̀ lórí ẹ̀rọ hàn, láìsí àwọn iye. |
| `request NOME` | Ó ń forúkọ ìbéèrè sílẹ̀ nínú ìgbòkègbodò lórí ẹ̀rọ, láìfúnni ní ìwọlé. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | Ó ń bẹ̀rẹ̀ olùpèsè MCP nípasẹ̀ stdio. Wo [Àwọn aṣojú àti MCP](agents.md). |

Àṣẹ kọ̀ọ̀kan gba `--help` pẹ̀lú àpèjúwe kíkún àwọn àṣàyàn.
