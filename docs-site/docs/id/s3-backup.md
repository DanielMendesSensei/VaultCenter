---
title: Cadangan ke S3
---

# Cadangan portabel ke S3 dari Linux

Layanan ini mengikuti brankas lokal selama pengguna masuk. Setelah penulisan di SQLite, layanan menunggu dua detik, membandingkan keadaan dengan pengiriman terakhir yang terkonfirmasi, dan membuat salinan bila ada perubahan. Pemeriksaan juga berjalan setelah login dan kira-kira setiap lima menit. Perubahan yang cepat dapat menghasilkan satu salinan dengan beberapa versi kunci.

Berkasnya tetap berformat `VCBACK01`. Gunakan frasa pemulihan yang sama dengan salinan yang Anda pilih saat mengaktifkan rangkaian ini. Untuk memulihkan, unduh versi yang diinginkan dan buka **Pulihkan salinan cadangan** di brankas yang kosong. Salinan berisi referensi, nilai, dan riwayat versi. Manifes proyek dan izin eksekusi disimpan terpisah. Layanan tidak menyalin basis data SQLite, data autentikasi, atau entri keyring ke AWS.

## Instalasi pertama {#primeira-instalacao}

Konfigurasi ini opsional. Pemasang tidak membuat akun, bucket, atau pengguna IAM. Ia memakai brankas lokal bawaan di sesi grafis Linux dengan systemd pengguna dan Secret Service yang terbuka kuncinya. Jika mesin sudah memiliki layanan ini, periksa statusnya di bagian [Operasi](#operacao-no-computador-configurado). Jangan mengulang instalasi di atas konfigurasi yang ada.

1. Di VaultCenter, buat salinan portabel terbaru dan periksa pemulihannya di brankas yang kosong. Simpan frasanya secara terpisah. Sampai konfigurasi selesai, hindari mengedit kunci.
2. Di akun AWS tujuan, siapkan bucket S3 serbaguna yang privat, dengan ACL nonaktif, semua pemblokiran akses publik, SSE-S3, dan [pembuatan versi aktif](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html). Tunggu 15 menit setelah mengaktifkan pembuatan versi untuk pertama kalinya. Gunakan nama tanpa titik. Objek `portable/VaultCenter.vcbackup` harus kosong. Gunakan bucket yang berbeda untuk setiap brankas.
3. Buat pengguna IAM khusus untuk pengiriman, tanpa path kustom, login konsol, grup, atau izin lain. Ganti `meu-bucket-de-backup` di bawah dengan nama yang Anda pilih dan pasang kebijakannya ke pengguna. Buat kunci akses khusus dan bersiaplah mengetiknya di terminal. Jangan memakai kredensial administratif.

```json
{
  "Version": "2012-10-17",
  "Statement": [{
    "Effect": "Allow",
    "Action": "s3:PutObject",
    "Resource": "arn:aws:s3:::meu-bucket-de-backup/portable/VaultCenter.vcbackup",
    "Condition": {
      "Bool": { "aws:SecureTransport": "true" },
      "StringEquals": { "s3:x-amz-server-side-encryption": "AES256" }
    }
  }]
}
```

4. Pastikan Anda memiliki Python 3.11 atau lebih baru, `/usr/bin/secret-tool`, `/usr/bin/systemctl`, dan AWS CLI v2 di `~/.local/bin/aws`. Jika Anda sudah memakai AWS CLI v2 di path lain, buat tautan ke berkas eksekusi itu di lokasi yang diharapkan. Gunakan akun Linux yang sama dengan pemilik brankas, tanpa `sudo`.
5. Dengan RPM atau DEB terpasang, masuk ke `/usr/lib/vaultcenter`. Dengan paket lengkap `.tar.gz`, masuk ke folder hasil ekstraksi yang berisi `bin/` dan `scripts/`. Jalankan perintah di bawah di Bash. Empat bidang pertama mengidentifikasi tujuan. Tidak satu pun dari bidang itu adalah ID kunci akses.

```bash
read -r -p 'Nome do bucket S3: ' bucket
read -r -p 'Número da conta AWS (12 dígitos): ' account
read -r -p 'Região do bucket: ' region
read -r -p 'Nome do usuário IAM exclusivo: ' uploader
read -r -p 'Caminho absoluto do backup portátil: ' backup
python3 -I -B scripts/install-portable-s3.py \
  --bucket "$bucket" --account "$account" --region "$region" \
  --user "$uploader" --backup "$backup"
```

Periksa tujuannya, ketik `ATIVAR`, lalu berikan kata sandi lokal dan frasa salinan di kolom tersembunyi. Setelah itu, ketik ID dan kunci rahasia akses IAM di dua kolom tersembunyi milik pemasang. Jangan pernah menaruh nilai-nilai itu di baris perintah. Pengiriman pertama memakai salinan yang sudah diperiksa itu sendiri. Pemantau baru diaktifkan setelah S3 mengonfirmasi penulisan.

Jika pemasang menunjukkan bahwa instalasi bisa dilanjutkan, ulangi perintah dengan parameter yang sama dan `--resume` pada distribusi yang sama. Jika objek sudah ada tanpa tanda terima lokal, periksa versi dan berkasnya di AWS sebelum percobaan baru apa pun. Pengiriman pertama tidak pernah mengganti objek yang sudah ada.

## Otorisasi dan batasan {#autorizacao-e-limites}

- Otorisasi bersifat lokal dan berdiri sendiri, terpisah dari MCP. Perintah `vaultcenter-backup enable` meminta konfirmasi di terminal, kata sandi lokal, dan frasa dari cadangan yang sudah diuji. Ia mengautentikasi berkas dan membandingkan isinya dengan brankas sebelum mengotorisasi.
- Rangkaian ini memakai salt Argon2id baru. VaultCenter hanya menyimpan salt dan kunci turunan rangkaian, terenkripsi oleh kunci sistem dan terikat pada identitas brankas dan tujuan S3. Setiap berkas memakai nonce acak 192 bit dan XChaCha20-Poly1305. Kata sandi dan frasa pemulihan berada di luar konfigurasi.
- Kunci turunan memungkinkan salinan otomatis dari rangkaian itu dibuka. Lindungi sesi lokal dan keyring. Proses yang membuat berkas harus mengakses nilai di memori. Integrasi S3 menerima berkas yang sudah terenkripsi.
- Otorisasi berlaku sampai dicabut. Membuat cadangan manual baru atau mengganti kata sandi lokal tidak mengubah frasa rangkaian otomatis. Untuk mengganti frasa, cabut aksesnya dan otorisasi rangkaian baru dengan salinan terbaru dari brankas yang sama. Versi lama tetap memerlukan frasa yang menghasilkannya.
- Pengirim memakai kredensial khusus di Secret Service dan deskriptor anonim tersegel untuk AWS CLI. Ia tidak memakai profil administratif mesin. Otorisasi IAM yang diperlukan adalah `s3:PutObject` pada objek `portable/VaultCenter.vcbackup`, dengan HTTPS dan SSE-S3 AES256. Jangan memberi izin baca, daftar, atau hapus kepada pengirim. Pemulihan memerlukan login terpisah dengan izin baca.
- Gunakan bucket privat, dengan ACL nonaktif, pembuatan versi aktif, dan pemblokiran akses publik. Sistem memeriksa akun dan pengguna lewat STS, pemilik bucket yang diharapkan, respons checksum SHA-256, dan pengenal versi. Berkas dan tanda terima lokal diperbarui hanya setelah S3 mengonfirmasi. Respons yang hilang dapat menyebabkan versi baru saat pengiriman ulang.
- Pembuatan versi menyimpan generasi sebelumnya. Orang dengan kuasa administratif masih dapat menghapusnya. Layanan tidak memakai Object Lock dan tidak menetapkan kedaluwarsa atau penghapusan otomatis.

## Operasi di komputer yang sudah dikonfigurasi {#operacao-no-computador-configurado}

Perintah bantu `vaultcenter-backup` dikompilasi terpisah di Linux. Instalasi layanan bersifat opsional dan lokal. Aplikasi bawaan tidak mengaktifkan akun AWS dan tidak membuat sumber daya di cloud.

| Komponen | Lokasi |
| --- | --- |
| Perintah otorisasi | `~/.local/bin/vaultcenter-backup` |
| Pembuat dan pengirim | `~/.local/libexec/vaultcenter-backup` dan `~/.local/libexec/vaultcenter-s3.py` |
| Konfigurasi pribadi | `~/.config/vaultcenter-s3/config.json` |
| Salinan terakhir yang terkonfirmasi | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| Tanda terima S3 | `~/.local/state/vaultcenter-s3/latest.json` |
| Unit pengguna | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

Tanda terima mencatat tanggal UTC, jumlah, pengenal versi S3, tujuan, dan digest berkas terenkripsi. Penanda `~/.local/state/vaultcenter-s3/pending` menunjukkan kegagalan pada percobaan terakhir. Saat sesi terbuka, layanan menampilkan notifikasi kegagalan paling banyak sekali per jam. Salinan tanpa perubahan tidak menghasilkan lalu lintas ke AWS.

Untuk memeriksa pemantau dan percobaan terbaru, gunakan

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

Untuk menjeda pengiriman, gunakan

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

Untuk melanjutkan selama otorisasi masih berlaku, gunakan

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

Untuk membatalkan rangkaian, jeda pengiriman dan jalankan `vaultcenter-backup revoke` di terminal lokal. Perintah ini menghapus otorisasi terenkripsi. Cadangan sebelumnya tetap ada. Saat mesin dipensiunkan secara permanen, nonaktifkan juga kredensial khusus di IAM dan hapus entri Secret Service. Mencabut akses lokal tidak membatalkan kredensial jaringan.

## Uji terisolasi {#teste-isolado}

Uji ini memakai folder sementara di memori, keyring lain, dan simulasi API S3 tanpa koneksi jaringan. Memerlukan Linux, Bubblewrap, Secret Service GNOME, D-Bus, Python 3, dan pexpect.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
