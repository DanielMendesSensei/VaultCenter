---
title: Keamanan
---

# Keamanan VaultCenter

VaultCenter tidak memiliki sertifikasi keamanan independen. Uji pemulihan dengan data fiktif sebelum mempercayakan sesuatu pada brankas. Untuk AWS opsional, gunakan identitas pengembangan dengan hak istimewa minimum dan pisahkan akun, lingkungan, dan tim.

## Batas kepercayaan {#limites-de-confianca}

- Gunakan pengguna sistem Anda sendiri, kunci layar, enkripsi disk, dan sesi sementara AWS. Hindari akun root. Aplikasi memercayai sistem operasi, biner yang terpasang, profil AWS, dan integritas folder proyek.
- Antarmuka dan terminal memakai pemverifikasi Argon2id yang sama dengan salt acak dan kata sandi minimal 12 karakter. Jendela terkunci setelah lima menit tanpa aktivitas dan membatasi percobaan yang salah. CLI mensyaratkan autentikasi interaktif untuk penulisan, persetujuan, perbandingan, dan ekspor. Metadata, permintaan akses, dan eksekusi yang sudah diotorisasi tetap tersedia. Penguncian jendela tidak mencabut izin-izin ini.
- Di [brankas lokal](local-vault.md), sistem menyimpan kunci enkripsi. Aplikasi lain dengan izin pengguna yang sama dapat memiliki akses ke keyring, berkas, atau sesi AWS. Untuk agen yang tidak tepercaya, pisahkan pengguna dan kredensial serta batasi akses ke sistem berkas. Protokol MCP dan lingkungan proses yang diperkecil bukanlah sandbox.
- Katalog berisi metadata yang berpotensi sensitif, termasuk argumen persis dari tugas. Jangan pernah menaruh token, kata sandi, atau nilai lingkungan di nama, path, atau argumen. Lindungi juga cadangan dan manifes.
- Server MCP hanya dapat menjalankan satu tugas tetap yang sudah disetujui sebelumnya. Jika agen memiliki akses independen ke terminal, profil AWS, atau berkas pengguna, akses-akses itu tetap tersedia di luar MCP.
- Di Linux, [peluncur opsional untuk program lokal](local-apps.md) memiliki persetujuan sendiri, 24 jam secara bawaan atau sampai dicabut atas pilihan eksplisit pemiliknya. Persetujuan itu tidak mengaktifkan alat MCP. Proses dari akun yang sama dapat memanggil profil yang disetujui. Adaptor yang menerima argumen harus memvalidasinya sebelum menjalankan aplikasi. Berkas yang disematkan diperiksa berdasarkan path dan hash sebelum eksekusi, tanpa jaminan tidak berubah antara pemeriksaan dan pembukaan oleh interpreter.
- Setiap otorisasi mengidentifikasi brankas, revisi proyek, lingkungan, tautan, folder, program, SHA-256-nya, dan argumen. Inti program membuang konfirmasi yang diubah, diulang, atau berusia lebih dari lima menit. Izin berlaku 1 sampai 1440 menit, dengan 60 sebagai bawaan. Mengganti kunci mempertahankan tautan dan memungkinkan tugas membaca versi baru pada eksekusi berikutnya. Mengubah folder atau tautan membatalkan persetujuan.
- Pemeriksaan berkas eksekusi tidak mencakup semua yang dimuatnya. Tinjau skrip, kode proyek, pustaka, dan dependensi. Program dan anak-anaknya dapat meneruskan nilai. Mencabut tugas memblokir eksekusi baru, tanpa menarik nilai yang sudah diserahkan. Di Linux, biner ELF dijalankan lewat deskriptor yang sudah diperiksa. Skrip masih bergantung pada integritas path.
- Demo tersedia sebelum kunci dibuka. Jangan memasukkan nama atau data pribadi lain ke dalamnya.

## Rotasi dan sesi sementara {#rotacao-e-sessoes-temporarias}

