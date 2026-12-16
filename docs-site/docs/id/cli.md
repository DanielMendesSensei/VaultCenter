---
title: Terminal
---

# VaultCenter di terminal

Biner `vaultcenter` memakai katalog, kata sandi, dan tautan yang sama dengan desktop. Tanpa `-w`, tujuannya adalah brankas lokal. Untuk operasi yang dilindungi, kata sandi dibaca dari terminal tanpa gema. Penggunaan terlindungi pertama memungkinkan Anda mengatur kata sandi. Metadata dan eksekusi tugas dengan otorisasi yang berlaku tetap tersedia saat jendela terkunci.

Paket lengkap menyertakan dua program opsional. Gunakan [`vaultcenter-rotate`](rotation.md) untuk memproses kebijakan yang sudah disetujui dan mengelola akun layanan OpenAI. Gunakan [`vaultcenter-session`](temporary-sessions.md) untuk mengotorisasi tugas dengan kredensial sementara AWS. Pada paket RPM dan DEB, program-program ini berada di `/usr/lib/vaultcenter/bin`.

## Brankas lokal {#cofre-local}

Jalankan di folder proyek. Salinan mencakup semua versi kunci lokal. Pilih berkas baru di luar proyek.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

Pada instalasi dengan brankas kosong, gunakan `vaultcenter recover "$HOME/VaultCenter.vcbackup"`. Baca [panduan pemulihan](local-vault.md) sebelum berpindah komputer.

## Uji tanpa akun AWS {#teste-sem-conta-aws}

Di root repositori, instal CLI dengan Rust stabil.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

Profil `demo` hanya menyimpan versi dan data fiktif. Perintah `simular` memperbarui versi yang dikonsumsi tanpa memulai proses. Demo mengabaikan masukan `save` dan menolak membaca atau mengekspor berkas rahasia.

Setiap perintah menerima `--help`. Gunakan `--json` untuk satu baris JSON per hasil. Lingkungan bawaannya `dev`. Pilih akun AWS dan demo secara eksplisit dengan `-w` dan proyek dengan `-p`. Direktori saat ini tidak pernah menentukan akun dengan sendirinya.

## Menghubungkan akun {#conectar-uma-conta}

Contoh berikut memakai nama fiktif. Konfigurasikan profil di AWS CLI v2 dengan izin minimum untuk awalan Anda. Gunakan `--sso` dengan IAM Identity Center. Hilangkan opsi itu jika profil memakai `aws login`. Definisikan `ACCOUNT_ID` dengan 12 digit akun yang diharapkan dan bandingkan dengan hasil `identify` sebelum menghubungkan.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter memvalidasi identitas di STS dan membatasi referensi pada awalan yang dipilih. Profil AWS dan kebijakan IAM juga harus mengikuti pemisahan ini. Gunakan ruang kerja berbeda untuk akun pribadi, perusahaan, dan lingkungan yang memerlukan tingkat akses berbeda.

## Membuat dan membagikan kunci {#criar-e-compartilhar-uma-chave}

Perintah `save` meminta nilai tanpa gema. Jangan menaruh rahasia di argumen. Dengan `--stdin`, berikan nilai langsung lewat saluran pribadi dari proses lain. Pembaca membuang satu pemisah baris di akhir dan menerima hingga 4096 byte. Pembuatan biasa gagal jika path sudah ada.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

Di dalam folder setiap proyek, gunakan `init` sekali per lingkungan. Pada contoh di bawah, blok pertama berlaku untuk folder editor dan blok kedua untuk folder pengindeks.

```sh
vaultcenter -w equipe -p editor init
vaultcenter -w equipe -p editor bind MODEL_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p editor doctor
```

```sh
vaultcenter -w equipe -p indexador init
vaultcenter -w equipe -p indexador bind API_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p indexador doctor
```

Aplikasi boleh memakai nama berbeda untuk parameter yang sama. `bind` menggabungkan referensi. Untuk mengubah path tautan yang sudah ada, tinjau asalnya dan gunakan `bind --replace NOME=/caminho`. Untuk menghapus tautan lokal saja, gunakan `unbind NOME`. Perubahan folder atau tautan membatalkan otorisasi eksekusi di lingkungan itu.

