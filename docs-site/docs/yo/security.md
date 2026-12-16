---
title: Ààbò
---

# Ààbò VaultCenter

VaultCenter kò ní ìwé ẹ̀rí ààbò òmìnira. Dán ìgbàpadà wò pẹ̀lú dátà àgbéléwò kí o tó gbẹ́kẹ̀lé àpótí ààbò náà. Fún AWS àṣàyàn, lo ìdánimọ̀ ìdàgbàsókè pẹ̀lú àṣẹ tí ó kéré jù lọ kí o sì ya àwọn àkáǹtì, àwọn àyíká àti àwọn ẹgbẹ́ sọ́tọ̀.

## Àwọn ààlà ìgbẹ́kẹ̀lé {#limites-de-confianca}

- Lo olùlò ẹ̀rọ tìrẹ, títì ojú ìwé, fífi disiki pamọ́ àti àkókò AWS fún ìgbà díẹ̀. Yẹra fún àkáǹtì gbòǹgbò. Ohun èlò náà ń gbẹ́kẹ̀lé ẹ̀rọ ìṣiṣẹ́, àwọn fáìlì ìṣiṣẹ́ tí a fi sórí ẹ̀rọ, àwọn pròfáìlì AWS àti ìpéye àpò àwọn iṣẹ́ àkànṣe.
- Ojú ìwé àti tẹ́mínà ń lo olùṣàyẹ̀wò Argon2id kan náà pẹ̀lú salt aláìlétò àti ọ̀rọ̀ aṣínà tí kò dín ní àmì 12. Fèrèsé ń tì lẹ́yìn ìṣẹ́jú márùn-ún láìsí ìgbòkègbodò ó sì ń dín àwọn ìgbìyànjú tí kò tọ́ kù. CLI nílò ìfìdí múlẹ̀ alábáṣepọ̀ fún àwọn ìkọ̀wé, ìfọwọ́sí, ìfiwéra àti kíkó jáde. Metadata, àwọn ìbéèrè ìwọlé àti àwọn ìṣiṣẹ́ tí a ti fàṣẹ sí ṣì wà. Títì fèrèsé kì í fagilé àwọn àṣẹ wọ̀nyí.
- Nínú [àpótí ààbò lórí ẹ̀rọ](local-vault.md), ẹ̀rọ ìṣiṣẹ́ ń pa kọ́kọ́rọ́ fífi pamọ́ mọ́. Ohun èlò mìíràn pẹ̀lú àwọn àṣẹ olùlò kan náà lè ní ìwọlé sí ibi ìpamọ́ kọ́kọ́rọ́, àwọn fáìlì tàbí àkókò AWS. Fún àwọn aṣojú tí a kò gbẹ́kẹ̀lé, ya àwọn olùlò àti àwọn ẹ̀rí ìwọlé sọ́tọ̀ kí o sì dín ìwọlé sí ẹ̀rọ fáìlì kù. Ìlànà MCP àti àyíká ìlànà tí a dín kù kì í ṣe sandbox.
- Àkójọ náà ní metadata tí ó lè jẹ́ onímọ̀lára, pẹ̀lú àwọn àríyànjiyàn gangan ti àwọn iṣẹ́. Má ṣe fi àwọn àmì, ọ̀rọ̀ aṣínà tàbí àwọn iye àyíká sínú àwọn orúkọ, ọ̀nà tàbí àwọn àríyànjiyàn láé. Dáàbò bo àwọn ẹ̀dà ààbò àti àwọn àkọsílẹ̀ pẹ̀lú.
- Olùpèsè MCP lè ṣe iṣẹ́ àtìpọ̀ tí a ti fọwọ́ sí tẹ́lẹ̀ nìkan. Tí aṣojú bá ní ìwọlé òmìnira sí tẹ́mínà, pròfáìlì AWS tàbí àwọn fáìlì olùlò, àwọn ìwọlé wọ̀nyí ṣì wà lóde MCP.
- Lórí Linux, [olùbẹ̀rẹ̀ àṣàyàn fún àwọn ètò lórí ẹ̀rọ](local-apps.md) ní àwọn ìfọwọ́sí tirẹ̀, wákàtí 24 ní àtìlẹ̀yìn tàbí títí di fífagilé nípa yíyàn ṣíṣe kedere olóhun. Wọn kì í mú àwọn irinṣẹ́ MCP ṣiṣẹ́. Ìlànà ti àkáǹtì kan náà lè pe pròfáìlì tí a fọwọ́ sí. Àwọn àtòpọ̀ tí ó ń gba àwọn àríyànjiyàn gbọ́dọ̀ ṣàyẹ̀wò wọn kí wọ́n tó bẹ̀rẹ̀ ohun èlò náà. A ń ṣàyẹ̀wò àwọn fáìlì tí a dì mú nípa ọ̀nà àti hash kí a tó ṣe wọ́n, láìsí ìdánilójú àìyípadà láàrín ìṣàyẹ̀wò àti ṣíṣí nípasẹ̀ atúmọ̀.
- Àṣẹ kọ̀ọ̀kan ń dámọ̀ àpótí ààbò, àtúnyẹ̀wò iṣẹ́ àkànṣe, àyíká, àwọn ìsopọ̀, àpò, ètò náà, SHA-256 rẹ̀ àti àwọn àríyànjiyàn. Ọkàn ètò ń sọ àwọn ìjẹ́rìí tí a yí padà, tí a tún ṣe tàbí tí ó ju ìṣẹ́jú márùn-ún lọ nù. Àwọn àṣẹ ń wà láti ìṣẹ́jú 1 sí 1440, pẹ̀lú 60 gẹ́gẹ́ bí àtìlẹ̀yìn. Yíyí kọ́kọ́rọ́ padà ń pa ìsopọ̀ mọ́ ó sì jẹ́ kí iṣẹ́ náà ka ẹ̀yà tuntun ní ìṣiṣẹ́ tó kàn. Yíyí àpò tàbí àwọn ìsopọ̀ padà ń sọ ìfọwọ́sí di aláìlágbára.
- Ìṣàyẹ̀wò fáìlì ìṣiṣẹ́ kì í bo gbogbo ohun tí ó ń kó wọlé. Ṣàyẹ̀wò àwọn àkọsílẹ̀, kóòdù iṣẹ́ àkànṣe, àwọn ibi ìkówèé àti àwọn ìgbẹ́kẹ̀lé. Ètò náà àti àwọn ọmọ rẹ̀ lè gbé àwọn iye ránṣẹ́. Fífagilé iṣẹ́ kan ń dènà àwọn ìṣiṣẹ́ tuntun, láìyọ àwọn iye tí a ti fi ránṣẹ́ kúrò. Lórí Linux, a ń bẹ̀rẹ̀ àwọn fáìlì ìṣiṣẹ́ ELF nípasẹ̀ olùdámọ̀ tí a ṣàyẹ̀wò. Àwọn àkọsílẹ̀ ṣì gbẹ́kẹ̀lé ìpéye ọ̀nà.
- Ìfihàn wà ṣáájú ṣíṣí. Má ṣe lo àwọn orúkọ tàbí dátà ara ẹni mìíràn nínú rẹ̀.

