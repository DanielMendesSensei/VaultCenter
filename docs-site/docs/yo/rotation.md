---
title: Pípààrọ̀ kọ́kọ́rọ́ àti ìfitónilétí
---

# Pípààrọ̀ kọ́kọ́rọ́ àti ìfitónilétí nínú àpótí ààbò lórí ẹ̀rọ

Ìmúdójúìwọ̀n náà ń pa àwọn kọ́kọ́rọ́ tó wà mọ́. **Kò sí pípààrọ̀ àdáṣe kankan tí a ti mú ṣiṣẹ́.** VaultCenter ń fi ọjọ́ orí àwọn kọ́kọ́rọ́ lórí ẹ̀rọ hàn, ó sì jẹ́ kí o yan ìlànà fún ìtọ́kasí kọ̀ọ̀kan. Ìsopọ̀ sí Parameter Store, fúnra rẹ̀, kò fúnni ní àṣẹ láti gbé jáde tàbí fagilé àwọn ẹ̀rí ìwọlé.

## Tọ́pa àwọn ọjọ́ ìparí {#acompanhar-vencimentos}

1. Ṣí **Àpótí ààbò lórí ẹ̀rọ → Àwọn kọ́kọ́rọ́ → Pàṣípààrọ̀ kọ́kọ́rọ́ àti ìfitónilétí** lórí kọ́kọ́rọ́ tí o fẹ́. Ṣàyẹ̀wò ọ̀nà, ẹ̀yà àti àwọn ohun èlò tí a so mọ́ ọn.
2. Tan ètò àkókò kí o sì lo ìránnilétí fún àwọn ẹ̀rí ìwọlé tí àwọn iṣẹ́ ìta gbé jáde. Ṣàlàyé àlàfo láti ọjọ́ 1 sí 365 àti ìkìlọ̀ ṣáájú tí ó kéré ju àlàfo náà. O tún lè fi ọjọ́ ìparí ẹ̀yà tí ó wà báyìí ní olùpèsè sílẹ̀.
3. Ṣàyẹ̀wò àtúnyẹ̀wò náà, tẹ ọ̀rọ̀ aṣínà ẹ̀rọ kí o sì fọwọ́ sí ìjẹ́rìí àbínibí. Ìtàn ìlànà náà ń fi àwọn ìṣẹ̀lẹ̀ 50 tuntun jù hàn pẹ̀lú déètì, èsì àti àwọn ẹ̀yà. Ìtàn àwọn iye wà lọ́tọ̀.

Ìkìlọ̀ tó kàn ń gbé àkókò tí ó kọ́kọ́ dé láàrín ọjọ́ orí ẹ̀yà lórí ẹ̀rọ àti déètì tí a fi sílẹ̀ yẹ̀ wò. Ìṣirò ọjọ́ orí bẹ̀rẹ̀ láti ìkọ̀wé lórí ẹ̀rọ, tí ó lè ti ṣẹlẹ̀ lẹ́yìn gbígbé e jáde. Ọjọ́ ìparí tí a fi sílẹ̀ wà títí di òpin ọjọ́ ní agbègbè àkókò rẹ, ó sì ń dẹ́kun láti wúlò nígbà tí ẹ̀yà bá yí padà. Má dúró de ọjọ́ ìkẹyìn láti pààrọ̀ ẹ̀rí ìwọlé tí ó lè parí ní kùtùkùtù. Ojú ìwé náà tún ń fi àmì sí àwọn ìtọ́kasí láìsí ìlànà láti ọjọ́ 83, pẹ̀lú àtúnyẹ̀wò ní ọjọ́ 90. Ìkìlọ̀ ọjọ́ orí ni, láìsí píparẹ́ tàbí yíyí àwọn iye padà.

## Ṣẹ̀dá àṣírí fún lílò inú {#gerar-um-segredo-de-uso-interno}

