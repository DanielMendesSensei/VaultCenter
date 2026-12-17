---
title: Simula
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# Isang key para sa maraming proyekto, walang nagkalat na `.env` sa disk

Iniimbak ng VaultCenter ang mga development secret sa computer mo, naka-encrypt gamit ang keyring ng system, at ibinibigay ang bawat halaga sa programang pinahintulutan mo lang. Kapag kailangan mo itong ibahagi sa isang team, ikonekta ang AWS Parameter Store.

<div class="vc-actions" markdown>
[:lucide-download: I-install](install.md){ .md-button .md-button--primary }
[:lucide-bot: I-install gamit ang AI mo](ai-setup.md){ .md-button }
[:lucide-circle-play: Mga unang hakbang](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![Screen ng mga key ng VaultCenter: nasa bersyon 2 ang OpenAI key at nagpapagana ito ng dalawang proyekto, ang isa ay updated at ang isa ay nasa bersyon 1 pa.](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">Bersyon 0.7.2 · Linux x86-64 · lisensyang MIT</span>

## Ano ang magagawa mo {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **Lokal na vault**

    ---

    Gumawa ng mga key, mag-import ng `.env` at itago ang bawat bersyon gamit ang XChaCha20-Poly1305. Gumagana ito offline at hindi humihingi ng account saanman.

    [Lokal na vault at pagbawi](local-vault.md)

-   :lucide-folder:{ .lg } **Mga proyekto at link**

    ---

    Ikonekta ang iisang key sa maraming proyekto, bawat isa ay may pangalan ng variable na inaasahan ng programa, at tingnan kung sino ang gumagamit pa ng lumang bersyon.

    [Mga konsepto](concepts.md)

-   :lucide-bot:{ .lg } **Mga kahilingan ng AI**

    ---

    Humihiling ang ahente, sa pamamagitan ng MCP, na gumawa, mag-save, mag-import o mag-link ng key. Ikaw ang aaprub sa app, gamit ang password at kumpirmasyon ng system. Hindi kailanman dumadaan sa chat ang halaga.

    [Mga ahente at MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **Pagpapalit at mga alerto**

    ---

    Tumanggap ng paalala sa pag-expire, gumawa ng mga bagong panloob na secret paminsan-minsan at i-renew ang mga key ng service account ng OpenAI.

    [Pagpapalit at mga alerto](rotation.md)

-   :lucide-cloud:{ .lg } **Opsyonal ang AWS**

    ---

    Ikonekta ang isang prefix ng Parameter Store ayon sa profile, account at region, o bigyan ang isang programa ng AWS session na mag-e-expire sa loob ng ilang minuto.

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **Naka-encrypt na backup**

    ---

    Gumawa ng kopyang protektado ng recovery phrase at, sa Linux, magpadala ng bagong kopya sa S3 bucket mo sa bawat pagbabago.

    [Awtomatikong backup sa S3](s3-backup.md)

-   :lucide-terminal:{ .lg } **Terminal**

    ---

    Ginagamit ng `vaultcenter` CLI ang parehong vault ng app: nag-i-import, nag-li-link, sumusuri ng mga bersyon at nagpapatakbo ng mga awtorisadong gawain.

    [VaultCenter sa terminal](cli.md)

-   :lucide-languages:{ .lg } **50 wika**

    ---

    Sinusunod ng interface ang wika ng system at gumagana nang walang network. Sinasaklaw ng dokumentasyong ito ang parehong mga wika.

    [Mga wika](languages.md)

</div>

## Paano ito gumagana {#como-funciona}

1. **Isang beses mo lang itatabi ang key.** Naka-encrypt ang halaga sa lokal na vault. Nasa keyring ng system, labas sa database, ang encryption key.
2. **Tumuturo ang bawat proyekto rito.** Tumatanggap ng `MODEL_KEY` ang editor at ng `API_KEY` ang indexer, parehong binabasa mula sa `/local/shared/model`.
3. **Ang awtorisadong programa lang ang tumatanggap ng halaga.** Susuriin mo ang executable, ang folder at ang mga argumento, pahihintulutan mo, at saka patatakbuhin. Sa susunod na takbo, ang bagong bersyon ng key na ang natatanggap ng programa.

!!! tip "Walang credential para subukan"
    Sa unang screen ng app, piliin ang **Subukan ang sample na data**. Gumagamit ang demo ng mga gawa-gawang halaga, hindi tumatawag sa AWS at hindi nagsisimula ng mga programa. Ang hakbang-hakbang ay nasa [Mga unang hakbang](quickstart.md#experimentar-com-dados-de-exemplo).

## Bago gumamit ng totoong data {#antes-de-usar-com-dados-reais}

Sinubukan ang desktop sa Fedora 44 x86-64. Hindi pa napapatunayan ang Windows at macOS. Mababasa at maipapasa ng isang awtorisadong programa ang mga variable na natatanggap nito, kaya pahintulutan lang ang mga nasuri mo na. Basahin ang [modelo ng seguridad](security.md) bago maglagay ng mga production secret sa vault.
