---
title: Wiwitan
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# Siji kunci kanggo akeh proyek, tanpa `.env` sing kasebar ing disk

VaultCenter nyimpen rahasia pangembangan ing komputer sampeyan, dienkripsi nganggo gantungan kunci sistem, lan mung maringake saben nilai marang program sing wis sampeyan idini. Yen kudu dituduhake marang tim, sambungna AWS Parameter Store.

<div class="vc-actions" markdown>
[:lucide-download: Instal](install.md){ .md-button .md-button--primary }
[:lucide-bot: Instal nganggo AI sampeyan](ai-setup.md){ .md-button }
[:lucide-circle-play: Langkah pisanan](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![Layar kunci VaultCenter: kunci OpenAI ana ing versi 2 lan nyuplai rong proyek, siji wis dianyari lan siji isih ing versi 1.](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">Versi 0.7.1 · Linux x86-64 · lisensi MIT</span>

## Apa sing bisa ditindakake {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **Brankas lokal**

    ---

    Gawe kunci, impor `.env`, lan simpen saben versi nganggo XChaCha20-Poly1305. Bisa digunakake tanpa internet lan ora njaluk akun ing ngendi wae.

    [Brankas lokal lan pemulihan](local-vault.md)

-   :lucide-folder:{ .lg } **Proyek lan gandhengan**

    ---

    Gandhengna kunci sing padha menyang akeh proyek, saben proyek nganggo jeneng variabel sing dibutuhake programe, lan priksa sapa sing isih nganggo versi lawas.

    [Konsep](concepts.md)

-   :lucide-bot:{ .lg } **Panjaluk AI**

    ---

    Agen njaluk gawe, nyimpen, ngimpor, utawa nggandhengake kunci liwat MCP. Sampeyan nyarujuki ing app, nganggo sandhi lan konfirmasi sistem. Nilaine ora tau liwat chat.

    [Agen lan MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **Rotasi lan pangeling**

    ---

    Antuk pangeling kadaluwarsa, gawe rahasia internal anyar kanthi periodik, lan ganti kunci akun layanan OpenAI.

    [Rotasi lan pangeling](rotation.md)

-   :lucide-cloud:{ .lg } **AWS (ora wajib)**

    ---

    Sambungna prefiks Parameter Store miturut profil, akun, lan wilayah, utawa wenehna program sesi AWS sing kadaluwarsa ing sawetara menit.

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **Serep sing dienkripsi**

    ---

    Gawe salinan sing dilindhungi frasa pemulihan lan, ing Linux, kirimna salinan anyar menyang bucket S3 sampeyan saben ana owah-owahan.

    [Serep otomatis menyang S3](s3-backup.md)

-   :lucide-terminal:{ .lg } **Terminal**

    ---

    CLI `vaultcenter` nggunakake brankas sing padha karo app: ngimpor, nggandhengake, mriksa versi, lan mbukak tugas sing wis diidini.

    [VaultCenter ing terminal](cli.md)

-   :lucide-languages:{ .lg } **50 basa**

    ---

    Antarmuka ngetutake basa sistem lan bisa digunakake tanpa internet. Dokumentasi iki ngetutake basa-basa sing padha.

    [Basa](languages.md)

</div>

## Carane makarya {#como-funciona}

1. **Sampeyan nyimpen kunci sapisan.** Nilaine disimpen kanthi dienkripsi ing brankas lokal. Kunci enkripsine ana ing gantungan kunci sistem, ora ing basis data.
2. **Saben proyek nuding menyang kunci iku.** Editor antuk `MODEL_KEY` lan indeksir antuk `API_KEY`, kalorone diwaca saka `/local/shared/model`.
3. **Mung program sing wis diidini sing antuk nilaine.** Sampeyan mriksa file sing bisa dieksekusi, folder, lan argumene, banjur ngidini lan mbukak. Ing eksekusi sabanjure, program iku langsung antuk versi kunci sing anyar.

!!! tip "Tanpa kredensial kanggo nyoba"
    Ing layar pisanan app, pilih **Coba karo data sampel**. Demonstrasi nggunakake nilai fiktif, ora nelpon AWS, lan ora miwiti program. Langkah-langkahe ana ing [Langkah pisanan](quickstart.md#experimentar-com-dados-de-exemplo).

## Sadurunge nggunakake data nyata {#antes-de-usar-com-dados-reais}

Desktop iki wis dites ing Fedora 44 x86-64. Windows lan macOS durung divalidasi. Program sing wis diidini bisa maca lan ngirim variabel sing ditampa, mula idinana mung sing wis sampeyan priksa. Waca [model keamanan](security.md) sadurunge nglebokake rahasia produksi ing brankas.
