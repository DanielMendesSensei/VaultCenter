---
title: Àwọn ètò lórí ẹ̀rọ
---

# Àwọn ètò lórí ẹ̀rọ lórí Linux

Fáìlì ìṣiṣẹ́ àṣàyàn `vaultcenter-app` ń bẹ̀rẹ̀ àwọn ètò tí a so mọ́ àwọn iṣẹ́ àkànṣe ìdàgbàsókè ti àpótí ààbò lórí ẹ̀rọ. Olóhun àpótí ààbò ni ó ń ṣe àyẹ̀wò nínú tẹ́mínà. Àṣẹ yìí jẹ́ òmìnira kúrò lọ́wọ́ àwọn ìfọwọ́sí àṣẹ MCP, kò sì fi irinṣẹ́ kún olùpèsè MCP.

## Kí o tó lò ó {#antes-de-usar}

Lo ó nínú àkókò iṣẹ́ ti ara ẹni nìkan àti pẹ̀lú àtòpọ̀ tí o ti ṣàyẹ̀wò kóòdù rẹ̀. Àtòpọ̀ kọ̀ọ̀kan jẹ́ ètò Python lórí ẹ̀rọ. Ó ń gba àwọn iye àyípadà nínú àyíká. Kóòdù ohun èlò àti àwọn ìlànà ọmọ lè ní ìwọlé sí àwọn ẹ̀rí ìwọlé. Yan àwọn orúkọ tí a nílò nìkan kí o sì yọ àwọn àyípadà kúrò nínú àyíká àwọn ìlànà abẹ́ tí kò lò wọ́n. Ìlànà èyíkéyìí ti olùlò kan náà tí ó lè ṣe olùbẹ̀rẹ̀ lè béèrè pròfáìlì tí a fàṣẹ sí. Dáàbò bo àkáǹtì ẹ̀rọ yẹn pẹ̀lú.

Olùbẹ̀rẹ̀ náà ń ṣàyẹ̀wò ọ̀nà, ìdánimọ̀ àpò, àwọn ìsopọ̀, atúmọ̀, àtòpọ̀ àti àwọn fáìlì tí a ṣe àtòjọ nínú pròfáìlì. Ìṣàyẹ̀wò náà kì í bo gbogbo àwọn ìgbẹ́kẹ̀lé láìfọwọ́yí, kì í sì í dènà àwọn pàṣípààrọ̀ fáìlì lẹ́ẹ̀kan náà láti ọwọ́ ìlànà mìíràn ti àkáǹtì kan náà. Lo àwọn àpò ìkọ̀kọ̀ kí o sì yẹra fún àwọn iṣẹ́ àkànṣe tí ń ṣe kóòdù ẹlòmíràn láìṣàyẹ̀wò. A gbọ́dọ̀ ṣe ìyàsọ́tọ̀ nẹ́tíwọ́ọ̀kì nínú olùṣàyẹ̀wò iṣẹ́ àkànṣe kọ̀ọ̀kan. Àṣàyàn `check` ń tì ìtẹ̀wọlé àtìlẹ̀yìn ó sì ń sọ àwọn ìjáde nù.

## Múra pròfáìlì sílẹ̀ {#preparar-um-perfil}

Kọ́ pẹ̀lú `cargo build --release --locked -p vaultcenter --bin vaultcenter-app`. Fi fáìlì ìṣiṣẹ́ sórí ẹ̀rọ nínú àpò ara ẹni tí ó ní ààbò. Ṣẹ̀dá àpò ìkọ̀kọ̀ ní `~/.local/lib/vaultcenter/consumers/` fún àwọn àtòpọ̀ rẹ. Fáìlì kọ̀ọ̀kan gbọ́dọ̀ ní àṣẹ `0600` tàbí `0700`. Python ẹ̀rọ ń ṣe fáìlì náà pẹ̀lú `-I -B`. Kò sí atúmọ̀ àṣẹ láàrín olùbẹ̀rẹ̀ àti àtòpọ̀.

Fi ètò náà pamọ́ sínú JSON ìkọ̀kọ̀, lóde ibi ìpamọ́ kóòdù. Lo àwọn ọ̀nà pípé gidi. Àpẹẹrẹ náà ń gbà pé a ti forúkọ iṣẹ́ àkànṣe náà sílẹ̀ nínú àyíká `dev`.

```json
[
  {
    "id": "exemplo-check",
    "project": "exemplo",
    "dir": "/home/usuario/projeto",
    "source": ".env",
    "script": "/home/usuario/.local/lib/vaultcenter/consumers/conferir.py",
    "args": [],
    "files": ["/home/usuario/projeto/carregador.py"],
    "forward": false,
    "check": true,
    "names": ["EXAMPLE_TOKEN"]
  }
]
```

Pápá `names` tí kò sí tàbí tí ó ṣófo ń kó gbogbo àwọn ìsopọ̀. Pápá `source` ń tọ́ka fáìlì tí a lò nínú ìfiwéra àkọ́kọ́. Pẹ̀lú `forward` ní títàn, àtòpọ̀ gbọ́dọ̀ ṣàyẹ̀wò àwọn àríyànjiyàn kí ó tó lò wọ́n. Má ṣe gba ètò èyíkéyìí, àṣẹ shell, àpò plugin tàbí fáìlì ètò tí olùpè yàn láé. Má ṣe fi àwọn ẹ̀rí ìwọlé sínú àwọn àríyànjiyàn.

