---
title: Ilé
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# Kọ́kọ́rọ́ kan fún ọ̀pọ̀ iṣẹ́ àkànṣe, láìsí `.env` tí ó fọ́n káàkiri orí disiki

VaultCenter ń pa àwọn àṣírí ìdàgbàsókè mọ́ sórí kọ̀ǹpútà rẹ, ó ń fi ibi ìpamọ́ kọ́kọ́rọ́ ẹ̀rọ fi pamọ́, ó sì ń fún ẹ̀yà kọ̀ọ̀kan ní iye rẹ̀ fún ètò tí o fàṣẹ sí nìkan. Tí o bá nílò láti pín wọn pẹ̀lú ẹgbẹ́ kan, so AWS Parameter Store mọ́ ọn.

<div class="vc-actions" markdown>
[:lucide-download: Fi sórí ẹ̀rọ](install.md){ .md-button .md-button--primary }
[:lucide-bot: Fi sórí ẹ̀rọ pẹ̀lú AI rẹ](ai-setup.md){ .md-button }
[:lucide-circle-play: Bí a ṣe ń bẹ̀rẹ̀](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![Ojú ìwé àwọn kọ́kọ́rọ́ ti VaultCenter: kọ́kọ́rọ́ OpenAI wà ní ẹ̀yà 2, ó sì ń bọ́ iṣẹ́ àkànṣe méjì, ọ̀kan ti dé ẹ̀yà tuntun, èkejì sì ṣì wà ní ẹ̀yà 1.](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">Ẹ̀yà 0.7.1 · Linux x86-64 · ìwé àṣẹ MIT</span>

## Ohun tí o lè ṣe {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **Àpótí ààbò lórí ẹ̀rọ**

    ---

    Ṣẹ̀dá àwọn kọ́kọ́rọ́, kó `.env` wọlé, kí o sì pa ẹ̀yà kọ̀ọ̀kan mọ́ pẹ̀lú XChaCha20-Poly1305. Ó ń ṣiṣẹ́ láìsí íńtánẹ́ẹ̀tì, kò sì béèrè àkáǹtì níbikíbi.

    [Àpótí ààbò lórí ẹ̀rọ àti ìgbàpadà](local-vault.md)

-   :lucide-folder:{ .lg } **Àwọn iṣẹ́ àkànṣe àti ìsopọ̀**

    ---

    So kọ́kọ́rọ́ kan náà mọ́ ọ̀pọ̀ iṣẹ́ àkànṣe, kọ̀ọ̀kan pẹ̀lú orúkọ àyípadà tí ètò rẹ̀ ń retí, kí o sì rí ẹni tí ó ṣì ń lo ẹ̀yà àtijọ́.

    [Àwọn èrò pàtàkì](concepts.md)

-   :lucide-bot:{ .lg } **Àwọn ìbéèrè AI**

    ---

    Aṣojú náà ń béèrè láti ṣẹ̀dá, fipamọ́, kó wọlé tàbí so kọ́kọ́rọ́ mọ́ nípasẹ̀ MCP. Ìwọ ni o ń fọwọ́ sí i nínú ohun èlò náà, pẹ̀lú ọ̀rọ̀ aṣínà àti ìjẹ́rìí ẹ̀rọ. Iye kọ́kọ́rọ́ kì í kọjá nínú ìfọ̀rọ̀wérọ̀.

    [Àwọn aṣojú àti MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **Pípààrọ̀ kọ́kọ́rọ́ àti ìfitónilétí**

    ---

    Gba ìránnilétí nípa ọjọ́ ìparí, ṣẹ̀dá àwọn àṣírí inú tuntun láti ìgbà dé ìgbà, kí o sì tún àwọn kọ́kọ́rọ́ àkáǹtì iṣẹ́ OpenAI ṣe.

    [Pípààrọ̀ kọ́kọ́rọ́ àti ìfitónilétí](rotation.md)

-   :lucide-cloud:{ .lg } **AWS tí a lè yàn**

    ---

    So ìṣáájú Parameter Store kan mọ́ pròfáìlì, àkáǹtì àti agbègbè kọ̀ọ̀kan, tàbí fún ètò kan ní àkókò AWS tí ó ń parí láàrín ìṣẹ́jú díẹ̀.

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **Afẹyinti ti a fi pamọ́**

    ---

    Ṣẹ̀dá ẹ̀dà tí gbólóhùn ìgbàpadà ń dáàbò bò, àti lórí Linux, fi ẹ̀dà tuntun ránṣẹ́ sí bọ́kẹ́ẹ̀tì S3 rẹ ní gbogbo ìgbà tí ìyípadà bá wà.

    [Afẹyinti àdáṣe sí S3](s3-backup.md)

-   :lucide-terminal:{ .lg } **Tẹ́mínà**

    ---

    CLI `vaultcenter` ń lo àpótí ààbò kan náà pẹ̀lú ohun èlò náà: ó ń kó wọlé, ó ń so mọ́, ó ń ṣàyẹ̀wò àwọn ẹ̀yà, ó sì ń ṣe àwọn iṣẹ́ tí a ti fàṣẹ sí.

    [VaultCenter nínú tẹ́mínà](cli.md)

-   :lucide-languages:{ .lg } **Èdè 50**

    ---

    Ojú ìwé ohun èlò náà ń tẹ̀lé èdè ẹ̀rọ, ó sì ń ṣiṣẹ́ láìsí íńtánẹ́ẹ̀tì. Ìwé yìí ń tẹ̀lé àwọn èdè kan náà.

    [Àwọn èdè](languages.md)

</div>

## Bí ó ṣe ń ṣiṣẹ́ {#como-funciona}

1. **O máa fi kọ́kọ́rọ́ pamọ́ lẹ́ẹ̀kan.** Iye rẹ̀ wà ní ìpamọ́ nínú àpótí ààbò lórí ẹ̀rọ. Kọ́kọ́rọ́ ìfipamọ́ wà nínú ibi ìpamọ́ kọ́kọ́rọ́ ẹ̀rọ, lóde ibi ìpamọ́ dátà.
2. **Iṣẹ́ àkànṣe kọ̀ọ̀kan ń tọ́ka sí i.** Olóòtú gba `MODEL_KEY`, olùṣàkójọ sì gba `API_KEY`, méjèèjì ni a ń kà láti `/local/shared/model`.
3. **Ètò tí a fàṣẹ sí nìkan ló ń gba iye náà.** O máa ṣàyẹ̀wò fáìlì ìṣiṣẹ́, àpò àti àwọn àríyànjiyàn, o máa fàṣẹ sí i, o sì máa ṣe é. Ní ìgbà ìṣiṣẹ́ tó kàn, ètò náà yóò ti gba ẹ̀yà tuntun kọ́kọ́rọ́ náà.

!!! tip "Láìsí ẹ̀rí ìwọlé láti dán an wò"
    Lórí ojú ìwé àkọ́kọ́ ti ohun èlò náà, yan **Gbiyanju pẹlu awọn data ayẹwo**. Ìfihàn náà ń lo àwọn iye àgbéléwò, kì í pe AWS, kì í sì í bẹ̀rẹ̀ ètò kankan. Àwọn ìgbésẹ̀ wà ní [Bí a ṣe ń bẹ̀rẹ̀](quickstart.md#experimentar-com-dados-de-exemplo).

## Kí o tó lò ó pẹ̀lú dátà gidi {#antes-de-usar-com-dados-reais}

A ti dán ẹ̀rọ orí tábìlì náà wò lórí Fedora 44 x86-64. A kò tíì ṣàyẹ̀wò Windows àti macOS. Ètò tí a fàṣẹ sí lè ka kí ó sì gbé àwọn àyípadà tí ó gbà ránṣẹ́, nítorí náà fàṣẹ sí ohun tí o ti ṣàyẹ̀wò nìkan. Ka [àwòṣe ààbò](security.md) kí o tó fi àṣírí iṣẹ́ gidi sínú àpótí ààbò.
