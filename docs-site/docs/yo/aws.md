---
title: AWS Parameter Store
---

# AWS Parameter Store

Àpótí ààbò lórí ẹ̀rọ tó fún ẹni tí ó ń ṣiṣẹ́ nìkan. Láti pín àwọn kọ́kọ́rọ́ pẹ̀lú ẹgbẹ́ kan, so ìṣáájú AWS Systems Manager Parameter Store mọ́ ọn. VaultCenter ń ṣiṣẹ́ pẹ̀lú àwọn pàrámítà onípele ti irú `SecureString`, kì í sì í gbé àwọn iye láàrín àpótí ààbò lórí ẹ̀rọ àti AWS láé.

## So mọ́ nípasẹ̀ ohun èlò {#conectar-pelo-app}

1. Ṣètò pròfáìlì AWS CLI v2 pẹ̀lú [ìwọlé tí a dín mọ́ ìṣáájú iṣẹ́ àkànṣe](#exemplo-de-politica-de-leitura). Ṣí olùyan àwọn àpótí ààbò kí o sì yan láti so àkáǹtì kan mọ́. Yan pròfáìlì àti agbègbè.
2. Ṣàyẹ̀wò àkáǹtì tí STS dámọ̀. Fún àpótí ààbò ní orúkọ kan kí o sì tọ́ka sí àpò kan, fún àpẹẹrẹ `/equipe/dev`. Lo àwọn àpótí ààbò yàtọ̀ fún àkáǹtì ara ẹni àti ti ẹgbẹ́.
3. Nínú **Àwọn kọ́kọ́rọ́**, yan pàrámítà tó ti wà tàbí ṣẹ̀dá `SecureString`. Nínú **Àwọn iṣẹ́ àkànṣe**, forúkọ àpò àti àyíká sílẹ̀. Lo **Ṣẹ̀dá ìsopọ̀** láti so ọ̀nà mọ́ orúkọ tí ètò náà ń retí.
4. Láti ṣí kúrò lórí fáìlì, ṣí **Kó fáìlì .env wọlé**. Ṣàyẹ̀wò àwọn orúkọ, àwọn tí ó tún ṣẹlẹ̀ àti àwọn ibi tí a ń lọ. A pa fáìlì àtilẹ̀wá mọ́, kíkó wọlé sì kọ̀ láti rọ́pò iye mìíràn.
5. Fàṣẹ sí àṣẹ tí o gbẹ́kẹ̀lé kí o sì ṣe é. Ìlànà náà ń gba àwọn àyípadà nínú àyíká, àti ní ìgbà ìṣiṣẹ́ tó kàn, àwọn ẹ̀yà tí a ti sọ di tuntun.

Pàrámítà kan ṣoṣo lè ṣe iṣẹ́ fún iṣẹ́ àkànṣe ju ọ̀kan lọ nínú àpótí ààbò kan náà.

| Iṣẹ́ àkànṣe | Àyípadà tí a gbà | Orísun nínú SSM |
| --- | --- | --- |
| Olóòtú | `MODEL_KEY` | `/equipe/dev/shared/model` |
| Olùṣàkójọ | `API_KEY` | `/equipe/dev/shared/model` |

Ìfiwéra àwọn tí ó tún ṣẹlẹ̀ jẹ́ àṣàyàn, ó sì ń ṣẹlẹ̀ nínú ìrántí. Ìwádìí àwọn kọ́kọ́rọ́ déédé ń gba àwọn metadata nìkan. Ìtàn jẹ́ kí a lè mú ẹ̀yà tẹ́lẹ̀ padà gẹ́gẹ́ bí ẹ̀yà tuntun. Pípààrọ̀ nínú SSM kì í ṣẹ̀dá tàbí fagilé kọ́kọ́rọ́ ní olùpèsè ìta. Àwọn ìgbésẹ̀ kan náà nínú tẹ́mínà wà ní [VaultCenter nínú tẹ́mínà](cli.md#conectar-uma-conta).

## Wá àwọn pàrámítà nínú console {#encontrar-os-parametros-no-console}

Parameter Store jẹ́ apá kan AWS Systems Manager (SSM). Nínú [console Systems Manager](https://console.aws.amazon.com/systems-manager/parameters/), yan àkáǹtì àti agbègbè kan náà pẹ̀lú àpótí ààbò náà kí o sì ṣí **Parameter Store**.

## Àwọn pròfáìlì {#perfis}

Lo ìdánimọ̀ ìdàgbàsókè pẹ̀lú àwọn àṣẹ tí a dín kù. Fún IAM Identity Center, ṣètò pròfáìlì pẹ̀lú `aws configure sso` kí o sì tún àkókò ṣe pẹ̀lú `aws sso login --profile equipe-dev`. Àwọn pròfáìlì ìwọlé nípasẹ̀ console ń lo `aws login --profile equipe-dev` nígbà tí wọ́n bá bá ìfisórí ẹ̀rọ AWS CLI v2 mu.

Ẹ̀rọ orí tábìlì ń lo AWS CLI tí ó wà nínú `PATH` láti kà àwọn pròfáìlì àti láti ṣí ìwọlé. SDK Rust ń yanjú pròfáìlì tí a yàn, ó sì ń ṣàyẹ̀wò àkáǹtì nípasẹ̀ STS. A kò ṣe àtìlẹ̀yìn fún àwọn pròfáìlì tí ó gbẹ́kẹ̀lé `credential_process`. Lo àwọn agbègbè ìṣòwò ti ìpín `aws`. Ohun èlò náà ló ń ṣàlàyé àwọn endpoint STS àti SSM. Má ṣe lo àwọn endpoint àdáni tàbí àwọn agbègbè China.

## Àpẹẹrẹ ìlànà kíkà {#exemplo-de-politica-de-leitura}

Àpẹẹrẹ náà ń lo àkáǹtì àgbéléwò. Ṣàtúnṣe agbègbè, àkáǹtì àti ìṣáájú kí o tó pín àwọn àṣẹ. Bẹ̀rẹ̀ nínú àyíká ìdánwò. Ṣàyẹ̀wò àwọn àṣẹ tí àwọn ìlànà mìíràn ti fúnni tẹ́lẹ̀.

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Sid": "ListMetadataInRegion",
      "Effect": "Allow",
      "Action": "ssm:DescribeParameters",
      "Resource": "*",
      "Condition": { "StringEquals": { "aws:RequestedRegion": "us-east-1" } }
    },
    {
      "Sid": "ReadOnlyProjectParameters",
      "Effect": "Allow",
      "Action": ["ssm:GetParameter"],
      "Resource": "arn:aws:ssm:us-east-1:123456789012:parameter/equipe/dev/*"
    }
  ]
}
```

Iṣẹ́ [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) nílò `Resource: "*"`. Kódà bí ojú ìwé bá ṣe àlẹ̀mọ́ àwọn èsì, àṣẹ yìí jẹ́ kí a lè béèrè metadata àwọn pàrámítà mìíràn nínú agbègbè náà lóde ohun èlò. Má ṣe fi àṣírí sínú àwọn orúkọ tàbí àpèjúwe. Tí àwọn orúkọ fúnra wọn bá nílò ìyàsọ́tọ̀, pín àwọn àkáǹtì sọ́tọ̀.

- Láti ṣàyẹ̀wò àti mú àwọn ẹ̀yà padà, fi `ssm:GetParameterHistory` kún ìpín kejì. Àṣẹ yìí lè tún fi ẹ̀yà àtìlẹ̀yìn hàn. Kà á sí ìwọlé kíkà sí àwọn àṣírí.
- Láti ṣẹ̀dá, kó wọlé, ṣe ìmúdójúìwọ̀n tàbí mú padà, fi `ssm:PutParameter` kún ìpín kejì. Ìṣàyẹ̀wò ìkọ̀wé nílò kíkà. Kò sí ìlànà tí ó nílò àṣẹ píparẹ́.
- Ìfiwéra àti ìṣiṣẹ́ ń lo `GetParameter` ní ọ̀kọ̀ọ̀kan. Kò pọn dandan láti ṣí `GetParametersByPath`, tàbí ìwọlé gbígbòòrò sí gbogbo ọ̀nà.
- Fún àwọn pàrámítà tí a dáàbò bo pẹ̀lú kọ́kọ́rọ́ KMS tí oníbàárà ń ṣàkóso, ṣàyẹ̀wò ìlànà kọ́kọ́rọ́ yẹn pẹ̀lú. Dín àwọn àṣẹ mọ́ kọ́kọ́rọ́ tó tọ́. Kíkà nílò `kms:Decrypt`, ìkọ̀wé Standard ń lo `kms:Encrypt`, ti ìpele ìlọsíwájú sì ń lo `kms:GenerateDataKey`. Wo [ìwé ìfipamọ́ Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html).
- Àwọn pàrámítà tuntun ń lo ìpele Standard. Láti nílò kọ́kọ́rọ́ tìrẹ nínú àwọn ìkọ̀wé, fi ARN kíkún kọ́kọ́rọ́ KMS sílẹ̀ nígbà tí o bá ń so àyè náà mọ́, tàbí lo `connect --kms-key-id ARN`. Kọ́kọ́rọ́ náà gbọ́dọ̀ jẹ́ ti agbègbè àti àkáǹtì tí a yàn. Tí ARN kò bá sí, àtìlẹ̀yìn ìṣẹ̀dá ni `alias/aws/ssm`. Àwọn ìmúdójúìwọ̀n ń pa kọ́kọ́rọ́ àti ìpele tó wà mọ́, a sì kọ̀ wọ́n tí ìdánimọ̀ bá yàtọ̀ sí ARN tí a nílò. Àṣàyàn náà kì í ṣí àwọn pàrámítà tó wà lọ́wọ́, kì í sì í dín kíkà kù nípasẹ̀ KMS. Lo IAM àti ìlànà kọ́kọ́rọ́ láti fi ààlà kíkà sílẹ̀. Ààlà ìkọ̀wé ohun èlò náà jẹ́ báìtì 4096.

Ohun èlò náà kì í ṣẹ̀dá àwọn olùlò, kì í yí àwọn ìlànà IAM padà, kì í fúnni ní ìwọlé láàrín àwọn àkáǹtì, kì í sì í pèsè àwọn kọ́kọ́rọ́ KMS. Ṣàyẹ̀wò [ìtọ́sọ́nà ìwọlé Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html) kí o tó mú ìkọ̀wé ṣiṣẹ́.
