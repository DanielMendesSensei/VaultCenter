---
title: Brankas lokal
---

# Brankas lokal dan pemulihan

Untuk menghubungkan program pengembangan di Linux, lihat [otorisasi aplikasi lokal](local-apps.md).

## Pembukaan pertama {#primeira-abertura}

Buka VaultCenter di sesi grafis Anda. Kata sandi lokal, minimal 12 karakter, mengatur pembukaan kunci dan operasi yang dilindungi. Sistem operasi menyimpan satu kunci enkripsi acak untuk setiap instalasi. Aplikasi tidak memerlukan pendaftaran, server, atau profil AWS. Akses pertama ke brankas mungkin meminta Anda membuka kunci keyring sesi.

| Sistem | Layanan keyring | Validasi |
| --- | --- | --- |
| Linux | Secret Service lewat sesi D-Bus, seperti GNOME Keyring | Diuji di Fedora |
| macOS | Keychain | Integrasi sudah dikonfigurasi, uji native masih tertunda |
| Windows | Credential Manager | Integrasi sudah dikonfigurasi, uji native masih tertunda |

Jika keyring tidak tersedia, periksa login di sesi grafis, buka kunci keyring, lalu coba lagi. Aplikasi menolak menyimpan nilai tanpa perlindungan. Jika entri keyring yang asli sudah hilang, simpan folder lama dan gunakan cadangan di instalasi lain. Menghapus katalog atau menginstal ulang aplikasi tidak memulihkan kuncinya.

## Membuat salinan {#criar-uma-copia}

1. Pilih **Brankas lokal** dan buka **Pengaturan → Buat salinan cadangan**.
2. Konfirmasikan kata sandi lokal. Pilih frasa pemulihan yang panjang dan unik, minimal 16 karakter, lalu konfirmasikan.
3. Pilih berkas baru dengan ekstensi `.vcbackup`. Simpan salinan di perangkat lain dan frasanya secara terpisah. Perbarui salinan setelah mengganti kunci.
4. Untuk menguji, pulihkan salinan ke brankas yang kosong. Periksa jumlah kunci dan versinya lewat riwayat.

Berkas ini berisi path, nilai, nomor versi, dan tanggal dari semua versi lokal. Yang tidak ikut dalam cadangan: profil AWS, parameter SSM, kunci sistem, pemverifikasi kata sandi, peristiwa, folder, proyek, tautan, dan perintah yang diotorisasi. Gunakan [manifes referensi](cli.md#transportar-apenas-referencias) jika Anda juga perlu memindahkan tautan. Tinjau setiap proyek sebelum mengotorisasi perintah lagi.

## Memulihkan di komputer lain {#recuperar-em-outro-computador}

Atur kata sandi pada instalasi baru. Di layar brankas lokal yang kosong, pilih **Pulihkan salinan cadangan**. Masukkan kata sandi instalasi ini dan frasa yang melindungi salinan. Pilih berkasnya dan konfirmasikan. Pemulihan memeriksa keaslian berkas, mengenkripsi ulang semua versi dengan kunci tujuan, dan menyimpan seluruh kumpulannya dalam satu transaksi. Frasa yang salah, berkas yang rusak, atau brankas yang sudah berisi kunci akan menghentikan operasi.

Jika komputer asal kehilangan akses ke keyring, simpan berkas lama. Anda bisa membuka instalasi lain tanpa menimpanya. Di Linux, pilih direktori baru dan selalu pakai path absolut yang sama setiap kali kembali ke instalasi itu.

```sh
install -d -m 700 "$HOME/.local/share/vaultcenter-recovery"
VAULTCENTER_HOME="$HOME/.local/share/vaultcenter-recovery" vaultcenter-desktop
```

Kata sandi VaultCenter, berkas basis data, atau salinan tanpa frasa tidak cukup untuk memulihkan nilai. Jangan mempublikasikan cadangan, meskipun terenkripsi.

## Salinan otomatis di Linux {#copias-automaticas-no-linux}

[Layanan opsional untuk S3](s3-backup.md) menghasilkan salinan yang bisa dipulihkan dengan frasa yang sama dari rangkaian tersebut. Pengaktifannya memerlukan salinan yang baru, kata sandi lokal, dan otorisasi terpisah di terminal. Layanan ini harus diinstal dan dikonfigurasi secara terpisah.

## Memperbarui dari versi 0.1 {#atualizar-da-versao-0-1}

Aplikasi mempertahankan pendaftaran akun, proyek, referensi, dan kata sandi. Brankas lokal dimulai dalam keadaan kosong. Jika `local` sebelumnya adalah nama akun AWS, aplikasi memilih nama kosong berikutnya, seperti `local-2`. Di CLI, tanpa `-w` yang dipilih selalu brankas perangkat. Path lokal diawali `/local/`.

Pembukaan katalog pertama menghapus persetujuan lama untuk perintah nyata dan membatasi riwayat pada 200 peristiwa terakhir per brankas. Basis data sintetis demo dapat diturunkan izinnya dari 0644 ke 0600. Untuk katalog nyata yang dipulihkan di Linux, aplikasi mensyaratkan folder pribadi pengguna, biasanya 0700, dan berkas pribadi, biasanya 0600. Periksa pemilik dan asal sebuah cadangan sebelum memperbaiki izin. Tautan ke berkas-berkas ini tidak diterima.

## Format versi 1 {#formato-da-versao-1}

Nilai di SQLite memakai XChaCha20-Poly1305 dengan kunci 256 bit dan nonce acak 192 bit untuk setiap penulisan. Autentikasi mengaitkan setiap nilai dengan identitas instalasi, path, versi, dan tanggal. Nama, versi, dan tanggal terlihat di basis data lokal. Verifikasi melindungi catatan yang dibaca, tanpa mencegah orang yang menguasai disk menghapus berkas atau memasang kembali versi lama dari seluruh basis data.

Cadangan hingga 64 MiB diawali `VCBACK01`, salt 16 byte, dan nonce 24 byte. Salt diundi pada setiap cadangan manual dan satu kali untuk setiap rangkaian otomatis. Setiap berkas menerima nonce acak yang baru. Profil Argon2id v19 memakai 64 MiB, tiga iterasi, satu jalur, dan keluaran 32 byte. Seluruh isinya diautentikasi oleh XChaCha20-Poly1305. Aplikasi membuka berkas di memori dan tidak menulis berkas sementara berupa teks biasa.
