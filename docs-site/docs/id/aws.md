---
title: AWS Parameter Store
---

# AWS Parameter Store

Brankas lokal sudah cukup bagi yang bekerja sendirian. Untuk berbagi kunci dengan tim, hubungkan awalan AWS Systems Manager Parameter Store. VaultCenter bekerja dengan parameter hierarkis bertipe `SecureString` dan tidak pernah memindahkan nilai antara brankas lokal dan AWS.

## Menghubungkan lewat aplikasi {#conectar-pelo-app}

1. Konfigurasikan profil AWS CLI v2 dengan [akses terbatas pada awalan proyek](#exemplo-de-politica-de-leitura). Buka pemilih brankas dan pilih untuk menghubungkan akun. Pilih profil dan wilayahnya.
2. Periksa akun yang diidentifikasi STS. Beri nama pada brankas dan tentukan folder, misalnya `/equipe/dev`. Gunakan brankas yang berbeda untuk akun pribadi dan akun organisasi.
3. Di **Kunci**, pilih parameter yang sudah ada atau buat `SecureString`. Di **Proyek**, daftarkan folder dan lingkungannya. Gunakan **Tautkan** untuk mengaitkan path dengan nama yang diharapkan program.
4. Untuk bermigrasi dari sebuah berkas, buka **Impor berkas .env**. Tinjau nama, duplikat, dan tujuannya. Berkas aslinya dipertahankan, dan impor menolak menimpa nilai yang berbeda.
5. Otorisasi perintah tepercaya dan jalankan. Proses menerima variabel di lingkungannya dan, pada eksekusi berikutnya, versi yang sudah diperbarui.

Satu parameter dapat melayani lebih dari satu proyek di brankas yang sama.

| Proyek | Variabel yang diterima | Asal di SSM |
| --- | --- | --- |
| Editor | `MODEL_KEY` | `/equipe/dev/shared/model` |
| Pengindeks | `API_KEY` | `/equipe/dev/shared/model` |

Perbandingan duplikat bersifat opsional dan berlangsung di memori. Pencarian kunci yang biasa hanya mengambil metadata. Riwayat memungkinkan pemulihan versi sebelumnya sebagai versi baru. Pergantian di SSM tidak menerbitkan atau mencabut kunci di penyedia eksternal. Langkah yang sama lewat terminal ada di [VaultCenter di terminal](cli.md#conectar-uma-conta).

## Menemukan parameter di konsol {#encontrar-os-parametros-no-console}

Parameter Store adalah bagian dari AWS Systems Manager (SSM). Di [konsol Systems Manager](https://console.aws.amazon.com/systems-manager/parameters/), pilih akun dan wilayah yang sama dengan brankas, lalu buka **Parameter Store**.

## Profil {#perfis}

Gunakan identitas pengembangan dengan izin terbatas. Untuk IAM Identity Center, konfigurasikan profil dengan `aws configure sso` dan perbarui sesi dengan `aws sso login --profile equipe-dev`. Profil login lewat konsol memakai `aws login --profile equipe-dev` bila kompatibel dengan instalasi AWS CLI v2 Anda.

Desktop memakai AWS CLI di `PATH` untuk mendaftar profil dan membuka proses login. SDK Rust menyelesaikan profil yang dipilih dan memeriksa akun lewat STS. Profil yang bergantung pada `credential_process` tidak didukung. Gunakan wilayah komersial dari partisi `aws`. Endpoint STS dan SSM ditentukan oleh aplikasi. Jangan memakai endpoint kustom atau wilayah Tiongkok.

## Contoh kebijakan baca {#exemplo-de-politica-de-leitura}

Contoh ini memakai akun fiktif. Sesuaikan wilayah, akun, dan awalan sebelum memberikan izin. Mulailah di lingkungan uji. Periksa izin yang sudah diberikan oleh kebijakan lain.

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Sid": "ListMetadataInRegion",
      "Effect": "Allow",
      "Action": "ssm:DescribeParameters",
      "Resource": "*",
      "Condition": { "StringEquals": { "aws:RequestedRegion": "us-east-1" } }
    },
    {
      "Sid": "ReadOnlyProjectParameters",
      "Effect": "Allow",
      "Action": ["ssm:GetParameter"],
      "Resource": "arn:aws:ssm:us-east-1:123456789012:parameter/equipe/dev/*"
    }
  ]
}
```

Aksi [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) memerlukan `Resource: "*"`. Meskipun layar menyaring hasilnya, izin ini memungkinkan metadata parameter lain di wilayah itu dibaca dari luar aplikasi. Jangan menaruh rahasia di nama atau deskripsi. Jika nama-nama itu sendiri perlu diisolasi, pisahkan akunnya.

- Untuk melihat dan memulihkan versi, tambahkan `ssm:GetParameterHistory` ke blok kedua. Izin ini juga dapat mengungkap versi saat ini. Perlakukan sebagai akses baca terhadap rahasia.
- Untuk membuat, mengimpor, memperbarui, atau memulihkan, tambahkan `ssm:PutParameter` ke blok kedua. Verifikasi penulisan memerlukan akses baca. Tidak ada alur yang memerlukan izin hapus.
- Perbandingan dan eksekusi memakai `GetParameter` satu per satu. Tidak perlu membuka `GetParametersByPath`, atau akses luas ke semua path.
- Untuk parameter yang dilindungi kunci KMS yang dikelola pelanggan, periksa juga kebijakan kunci tersebut. Batasi izin pada kunci yang benar. Pembacaan memerlukan `kms:Decrypt`, penulisan Standard memakai `kms:Encrypt`, dan penulisan tingkat lanjut memakai `kms:GenerateDataKey`. Lihat [dokumentasi enkripsi Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html).
- Parameter baru memakai tingkat Standard. Untuk mewajibkan kunci sendiri pada penulisan, masukkan ARN lengkap kunci KMS saat menghubungkan ruang kerja, atau gunakan `connect --kms-key-id ARN`. Kunci harus milik wilayah dan akun yang dipilih. Jika ARN tidak ada, bawaan pembuatannya adalah `alias/aws/ssm`. Pembaruan mempertahankan kunci dan tingkat yang sudah ada dan ditolak jika pengenalnya berbeda dari ARN yang diwajibkan. Opsi ini tidak memigrasikan parameter yang sudah ada dan tidak membatasi pembacaan lewat KMS. Terapkan pembatasan baca lewat IAM dan kebijakan kunci. Batas penulisan aplikasi adalah 4096 byte.

Aplikasi tidak membuat pengguna, mengubah kebijakan IAM, memberi akses lintas akun, atau menyediakan kunci KMS. Tinjau [panduan akses Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html) sebelum mengaktifkan penulisan.