## Pípààrọ̀ kọ́kọ́rọ́ àti àwọn àkókò fún ìgbà díẹ̀ {#rotacao-e-sessoes-temporarias}

[Pípààrọ̀ kọ́kọ́rọ́](rotation.md) ń tẹ̀síwájú pẹ̀lú fèrèsé ní títì nígbà tí àṣẹ àti ìwọlé sí ibi ìpamọ́ kọ́kọ́rọ́ bá wà. Àpótí ààbò ń jẹ́rìí ìlànà, ẹ̀yà àti, fún àwọn àṣírí inú, àpapọ̀ àwọn ìsopọ̀ tí a fọwọ́ sí. Orúkọ tí ó yẹ kò jẹ́rìí pé ohun èlò náà gba pípààrọ̀. Gbèrò láti tún gbogbo àwọn tí ó ń lò ó bẹ̀rẹ̀. A ṣírò ọjọ́ orí lórí ẹ̀rọ láti ìkọ̀wé tó kẹ́yìn nínú àpótí ààbò, èyí tí ó lè jẹ́ lẹ́yìn gbígbé jáde àtilẹ̀wá.

Ìsopọ̀ OpenAI àṣàyàn ń pa ẹ̀rí ìwọlé olùṣàkóso tí a fi pamọ́ mọ́ lóde àwọn ẹ̀yà iṣẹ́ àkànṣe àti afẹyinti tí a lè gbé kiri. Ó lè fúnni ní ìwọlé gbígbòòrò sí ẹgbẹ́. Lo àṣẹ tí ó kéré jù lọ tí ó wà kí o sì fẹ́ràn àwọn ìdánimọ̀ fún ìgbà díẹ̀ nígbà tí ó bá ṣeé ṣe. Àwọn ẹ̀yà tí a gbé jáde fún ohun èlò náà wà nínú afẹyinti. Àwọn àkọsílẹ̀ àṣeyọrí wà lórí ẹ̀rọ wọ́n sì ń fi ìjáde àṣẹ kan fún iṣẹ́ àkànṣe àti àyíká hàn. Wọn kò jẹ́rìí lílò tó tọ́ ti àṣẹ kọ̀ọ̀kan tàbí ṣíṣí àwọn ìlànà òmìnira lọ. Àwọn ìkùnà pẹ̀lú èsì jíjìnnà tí kò dájú nílò ìṣètò ní olùpèsè.

