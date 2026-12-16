---
title: Farko
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# Maɓalli ɗaya don ayyuka da yawa, ba tare da `.env` a warwatse a faifai ba

VaultCenter yana adana sirran ci gaba a kwamfutarka, an ɓoye su da keyring na tsarin, kuma yana ba da kowace ƙima ga shirin da ka ba izini kaɗai. Idan kana buƙatar raba da ƙungiya, haɗa AWS Parameter Store.

<div class="vc-actions" markdown>
[:lucide-download: Shigar](install.md){ .md-button .md-button--primary }
[:lucide-bot: Shigar da taimakon AI ɗinka](ai-setup.md){ .md-button }
[:lucide-circle-play: Matakan farko](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![Shafin maɓallan VaultCenter: maɓallin OpenAI yana a sigar 2 kuma yana ciyar da ayyuka biyu, ɗaya an sabunta shi, ɗayan kuma yana kan sigar 1.](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">Sigar 0.7.1 · Linux x86-64 · lasisin MIT</span>

## Abin da za ka iya yi {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **Ma'ajiyar sirri ta na'ura**

    ---

    Ƙirƙiri maɓallai, shigo da `.env`, kuma adana kowace sigar da XChaCha20-Poly1305. Yana aiki ba tare da intanet ba, kuma ba ya buƙatar asusu a ko'ina.

    [Ma'ajiyar gida da dawowa](local-vault.md)

-   :lucide-folder:{ .lg } **Ayyuka da haɗe-haɗe**

    ---

    Haɗa maɓalli ɗaya da ayyuka da yawa, kowanne da sunan maɓalli da shirinsa yake tsammani, kuma ka ga waɗanda har yanzu suke amfani da tsohuwar sigar.

    [Ma'anoni](concepts.md)

-   :lucide-bot:{ .lg } **Buƙatun AI**

    ---

    Wakili yana nema ta MCP a ƙirƙira, adana, shigo da ko haɗa maɓalli. Kai kake amincewa a cikin manhajar, da kalmar sirri da tabbatarwar tsarin. Ƙimar ba ta taɓa wucewa ta hira.

    [Wakilai da MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **Sauya maɓalli da faɗakarwa**

    ---

    Karɓi tunatarwar wa'adi, ƙirƙiri sabbin sirran ciki lokaci zuwa lokaci, kuma sabunta maɓallan asusun sabis na OpenAI.

    [Sauya maɓalli da faɗakarwa](rotation.md)

-   :lucide-cloud:{ .lg } **AWS na zaɓi**

    ---

    Haɗa prefix na Parameter Store ta kowace bayanin martaba, asusu da yanki, ko ba wa shiri zaman AWS da yake ƙarewa cikin mintuna.

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **Ajiyar madadin da aka ɓoye**

    ---

    Ƙirƙiri kwafi da jimlar dawowa ke kare shi, kuma a Linux, aika sabon kwafi zuwa bucket ɗin S3 naka duk lokacin da aka sami canji.

    [Ajiyar S3 ta atomatik](s3-backup.md)

-   :lucide-terminal:{ .lg } **Tasha**

    ---

    CLI ɗin `vaultcenter` yana amfani da ma'ajiyar da manhajar ke amfani da ita: yana shigo da, yana haɗawa, yana duba sigogi kuma yana gudanar da ayyukan da aka ba izini.

    [VaultCenter a tasha](cli.md)

-   :lucide-languages:{ .lg } **Harsuna 50**

    ---

    Hanyar sadarwa tana bin harshen tsarin kuma tana aiki ba tare da intanet ba. Waɗannan takardu suna bin harsuna iri ɗaya.

    [Harsuna](languages.md)

</div>

## Yadda yake aiki {#como-funciona}

1. **Kana adana maɓalli sau ɗaya.** Ƙimar tana ɓoye a cikin ma'ajiyar gida. Maɓallin ɓoyewa yana cikin keyring na tsarin, nesa da bayanan.
2. **Kowane aiki yana nuni zuwa gare shi.** Edita yana karɓar `MODEL_KEY`, mai ƙididdiga kuma yana karɓar `API_KEY`, duka ana karanta su daga `/local/shared/model`.
3. **Shirin da aka ba izini kaɗai yake karɓar ƙimar.** Kana duba fayil ɗin da zai gudana, babban fayil da hujjoji, ka ba da izini, ka gudanar. A gudanarwa ta gaba shirin zai karɓi sabuwar sigar maɓallin.

!!! tip "Ba tare da shaidar shiga don gwadawa ba"
    A shafin farko na manhajar, zaɓi **Gwada tare da samfur data**. Demo yana amfani da ƙimomi na ƙirƙira, ba ya kiran AWS kuma ba ya fara shirye-shirye. Ana bayanin matakan a [Matakan farko](quickstart.md#experimentar-com-dados-de-exemplo).

## Kafin amfani da bayanai na gaske {#antes-de-usar-com-dados-reais}

An gwada tebur ɗin a Fedora 44 x86-64. Ba a tabbatar da Windows da macOS ba tukuna. Shirin da aka ba izini zai iya karanta da aika masu canji da yake karɓa, don haka ka ba izini ga abin da ka duba kaɗai. Karanta [samfurin tsaro](security.md) kafin ka sanya sirran samarwa a cikin ma'ajiya.