[Rotasi](rotation.md) berlanjut saat jendela terkunci jika ada otorisasi dan akses ke keyring. Brankas mengautentikasi kebijakan, versi, dan, untuk rahasia internal, kumpulan tautan yang disetujui. Nama yang memenuhi syarat tidak membuktikan bahwa aplikasi menerima pergantian. Rencanakan untuk memulai ulang semua konsumen. Usia lokal dihitung sejak penulisan terakhir di brankas, yang bisa lebih baru daripada penerbitan aslinya.

Integrasi opsional dengan OpenAI menyimpan kredensial administratif terenkripsi di luar versi proyek dan cadangan portabel. Kredensial itu dapat memberi akses luas ke organisasi. Gunakan hak istimewa terkecil yang tersedia dan utamakan identitas sementara bila memungkinkan. Versi yang diterbitkan untuk aplikasi masuk ke dalam cadangan. Catatan keberhasilan bersifat lokal dan menunjukkan keluaran perintah per proyek dan lingkungan. Catatan itu tidak membuktikan penggunaan yang benar atas setiap izin atau migrasi proses yang independen. Kegagalan dengan hasil jarak jauh yang tidak pasti memerlukan rekonsiliasi di penyedia.

[Sesi AWS sementara](temporary-sessions.md) mewarisi izin identitas di IAM. Awalan Parameter Store tidak membatasi sesi yang diserahkan kepada program. Proses dan turunannya dapat menyalin kredensial sampai kedaluwarsa. Gunakan peran khusus untuk tugas itu dan tinjau berkas eksekusi, kode yang dimuat, dan argumennya.

## Cadangan otomatis opsional {#backup-automatico-opcional}

Dengan mengaktifkan [rangkaian cadangan ke S3](s3-backup.md), Anda mengotorisasi proses lokal untuk membaca dan mengenkripsi isi seluruh brankas, termasuk versi-versi sebelumnya, selama keyring tersedia. Otorisasi ini berdiri sendiri, terpisah dari MCP, dan tetap aktif sampai dicabut. Program yang memiliki akses ke keyring dan berkas pengguna dapat memperoleh kunci turunan rangkaian tersebut.

Pengiriman memakai kredensial IAM khusus, disimpan di Secret Service. Berikan hanya izin tulis pada objek tujuan dan jaga agar bucket tetap privat dan berversi. Setiap pengiriman memeriksa akun dan principal di STS, pemilik bucket, checksum berkas, dan versi yang dikembalikan S3. Siapa pun yang memperoleh kredensial pengiriman dapat menulis versi baru dan menimbulkan biaya. Periksa cadangan secara berkala dan nonaktifkan kredensial di IAM saat memensiunkan instalasi.

## Permintaan AI {#pedidos-da-ia}

[MCP](agents.md) menerima permintaan pembuatan, pendaftaran, impor, dan tautan untuk proyek dan lingkungan yang dikonfigurasi. Tidak ada alat yang menerima nilai rahasia atau berkas sebagai masukan. Klien dapat menyarankan referensi di dalam brankas. Perlakukan permintaan sebagai usulan dari sumber yang belum diverifikasi. Periksa setiap tujuan di jendela native, bahkan ketika Anda mengenali nama variabelnya.

