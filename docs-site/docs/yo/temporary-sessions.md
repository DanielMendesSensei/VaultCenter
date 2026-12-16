---
title: Àwọn àkókò AWS fún ìgbà díẹ̀
---

# Àwọn àkókò AWS fún ìgbà díẹ̀ fún iṣẹ́ lórí ẹ̀rọ

`vaultcenter-session` ń fi àwọn ẹ̀rí ìwọlé fún ìgbà díẹ̀ fún ètò tí olóhun àpótí ààbò yàn. Ó ń lo pròfáìlì, àkáǹtì àti agbègbè ti [àyè AWS tí a ti sopọ̀ tẹ́lẹ̀](aws.md). Ó ń ṣiṣẹ́ nínú tẹ́mínà, láìsí irinṣẹ́ ṣíṣe nínú MCP àti láìṣẹ̀dá kọ́kọ́rọ́ nínú àpótí ààbò, nínú SSM tàbí nínú fáìlì `.env`.

## Ìgbà tí a ó lò ó {#quando-usar}

Lo ó fún iṣẹ́ kúkúrú tí a lè ṣàyẹ̀wò èsì rẹ̀ nípasẹ̀ koodu ìjáde tàbí ipa tí a ń retí lórí iṣẹ́ náà. Ètò náà ń ṣiṣẹ́ nínú àpò lọ́wọ́lọ́wọ́, láìsí ìtẹ̀wọlé àtìlẹ̀yìn, ìjáde àtìlẹ̀yìn tàbí ìjáde àṣìṣe. VaultCenter ń sọ koodu ìjáde. Má ṣe lo ó pẹ̀lú àwọn iṣẹ́ tí ó nílò láti máa ṣiṣẹ́ láìdúró tàbí láti ṣí tẹ́mínà alábáṣepọ̀.

Kọ́ pẹ̀lú `cargo build --release --locked -p vaultcenter --bin vaultcenter-session`. Àwọn àpẹẹrẹ ń lo àwọn orúkọ àgbéléwò. Fi àyè, ipa àti ọ̀nà ètò tí a fi sórí ẹ̀rọ rọ́pò wọn.

### Gba ipa kan fún ìṣẹ́jú 15 {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

Ipa náà gbọ́dọ̀ wà nínú àkáǹtì àyè náà kí ó sì jẹ́ kí olùdarí pròfáìlì gbà á. Yan ipa pẹ̀lú àwọn àṣẹ tí ó kéré jù lọ fún iṣẹ́ náà. [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) ń gbé àkókò tuntun jáde lẹ́yìn ìfọwọ́sí. Nínú àṣẹ yìí, àtìlẹ̀yìn jẹ́ ìṣẹ́jú 15 àti ààlà jẹ́ 60. Ẹ̀rí ìwọlé títí láé ti pròfáìlì lè buwọ́lù ìbéèrè sí STS, ṣùgbọ́n a kì í fi í fún ètò náà láé. Kò sí ṣíṣẹ̀dá ipa tàbí yíyí ìlànà IAM padà.

### Tún lo àkókò tó kù ti àkókò pròfáìlì {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

Láìsí `--role-arn`, pròfáìlì gbọ́dọ̀ pèsè ẹ̀rí ìwọlé fún ìgbà díẹ̀ pẹ̀lú àmì, ìparí tí a mọ̀ àti láàrín ìṣẹ́jú-àáyá 30 sí ìṣẹ́jú 60 ti ìgbà tó kù. Tí àkókò SSO bá gùn jù, lo ipa pẹ̀lú ìgbà kúkúrú. Àṣẹ náà kì í ṣí aṣàwákiri, kì í tún ìwọlé alábáṣepọ̀ ṣe, kì í sì í gba ẹ̀rí ìwọlé títí láé gẹ́gẹ́ bí àfidípò.

## Ohun tí o ó ṣàyẹ̀wò kí o tó fọwọ́ sí i {#o-que-conferir-antes-de-aprovar}

