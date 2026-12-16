# Ìṣòro àti ojútùú

Àwọn ìṣòro tó wọ́pọ̀, ohun tí wọ́n túmọ̀ sí àti ohun tí a ó ṣe. Tí ọ̀ràn rẹ kò bá wà níbí, ṣí [issue lórí GitHub](https://github.com/DanielMendesSensei/VaultCenter/issues) pẹ̀lú dátà àgbéléwò. Fún àwọn àṣìṣe ààbò, lo [ọ̀nà ìkọ̀kọ̀](security.md#comunicar-problemas).

## Ibi ìpamọ́ kọ́kọ́rọ́ kò sí {#chaveiro-indisponivel}

Àpótí ààbò lórí ẹ̀rọ ń pa kọ́kọ́rọ́ fífi pamọ́ mọ́ sínú ibi ìpamọ́ kọ́kọ́rọ́ ẹ̀rọ. Lórí Linux, èyí nílò àkókò iṣẹ́ onírísí àwòrán pẹ̀lú Secret Service, bíi GNOME Keyring.

1. Ṣàyẹ̀wò pé o wọlé nípasẹ̀ àkókò iṣẹ́ onírísí àwòrán, kì í ṣe SSH nìkan.
2. Ṣí ibi ìpamọ́ kọ́kọ́rọ́ kí o sì tún gbìyànjú.
3. Tí ohun tí a kọ sínú ibi ìpamọ́ kọ́kọ́rọ́ bá ti sọnù, má ṣe pa àkójọ náà rẹ́ tàbí tún ohun èlò náà fi sórí ẹ̀rọ: èyí kò gba kọ́kọ́rọ́ padà. Pa àpò àtijọ́ mọ́ kí o sì gba afẹyinti padà nínú ìfisórí ẹ̀rọ lọ́tọ̀, gẹ́gẹ́ bí [ìtọ́sọ́nà àpótí ààbò lórí ẹ̀rọ](local-vault.md#recuperar-em-outro-computador) ṣe fi hàn.

## Ohun èlò náà kò ṣí: ẹ̀yà glibc {#o-app-nao-abre-versao-da-glibc}

Àwọn ìkọ́ tí a tẹ̀ jáde nílò glibc 2.39 tàbí èyí tí ó tún tuntun jù. Àwọn ìpín àtijọ́ ń fi àṣìṣe hàn pẹ̀lú `GLIBC_2.39 not found`. Ṣe ìmúdójúìwọ̀n ìpín náà tàbí [kọ́ láti inú kóòdù](install.md#compilar).

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

Àwọn àpò RPM àti DEB ń gbé CLI sí `/usr/lib/vaultcenter/bin`, lóde `PATH`. Ṣẹ̀dá ìsopọ̀ kan nínú `~/.local/bin`, gẹ́gẹ́ bí [fífi sórí ẹ̀rọ](install.md#instalar) ṣe fi hàn.

## Aṣojú kò rí àwọn irinṣẹ́ VaultCenter {#o-agente-nao-ve-as-ferramentas}

Pẹ̀lú àwòrán ìkọ̀kọ̀ ti àwọn iṣẹ́ àkànṣe, olùpèsè MCP ń pèsè àwọn irinṣẹ́ nígbà tí ìlànà bá bẹ̀rẹ̀ nínú àpò tí a forúkọ sílẹ̀ nìkan. Lóde àwòrán ilẹ̀, ó wà láìsí irinṣẹ́, lọ́nà tí a ṣètò.

- Ṣàyẹ̀wò pé oníbàárà ṣí àkókò iṣẹ́ nínú àpò iṣẹ́ àkànṣe.
- Ṣàyẹ̀wò pé àpò náà wà nínú `~/.config/vaultcenter/projects.json`.
- Lẹ́yìn tí o bá yí àwọn ìsopọ̀ padà, tún àkókò MCP bẹ̀rẹ̀. Àkókò àtijọ́ ń tẹ̀síwájú pẹ̀lú àtúnyẹ̀wò tẹ́lẹ̀.

Àwọn àlàyé kíkún wà nínú [Àwọn aṣojú àti MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao).

## Ìbéèrè AI ti sọnù {#o-pedido-da-ia-sumiu}

Àwọn ìbéèrè tí ó wà ní ìdúró ń parí láàrín ìṣẹ́jú 15. Tún béèrè lọ́wọ́ aṣojú kí o sì ṣí **Àwọn ìbéèrè AI** nínú àpótí ààbò tó báramu. Tí káàdì àyẹ̀wò kò bá farahàn nínú ìfọ̀rọ̀wérọ̀, lo **Àpótí ààbò lórí ẹ̀rọ → Àwọn ìbéèrè AI → Ṣàyẹ̀wò ẹgbẹ́**.

## Káàdì náà farahàn láìsí bọ́tìnì {#o-cartao-aparece-sem-botoes}

Nínú àwọn ẹ̀yà 0.6.0 àti 0.7.0, káàdì MCP App dúró lórí "Review in VaultCenter", láìsí **Ṣàyẹ̀wò lórí kọ̀ǹpútà yìí**. Oníbàárà dí àkọsílẹ̀ káàdì náà nítorí pé hash rẹ̀ nínú ìlànà ààbò (CSP) káàdì náà ti di àtijọ́ nínú àwọn ẹ̀yà wọ̀nyẹn. Ẹ̀yà 0.7.1 ṣàtúnṣe àṣìṣe náà: ṣe ìmúdójúìwọ̀n VaultCenter kí o sì tún oníbàárà AI bẹ̀rẹ̀. Títí o ó fi ṣe ìmúdójúìwọ̀n, ìbéèrè náà ṣì wúlò: ṣí **Àpótí ààbò lórí ẹ̀rọ → Àwọn ìbéèrè AI** nínú ohun èlò náà kí o sì fọwọ́ sí i níbẹ̀.

## Olùyan iṣẹ́ àkànṣe kò farahàn {#o-seletor-de-projeto-nao-aparece}

Ipò `--choose-project`, tí a ń lò nínú àwọn oníbàárà láìsí àpò àtìpọ̀ bíi Claude Desktop, ń ṣí olùyan nípasẹ̀ Zenity. Fi Zenity sórí ẹ̀rọ kí o sì ṣàyẹ̀wò pé oníbàárà ń ṣiṣẹ́ nínú àkókò iṣẹ́ onírísí àwòrán rẹ.

## `doctor` parí pẹ̀lú koodu 2 {#doctor-termina-com-codigo-2}

Ìwádìí àìsàn ń lo àwọn koodu ìjáde mẹ́ta:

| Koodu | Ìtumọ̀ |
| --- | --- |
| `0` | Ohun gbogbo wà ní ìmúdójúìwọ̀n. |
| `2` | Orúkọ kan kò sí tàbí ètò kan ṣiṣẹ́ pẹ̀lú ẹ̀yà àtijọ́. Tún ètò náà bẹ̀rẹ̀ tàbí ṣàyẹ̀wò àwọn ìsopọ̀. |
| `1` | Ìbéèrè náà kùnà, fún àpẹẹrẹ nítorí àkókò AWS tí ó ti parí. |

## A kọ ìṣiṣẹ́ náà {#a-execucao-foi-recusada}

Àṣẹ ń parẹ́ nígbà tí àpò, ìsopọ̀ tàbí fáìlì ìṣiṣẹ́ bá yí padà. Ọkàn ètò ń fi SHA-256 fáìlì ìṣiṣẹ́ wé ní ìṣiṣẹ́ kọ̀ọ̀kan, nítorí náà ìmúdójúìwọ̀n ètò náà tún nílò ìfọwọ́sí tuntun. Ṣàyẹ̀wò àṣẹ náà kí o sì tún fàṣẹ sí i.

Lóde tẹ́mínà alábáṣepọ̀, ìṣiṣẹ́ ń wáyé ní ipò ìdínkù: láìsí ìtẹ̀wọlé àti láìsí ìjáde, pẹ̀lú ààlà ìṣẹ́jú márùn-ún.

## Àkókò AWS ti parí {#a-sessao-aws-expirou}

Tún ìwọlé pròfáìlì ṣe pẹ̀lú `aws sso login --profile <perfil>` tàbí `aws login --profile <perfil>` kí o sì tún gbìyànjú. A kò ṣe àtìlẹ̀yìn fún àwọn pròfáìlì tí ó gbẹ́kẹ̀lé `credential_process`, tàbí àwọn agbègbè China. Wo [AWS Parameter Store](aws.md#perfis).

## Kíkó wọlé kọ iye kan {#a-importacao-recusou-um-valor}

Kíkó wọlé kì í rọ́pò iye mìíràn tí a ti fi pamọ́ sí ibi tí a ń lọ. Yan ọ̀nà mìíràn tàbí ṣàyẹ̀wò èwo nínú méjèèjì ló tọ́ kí o tó kọ ẹ̀yà tuntun. Tí ìkùnà nẹ́tíwọ́ọ̀kì bá dá ọ̀pọ̀ ìṣẹ̀dá dúró nínú AWS, ṣàyẹ̀wò `list` àti `audit` kí o tó tún un ṣe.

## Ìtumọ̀ kan dà bí èyí tí kò tọ́ {#uma-traducao-parece-errada}

A ṣe àwọn ìtumọ̀ ohun èlò náà àti ti ìwé yìí pẹ̀lú AI, àwọn olùsọ̀rọ̀ èdè àbínibí kò sì tíì yẹ̀ wọ́n wò. Nínú àwọn àpótí ìbánisọ̀rọ̀ ohun èlò náà, bọ́tìnì **English** ń fi ọ̀rọ̀ ìtọ́kasí hàn. Kí o tó fọwọ́ sí nǹkan kan, ṣàyẹ̀wò àpò, àyíká, iṣẹ́ àti ibi tí a ń lọ. A kí àwọn àtúnṣe káàbọ̀; wo [Àwọn èdè](languages.md#como-contribuir).