Untuk menyelidiki duplikat yang sudah tersimpan di path berbeda, gunakan `vaultcenter -w equipe compare --confirm`. Konfirmasi mengizinkan pembacaan terdekripsi hingga 60 parameter tertaut di akun tersebut. Perbandingan berlangsung di memori dan hanya mengembalikan kelompok path yang sama. Tidak ada referensi yang diganti secara otomatis.

## Mengimpor dan mengekspor {#importar-e-exportar}

Di root proyek, gunakan `scan` untuk mendaftar nama berkas lokal dan `import` tanpa `--apply` untuk membaca pratinjau. Tinjau nama, indikasi data sensitif, dan duplikatnya. Klasifikasi berdasarkan nama hanyalah bantuan untuk peninjauan.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- Pembaca menerima berkas biasa UTF-8 hingga 1 MiB, dengan hingga 512 variabel, dalam format `.env`, `.env.sufixo`, dan `nome.env`. Impor mensyaratkan berkas di dalam proyek. Tidak ada eksekusi shell dan tidak ada ekspansi variabel.
- Ulangi `--map` untuk memilih beberapa variabel. Dengan `--apply`, CLI membaca ulang berkas, memeriksa konsistensi pembacaan itu selama penulisan, dan memakai nilai yang ada pada eksekusi tersebut. Pratinjau sebelumnya tidak mengunci versi berkas.
- Nilai yang sama di tujuan dapat dipakai ulang. Nilai yang berbeda menghalangi impor. Kegagalan jaringan di tengah beberapa pembuatan dapat meninggalkan sebagian parameter di SSM. Periksa `list` dan `audit` sebelum mengulang. Berkas aslinya tetap utuh.
- Ekspor hanya jika program mewajibkan data di disk. `vaultcenter -w equipe -p editor export .env.local --confirm` membuat berkas teks biasa baru di folder proyek, dengan mode `0600` di Unix. Berkas yang sudah ada tidak diganti. Periksa izin direktori dan aturan pengecualian Git.

## Mengotorisasi dan menjalankan {#autorizar-e-executar}

Tinjau berkas eksekusi, direktori, skrip, dan dependensinya. Gunakan path absolut bila memungkinkan. Menyetujui pengelola paket juga memberi akses ke kode yang dijalankannya. Argumen menjadi bagian dari pendaftaran lokal dan tidak boleh berisi rahasia.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

Persetujuan meminta kata sandi dan konfirmasi di terminal. Berlaku 60 menit secara bawaan, dengan rentang 1 sampai 1440 menit. Pemanggilan harus mengulang perintah dan argumen yang persis sama setelah `--`. Inti program memeriksa revisi, folder, tautan, dan SHA-256 berkas eksekusi. Skrip yang dimuat oleh interpreter dan dependensi tetap menjadi tanggung jawab Anda.

Bila ketiga aliran terhubung ke terminal interaktif, program menerima terminal itu. Jika salah satu aliran dialihkan, berlaku mode terbatas untuk [agen](agents.md), tanpa masukan atau keluaran dan dengan batas lima menit. Perintah `run` mengembalikan kode keluar program bila berada di antara 0 dan 255.

## Mengganti kunci dan menemukan konsumennya {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

Gunakan nomor nyata dari riwayat. Pemulihan membuat versi lain di SSM. Layanan ini tidak menyediakan pergantian kondisional atomik antara pemeriksaan dan penulisan. Jika ada ketidaksesuaian atau kegagalan, periksa riwayat sebelum mengulang. Memperbarui parameter tidak membuat dan tidak mencabut kredensial di penyedia eksternal.

Diagnosis membandingkan parameter yang tersedia dengan eksekusi terakhir yang dicatat VaultCenter. Kunci baru hanya sampai ke program pada saat dimulai berikutnya. `doctor` keluar dengan 0 bila semuanya mutakhir, 2 bila ada nama yang hilang atau versi lama, dan 1 bila pencarian gagal.

## Memindahkan referensi saja {#transportar-apenas-referencias}

