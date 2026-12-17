# Rilis

VaultCenter mengikuti penomoran versi semantik. Paket setiap versi yang dirilis ada di [halaman rilis GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), dengan berkas `SHA256SUMS`. Versi 0.7.3 dan 0.7.2 dirilis pada 17/12/2026 dan versi 0.7.1 pada 16/12/2026; versi lain di bawah dirilis pada 15/12/2026.

## 0.7.3 {#0-7-3}

Peninjauan pesan aplikasi.

- Pesan antarmuka ditinjau dalam 20 bahasa. Ada kata dengan arti lain, kalimat yang menyatakan kebalikan dari aslinya, dan bagian yang ditulis dalam bahasa baku tetangga, bukan dalam ragam setempat.
- Halaman dokumentasi ini kini selaras dengan label baru dalam 16 bahasa.

Terjemahan ini belum ditinjau oleh penutur asli.

## 0.7.2 {#0-7-2}

Bahasa aplikasi dan MCP App.

- Kartu MCP App kini tampil dalam 50 bahasa aplikasi. Kartu mengikuti bahasa klien AI dan ditulis dari kanan ke kiri dalam bahasa yang memerlukannya.
- Label antarmuka diperbaiki dalam 46 bahasa. Ada kata dengan arti lain yang berasal dari terjemahan mesin, dan satu konsep punya dua atau tiga nama.
- Contoh pada kolom Proyek, perintah `aws login`, berkas `desktop.phc`, dan nomor versi tidak lagi diterjemahkan.

Terjemahan ini belum ditinjau oleh penutur asli. Kartu datang di dalam `vaultcenter`. Setelah memperbarui, mulai ulang klien AI agar proses MCP memuat versi baru.

## 0.7.1 {#0-7-1}

Perbaikan MCP App.

- Kartu peninjauan berfungsi lagi di Claude dan Codex. Pada versi 0.6.0 dan 0.7.0, klien memblokir skrip kartu karena hash-nya di kebijakan keamanan (CSP) sudah usang.
- Kartu kini bernama MCP App dan mengikuti sistem desain aplikasi.
- Uji baru membandingkan hash skrip dengan CSP dan dengan versi yang dirilis, agar cacat ini tidak kembali.

Kartu datang di dalam `vaultcenter`. Setelah memperbarui, mulai ulang klien AI agar proses MCP memuat versi baru.

## 0.7.0 {#0-7-0}

Rotasi dan kredensial sementara.

- Peringatan masa berlaku dan riwayat per kunci di **Brankas lokal → Kunci → Rotasi dan peringatan**.
- Pembuatan berkala rahasia internal yang kompatibel, dengan kebijakan yang disetujui per kunci.
- Rotasi opsional untuk kunci baru akun layanan OpenAI.
- `vaultcenter-session`: sesi AWS STS 15 sampai 60 menit untuk program yang disetujui di terminal.
- Matriks [kapabilitas per penyedia](providers.md).

Otorisasi rotasi dan sesi memerlukan konfirmasi lokal, di luar MCP. Kunci yang diimpor tetap hanya mendapat pengingat.

## 0.6.0 {#0-6-0}

Cadangan otomatis ke S3.

- Layanan opsional untuk Linux yang mengirim salinan terenkripsi baru setiap ada perubahan di brankas.
- Pemasang layanan kini disertakan di RPM, DEB, dan paket lengkap.
- Perbaikan: path yang panjang tidak lagi meluap dari baris kunci dan proyek.

## 0.5.0 {#0-5-0}

Peninjauan lewat obrolan dan sekaligus.

- Kartu MCP App yang membuka peninjauan di aplikasi dan memantau status serta batas waktu permintaan, tanpa menampilkan nilai.
- Peninjauan sekaligus hingga 20 proyek pengembangan dengan satu kata sandi dan satu konfirmasi.
- `vaultcenter-app`: otorisasi program lokal di Linux, terpisah dari MCP.

## 0.4.0 {#0-4-0}

Bahasa dan proyek per folder.

- Antarmuka dalam 50 bahasa, dengan pergantian tanpa jaringan.
- **Pengaturan → Tentang VaultCenter**, dengan versi, lisensi, dan kode sumber.
- Peta proyek pribadi untuk memakai klien MCP yang sama di banyak folder, dengan pendaftaran yang disetujui di aplikasi.

## 0.3.0 {#0-3-0}

Permintaan AI.

- Antrean **Permintaan AI**: agen meminta untuk membuat, menyimpan, mengimpor, atau menautkan, dan Anda menyetujuinya dengan kata sandi dan konfirmasi sistem.
- Permintaan kedaluwarsa dalam 15 menit. Mengubah tautan mencabut otorisasi di lingkungan itu.

## 0.2.0 {#0-2-0}

Brankas lokal sebagai bawaan. Versi internal, tanpa paket yang dirilis.

- Brankas lokal terenkripsi dengan kunci di keyring sistem. AWS menjadi opsional.
- Cadangan portabel yang dilindungi frasa pemulihan.
- Otorisasi lama untuk program nyata kedaluwarsa saat migrasi.

## 0.1.0 {#0-1-0}

Versi pertama: desktop dengan Rust dan Tauri, CLI, dan server MCP untuk mengatur rahasia proyek di AWS Parameter Store.