[Àkókò AWS fún ìgbà díẹ̀](temporary-sessions.md) ń jogún àwọn àṣẹ ìdánimọ̀ nínú IAM. Ìṣáájú Parameter Store kì í dín àkókò tí a fún ètò náà. Ìlànà náà àti àwọn ọmọ rẹ̀ lè ṣẹ̀dà àwọn ẹ̀rí ìwọlé títí di ìparí. Lo ipa pàtó fún iṣẹ́ náà kí o sì ṣàyẹ̀wò fáìlì ìṣiṣẹ́, kóòdù tí a kó wọlé àti àwọn àríyànjiyàn.

## Afẹyinti àdáṣe àṣàyàn {#backup-automatico-opcional}

Nígbà tí o bá mú [ìtẹ̀léra afẹyinti sí S3](s3-backup.md) ṣiṣẹ́, o ń fàṣẹ sí ìlànà lórí ẹ̀rọ láti ka kí ó sì fi àkóónú gbogbo àpótí ààbò pamọ́, pẹ̀lú àwọn ẹ̀yà tẹ́lẹ̀, níwọ̀n ìgbà tí ibi ìpamọ́ kọ́kọ́rọ́ bá wà. Àṣẹ náà jẹ́ òmìnira kúrò lọ́wọ́ MCP ó sì wà ní agbára títí a ó fi fagilé e. Ètò kan pẹ̀lú ìwọlé sí ibi ìpamọ́ kọ́kọ́rọ́ àti àwọn fáìlì olùlò lè gba kọ́kọ́rọ́ tí a yọ jáde ti ìtẹ̀léra náà.

Ìfiránṣẹ́ ń lo ẹ̀rí ìwọlé IAM àdáni, tí a pamọ́ sínú Secret Service. Fúnni ní ìkọ̀wé sí ohun ibi tí a ń lọ nìkan kí o sì pa bọ́kẹ́ẹ̀tì náà ní aládàáni àti pẹ̀lú àwọn ẹ̀yà. Ìfiránṣẹ́ kọ̀ọ̀kan ń ṣàyẹ̀wò àkáǹtì àti olùdarí nínú STS, olóhun bọ́kẹ́ẹ̀tì, checksum fáìlì àti ẹ̀yà tí S3 dá padà. Ẹnikẹ́ni tí ó bá ní ẹ̀rí ìwọlé ìfiránṣẹ́ lè kọ àwọn ẹ̀yà tuntun kí ó sì fa ìnáwó. Ṣàyẹ̀wò àwọn afẹyinti lọ́pọ̀ ìgbà kí o sì pa ẹ̀rí ìwọlé náà nínú IAM nígbà tí o bá ń fi ìfisórí ẹ̀rọ sílẹ̀.