Untuk membuat `vault.toml` baru di folder saat ini, jalankan `vaultcenter -w equipe -p editor manifest write`. Manifes mencakup lingkungan proyek yang terdaftar. Untuk proyek dengan satu lingkungan, berkasnya bisa seperti ini.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

Periksa sensitivitas nama dan path sebelum membagikan berkas. Berkas ini tidak mencakup nilai, path eksekusi lokal, atau otorisasi. Di mesin lain, daftarkan ruang kerja, masuk ke folder proyek, dan lakukan pemeriksaan.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

Baris kedua mengganti tautan lokal **di lingkungan itu** dengan yang ada di berkas pada saat itu. Tidak ada perintah yang membaca manifes secara otomatis. Tinjau kembali tugasnya sebelum mengotorisasi eksekusi.

## Referensi perintah {#referencia-de-comandos}

Opsi yang berlaku untuk semua perintah:

| Opsi | Efek |
| --- | --- |
| `-w`, `--workspace` | Memilih brankas. Tanpanya, berlaku brankas lokal. Untuk AWS dan demo, pilihannya selalu eksplisit. |
| `-p`, `--project` | Proyek yang terdaftar di VaultCenter. |
| `-e`, `--env` | Lingkungan proyek. Bawaannya `dev`. |
| `--json` | Satu baris JSON per hasil, untuk skrip. |

| Perintah | Fungsinya |
| --- | --- |
| `demo` | Menyiapkan demo terisolasi, tanpa mengakses AWS. |
| `profiles` | Mendaftar profil AWS CLI lokal. |
| `login --profile P --region R [--sso]` | Membuka autentikasi profil di peramban. |
| `identify --profile P --region R` | Memeriksa akun profil lewat STS. |
| `workspaces` | Mendaftar brankas yang terdaftar. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | Menghubungkan brankas `-w` ke akun, wilayah, dan awalan, setelah memvalidasi sesi. |
| `list` | Mendaftar metadata kunci saja. |
| `compare --confirm` | Membandingkan di memori hingga 60 kunci tertaut dan hanya menampilkan path yang duplikat. |
| `save CAMINHO [--expected-version N] [--stdin]` | Membuat kunci atau menyimpan versi baru. Membaca nilai tanpa gema. |
| `history CAMINHO` | Mendaftar versi, tanpa nilainya. |
| `restore CAMINHO --version N --expected-version M --confirm` | Menyalin versi lama sebagai versi baru. |
| `projects` | Mendaftar proyek dan tautannya. |
| `init` | Mendaftarkan folder saat ini untuk `-w`, `-p`, dan `-e`. |
| `bind NOME=/caminho... [--replace]` | Menambah tautan. Perubahan mencabut otorisasi lingkungan. |
| `unbind NOME...` | Menghapus tautan lokal tanpa menghapus kunci. |
| `manifest write` / `manifest apply [--confirm]` | Menulis atau menerapkan `vault.toml` di folder saat ini. |
| `scan` | Mendaftar berkas `.env` di folder saat ini, tanpa membukanya. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | Menampilkan pratinjau impor. Hanya menulis dengan `--map` dan `--apply`. |
| `doctor` | Menunjukkan nama yang hilang dan versi lama. Keluar dengan 2 bila ada yang tertunda. |
| `export ARQUIVO --confirm` | Menulis nilai dalam teks biasa ke berkas baru, dengan izin terbatas. |
| `backup ARQUIVO` | Membuat salinan terenkripsi dari semua versi brankas lokal. |
| `recover ARQUIVO` | Memulihkan salinan ke brankas lokal yang kosong. |
| `approve [--ttl-minutes N] -- COMANDO...` | Mengotorisasi satu perintah yang persis, 1 sampai 1440 menit (60 secara bawaan). |
| `revoke -- COMANDO...` | Mencabut otorisasi satu perintah yang persis. |
| `run -- COMANDO...` | Menjalankan tugas yang sudah diotorisasi. |
| `audit` | Menampilkan peristiwa lokal, tanpa nilai. |
| `request NOME` | Mencatat permintaan di aktivitas lokal, tanpa memberi akses. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | Memulai server MCP lewat stdio. Lihat [Agen dan MCP](agents.md). |

Setiap perintah menerima `--help` dengan deskripsi lengkap opsinya.
