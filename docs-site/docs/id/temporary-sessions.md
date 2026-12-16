---
title: Sesi AWS sementara
---

# Sesi AWS sementara untuk tugas lokal

`vaultcenter-session` menyerahkan kredensial sementara kepada program yang dipilih pemilik brankas. Ia memakai profil, akun, dan wilayah dari [ruang kerja AWS yang sudah terhubung](aws.md). Berfungsi lewat terminal, tanpa alat eksekusi di MCP dan tanpa membuat kunci di brankas, di SSM, atau di berkas `.env`.

## Kapan dipakai {#quando-usar}

Gunakan untuk tugas singkat yang hasilnya dapat diverifikasi lewat kode keluar atau efek yang diharapkan pada layanan. Program berjalan di folder saat ini, tanpa masukan standar, keluaran standar, atau keluaran kesalahan. VaultCenter melaporkan kode keluarnya. Jangan pakai untuk layanan yang harus berjalan terus-menerus atau membuka terminal interaktif.

Kompilasi dengan `cargo build --release --locked -p vaultcenter --bin vaultcenter-session`. Contoh memakai nama fiktif. Ganti ruang kerja, peran, dan path dengan program yang terpasang.

### Mengambil peran selama 15 menit {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

Peran harus ada di akun ruang kerja dan mengizinkan principal profil untuk mengambilnya. Pilih peran dengan izin minimum untuk tugas tersebut. [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) menerbitkan sesi baru setelah persetujuan. Pada perintah ini, bawaannya 15 menit dan batasnya 60. Kredensial permanen milik profil boleh menandatangani permintaan ke STS, tetapi tidak pernah diserahkan kepada program. Tidak ada pembuatan peran atau perubahan kebijakan IAM.

### Memakai ulang sisa waktu sesi profil {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

Tanpa `--role-arn`, profil harus menyediakan kredensial sementara dengan token, masa berlaku yang diketahui, dan sisa validitas antara 30 detik dan 60 menit. Jika sesi SSO berlaku lebih lama, gunakan peran dengan durasi lebih pendek. Perintah tidak membuka peramban, tidak memperbarui login secara interaktif, dan tidak menerima kredensial permanen sebagai alternatif.

## Yang perlu diperiksa sebelum menyetujui {#o-que-conferir-antes-de-aprovar}

1. Tinjau akun, profil, wilayah, peran atau mode sesi, folder, berkas eksekusi, SHA-256, dan argumennya. Jangan menaruh rahasia di argumen. Argumen muncul di peninjauan dan dapat tersimpan di riwayat terminal.
2. Ketik `EXECUTAR` dan kata sandi lokal VaultCenter. Peninjauan kedaluwarsa dalam lima menit dan berlaku satu kali. Program diperiksa lagi sebelum dimulai. Eksekusi baru memerlukan otorisasi lain.
3. Periksa kode keluarnya. Peristiwa `awsSession` mencatat ruang kerja, wilayah, waktu, dan hasil setelah percobaan, tanpa argumen atau nilai kredensial.

Klien memanggil [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html) untuk memastikan akun asal. Bila ada peran, ia juga memverifikasi identitas sesi baru dengan kredensial yang diterbitkan. Akun yang berbeda, peran yang tidak cocok, token yang tidak ada, kunci permanen, masa berlaku yang tidak diketahui, atau durasi di luar rentang akan menghentikan operasi.

Program menerima `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `AWS_REGION`, dan `AWS_DEFAULT_REGION` dalam lingkungan bersih. Pencarian metadata EC2 dan penggantian endpoint lewat konfigurasi dinonaktifkan. Profil asal dan kunci lain di brankas tidak disuntikkan. Peluncur membatasi waktu tunggu pada sisa masa sesi dan mencoba mengakhiri tugas saat batas itu tercapai. Kedaluwarsa yang efektif diterapkan oleh AWS.

**Program dan turunannya dapat memakai atau menyalin kredensial.** Jalankan hanya kode tepercaya. Peninjauan berkas eksekusi tidak memeriksa dependensi, skrip yang diteruskan sebagai argumen, atau akses yang dilakukan program itu sendiri. Awalan SSM ruang kerja membatasi operasi VaultCenter, bukan izin sesi di IAM. Mengakhiri tugas tidak mencabut sesi di AWS. Kredensial bisa tetap valid sampai kedaluwarsa.

## Amazon Bedrock {#amazon-bedrock}

Program yang memakai SDK AWS dengan autentikasi SigV4 dapat memakai sesi di atas, selama peran mengizinkan operasi dan modelnya. Klien yang memerlukan `AWS_BEARER_TOKEN_BEDROCK` membutuhkan format lain. AWS menyediakan [pembuat token singkat resmi untuk Bedrock](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html) bagi Python, JavaScript, dan Java. Konsumen yang kompatibel dapat memanggil pembuat itu di memori dari sesi sementara. Token mewarisi izin principal dan berakhir paling lambat bersama sesi asal. VaultCenter tidak mengonversi kunci permanen Bedrock dan tidak menyimpan token yang dihasilkan.
