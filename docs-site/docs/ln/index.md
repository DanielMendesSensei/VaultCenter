---
title: Ebandeli
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# Fungola moko mpo na misala ebele, na `.env` te ekosala mobulu na disque

VaultCenter ebombaka bisekele ya mosala na komputɛr na yo, ebombami na lisungi ya chaveiro ya système, mpe epesaka ntalo moko na moko kaka na programɛ oyo opesi ndingisa. Ntango olingi kokabola yango na etuluku, kangisá AWS Parameter Store.

<div class="vc-actions" markdown>
[:lucide-download: Kotia](install.md){ .md-button .md-button--primary }
[:lucide-bot: Kotia na lisungi ya AI na yo](ai-setup.md){ .md-button }
[:lucide-circle-play: Mikano ya liboso](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![Ecran ya bafungola ya VaultCenter: fungola ya OpenAI ezali na kopi ya 2 mpe epesaka nguya na misala mibale, moko ebongisami mpe mosusu ezali naino na kopi ya 1.](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">Kopi 0.7.1 · Linux x86-64 · lisansi MIT</span>

## Biloko oyo okoki kosala {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **Esika ya kobomba bafungola**

    ---

    Salá bafungola, tinda dossier `.env` mpe bomba kopi nyonso na XChaCha20-Poly1305. Esalaka na internet te, mpe esɛngi compte na esika moko te.

    [Esika ya kobomba bafungola mpe kozongisa](local-vault.md)

-   :lucide-folder:{ .lg } **Misala mpe baliyanganisi**

    ---

    Kangisá fungola moko na misala ebele, mosala na mosala na nkombo ya variable oyo programɛ ezali kozela, mpe tala nani azali naino kosalela kopi ya kala.

    [Maloba ya ntina](concepts.md)

-   :lucide-bot:{ .lg } **Masɛngi ya AI**

    ---

    Ajɛnti asɛngaka kosala, kobomba, kotinda to kokangisa fungola na nzela ya MCP. Yo ondimaka na app, na mot de passe mpe ndimisi ya système. Ntalo eleki na lisolo ata mbala moko te.

    [Bajɛnti mpe MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **Mbongwana ya fungola mpe mayebisi**

    ---

    Zwá bokundoli ya ntango ekosila, salá bisekele ya sika ya kati ntango na ntango, mpe bongolá bafungola ya compte ya service ya OpenAI.

    [Kobongola fungola mpe mayebisi](rotation.md)

-   :lucide-cloud:{ .lg } **AWS, soki olingi**

    ---

    Kangisá préfixe ya Parameter Store na profil, compte mpe région, to pesá programɛ session ya AWS oyo esilaka na miniti mwa moke.

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **Sauvegarde ebombami na kobomba mabombi**

    ---

    Salá kopi oyo ebatelami na liloba ya kozongisa, mpe na Linux, tindá kopi ya sika na bucket S3 na yo mbala nyonso oyo likambo ebongwani.

    [Sauvegarde ya otomatikɛ na S3](s3-backup.md)

-   :lucide-terminal:{ .lg } **Terminal**

    ---

    CLI `vaultcenter` esalelaka kofre moko na app: etindaka, ekangisaka, etalaka kopi mpe esalaka misala oyo endimami.

    [VaultCenter na terminal](cli.md)

-   :lucide-languages:{ .lg } **Minɔkɔ 50**

    ---

    Interface elandaka lokota ya système mpe esalaka na internet te. Mikanda oyo elandaka minɔkɔ yango moko.

    [Minɔkɔ](languages.md)

</div>

## Ndenge esalaka {#como-funciona}

1. **Obombaka fungola mbala moko.** Ntalo ebombami na kofre ya komputɛr na yo, na kobomba mabombi. Fungola ya kobomba mabombi ezali na chaveiro ya système, libanda ya base de données.
2. **Mosala na mosala emonisaka yango.** Éditɛr ezwaka `MODEL_KEY` mpe indexɛr ezwaka `API_KEY`, nyonso bakotángaka yango na `/local/shared/model`.
3. **Programɛ oyo endimami kaka ezwaka ntalo.** Yo otalaka fichier ya kosala, folda mpe ba argument, ondimaka mpe osalaka yango. Na mbala oyo ekoya, programɛ ezwi kopi ya sika ya fungola.

!!! tip "Ba compte te mpo na komeka"
    Na ecran ya liboso ya app, poná **Meká kosalela ba données**. Démo esalelaka ntalo ya lokuta, ebengi AWS te mpe ebandisi programɛ te. Matambi ezali na [Mikano ya liboso](quickstart.md#experimentar-com-dados-de-exemplo).

## Liboso ya kosalela na makambo ya solo {#antes-de-usar-com-dados-reais}

Desktop ekomekaki na Fedora 44 x86-64. Windows mpe macOS etalelami naino te. Programɛ oyo endimami ekoki kotanga mpe kotinda ba variable oyo ezwi, yango wana ndima kaka oyo otalaki. Tángá [motuya ya libateli](security.md) liboso ya kotia bisekele ya production na kofre.