- Antrean menyimpan metadata di SQLite, termasuk pengenal, folder, revisi, batas waktu, operasi, dan referensi yang disarankan. Pemeriksaan lewat MCP memerlukan pengenal dan brankas, proyek, serta lingkungan yang sama. Tanda terima persetujuan hanya memuat tautan yang dipilih. Entri tidak lagi tersedia setelah 24 jam dan dibersihkan pada akses antrean berikutnya. Aktivitas memiliki masa retensi yang terpisah.
- Pratinjau impor individual dan persetujuan memerlukan pembukaan kunci, kata sandi, dan konfirmasi native. Inti program memeriksa identitas folder dan revisi sebelum menulis. Menolak atau membatalkan konfirmasi tidak membuat kunci. Saat dibatalkan, permintaan tetap menunggu sampai ditolak, disetujui, atau kedaluwarsa.
- Impor mensyaratkan berkas di dalam proyek. Aplikasi memeriksa di memori apakah berkas berubah sejak pratinjau. Dengan mengotorisasi pratinjau individual lokal, Anda mengizinkan perbandingan dengan hingga 60 kunci. Pratinjau di AWS hanya membandingkan nilai berkas. Pada impor, aplikasi memeriksa konflik di path yang dipilih dan memverifikasi nilai baru setelah penulisan.
- Kartu MCP Apps menerima pengenal permintaan, status, masa berlaku, dan, setelah persetujuan, jumlahnya. Server memvalidasi sesi dan tujuan sebelum memberi sinyal ke jendela. Sinyal lokal hanya berisi UUID, kedaluwarsa dalam satu menit, dan tidak pernah membuka kunci aplikasi. Jendela memeriksa antrean lagi. Perlakukan setiap permintaan yang tidak terduga sebagai tidak tepercaya.
- Pada peninjauan sekaligus, jendela yang terbuka kuncinya dapat membaca berkas proyek yang termasuk dalam peninjauan untuk menampilkan nama dan tujuan. Inti program menghitung saran secara lokal, tanpa membandingkan nilai dengan brankas. Konfirmasi mensyaratkan kata sandi dan dialog sistem untuk seluruh pilihan. Menerima hingga 20 proyek lokal berbeda di lingkungan `dev`. Tinjau semua baris, termasuk baris dari permintaan lain yang menunggu. Klasifikasi berdasarkan nama bisa keliru dan tidak menggantikan peninjauan manusia.
- Pengenal pratinjau sekaligus bersifat sementara dan sekali pakai. Pilihan hanya boleh berisi tujuan yang ditawarkan di pratinjau. Inti program memeriksa ulang permintaan, berkas, dan versi sebelum menulis. Kegagalan saat penulisan dapat meninggalkan proyek-proyek sebelumnya yang sudah disetujui. Operasi yang tersisa berhenti. Periksa hasil per proyek dan kunci yang sudah dibuat sebelum mencoba lagi.
- Permintaan tidak mengganti kunci dan tidak mengalihkan tautan. Untuk mencegah akses tidak langsung, VaultCenter mencegah pembuatan lewat alur ini path yang belum ada tetapi sudah dirujuk oleh proyek di katalog. Ia tidak mengetahui konsumen di luar katalog. Tautan yang diotorisasi dapat menyediakan kunci itu kepada proyek pada eksekusi berikutnya yang diotorisasi.
- Permintaan kedaluwarsa dalam 15 menit bila masih menunggu. Operasi yang sudah dimulai dapat selesai setelah batas waktu. Setelah gangguan, aplikasi tidak mengulang penulisan dengan sendirinya. Periksa brankas dan tautan sebelum membuat permintaan lain.

## Operasi dengan nilai nyata {#operacoes-com-valores-reais}