## Àwọn ìbéèrè AI {#pedidos-da-ia}

[MCP](agents.md) ń gba àwọn ìbéèrè fún ṣíṣẹ̀dá, ìforúkọsílẹ̀, kíkó wọlé àti ìsopọ̀ fún iṣẹ́ àkànṣe àti àyíká tí a ṣètò. Kò sí irinṣẹ́ tí ó gba iye àṣírí tàbí fáìlì gẹ́gẹ́ bí ìtẹ̀wọlé. Oníbàárà lè dábàá ìtọ́kasí nínú àpótí ààbò. Kà àwọn ìbéèrè sí àbá láti orísun tí a kò fìdí múlẹ̀. Ṣàyẹ̀wò ibi tí a ń lọ kọ̀ọ̀kan nínú fèrèsé àbínibí, kódà bí o bá mọ orúkọ àyípadà náà.

- Àtòsẹ̀sẹ̀ ń pa metadata mọ́ nínú SQLite, pẹ̀lú ìdánimọ̀, àpò, àtúnyẹ̀wò, àkókò, iṣẹ́ àti ìtọ́kasí tí a dábàá. Ìwádìí nípasẹ̀ MCP nílò ìdánimọ̀ àti àpótí ààbò, iṣẹ́ àkànṣe àti àyíká kan náà. Ìwé ẹ̀rí ìfọwọ́sí ní àwọn ìsopọ̀ tí a yàn nìkan. Àwọn ohun tí a kọ ń dẹ́kun wíwà lẹ́yìn wákàtí 24, a sì ń fọ̀ wọ́n mọ́ ní ìwọlé tó kàn sí àtòsẹ̀sẹ̀. Ìgbòkègbodò ní ìpamọ́ lọ́tọ̀.
- Àfihàn ìkó wọlé àdáwà àti ìfọwọ́sí nílò ṣíṣí, ọ̀rọ̀ aṣínà àti ìjẹ́rìí àbínibí. Ọkàn ètò ń ṣàyẹ̀wò ìdánimọ̀ àpò àti àtúnyẹ̀wò kí ó tó kọ̀wé. Kíkọ̀ tàbí fífagilé ìjẹ́rìí kì í ṣẹ̀dá àwọn kọ́kọ́rọ́. Nígbà tí a bá fagilé, ìbéèrè náà wà ní ìdúró títí di kíkọ̀, ìfọwọ́sí tàbí ìparí.
- Kíkó wọlé nílò fáìlì nínú iṣẹ́ àkànṣe. Ohun èlò náà ń ṣàyẹ̀wò nínú ìrántí bóyá fáìlì ti yí padà láti àfihàn. Nígbà tí o bá fàṣẹ sí àfihàn àdáwà lórí ẹ̀rọ, o gba ìfiwéra pẹ̀lú kọ́kọ́rọ́ 60 láàyè. Àfihàn nínú AWS ń fi àwọn iye fáìlì wé ara wọn nìkan. Nínú kíkó wọlé, ohun èlò náà ń ṣàyẹ̀wò àwọn ìforígbárí nínú àwọn ọ̀nà tí a yàn ó sì ń jẹ́rìí àwọn iye tuntun lẹ́yìn ìkọ̀wé.
- Nínú ẹgbẹ́, fèrèsé tí a ti ṣí lè ka àwọn fáìlì iṣẹ́ àkànṣe tí ó wà nínú àyẹ̀wò láti fi àwọn orúkọ àti àwọn ibi tí a ń lọ hàn. Ọkàn ètò ń ṣírò àwọn àbá lórí ẹ̀rọ, láìfi àwọn iye wé àpótí ààbò. Ìjẹ́rìí nílò ọ̀rọ̀ aṣínà àti àpótí ìbánisọ̀rọ̀ ẹ̀rọ fún gbogbo àṣàyàn. Ó gba títí dé iṣẹ́ àkànṣe 20 lórí ẹ̀rọ tí ó yàtọ̀ nínú àyíká `dev`. Ṣàyẹ̀wò gbogbo àwọn ìlà, pẹ̀lú ti àwọn ìbéèrè mìíràn tí ó wà ní ìdúró. Ìpín orúkọ lè ṣe àṣìṣe kò sì rọ́pò àyẹ̀wò ènìyàn.
- Àwọn ìdánimọ̀ àwọn àfihàn ẹgbẹ́ jẹ́ ti ìgbà díẹ̀ àti lílò ẹ̀ẹ̀kan. Àṣàyàn náà lè ní àwọn ibi tí a ń lọ tí àfihàn fi hàn nìkan. Ọkàn ètò ń tún àwọn ìbéèrè, àwọn fáìlì àti àwọn ẹ̀yà ṣàyẹ̀wò kí ó tó kọ̀wé. Ìkùnà nígbà ìkọ̀wé lè fi àwọn iṣẹ́ àkànṣe tẹ́lẹ̀ tí a ti fọwọ́ sí sílẹ̀. Àwọn iṣẹ́ tí ó kù ń dúró. Ṣàyẹ̀wò èsì fún iṣẹ́ àkànṣe kọ̀ọ̀kan àti àwọn kọ́kọ́rọ́ tí a ti ṣẹ̀dá kí o tó gbìyànjú lẹ́ẹ̀kan sí i.
- Ìbéèrè kì í rọ́pò àwọn kọ́kọ́rọ́ tàbí darí àwọn ìsopọ̀. Láti yẹra fún ìwọlé aláìtààrà, VaultCenter ń dènà ṣíṣẹ̀dá ọ̀nà tí kò sí tí àwọn iṣẹ́ àkànṣe inú àkójọ ti tọ́ka sí nípasẹ̀ ìlànà yìí. Kò mọ àwọn tí ó ń lò ó lóde àkójọ. Ìsopọ̀ tí a fàṣẹ sí lè fi kọ́kọ́rọ́ fún iṣẹ́ àkànṣe náà ní ìṣiṣẹ́ tí a fàṣẹ sí tó kàn.
- Ìbéèrè ń parí láàrín ìṣẹ́jú 15 tí ó bá wà ní ìdúró. Iṣẹ́ tí ó ti bẹ̀rẹ̀ lè parí lẹ́yìn àkókò. Lẹ́yìn ìdílọ́wọ́, ohun èlò náà kì í tún ìkọ̀wé ṣe fúnra rẹ̀. Ṣàyẹ̀wò àpótí ààbò àti àwọn ìsopọ̀ kí o tó ṣe ìbéèrè mìíràn.

