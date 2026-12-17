---
title: Mwanzo
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# Ufunguo mmoja kwa miradi mingi, bila `.env` zilizotawanyika kwenye diski

VaultCenter huhifadhi siri za uundaji wa programu kwenye kompyuta yako, zikiwa zimesimbwa kwa fiche na kiweka funguo cha mfumo, na humpa kila thamani programu uliyoiruhusu pekee. Unapohitaji kushiriki na timu, unganisha AWS Parameter Store.

<div class="vc-actions" markdown>
[:lucide-download: Sakinisha](install.md){ .md-button .md-button--primary }
[:lucide-bot: Sakinisha kwa msaada wa AI yako](ai-setup.md){ .md-button }
[:lucide-circle-play: Hatua za kwanza](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![Skrini ya funguo ya VaultCenter: ufunguo wa OpenAI uko kwenye toleo la 2 na unaendesha miradi miwili, mmoja ukiwa umesasishwa na mwingine bado uko kwenye toleo la 1.](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">Toleo 0.7.2 · Linux x86-64 · leseni ya MIT</span>

## Unachoweza kufanya {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **Hazina ya ndani**

    ---

    Unda funguo, ingiza `.env` na uhifadhi kila toleo kwa XChaCha20-Poly1305. Inafanya kazi bila mtandao na haihitaji akaunti popote.

    [Hazina ya ndani na urejeshaji](local-vault.md)

-   :lucide-folder:{ .lg } **Miradi na viungo**

    ---

    Unganisha ufunguo uleule na miradi mingi, kila mmoja ukiwa na jina la kigeu ambalo programu inatarajia, kisha uone ni nani bado anatumia toleo la zamani.

    [Dhana](concepts.md)

-   :lucide-bot:{ .lg } **Maombi ya AI**

    ---

    Wakala huomba kuzalisha, kuhifadhi, kuingiza au kuunganisha ufunguo kupitia MCP. Unaidhinisha kwenye programu, kwa nenosiri na uthibitisho wa mfumo. Thamani haipiti kwenye mazungumzo kamwe.

    [Mawakala na MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **Ubadilishaji wa ufunguo na arifa**

    ---

    Pokea vikumbusho vya muda wa kuisha, zalisha siri mpya za ndani mara kwa mara, na ubadilishe funguo za akaunti za huduma za OpenAI.

    [Ubadilishaji wa ufunguo na arifa](rotation.md)

-   :lucide-cloud:{ .lg } **AWS si lazima**

    ---

    Unganisha kiambishi cha Parameter Store kwa wasifu, akaunti na eneo, au mpe programu kipindi cha AWS kinachoisha baada ya dakika chache.

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **Nakala rudufu iliyosimbwa**

    ---

    Tengeneza nakala iliyolindwa kwa msemo wa urejeshaji na, kwenye Linux, tuma nakala mpya kwenye bucket yako ya S3 kila kunapokuwa na mabadiliko.

    [Nakala rudufu ya kiotomatiki kwenye S3](s3-backup.md)

-   :lucide-terminal:{ .lg } **Terminali**

    ---

    CLI ya `vaultcenter` hutumia hazina ileile ya programu: huingiza, huunganisha, hukagua matoleo na huendesha kazi zilizoidhinishwa.

    [VaultCenter kwenye terminali](cli.md)

-   :lucide-languages:{ .lg } **Lugha 50**

    ---

    Kiolesura hufuata lugha ya mfumo na hufanya kazi bila mtandao. Nyaraka hizi zinapatikana kwa lugha zilezile.

    [Lugha](languages.md)

</div>

## Jinsi inavyofanya kazi {#como-funciona}

1. **Unahifadhi ufunguo mara moja.** Thamani inabaki imesimbwa kwenye hazina ya ndani. Ufunguo wa usimbaji unakaa kwenye kiweka funguo cha mfumo, nje ya hifadhidata.
2. **Kila mradi unauelekeza.** Kihariri hupokea `MODEL_KEY` na kiorodheshaji hupokea `API_KEY`, vyote vikisomwa kutoka `/local/shared/model`.
3. **Programu iliyoidhinishwa pekee ndiyo hupokea thamani.** Unakagua faili inayotekelezwa, folda na hoja, unaidhinisha, kisha unaiendesha. Katika utekelezaji unaofuata programu tayari hupokea toleo jipya la ufunguo.

!!! tip "Bila vitambulisho vya kujaribu"
    Kwenye skrini ya kwanza ya programu, chagua **Jaribu kwa data ya mfano**. Onyesho hutumia thamani za kubuni, haliiti AWS na haliwashi programu. Hatua kwa hatua ziko kwenye [Hatua za kwanza](quickstart.md#experimentar-com-dados-de-exemplo).

## Kabla ya kutumia na data halisi {#antes-de-usar-com-dados-reais}

Programu ya desktop ilijaribiwa kwenye Fedora 44 x86-64. Windows na macOS bado hazijathibitishwa. Programu iliyoidhinishwa inaweza kusoma na kutuma vigeu inavyopokea, kwa hivyo idhinisha tu kile ulichokikagua. Soma [mfumo wa usalama](security.md) kabla ya kuweka siri za uzalishaji kwenye hazina.