1. Ṣàyẹ̀wò àkáǹtì, pròfáìlì, agbègbè, ipa tàbí ipò àkókò, àpò, fáìlì ìṣiṣẹ́, SHA-256 àti àwọn àríyànjiyàn. Má ṣe fi àṣírí sínú àwọn àríyànjiyàn. Wọ́n ń farahàn nínú àyẹ̀wò, wọ́n sì lè wà nínú ìtàn tẹ́mínà.
2. Tẹ `EXECUTAR` àti ọ̀rọ̀ aṣínà ẹ̀rọ VaultCenter. Àyẹ̀wò náà ń parí ní ìṣẹ́jú márùn-ún ó sì wúlò lẹ́ẹ̀kan. A tún ṣàyẹ̀wò ètò náà kí ó tó bẹ̀rẹ̀. Ìṣiṣẹ́ tuntun nílò àṣẹ mìíràn.
3. Ṣàyẹ̀wò koodu ìjáde. Ìṣẹ̀lẹ̀ `awsSession` ń kọ àyè, agbègbè, wákàtí àti èsì lẹ́yìn ìgbìyànjú, láìsí àwọn àríyànjiyàn tàbí àwọn iye ẹ̀rí ìwọlé.

Oníbàárà náà ń béèrè [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html) láti jẹ́rìí àkáǹtì orísun. Nígbà tí ipa bá wà, ó tún ń ṣàyẹ̀wò ìdánimọ̀ àkókò tuntun pẹ̀lú àwọn ẹ̀rí ìwọlé tí a gbé jáde. Àkáǹtì yàtọ̀, ipa tí kò báramu, àìsí àmì, kọ́kọ́rọ́ títí láé, ìparí tí a kò mọ̀ tàbí ìgbà tí ó wà lóde àlàfo ń dá iṣẹ́ náà dúró.

Ètò náà ń gba `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `AWS_REGION` àti `AWS_DEFAULT_REGION` nínú àyíká mímọ́. Ìbéèrè metadata EC2 àti àwọn ìrọ́pò endpoint nípasẹ̀ ìṣètò wà ní píparẹ́. A kì í fi pròfáìlì orísun àti àwọn kọ́kọ́rọ́ àpótí ààbò mìíràn sínú rẹ̀. Olùbẹ̀rẹ̀ ń dín ìdúró mọ́ ìgbà tí ó kù fún àkókò náà ó sì ń gbìyànjú láti parí iṣẹ́ náà nígbà tí ó bá dé ààlà yẹn. AWS ni ó ń lo ìparí gidi.

**Ètò náà àti àwọn ọmọ rẹ̀ lè lo tàbí ṣẹ̀dà àwọn ẹ̀rí ìwọlé.** Ṣe kóòdù tí o gbẹ́kẹ̀lé nìkan. Àyẹ̀wò fáìlì ìṣiṣẹ́ kì í ṣàyẹ̀wò àwọn ìgbẹ́kẹ̀lé, àwọn àkọsílẹ̀ tí a fi ránṣẹ́ gẹ́gẹ́ bí àwọn àríyànjiyàn tàbí àwọn ìwọlé tí ètò náà fúnra rẹ̀ ṣe. Ìṣáájú SSM ti àyè ń dín àwọn iṣẹ́ VaultCenter mọ́, kì í dín àwọn àṣẹ àkókò náà nínú IAM. Parí iṣẹ́ náà kì í fagilé àkókò náà ní AWS. Ẹ̀rí ìwọlé lè wà ní agbára títí yóò fi parí.

## Amazon Bedrock {#amazon-bedrock}

Ètò tí ó ń lo SDK AWS pẹ̀lú ìfìdí múlẹ̀ SigV4 lè lo àkókò tí ó wà lókè, bí ipa náà bá gba iṣẹ́ àti àwòṣe náà. Oníbàárà tí ó nílò `AWS_BEARER_TOKEN_BEDROCK` nílò ìgbékalẹ̀ mìíràn. AWS ń pèsè [olùgbéjáde àmì kúkúrú oníṣẹ́ fún Bedrock](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html) fún Python, JavaScript àti Java. Olùlò tí ó báramu lè pe olùgbéjáde náà nínú ìrántí láti inú àkókò fún ìgbà díẹ̀. Àmì náà ń jogún àwọn àṣẹ olùdarí ó sì ń parí ní ọ̀pọ̀jù pẹ̀lú àkókò orísun. VaultCenter kì í yí kọ́kọ́rọ́ Bedrock títí láé padà, kì í sì í kọ àmì tí a gbé jáde.