## Àwọn iṣẹ́ pẹ̀lú àwọn iye gidi {#operacoes-com-valores-reais}

- Àpótí ààbò lórí ẹ̀rọ kì í pe AWS. Àyè AWS kọ̀ọ̀kan ni a so mọ́ pròfáìlì, àkáǹtì tí a ń retí, agbègbè àti ìṣáájú. STS àti SSM ń gba ẹ̀rí ìwọlé kan náà tí SDK yanjú ní iṣẹ́ kọ̀ọ̀kan. Àwọn àṣẹ IAM ni ìdíwọ́ gidi. Wo [AWS àti IAM](aws.md).
- Àtòjọ ń lo metadata. Kíkà àwọn iye ń ṣẹlẹ̀ nínú àwọn iṣẹ́ tí ó nílò wọn, pẹ̀lú ìfiwéra, ìṣiṣẹ́, kíkó jáde, ìmúpadàbọ̀sípò, ìṣàyẹ̀wò ìkọ̀wé àti ṣíṣàyẹ̀wò ìforígbárí nígbà kíkó wọlé. Àwọn iye ń kọjá nípasẹ̀ ìrántí àwọn èròjà tí ó kan ọ̀rọ̀. Kò sí ìdánilójú pé a ó fọ àwọn ẹ̀dà tí àwọn ibi ìkówèé, ẹ̀rọ ìṣiṣẹ́ tàbí WebView ṣe.
- Fífi hàn àti ṣíṣẹ̀dà tún ń béèrè ọ̀rọ̀ aṣínà fèrèsé. Fífi hàn ń wà títí dé ìṣẹ́jú-àáyá 15, a sì fi pamọ́ nígbà tí fèrèsé bá pàdánù ìfojúsùn. Ohun èlò náà ń gbìyànjú láti fọ ẹ̀dà lẹ́yìn ìṣẹ́jú-àáyá 30 tàbí nígbà títì àti jíjáde, tí àkóónú bá ṣì jẹ́ bákan náà. Àwọn olùṣàkóso míràn lè pa ìtàn mọ́.
- Kíkó jáde ń ṣẹ̀dá fáìlì ọ̀rọ̀ lásán tuntun nínú àpò iṣẹ́ àkànṣe, pẹ̀lú àwọn àṣẹ `0600` lórí Unix. Pa á mọ́ lóde Git àti àwọn olùṣọ̀kan. Kíkó wọlé kì í pa fáìlì àtilẹ̀wá rẹ́. Ṣàyẹ̀wò ìgbékalẹ̀ àwọn àmì àyọkà àti àwọn àmì ìsá ti olùkà ibi tí a ń lọ. Má ṣe ṣe fáìlì àwọn àyípadà bí àkọsílẹ̀ láé.
- Kíkó wọlé lórí ẹ̀rọ ń kọ ẹgbẹ́ àwọn iye nínú ìgbésẹ̀ kan. Ìforúkọsílẹ̀ àwọn ìsopọ̀ jẹ́ ìgbésẹ̀ lọ́tọ̀. Tí ìgbésẹ̀ yẹn bá kùnà, ṣàyẹ̀wò àwọn kọ́kọ́rọ́ tí a ti kọ kí o sì tún àfihàn ṣe.
- Nínú SSM, ṣíṣẹ̀dá ń lo `Overwrite=false`. Láti pààrọ̀ kọ́kọ́rọ́, ohun èlò náà ń béèrè ẹ̀yà ṣáájú kíkọ̀wé, ó ń pa ìdámọ̀ KMS mọ́ ó sì ń jẹ́rìí ẹ̀yà tí a kọ nípa kíkà á lẹ́ẹ̀kan sí i. SSM kì í pèsè iṣẹ́ ìfiwéra-àti-pààrọ̀ onípò kan ṣoṣo. Yẹra fún àwọn ìṣàtúnṣe lẹ́ẹ̀kan náà. Lẹ́yìn ìkùnà, ṣàyẹ̀wò ìtàn kí o tó tún gbìyànjú. Kíkó ọ̀pọ̀ kọ́kọ́rọ́ wọlé lè parí ní apá kan.
- Ìmúpadàbọ̀sípò ń ṣẹ̀dá ẹ̀yà pàrámítà mìíràn. Ìgbà tí ẹ̀rí ìwọlé wúlò gbẹ́kẹ̀lé ẹni tí ó gbé e jáde. Tí ìfura ìfarahàn bá wà, fagilé e ní orísun, gbé òmíràn jáde kí o sì tún àwọn tí ó ń lò ó bẹ̀rẹ̀. Ìkìlọ̀ ọjọ́ 90 jẹ́ ìránnilétí nìkan.
- Ìgbòkègbodò ń pa ìṣẹ̀lẹ̀ 200 tó kẹ́yìn mọ́ fún àpótí ààbò kọ̀ọ̀kan, olùlò ẹ̀rọ sì lè yí i padà. Lo àwọn ìṣàkóso àyẹ̀wò àkáǹtì AWS fún ìwádìí òmìnira.

