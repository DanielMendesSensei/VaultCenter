---
title: Beranda
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# Satu kunci untuk banyak proyek, tanpa `.env` berserakan di disk

VaultCenter menyimpan rahasia pengembangan di komputer Anda, dienkripsi oleh keyring sistem, dan hanya menyerahkan setiap nilai kepada program yang Anda otorisasi. Saat perlu berbagi dengan tim, hubungkan AWS Parameter Store.

<div class="vc-actions" markdown>
[:lucide-download: Instal](install.md){ .md-button .md-button--primary }
[:lucide-bot: Instal dengan AI Anda](ai-setup.md){ .md-button }
[:lucide-circle-play: Langkah pertama](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![Layar kunci VaultCenter: kunci OpenAI berada di versi 2 dan melayani dua proyek, satu sudah diperbarui dan satu lagi masih di versi 1.](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">Versi 0.7.3 · Linux x86-64 · lisensi MIT</span>

## Apa yang bisa dilakukan {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **Brankas lokal**

    ---

    Buat kunci, impor berkas `.env`, dan simpan setiap versi dengan XChaCha20-Poly1305. Berfungsi secara offline dan tidak meminta akun di mana pun.

    [Brankas lokal dan pemulihan](local-vault.md)

-   :lucide-folder:{ .lg } **Proyek dan tautan**

    ---

    Hubungkan satu kunci yang sama ke beberapa proyek, masing-masing dengan nama variabel yang diharapkan programnya, dan lihat siapa yang masih memakai versi lama.

    [Konsep](concepts.md)

-   :lucide-bot:{ .lg } **Permintaan AI**

    ---

    Agen meminta untuk membuat, menyimpan, mengimpor, atau menautkan kunci lewat MCP. Anda menyetujuinya di aplikasi, dengan kata sandi dan konfirmasi sistem. Nilainya tidak pernah lewat di obrolan.

    [Agen dan MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **Rotasi dan peringatan**

    ---

    Terima pengingat masa berlaku, buat rahasia internal baru secara berkala, dan perbarui kunci akun layanan OpenAI.

    [Rotasi dan peringatan](rotation.md)

-   :lucide-cloud:{ .lg } **AWS opsional**

    ---

    Hubungkan awalan Parameter Store per profil, akun, dan wilayah, atau serahkan kepada program sesi AWS yang kedaluwarsa dalam hitungan menit.

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **Cadangan terenkripsi**

    ---

    Buat salinan yang dilindungi frasa pemulihan dan, di Linux, kirim salinan baru ke bucket S3 Anda setiap kali ada perubahan.

    [Cadangan otomatis ke S3](s3-backup.md)

-   :lucide-terminal:{ .lg } **Terminal**

    ---

    CLI `vaultcenter` memakai brankas yang sama dengan aplikasi: mengimpor, menautkan, memeriksa versi, dan menjalankan tugas yang sudah diotorisasi.

    [VaultCenter di terminal](cli.md)

-   :lucide-languages:{ .lg } **50 bahasa**

    ---

    Antarmuka mengikuti bahasa sistem dan berfungsi tanpa jaringan. Dokumentasi ini mengikuti bahasa yang sama.

    [Bahasa](languages.md)

</div>

## Cara kerjanya {#como-funciona}

1. **Anda menyimpan kunci satu kali.** Nilainya terenkripsi di brankas lokal. Kunci enkripsinya berada di keyring sistem, di luar basis data.
2. **Setiap proyek menunjuk ke kunci itu.** Editor menerima `MODEL_KEY` dan pengindeks menerima `API_KEY`, keduanya dibaca dari `/local/shared/model`.
3. **Hanya program yang diotorisasi yang menerima nilainya.** Anda memeriksa berkas yang dieksekusi, folder, dan argumennya, lalu mengotorisasi dan menjalankannya. Pada eksekusi berikutnya, program sudah menerima versi kunci yang baru.

!!! tip "Tanpa kredensial untuk mencoba"
    Di layar pertama aplikasi, pilih **Coba dengan data contoh**. Demo memakai nilai fiktif, tidak memanggil AWS, dan tidak menjalankan program. Langkah demi langkahnya ada di [Langkah pertama](quickstart.md#experimentar-com-dados-de-exemplo).

## Sebelum dipakai dengan data nyata {#antes-de-usar-com-dados-reais}

Versi desktop diuji di Fedora 44 x86-64. Windows dan macOS belum divalidasi. Program yang diotorisasi dapat membaca dan meneruskan variabel yang diterimanya, jadi otorisasi hanya program yang sudah Anda periksa. Baca [model keamanan](security.md) sebelum menaruh rahasia produksi di brankas.
