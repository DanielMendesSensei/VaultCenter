# Bí a ṣe ń bẹ̀rẹ̀

Ìtọ́sọ́nà yìí gbà ọ́ láti ṣíṣí àkọ́kọ́ títí dé ìgbà tí ètò kan bá gba kọ́kọ́rọ́ tó tọ́. Ó gba nǹkan bí ìṣẹ́jú mẹ́wàá. Tí o bá fẹ́ kọ́kọ́ rí ohun èlò náà ní ìṣiṣẹ́, bẹ̀rẹ̀ pẹ̀lú [ìfihàn pẹ̀lú dátà àpẹẹrẹ](#experimentar-com-dados-de-exemplo).

## Ṣẹ̀dá ọ̀rọ̀ aṣínà ẹ̀rọ {#criar-a-senha-local}

Ṣí VaultCenter nínú àkókò iṣẹ́ onírísí àwòrán rẹ, kí o sì ṣẹ̀dá ọ̀rọ̀ aṣínà tí kò dín ní àmì 12. Ó ń ṣí fèrèsé, ó sì ń dáàbò bo àwọn iṣẹ́ onímọ̀lára, nínú ohun èlò àti nínú tẹ́mínà. Ẹni tí ó ti ń lo ẹ̀yà 0.1 ń wọlé pẹ̀lú ọ̀rọ̀ aṣínà kan náà.

Èdè ń tẹ̀lé ti ẹ̀rọ ní ṣíṣí àkọ́kọ́. Láti yí i padà, lo ìyàn èdè lórí ojú ìwé ìwọlé fúnra rẹ̀, tàbí lẹ́yìn náà nínú **Ètò**.

## Fi kọ́kọ́rọ́ àkọ́kọ́ pamọ́ {#guardar-a-primeira-chave}

1. Nínú **Àpótí ààbò lórí ẹ̀rọ**, ṣí **Àwọn kọ́kọ́rọ́** kí o sì tẹ **Kọ́kọ́rọ́ tuntun**. Nígbà tí àpótí ààbò bá ṣófo, bọ́tìnì náà ń jẹ́ **Ṣẹ̀dá kọ́kọ́rọ́**.
2. Nínú **Ọ̀nà nínú àpótí ààbò**, yan orúkọ tí ó sọ ohun tí kọ́kọ́rọ́ náà wà fún, fún àpẹẹrẹ `/local/shared/model`. Lẹ̀ iye náà mọ́ **Iye kọ́kọ́rọ́**.
3. Fi pamọ́. Kọ́kọ́rọ́ náà máa farahàn nínú àtòjọ pẹ̀lú ẹ̀yà `v1`.

Láti ṣàyẹ̀wò iye náà lẹ́yìn náà, **Fi kọ́kọ́rọ́ hàn** ń fi àkóónú hàn fún ìṣẹ́jú-àáyá 15, **Ṣẹ̀dà kọ́kọ́rọ́** sì ń gbìyànjú láti pa ẹ̀dà tó wà nínú àpótí ìkọ̀wé rẹ́ lẹ́yìn ìṣẹ́jú-àáyá 30. Méjèèjì ń béèrè ọ̀rọ̀ aṣínà ẹ̀rọ.

Láti kó gbogbo fáìlì wọlé, lo **Kó fáìlì .env wọlé**. Ohun èlò náà fi àwọn orúkọ hàn, ó tọ́ka sí àwọn tí ó tún ṣẹlẹ̀, ó sì jẹ́ kí o yan ibi tí àyípadà kọ̀ọ̀kan ń lọ. Fáìlì àtilẹ̀wá wà níbi tí ó wà, kíkó wọlé sì kọ̀ láti rọ́pò iye mìíràn tí a ti fi pamọ́.

!!! warning "Ibi ìpamọ́ kọ́kọ́rọ́ gbọ́dọ̀ wà"
    Lórí Linux, àpótí ààbò ń lo Secret Service ti àkókò iṣẹ́, bíi GNOME Keyring. Tí ohun èlò náà bá kìlọ̀ pé ibi ìpamọ́ kọ́kọ́rọ́ kò sí, ṣí i kí o sì gbìyànjú lẹ́ẹ̀kan sí i. Wo [Ìṣòro àti ojútùú](troubleshooting.md#chaveiro-indisponivel).

## So kọ́kọ́rọ́ mọ́ iṣẹ́ àkànṣe {#ligar-a-chave-a-um-projeto}

1. Nínú **Àwọn iṣẹ́ àkànṣe**, forúkọ àpò iṣẹ́ àkànṣe àti àyíká sílẹ̀, ní ìwọ̀nba `dev`.
2. Tẹ **Ṣẹ̀dá ìsopọ̀** kí o sì so orúkọ tí ètò náà ń retí, bíi `MODEL_KEY`, mọ́ ọ̀nà `/local/shared/model`.
3. Tún un ṣe nínú iṣẹ́ àkànṣe mìíràn, tí o bá fẹ́. Iṣẹ́ àkànṣe kọ̀ọ̀kan lè lo orúkọ yàtọ̀ fún kọ́kọ́rọ́ kan náà.

| Iṣẹ́ àkànṣe | Àyípadà tí a gbà | Orísun |
| --- | --- | --- |
| Olóòtú | `MODEL_KEY` | `/local/shared/model` |
| Olùṣàkójọ | `API_KEY` | `/local/shared/model` |

## Fàṣẹ sí i kí o sì ṣe é {#autorizar-e-executar}

VaultCenter ń fi àwọn iye fún àṣẹ tí o ti ṣàyẹ̀wò nìkan. Ṣàyẹ̀wò fáìlì ìṣiṣẹ́, àpò àti àwọn àríyànjiyàn kí o tó fàṣẹ sí i. Àṣẹ náà wà fún àkókò kúkúrú, ó sì parẹ́ fúnra rẹ̀ nígbà tí o bá yí àpò tàbí àwọn ìsopọ̀ iṣẹ́ àkànṣe padà.

Nínú tẹ́mínà, ìlànà náà rí báyìí:

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

Ètò náà ń gba àwọn àyípadà nínú àyíká. Nígbà tí kọ́kọ́rọ́ bá ní ẹ̀yà tuntun, ó máa gba ẹ̀yà tuntun ní ìgbà ìṣiṣẹ́ tó kàn. Àṣẹ `vaultcenter -p editor doctor` ń tọ́ka sí ẹni tí ó ṣì wà lórí ẹ̀yà àtijọ́. Àwọn àlàyé kíkún wà ní [VaultCenter nínú tẹ́mínà](cli.md#autorizar-e-executar).

## Ṣẹ̀dá afẹyinti àkọ́kọ́ {#criar-o-primeiro-backup}

Ṣí **Ètò → Ṣẹ̀dá afẹyinti**, jẹ́rìí ọ̀rọ̀ aṣínà, kí o sì yan gbólóhùn ìgbàpadà tí kò dín ní àmì 16. Fi fáìlì `.vcbackup` pamọ́ sórí ẹ̀rọ mìíràn àti gbólóhùn náà sí ibòmíràn.

!!! danger "Ọ̀rọ̀ aṣínà nìkan kò lè gba nǹkan padà"
    Àwọn iye gbẹ́kẹ̀lé kọ́kọ́rọ́ tí ó wà nínú ibi ìpamọ́ kọ́kọ́rọ́ ẹ̀rọ. Tí ibi ìpamọ́ kọ́kọ́rọ́ àtilẹ̀wá bá sọnù tí kò sì sí afẹyinti tí a lè gbàpadà, ọ̀rọ̀ aṣínà VaultCenter kò lè mú àwọn iye padà wá. [Ìtọ́sọ́nà àpótí ààbò lórí ẹ̀rọ](local-vault.md#criar-uma-copia) ṣàlàyé bí a ṣe ń dán ìgbàpadà wò.

## Dán an wò pẹ̀lú dátà àpẹẹrẹ {#experimentar-com-dados-de-exemplo}

Lórí ojú ìwé àkọ́kọ́, yan **Gbìyànjú pẹ̀lú dátà àpẹẹrẹ**. Ìfihàn náà ń lo àwọn iye àgbéléwò, kì í pe AWS, kì í ṣí àwọn fáìlì àṣírí, kì í sì í bẹ̀rẹ̀ ètò kankan.

1. Yan **OpenAI**. Àwọn iṣẹ́ àkànṣe méjèèjì ń lo kọ́kọ́rọ́ kan náà pẹ̀lú orúkọ yàtọ̀ síra.
2. Tẹ **Ṣe àfarawé pípààrọ̀ kọ́kọ́rọ́**. Ẹ̀yà kọ́kọ́rọ́ náà ń lọ sókè, àwọn iṣẹ́ àkànṣe méjèèjì sì di àwọn tí a samisi bí àtijọ́.
3. Tẹ **Tún bẹ̀rẹ̀** lórí iṣẹ́ àkànṣe kan péré. Ṣe àfiwé àwọn ẹ̀yà kí o sì ṣí **Ìtàn** láti ṣe àfarawé ìmúpadàbọ̀sípò.

Ìfihàn náà ń pa ipò mọ́ láàrín àwọn àkókò iṣẹ́. Ọ̀ràn kan náà wà nínú tẹ́mínà:

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## Àwọn ìgbésẹ̀ tó kàn {#proximos-passos}

- Kọ́ àwọn ọ̀rọ̀ ohun èlò náà nínú [Àwọn èrò pàtàkì](concepts.md).
- So àkáǹtì AWS kan mọ́ láti pín àwọn kọ́kọ́rọ́ pẹ̀lú ẹgbẹ́ nínú [AWS Parameter Store](aws.md).
- Jẹ́ kí aṣojú AI béèrè fún àwọn kọ́kọ́rọ́ láìrí àwọn iye nínú [Àwọn aṣojú àti MCP](agents.md).
- Ṣètò àwọn ìránnilétí ọjọ́ ìparí nínú [Pípààrọ̀ kọ́kọ́rọ́ àti ìfitónilétí](rotation.md).