## Pípín {#distribuicao}

Nínú ìṣàyẹ̀wò lórí ẹ̀rọ ti ẹ̀yà 0.7.0 ní 15/12/2026, `cargo audit` forúkọ ìkìlọ̀ ìtọ́jú mẹ́ta nínú `Cargo.lock` fún `zbus_names`, `zvariant` àti `zvariant_derive`. Igi àwọn ìgbẹ́kẹ̀lé ti ìkọ́ Linux x86-64 ń lo `dbus-secret-service` ó sì yọ àwọn ibi ìkówèé mẹ́ta wọ̀nyí kúrò. Ṣàyẹ̀wò lẹ́ẹ̀kan sí i nígbà tí o bá yí ẹ̀rọ padà tàbí mú backend ibi ìpamọ́ kọ́kọ́rọ́ asynchronous ṣiṣẹ́.

A ń kọ́ àwọn àpò gbangba, a sì ń dán wọn wò lórí ẹ̀rọ. Títẹ̀ tag jáde tàbí pull request kì í fa àwọn ìkọ́. Fáìlì `SHA256SUMS` ń bá pípín Linux rìn. Gbà á pẹ̀lú àwọn àpò kí o sì ṣe `sha256sum --check --ignore-missing SHA256SUMS` nínú àpò àwọn ohun tí o gbà. Fi orúkọ àti èsì fáìlì kọ̀ọ̀kan tí o gbà wé.