Lo **Ṣẹ̀dá àṣírí inú tuntun** nìkan tí gbogbo ẹ̀gbẹ́ ìsopọ̀ bá ń ka ìtọ́kasí kan náà tí o sì lè tún wọn bẹ̀rẹ̀ ní ìṣọ̀kan. Apá ìkẹyìn ọ̀nà náà gbọ́dọ̀ jẹ́ `internal_service_token`, `internal_token`, `internal_shared_secret`, `local_service_token` tàbí `landing_bff_service_token`. Orúkọ náà jẹ́ àlẹ̀mọ́ àkọ́kọ́ nìkan. Ṣàyẹ̀wò ète àti ìgbékalẹ̀ tí ètò náà nílò.

Àṣàyàn náà ń ṣẹ̀dá báìtì 32 aláìlétò tí àmì hexadecimal 64 ń ṣojú fún. Àpótí ààbò ń jẹ́rìí ẹ̀yà tí ó wà báyìí, ó kọ ẹ̀yà olùdíje, ó sì kà á kí ó ṣàyẹ̀wò iye náà nínú ìgbésẹ̀ kan náà. Àṣìṣe ń fagilé ìkọ̀wé. Àyẹ̀wò náà ní àwọn iṣẹ́ àkànṣe, àwọn àyíká àti àwọn àyípadà tí a so mọ́. Àwọn ìyípadà nínú ẹ̀yà tàbí àwọn ìsopọ̀ nílò àyẹ̀wò tuntun. Láti ṣáájú pípààrọ̀, lo **Pààrọ̀ kọ́kọ́rọ́ báyìí** lórí ìlànà ìṣẹ̀dá tí a ti fọwọ́ sí.

**Tún àwọn tí ó ń lò ó bẹ̀rẹ̀.** Àwọn ìlànà tó wà ń pa àyíká àtijọ́ mọ́. Ìṣàyẹ̀wò lórí ẹ̀rọ ń dáàbò bo ìkọ̀wé, ṣùgbọ́n kì í dán àwọn iṣẹ́ ìta wò. Yẹra fún ṣíṣe ìsopọ̀ tí kò gba ìyípadà láàrín àwọn ẹ̀yà láìfọwọ́yí. Fún JWT, fífi dátà pamọ́, webhooks, àwọn ibi ìpamọ́ dátà àti àwọn ọ̀rọ̀ aṣínà ẹlòmíràn, lo àwọn ìránnilétí àti ìlànà olùgbéjáde.

## OpenAI pẹ̀lú àkáǹtì iṣẹ́ {#openai-com-conta-de-servico}

