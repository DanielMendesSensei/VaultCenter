# Àwọn èrò pàtàkì

VaultCenter ń ya nǹkan mẹ́ta tí ó sábà máa ń dàpọ̀ nínú `.env` sọ́tọ̀: iye àṣírí, orúkọ tí ètò kọ̀ọ̀kan ń retí àti àṣẹ láti lo iye náà. Ojú ìwé yìí ṣàlàyé àwọn ọ̀rọ̀ tí ó farahàn nínú ohun èlò náà, nínú CLI àti nínú MCP.

## Àpótí ààbò {#cofre}

Àpótí ààbò (nínú CLI, àyè kan, tí a yàn pẹ̀lú `-w`) ni ibi tí àwọn kọ́kọ́rọ́ wà. Oríṣi mẹ́ta ló wà:

| Àpótí ààbò | Ibi tí àwọn iye wà | Ìgbà tí a ó lò ó |
| --- | --- | --- |
| **Àpótí ààbò lórí ẹ̀rọ** | Nínú fáìlì `local.sqlite3` ti kọ̀ǹpútà yìí, tí a fi kọ́kọ́rọ́ kan tí ó wà nínú ibi ìpamọ́ kọ́kọ́rọ́ ẹ̀rọ fi pamọ́ | Àtìlẹ̀yìn àkọ́kọ́. Ó ń ṣiṣẹ́ láìsí íńtánẹ́ẹ̀tì. Àwọn ọ̀nà bẹ̀rẹ̀ pẹ̀lú `/local/`. |
| **Àkáǹtì AWS** | Nínú AWS Systems Manager Parameter Store, bí `SecureString` | Fún pípín àwọn kọ́kọ́rọ́ pẹ̀lú ẹgbẹ́ kan. Àpótí ààbò AWS kọ̀ọ̀kan ni a so mọ́ pròfáìlì kan, àkáǹtì kan, agbègbè kan àti ìṣáájú kan. |
| **Ìfihàn** | Kò sí níbikíbi: àwọn iye náà jẹ́ àgbéléwò | Láti mọ ohun èlò náà láìsí ẹ̀rí ìwọlé. |

Nínú CLI, fífi `-w` sílẹ̀ máa ń yan àpótí ààbò lórí ẹ̀rọ nígbà gbogbo. Àpò tí o wà báyìí kì í yan àkáǹtì AWS fúnra rẹ̀ láé.

## Kọ́kọ́rọ́ àti ẹ̀yà {#chave-e-versao}

Kọ́kọ́rọ́ jẹ́ iye àṣírí tí a pamọ́ sí ọ̀nà kan, bíi `/local/shared/model` tàbí `/equipe/dev/shared/model`. Ìkọ̀wé kọ̀ọ̀kan ń ṣẹ̀dá ẹ̀yà tuntun (`v1`, `v2`...). Ìtàn ń pa àwọn ẹ̀yà àtijọ́ mọ́, ìmúpadàbọ̀sípò sì ń ṣẹ̀dà ẹ̀yà àtijọ́ gẹ́gẹ́ bí ẹ̀yà tuntun, láìpa nǹkan kan.

Yíyí iye padà nínú VaultCenter kì í ṣẹ̀dá tàbí fagilé ẹ̀rí ìwọlé ní iṣẹ́ orísun. Ìyẹn gbẹ́kẹ̀lé olùpèsè; wo [Àwọn olùpèsè](providers.md).

## Iṣẹ́ àkànṣe, àyíká àti ìsopọ̀ {#projeto-ambiente-e-vinculo}

- **Iṣẹ́ àkànṣe** jẹ́ àpò tí a forúkọ sílẹ̀ pẹ̀lú orúkọ kan, bíi `editor`.
- **Àyíká** ń ya àwọn ètò iṣẹ́ àkànṣe kan náà sọ́tọ̀, bíi `dev` àti `prod`. Àtìlẹ̀yìn àkọ́kọ́ ni `dev`.
- **Ìsopọ̀** ń so orúkọ àyípadà kan mọ́ ọ̀nà kọ́kọ́rọ́ kan, fún àpẹẹrẹ `MODEL_KEY=/local/shared/model`.

Ọ̀pọ̀ iṣẹ́ àkànṣe lè tọ́ka sí kọ́kọ́rọ́ kan náà pẹ̀lú orúkọ yàtọ̀ síra. Nígbà tí kọ́kọ́rọ́ bá yí padà, gbogbo wọn ń gba ẹ̀yà tuntun ní ìgbà ìṣiṣẹ́ tó kàn, ìwádìí àìsàn sì máa fi ẹni tí ó ṣì ń ṣiṣẹ́ pẹ̀lú ti àtijọ́ hàn.

## Àṣẹ {#autorizacao}

Àṣẹ kan ń jẹ́ kí àṣẹ gangan kan (fáìlì ìṣiṣẹ́, àwọn àríyànjiyàn àti àpò) gba àwọn iye iṣẹ́ àkànṣe àti àyíká kan. Ó ní àkókò, ó sì parẹ́ nígbà tí àpò, àwọn ìsopọ̀ tàbí fáìlì ìṣiṣẹ́ bá yí padà. Ọkàn ètò náà ń ṣàyẹ̀wò SHA-256 ti fáìlì ìṣiṣẹ́ ṣáájú ìṣiṣẹ́ kọ̀ọ̀kan.

