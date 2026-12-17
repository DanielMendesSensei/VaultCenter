# Matoleo

VaultCenter hufuata uwekaji wa matoleo wa kisemantiki. Vifurushi vya kila toleo lililochapishwa viko kwenye [ukurasa wa matoleo wa GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), pamoja na faili ya `SHA256SUMS`. Matoleo ya 0.7.3 na 0.7.2 yalitoka tarehe 17/12/2026 na toleo la 0.7.1 tarehe 16/12/2026; matoleo mengine yaliyo hapa chini yalitoka tarehe 15/12/2026.

## 0.7.3 {#0-7-3}

Ukaguzi wa jumbe za programu.

- Jumbe za kiolesura zimekaguliwa katika lugha 20. Kulikuwa na maneno yenye maana tofauti, sentensi zilizosema kinyume cha asili, na sehemu zilizoandikwa kwa lugha sanifu jirani badala ya lahaja husika.
- Kurasa za nyaraka hizi sasa zinafuata lebo mpya katika lugha 16.

Tafsiri bado hazijakaguliwa na wazungumzaji asilia.

## 0.7.2 {#0-7-2}

Lugha za programu na za MCP App.

- Kadi ya MCP App sasa inaonekana katika lugha 50 za programu. Inafuata lugha ya mteja wa AI na inaandika kutoka kulia kwenda kushoto katika lugha zinazohitaji hivyo.
- Lebo za kiolesura zimerekebishwa katika lugha 46. Kulikuwa na maneno yenye maana tofauti, yaliyotokana na tafsiri ya mashine, na dhana moja ilikuwa na majina mawili au matatu.
- Mfano wa sehemu ya Mradi, amri ya `aws login`, faili ya `desktop.phc` na nambari ya toleo havitafsiriwi tena.

Tafsiri bado hazijakaguliwa na wazungumzaji asilia. Kadi inakuja ndani ya `vaultcenter`. Baada ya kusasisha, anzisha upya mteja wa AI ili mchakato wa MCP upakie toleo jipya.

## 0.7.1 {#0-7-1}

Marekebisho ya MCP App.

- Kadi ya ukaguzi inafanya kazi tena kwenye Claude na Codex. Kwenye matoleo 0.6.0 na 0.7.0, mteja alizuia hati ya kadi kwa sababu heshi yake kwenye sera ya usalama (CSP) ilikuwa imepitwa na wakati.
- Kadi sasa inaitwa MCP App na inafuata mfumo wa usanifu wa programu.
- Jaribio jipya linalinganisha heshi ya hati na CSP na toleo lililochapishwa, ili kasoro isirudi.

Kadi inakuja ndani ya `vaultcenter`. Baada ya kusasisha, anzisha upya mteja wa AI ili mchakato wa MCP upakie toleo jipya.

## 0.7.0 {#0-7-0}

Ubadilishaji wa funguo na vitambulisho vya muda.

- Arifa za muda wa kuisha na historia kwa kila ufunguo kwenye **Hazina ya ndani → Funguo → Ubadilishaji wa ufunguo na arifa**.
- Uzalishaji wa mara kwa mara wa siri za ndani zinazooana, kwa sera iliyoidhinishwa kwa kila ufunguo.
- Ubadilishaji wa hiari wa funguo mpya za akaunti za huduma za OpenAI.
- `vaultcenter-session`: vipindi vya AWS STS vya dakika 15 hadi 60 kwa programu iliyoidhinishwa kwenye terminali.
- Jedwali la [uwezo kwa kila mtoa huduma](providers.md).

Idhini za ubadilishaji na za vipindi zinahitaji uthibitisho wa ndani, nje ya MCP. Funguo zilizoingizwa zinaendelea kuwa na vikumbusho tu.

## 0.6.0 {#0-6-0}

Nakala rudufu ya kiotomatiki kwenye S3.

- Huduma ya hiari kwa Linux inayotuma nakala mpya iliyosimbwa kila hazina inapobadilika.
- Kisakinishi cha huduma sasa kinakuja kwenye RPM, DEB na kifurushi kamili.
- Marekebisho: njia ndefu hazizidi tena upana wa mistari ya funguo na miradi.

## 0.5.0 {#0-5-0}

Ukaguzi kupitia gumzo na kwa pamoja.

- Kadi ya MCP App inayofungua ukaguzi kwenye programu na kufuatilia hali na muda wa ombi, bila kuonyesha thamani.
- Ukaguzi wa pamoja wa hadi miradi 20 ya uundaji kwa nenosiri moja na uthibitisho mmoja.
- `vaultcenter-app`: idhini ya programu za ndani kwenye Linux, tofauti na MCP.

## 0.4.0 {#0-4-0}

Lugha na miradi kwa folda.

- Kiolesura kwa lugha 50, kinachobadilishwa bila mtandao.
- **Mipangilio → Kuhusu VaultCenter**, yenye toleo, leseni na msimbo chanzo.
- Ramani ya faragha ya miradi ya kutumia mteja mmoja wa MCP kwenye folda nyingi, na usajili unaoidhinishwa kwenye programu.

## 0.3.0 {#0-3-0}

Maombi ya AI.

- Foleni ya **Maombi ya AI**: wakala huomba kuzalisha, kuhifadhi, kuingiza au kuunganisha, na wewe unaidhinisha kwa nenosiri na uthibitisho wa mfumo.
- Maombi huisha baada ya dakika 15. Kubadilisha viungo hubatilisha idhini za mazingira hayo.

## 0.2.0 {#0-2-0}

Hazina ya ndani kama chaguo-msingi. Toleo la ndani, bila kifurushi kilichochapishwa.

- Hazina ya ndani iliyosimbwa, ufunguo ukiwa kwenye kiweka funguo cha mfumo. AWS ikawa ya hiari.
- Nakala rudufu inayohamishika iliyolindwa kwa msemo wa urejeshaji.
- Idhini za zamani za programu halisi huisha wakati wa uhamishaji.

## 0.1.0 {#0-1-0}

Toleo la kwanza: desktop ya Rust na Tauri, CLI na seva ya MCP ya kupanga siri za miradi kwenye AWS Parameter Store.
