# Dhana

VaultCenter hutenganisha mambo matatu ambayo kwa kawaida huchanganyika kwenye `.env`: thamani ya siri, jina ambalo kila programu inatarajia na ruhusa ya kutumia thamani. Ukurasa huu unaeleza istilahi zinazoonekana kwenye programu, kwenye CLI na kwenye MCP.

## Hazina {#cofre}

Hazina (kwenye CLI, nafasi ya kazi, inayochaguliwa kwa `-w`) ni mahali funguo zinapohifadhiwa. Kuna aina tatu:

| Hazina | Thamani zinakaa wapi | Wakati wa kutumia |
| --- | --- | --- |
| **Hazina ya ndani** | Kwenye faili ya `local.sqlite3` ya kompyuta hii, zikiwa zimesimbwa kwa ufunguo uliohifadhiwa kwenye kiweka funguo cha mfumo | Chaguo-msingi. Inafanya kazi bila mtandao. Njia huanza na `/local/`. |
| **Akaunti ya AWS** | Kwenye AWS Systems Manager Parameter Store, kama `SecureString` | Kwa kushiriki funguo na timu. Kila hazina ya AWS imefungwa kwa wasifu, akaunti, eneo na kiambishi kimoja. |
| **Onyesho** | Hakuna mahali: thamani ni za kubuni | Kwa kuijua programu bila vitambulisho. |

Kwenye CLI, kuacha `-w` kila mara huchagua hazina ya ndani. Folda ya sasa haichagui akaunti ya AWS yenyewe kamwe.

## Ufunguo na toleo {#chave-e-versao}

Ufunguo ni thamani ya siri iliyohifadhiwa kwenye njia, kama `/local/shared/model` au `/equipe/dev/shared/model`. Kila kuhifadhi huunda toleo jipya (`v1`, `v2`...). Historia huweka matoleo ya awali, na urejeshaji hunakili toleo la zamani kama toleo jipya, bila kufuta chochote.

Kubadilisha thamani kwenye VaultCenter hakutoi wala hakubatilishi kitambulisho kwenye huduma ya asili. Sehemu hiyo inategemea mtoa huduma; tazama [Watoa huduma](providers.md).

## Mradi, mazingira na kiungo {#projeto-ambiente-e-vinculo}

- **Mradi** ni folda iliyosajiliwa kwa jina, kama `editor`.
- **Mazingira** hutenganisha mipangilio ya mradi mmoja, kama `dev` na `prod`. Chaguo-msingi ni `dev`.
- **Kiungo** huhusisha jina la kigeu na njia ya ufunguo, kwa mfano `MODEL_KEY=/local/shared/model`.

Miradi mingi inaweza kuelekeza kwenye ufunguo mmoja kwa majina tofauti. Ufunguo unapobadilika, wote hupokea toleo jipya katika utekelezaji unaofuata, na uchunguzi unaonyesha ni nani bado aliendesha kwa toleo la awali.

## Idhini {#autorizacao}

Idhini huruhusu amri mahususi (faili inayotekelezwa, hoja na folda) ipokee thamani za mradi na mazingira. Ina muda wake na huisha folda, viungo au faili inayotekelezwa vikibadilika. Kiini hukagua SHA-256 ya faili inayotekelezwa kabla ya kila utekelezaji.

Kuna njia tatu za idhini, zisizotegemeana:

| Njia | Nani anatumia | Inaidhinishwa wapi |
| --- | --- | --- |
| Kazi za CLI | `vaultcenter run` | Nenosiri na uthibitisho kwenye terminali, kuanzia dakika 1 hadi 1440 |
| Kazi isiyobadilika ya MCP | Wakala wa AI, kwa `vaultcenter_run` | Idhini ya kazi hiyohiyo kupitia CLI |
| Programu za ndani | `vaultcenter-app` kwenye Linux | Ukaguzi kwenye terminali, saa 24 kwa chaguo-msingi |

## Maombi ya AI {#pedidos-da-ia}

Wakala aliyeunganishwa kupitia MCP anaweza kuomba kuzalisha, kuhifadhi, kuingiza au kuunganisha funguo. Ombi huingia kwenye foleni ya **Maombi ya AI** ya programu na huisha baada ya dakika 15. Unaidhinisha kwa nenosiri la ndani na uthibitisho wa mfumo. Wakala hupokea matokeo tu: majina na njia zilizoidhinishwa, kamwe si thamani. Tazama [Mawakala na MCP](agents.md).

## Nakala rudufu inayohamishika na faharasa {#backup-portatil-e-manifesto}

- **Nakala rudufu inayohamishika** (`.vcbackup`) hubeba matoleo yote ya funguo za ndani, ikilindwa kwa msemo wa urejeshaji. Haibebi miradi, viungo wala idhini.
- **Faharasa** (`vault.toml`) hubeba marejeleo ya mradi tu: majina ya vigeu na njia, bila thamani. Inafaa kwa kuunda upya viungo kwenye mashine nyingine.

## Data iko wapi {#onde-ficam-os-dados}

- **Hazina ya ndani:** kila toleo liko kwenye `local.sqlite3`, thamani ikiwa imesimbwa kwa XChaCha20-Poly1305. Ufunguo nasibu wa biti 256 uko kwenye kiweka funguo cha mfumo.
- **AWS:** vigezo viko kwenye Parameter Store kama `SecureString`. VaultCenter hukagua akaunti kupitia STS kabla ya kufikia SSM. Vigezo vipya hutumia daraja la Standard na ufunguo wa KMS uliowekwa kwa uandishi, au ule wa chaguo-msingi wa SSM.
- **Kwenye kompyuta hii:** SQLite huhifadhi wasifu kwa jina, akaunti, eneo, njia, viungo, matoleo yaliyoonekana, idhini na matukio. Historia huhifadhi hadi matukio 200 kwa kila hazina. Kwenye Linux, folda ya chaguo-msingi ni `~/.local/share/vaultcenter`.
- **Nenosiri la ndani** hulinda dirisha na shughuli zenye hadhi ya juu kwenye terminali. Idhini zinazotumika zinaendelea kufanya kazi dirisha likiwa limefungwa.

Programu iliyoidhinishwa inaweza kusoma na kutuma vigeu inavyopokea. Usafirishaji wa wazi huunda faili ya maandishi matupu. Mipaka kamili iko kwenye [mfumo wa usalama](security.md).