Ìsopọ̀ yìí jẹ́ àṣàyàn, ó sì nílò àkáǹtì iṣẹ́ àdáni nínú iṣẹ́ àkànṣe OpenAI kan. Fẹ́ràn [ìṣọ̀kan ìdánimọ̀](https://developers.openai.com/api/docs/guides/workload-identity-federation) nígbà tí àyíká rẹ bá lè ṣe láìsí ẹ̀rí ìwọlé olùṣàkóso títí láé. VaultCenter 0.7.0 ń lo [Admin API](https://developers.openai.com/api/docs/guides/api-keys) láti ṣẹ̀dá ìtọ́kasí tuntun. Kì í gba àwọn kọ́kọ́rọ́ ara ẹni tàbí àwọn tí ó ti wà. Ṣàyẹ̀wò àwọn àṣẹ ẹgbẹ́ àti àwọn ààlà ìgbà tí ó wúlò kí o tó mú un ṣiṣẹ́.

Àpẹẹrẹ náà ń lo àwọn ìdánimọ̀ àgbéléwò ó sì fúnni ní kíkà àwọn àwòṣe nìkan. Fún ohun èlò gidi, ṣàyẹ̀wò àwọn ààlà tí a nílò kí o sì tún `--scope` ṣe fún àṣẹ afikún kọ̀ọ̀kan. Ipa àkáǹtì àti kọ́kọ́rọ́ gbọ́dọ̀ gba `api.model.read`. Má ṣe fi ẹ̀rí ìwọlé olùṣàkóso sínú àwọn àríyànjiyàn, àwọn fáìlì iṣẹ́ àkànṣe tàbí ìfọ̀rọ̀wérọ̀ láé.

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. Ṣàyẹ̀wò ètò náà nínú tẹ́mínà lórí ẹ̀rọ. Ìfọwọ́sí pẹ̀lú `ATIVAR` àti ọ̀rọ̀ aṣínà àpótí ààbò ń fàṣẹ sí ìgbé jáde àkọ́kọ́ lẹ́sẹ̀kẹsẹ̀ àti àwọn pípààrọ̀ tó kàn. Fi kọ́kọ́rọ́ olùṣàkóso sínú pápá tí a fi pamọ́ nìkan. Ó wà ní ìpamọ́ lórí ìfisórí ẹ̀rọ yìí, lóde àwọn ìsopọ̀, MCP àti afẹyinti tí a lè gbé kiri.
2. Oníbàárà náà nílò ìjẹ́rìí ìgbà tí ó wúlò, ó ń ṣàyẹ̀wò iṣẹ́ àkànṣe, olùdani àti ipò, ó sì ń dán ìfìdí múlẹ̀ wò nípa kíkọ àwọn àwòṣe. Ìbéèrè yìí kì í ṣe ìṣirò àbájáde. Olùpèsè lè fi àwọn ààlà sílẹ̀ nínú èsì. Ṣàyẹ̀wò àwọn àṣẹ nínú pánẹ́ẹ̀lì pẹ̀lú kí o tó yí ìlànà ìwọlé padà.
3. So `/local/managed/openai/exemplo` mọ́ nínú ohun èlò náà. Dán àṣẹ tí a fàṣẹ sí wò nínú iṣẹ́ àkànṣe àti àyíká kọ̀ọ̀kan tí ó ń lo ìsopọ̀ náà ní ti gidi. Nínú olùbẹ̀rẹ̀ lórí ẹ̀rọ, lo ìṣàyẹ̀wò tí ó gba gbogbo àwọn ìsopọ̀. Àyípo àkọ́kọ́ ń dúró de ìsopọ̀ kan ó kéré tán àti àwọn àkọsílẹ̀ àṣeyọrí pẹ̀lú ẹ̀yà tí ó wà báyìí.
4. Ní àkókò rẹ̀, VaultCenter ń gbé jáde, ń fìdí múlẹ̀ ó sì ń kọ ẹ̀yà mìíràn. Ti tẹ́lẹ̀ wà ní ìdúró. Tún àwọn ìlànà yòókù bẹ̀rẹ̀ kí o tó parí àwọn ìṣàyẹ̀wò. **Àṣẹ pẹ̀lú ìjáde òfo fún iṣẹ́ àkànṣe àti àyíká kọ̀ọ̀kan kò jẹ́rìí pé gbogbo àwọn ìlànà ti ṣí lọ.** Ìṣàyẹ̀wò tuntun ti ìfìdí múlẹ̀ àti àwọn ìsopọ̀ ṣáájú fífagilé kọ́kọ́rọ́ tẹ́lẹ̀ tí VaultCenter gbé jáde nìkan.
5. Ìparí ní olùpèsè ṣì wà ní agbára tí kọ̀ǹpútà bá wà ní pípa, nẹ́tíwọ́ọ̀kì kùnà, ibi ìpamọ́ kọ́kọ́rọ́ wà ní títì tàbí ẹni tí ó ń lò ó wà ní ìdúró. Yan ìgbà tí ó gùn ju àlàfo lọ, pẹ̀lú àyè tó fún àwọn ìdánwò. Kò ní sí ìgbé jáde mìíràn níwọ̀n ìgbà tí pípààrọ̀ tẹ́lẹ̀ bá wà ní ìdúró.

### Dá dúró tàbí yanjú ìkùnà {#interromper-ou-reconciliar-uma-falha}

Tí olùpèsè kò bá jẹ́rìí ìgbé jáde tàbí píparẹ́, ìṣiṣẹ́ àdáṣe ń dá àwọn ìgbìyànjú tuntun ti iṣẹ́ yẹn dúró. Ṣàyẹ̀wò àkáǹtì iṣẹ́ àti orúkọ `VaultCenter-<alias>-v<N>` nínú pánẹ́ẹ̀lì. Èsì tí kò pé lè túmọ̀ sí pé a ti ṣẹ̀dá kọ́kọ́rọ́ kan. Dámọ̀ ẹ̀yà tí ó wà ní lílò kí o tó yọ àwọn ẹ̀rí ìwọlé kúrò. Má ṣe tún ìgbé jáde ṣe láìmọ̀ láé.

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

Ìdáwọ́dúró nílò ìjẹ́rìí àti ọ̀rọ̀ aṣínà. Ó ń yọ àṣẹ olùṣàkóso lórí ẹ̀rọ kúrò ó sì ń pa àwọn kọ́kọ́rọ́ tí a ti gbé jáde mọ́. Láti tún bẹ̀rẹ̀ lẹ́yìn ìdáwọ́dúró, ṣàyẹ̀wò olùpèsè, lo alias mìíràn kí o sì ṣí àwọn ìsopọ̀ lọ. Lẹ́yìn gbígba afẹyinti padà sórí ìfisórí ẹ̀rọ mìíràn, ìtàn tí a fi pamọ́ ṣì wà láìkó àwọn ìlànà tàbí àṣẹ ẹ̀rọ tẹ́lẹ̀ wọlé.

## Ìgbà tí olùṣètò ń ṣiṣẹ́ {#quando-o-agendador-roda}

Pẹ̀lú ẹ̀rọ orí tábìlì ní ṣíṣí, olùṣètò ń béèrè àwọn ìlànà ní ìbẹ̀rẹ̀ lẹ́yìn náà ní ìṣẹ́jú 15 kọ̀ọ̀kan. Fèrèsé lè wà ní títì. Ibi ìpamọ́ kọ́kọ́rọ́ ti àkókò iṣẹ́ gbọ́dọ̀ wà. Títì ohun èlò náà ń dá olùṣètò yìí dúró. Lórí Linux, ìṣàkóso àkókò àṣàyàn ti olùlò ń ṣàyẹ̀wò ní wákàtí kọ̀ọ̀kan, kódà pẹ̀lú ẹ̀rọ orí tábìlì ní títì. Ìmúdójúìwọ̀n kò fi tàbí tan àkókò kankan.

Àṣẹ `vaultcenter-rotate tick --notify` ń ṣe àwọn iṣẹ́ tí a ti fàṣẹ sí tí ó ti dé. **Ó lè ṣe àwọn pípààrọ̀ gidi.** Èsì rẹ̀ ní àwọn iye nìkan. Àwọn ìfitónilétí àṣàyàn ń lo `/usr/bin/notify-send`. Ọ̀nà ìṣiṣẹ́ méjèèjì ń lo ìdè kan náà láti yẹra fún àwọn àyípo lẹ́ẹ̀kan náà.

Láti fi àkókò àṣàyàn sórí ẹ̀rọ pẹ̀lú àwọn fáìlì àpò RPM tàbí DEB, ṣàyẹ̀wò àkóónú àwọn ẹyọ kí o tó mú wọn ṣiṣẹ́. Nínú àpò tí a lè gbé kiri, rọ́pò ìlà àkọ́kọ́ pẹ̀lú àpò tí a ti yọ jáde. Tí fáìlì ìṣiṣẹ́ kan pẹ̀lú orúkọ kan náà bá ti wà ní `~/.local/bin`, ṣàyẹ̀wò orísun rẹ̀ kí o tó rọ́pò rẹ̀.

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

Láti dá àkókò náà dúró, ṣe `systemctl --user disable --now vaultcenter-rotate.timer`. Pa ìlànà kọ́kọ́rọ́ kọ̀ọ̀kan náà pẹ̀lú láti dá ìṣiṣẹ́ nípasẹ̀ ẹ̀rọ orí tábìlì dúró. Àkókò tí a pín ń gbà pé àpò dátà àtìlẹ̀yìn lórí Linux ni.

Wo pẹ̀lú [àwọn àkókò AWS fún ìgbà díẹ̀](temporary-sessions.md), [àwọn agbára ní olùpèsè kọ̀ọ̀kan](providers.md) àti [àwọn ààlà ààbò](security.md).