- Brankas lokal tidak melakukan panggilan ke AWS. Setiap ruang kerja AWS terikat pada profil, akun yang diharapkan, wilayah, dan awalan. STS dan SSM menerima kredensial yang sama yang diselesaikan oleh SDK pada setiap operasi. Izin IAM adalah penghalang yang efektif. Lihat [AWS dan IAM](aws.md).
- Pendaftaran memakai metadata. Pembacaan nilai terjadi pada operasi yang memerlukannya, termasuk perbandingan, eksekusi, ekspor, pemulihan, verifikasi penulisan, dan pemeriksaan konflik saat impor. Nilai melewati memori komponen yang terlibat. Tidak ada jaminan salinan yang dibuat oleh pustaka, sistem operasi, atau WebView dibersihkan.
- Menampilkan dan menyalin meminta kembali kata sandi jendela. Tampilan berlangsung hingga 15 detik dan disembunyikan saat kehilangan fokus. Aplikasi mencoba membersihkan salinan setelah 30 detik atau saat mengunci dan keluar, jika isinya masih sama. Pengelola lain dapat menyimpan riwayatnya.
- Ekspor membuat berkas teks biasa baru di folder proyek, dengan izin `0600` di Unix. Jauhkan dari Git dan penyinkron. Impor tidak menghapus berkas asli. Periksa format tanda kutip dan escape pada pembaca tujuan. Jangan pernah menjalankan berkas variabel sebagai skrip.
- Impor lokal menulis kumpulan nilai dalam satu transaksi. Pendaftaran tautan adalah tahap terpisah. Jika tahap itu gagal, periksa kunci yang sudah ditulis dan ulangi pratinjau.
- Di SSM, pembuatan memakai `Overwrite=false`. Untuk mengganti kunci, aplikasi memeriksa versi sebelum menulis, mempertahankan pengenal KMS, dan memverifikasi versi yang ditulis dengan membaca ulang. SSM tidak menyediakan operasi atomik untuk membandingkan dan mengganti. Hindari penyuntingan serentak. Setelah kegagalan, periksa riwayat sebelum mencoba lagi. Impor beberapa kunci dapat selesai sebagian.
- Pemulihan membuat versi lain dari parameter. Masa berlaku kredensial bergantung pada penerbitnya. Jika dicurigai terekspos, cabut di sumbernya, terbitkan penggantinya, dan mulai ulang konsumen. Peringatan 90 hari hanyalah pengingat.
- Aktivitas menyimpan 200 peristiwa terakhir per brankas dan dapat diubah oleh pengguna sistem. Gunakan kontrol audit akun AWS untuk penyelidikan independen.

## Distribusi {#distribuicao}

Pada verifikasi lokal versi 0.7.0 tanggal 15/12/2026, `cargo audit` mencatat tiga peringatan pemeliharaan di `Cargo.lock` untuk `zbus_names`, `zvariant`, dan `zvariant_derive`. Pohon dependensi build Linux x86-64 memakai `dbus-secret-service` dan tidak menyertakan ketiga pustaka itu. Periksa kembali saat berpindah platform atau mengaktifkan backend keyring asinkron.

Paket resmi dikompilasi dan diuji secara lokal. Penerbitan tag atau pull request tidak memicu build. Berkas `SHA256SUMS` menyertai distribusi untuk Linux. Unduh bersama paketnya dan jalankan `sha256sum --check --ignore-missing SHA256SUMS` di folder unduhan. Bandingkan nama dan hasil setiap berkas yang diunduh.

Bagi yang memelihara fork dengan GitHub Actions, alur opsional `checks.yml` hanya menerima pemicu manual. Alur itu menyematkan aksi berdasarkan commit, menanyakan npm dan RustSec, dan menguji keyring sekali pakai. Eksekusi manual pada tag versi juga dapat menghasilkan atestasi. Publikasi lokal tidak menerima atestasi itu. Periksa asal yang dijelaskan di catatan versi.

Untuk paket yang didistribusikan dengan atestasi, periksa berkas dan tag yang diharapkan lewat GitHub CLI. Ganti bidang-bidangnya dengan milik versi yang Anda unduh.

```sh
gh attestation verify ARQUIVO --repo DanielMendesSensei/VaultCenter --source-ref refs/tags/vVERSAO --signer-workflow DanielMendesSensei/VaultCenter/.github/workflows/checks.yml
```

Bandingkan commit yang diatestasi dengan revisi yang ingin Anda instal. Checksum saja memastikan keutuhan salinan, tanpa menunjukkan siapa yang membuatnya.

## Melaporkan masalah {#comunicar-problemas}

Gunakan [kanal keamanan pribadi GitHub](https://github.com/DanielMendesSensei/VaultCenter/security/advisories/new) untuk menjelaskan versi, dampak, dan cara mereproduksi dengan data fiktif. Jangan mempublikasikan kunci, pengenal akun nyata, berkas konfigurasi, basis data lokal, log lengkap, atau tangkapan layar profil pribadi di issue.