Ọ̀nà àṣẹ mẹ́ta ló wà, tí kò gbẹ́kẹ̀lé ara wọn:

| Ọ̀nà | Ẹni tí ó ń lò ó | Ibi tí a ti ń fọwọ́ sí i |
| --- | --- | --- |
| Àwọn iṣẹ́ CLI | `vaultcenter run` | Ọ̀rọ̀ aṣínà àti ìjẹ́rìí nínú tẹ́mínà, láti ìṣẹ́jú 1 sí 1440 |
| Iṣẹ́ àtìpọ̀ ti MCP | Aṣojú AI, pẹ̀lú `vaultcenter_run` | Ìfọwọ́sí iṣẹ́ kan náà nípasẹ̀ CLI |
| Àwọn ètò lórí ẹ̀rọ | `vaultcenter-app` lórí Linux | Àyẹ̀wò nínú tẹ́mínà, wákàtí 24 ní àtìlẹ̀yìn àkọ́kọ́ |

## Àwọn ìbéèrè AI {#pedidos-da-ia}

Aṣojú tí a so mọ́ nípasẹ̀ MCP lè béèrè láti ṣẹ̀dá, fipamọ́, kó wọlé tàbí so àwọn kọ́kọ́rọ́ mọ́. Ìbéèrè náà máa wọ àtòsẹ̀sẹ̀ **Àwọn ìbéèrè AI** ti ohun èlò náà, ó sì máa parí láàrín ìṣẹ́jú 15. O máa fọwọ́ sí i pẹ̀lú ọ̀rọ̀ aṣínà ẹ̀rọ àti ìjẹ́rìí ẹ̀rọ. Aṣojú náà gba èsì nìkan: àwọn orúkọ àti ọ̀nà tí a fọwọ́ sí, kò gba iye láé. Wo [Àwọn aṣojú àti MCP](agents.md).

## Afẹyinti tí a lè gbé kiri àti àkọsílẹ̀ {#backup-portatil-e-manifesto}

- **Afẹyinti tí a lè gbé kiri** (`.vcbackup`) ń kó gbogbo ẹ̀yà àwọn kọ́kọ́rọ́ ẹ̀rọ, tí gbólóhùn ìgbàpadà ń dáàbò bò. Kì í kó àwọn iṣẹ́ àkànṣe, ìsopọ̀ tàbí àṣẹ.
- **Àkọsílẹ̀** (`vault.toml`) ń kó àwọn ìtọ́kasí iṣẹ́ àkànṣe kan nìkan: àwọn orúkọ àyípadà àti àwọn ọ̀nà, láìsí iye. Ó wúlò láti tún àwọn ìsopọ̀ ṣe lórí ẹ̀rọ mìíràn.

## Ibi tí dátà wà {#onde-ficam-os-dados}

- **Àpótí ààbò lórí ẹ̀rọ:** ẹ̀yà kọ̀ọ̀kan wà nínú `local.sqlite3`, pẹ̀lú iye tí XChaCha20-Poly1305 fi pamọ́. Kọ́kọ́rọ́ aláìlétò 256-bit wà nínú ibi ìpamọ́ kọ́kọ́rọ́ ẹ̀rọ.
- **AWS:** àwọn pàrámítà wà nínú Parameter Store bí `SecureString`. VaultCenter ń ṣàyẹ̀wò àkáǹtì nípasẹ̀ STS kí ó tó wọ SSM. Àwọn pàrámítà tuntun ń lo ìpele Standard àti kọ́kọ́rọ́ KMS tí a ṣètò fún ìkọ̀wé, tàbí ti SSM àtìlẹ̀yìn.
- **Lórí kọ̀ǹpútà yìí:** SQLite ń pa àwọn pròfáìlì mọ́ ní orúkọ, àkáǹtì, agbègbè, àwọn ọ̀nà, àwọn ìsopọ̀, àwọn ẹ̀yà tí a ṣàkíyèsí, àwọn àṣẹ àti àwọn ìṣẹ̀lẹ̀. Ìtàn ń pa títí dé ìṣẹ̀lẹ̀ 200 mọ́ fún àpótí ààbò kọ̀ọ̀kan. Lórí Linux, àpò àtìlẹ̀yìn ni `~/.local/share/vaultcenter`.
- **Ọ̀rọ̀ aṣínà ẹ̀rọ** ń dáàbò bo fèrèsé àti àwọn iṣẹ́ tí ó ní ààbò nínú tẹ́mínà. Àwọn àṣẹ tí ó wà ní agbára ń ṣiṣẹ́ lọ nígbà tí fèrèsé bá wà ní títì.

Ètò tí a fàṣẹ sí lè ka kí ó sì gbé àwọn àyípadà tí ó gbà ránṣẹ́. Ìfiránṣẹ́ jáde ní tààràtà ń ṣẹ̀dá fáìlì ọ̀rọ̀ lásán. Gbogbo ààlà wà nínú [àwòṣe ààbò](security.md).