## Ṣàyẹ̀wò kí o sì fàṣẹ sí i {#conferir-e-autorizar}

Nínú ìfọwọ́sí lórí ẹ̀rọ, tẹ `ATIVAR` kí o sì lo ọ̀rọ̀ aṣínà VaultCenter. A fi ohun tí o tẹ pamọ́. O lè gbìyànjú títí dé ìgbà mẹ́ta fún àyẹ̀wò kọ̀ọ̀kan tàbí tẹ Enter pẹ̀lú pápá òfìfo láti fagilé.

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

Àṣàyàn `--compare` ń ṣàyẹ̀wò àwọn iye tí a so mọ́ nínú àpótí ààbò àti nínú fáìlì àtilẹ̀wá kí ó tó forúkọ àwọn àṣẹ sílẹ̀. Ìyàtọ̀ kan ń fagilé ẹgbẹ́ náà. Ìdánwò tó wúlò gbọ́dọ̀ ṣí olùgbé ohun èlò náà pẹ̀lú ẹ̀dà ìkọ̀kọ̀ ti ètò láìsí àwọn ìlà tí a ṣí lọ. Ṣàyẹ̀wò èsì náà kí o tó yọ àwọn ìlà wọ̀nyẹn kúrò nínú èyí àtilẹ̀wá. Pa ẹ̀dà tí a fi pamọ́ mọ́ kí o sì tún ìdánwò náà ṣe lẹ́yìn pípààrọ̀.

Láti fi àwọn pròfáìlì lílò déédé kún un, ṣàyẹ̀wò ètò kan náà kí o sì fọwọ́ sí i láìsí `--checks-only`. Àkókò àtìlẹ̀yìn jẹ́ wákàtí 24. Àṣàyàn ṣíṣe kedere `--until-revoked` ń pa àwọn pròfáìlì mọ́ ní fífàṣẹ sí títí a ó fi fagilé tàbí tí àwọn ìsopọ̀ yóò fi yí padà. Lẹ́yìn mímọ́ àwọn fáìlì, fi `--compare` sílẹ̀ nígbà tí o bá ń tún ṣe. Ìyípadà nínú fáìlì tí a dì mú ń dènà ìṣiṣẹ́ títí di àyẹ̀wò tuntun.

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

Fífagilé kan àwọn ìṣiṣẹ́ tuntun. Àwọn ìlànà tó wà lè máa tẹ̀síwájú pẹ̀lú àwọn ẹ̀rí ìwọlé tẹ́lẹ̀ títí di ìbẹ̀rẹ̀ tuntun. Àwọn pròfáìlì kì í rin pẹ̀lú ẹ̀dà àpótí ààbò tí a lè gbé kiri. Pa ètò àti àwọn àtòpọ̀ mọ́ lọ́tọ̀ọ̀tọ̀ kí o sì ṣàyẹ̀wò àwọn àṣẹ nígbà tí o bá ń gba ìfisórí ẹ̀rọ padà.

## Fi àwọn ìdánimọ̀ kún un lẹ́yìn ìṣí lọ {#acrescentar-identificadores-depois-da-migracao}

Nígbà tí ìdánimọ̀ gbogbo ènìyàn bá ní ọ̀rọ̀ kan náà pẹ̀lú ẹ̀rí ìwọlé ìdánwò, pa àwọn ìtọ́kasí yàtọ̀ mọ́. Báyìí, yíyí ẹ̀rí ìwọlé padà kò ní yí ìdánimọ̀ padà. Múra ètò kan pẹ̀lú gbogbo àwọn pròfáìlì iṣẹ́ àkànṣe kan ṣoṣo, àpò kan náà àti fáìlì orísun kan náà. Lo `review` ṣáájú `approve` pẹ̀lú àṣàyàn `--add-id=EXAMPLE_CLIENT_ID`. A lè tún àṣàyàn náà ṣe fún àwọn orúkọ tí ó parí pẹ̀lú `_CLIENT_ID` tàbí `_ACCESS_KEY_ID`. Àyípadà kọ̀ọ̀kan ń gba ìtọ́kasí tirẹ̀ ní `/local/<projeto>/dev/`.

Àyẹ̀wò náà ń fi àwọn orúkọ àti àwọn ibi tí a ń lọ hàn. Fáìlì náà gbọ́dọ̀ wà bákan náà títí di ìjẹ́rìí. Àtúnyẹ̀wò tuntun iṣẹ́ àkànṣe ń sọ àwọn àṣẹ tẹ́lẹ̀ di aláìlágbára, ó sì ń forúkọ àwọn pròfáìlì tí a fọwọ́ sí nìkan sílẹ̀. Iṣẹ́ náà kì í yọ àwọn ìlà kúrò nínú fáìlì orísun. Tún àwọn ìdánwò ṣe pẹ̀lú ètò mímọ́ kí o tó ṣàtúnṣe fáìlì náà. Ṣe ìmúdójúìwọ̀n àwọn àkọsílẹ̀ àti àwọn ẹ̀dà lẹ́yìn ìyípadà náà.