Fún ẹni tí ó ń tọ́jú fork pẹ̀lú GitHub Actions, ìgbésẹ̀ àṣàyàn `checks.yml` ń gba ìbẹ̀rẹ̀ ọwọ́ nìkan. Ó ń dì àwọn ìṣe mú nípa commit, ó ń béèrè npm àti RustSec, ó sì ń dán ibi ìpamọ́ kọ́kọ́rọ́ tí a lè sọ nù wò. Ìṣiṣẹ́ ọwọ́ lórí tag ẹ̀yà lè tún ṣẹ̀dá ìjẹ́rìí. Títẹ̀ jáde lórí ẹ̀rọ kì í gba ìjẹ́rìí yìí. Ṣàyẹ̀wò orísun tí a ṣàpèjúwe nínú àwọn àkíyèsí ẹ̀yà.

Fún àpò tí a pín pẹ̀lú ìjẹ́rìí, ṣàyẹ̀wò fáìlì àti tag tí GitHub CLI ń retí. Fi àwọn pápá ẹ̀yà tí o gbà rọ́pò wọn.

```sh
gh attestation verify ARQUIVO --repo DanielMendesSensei/VaultCenter --source-ref refs/tags/vVERSAO --signer-workflow DanielMendesSensei/VaultCenter/.github/workflows/checks.yml
```

Fi commit tí a jẹ́rìí wé àtúnyẹ̀wò tí o fẹ́ fi sórí ẹ̀rọ. Checksum nìkan jẹ́rìí ìpéye ẹ̀dà, láìdámọ̀ ẹni tí ó ṣe é.

## Ròyìn àwọn ìṣòro {#comunicar-problemas}

Lo [ọ̀nà ààbò ìkọ̀kọ̀ ti GitHub](https://github.com/DanielMendesSensei/VaultCenter/security/advisories/new) láti ṣàpèjúwe ẹ̀yà, ipa àti àtúnṣe pẹ̀lú dátà àgbéléwò. Má ṣe tẹ àwọn kọ́kọ́rọ́, àwọn ìdánimọ̀ àkáǹtì gidi, àwọn fáìlì ìṣètò, àwọn ibi ìpamọ́ dátà lórí ẹ̀rọ, àwọn àkọsílẹ̀ kíkún tàbí àwòrán àwọn pròfáìlì ara ẹni jáde nínú àwọn issue.
