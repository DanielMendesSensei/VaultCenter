# Konsep

VaultCenter memisahkan tiga hal yang biasanya tercampur dalam satu `.env`: nilai rahasia, nama yang diharapkan setiap program, dan izin untuk memakai nilai tersebut. Halaman ini menjelaskan istilah yang muncul di aplikasi, CLI, dan MCP.

## Brankas {#cofre}

Brankas (di CLI disebut ruang kerja, dipilih dengan `-w`) adalah tempat kunci disimpan. Ada tiga jenis:

| Brankas | Tempat nilai disimpan | Kapan dipakai |
| --- | --- | --- |
| **Brankas lokal** | Di berkas `local.sqlite3` pada komputer ini, dienkripsi dengan kunci yang disimpan di keyring sistem | Bawaan. Berfungsi offline. Path diawali `/local/`. |
| **Akun AWS** | Di AWS Systems Manager Parameter Store, sebagai `SecureString` | Untuk berbagi kunci dengan tim. Setiap brankas AWS terikat pada satu profil, akun, wilayah, dan awalan. |
| **Demo** | Tidak di mana pun: nilainya sintetis | Untuk mengenal aplikasi tanpa kredensial. |

Di CLI, tanpa `-w` yang dipilih selalu brankas lokal. Folder saat ini tidak pernah memilih akun AWS dengan sendirinya.

## Kunci dan versi {#chave-e-versao}

Kunci adalah nilai rahasia yang disimpan pada sebuah path, seperti `/local/shared/model` atau `/equipe/dev/shared/model`. Setiap penyimpanan membuat versi baru (`v1`, `v2`...). Riwayat menyimpan versi-versi sebelumnya, dan pemulihan menyalin versi lama sebagai versi baru, tanpa menghapus apa pun.

Mengganti nilai di VaultCenter tidak menerbitkan atau mencabut kredensial di layanan asalnya. Bagian itu bergantung pada penyedia; lihat [Penyedia](providers.md).

## Proyek, lingkungan, dan tautan {#projeto-ambiente-e-vinculo}

- **Proyek** adalah folder terdaftar dengan sebuah nama, seperti `editor`.
- **Lingkungan** memisahkan konfigurasi dari proyek yang sama, seperti `dev` dan `prod`. Bawaannya `dev`.
- **Tautan** mengaitkan nama variabel dengan path sebuah kunci, misalnya `MODEL_KEY=/local/shared/model`.

Beberapa proyek dapat menunjuk ke kunci yang sama dengan nama berbeda. Ketika kunci berubah, semuanya menerima versi baru pada eksekusi berikutnya, dan diagnosis menunjukkan siapa yang masih berjalan dengan versi sebelumnya.

## Otorisasi {#autorizacao}

Sebuah otorisasi mengizinkan satu perintah yang persis (berkas eksekusi, argumen, dan folder) menerima nilai dari suatu proyek dan lingkungan. Otorisasi punya batas waktu dan gugur ketika folder, tautan, atau berkas eksekusi berubah. Inti program memeriksa SHA-256 berkas eksekusi sebelum setiap eksekusi.

Ada tiga jalur otorisasi, yang masing-masing berdiri sendiri:

| Jalur | Siapa yang memakai | Di mana disetujui |
| --- | --- | --- |
| Tugas CLI | `vaultcenter run` | Kata sandi dan konfirmasi di terminal, 1 sampai 1440 menit |
| Tugas tetap MCP | Agen AI, dengan `vaultcenter_run` | Persetujuan tugas yang sama lewat CLI |
| Program lokal | `vaultcenter-app` di Linux | Peninjauan di terminal, 24 jam secara bawaan |

## Permintaan AI {#pedidos-da-ia}

Agen yang terhubung lewat MCP dapat meminta untuk membuat, menyimpan, mengimpor, atau menautkan kunci. Permintaan masuk ke antrean **Permintaan AI** di aplikasi dan kedaluwarsa dalam 15 menit. Anda menyetujuinya dengan kata sandi lokal dan konfirmasi sistem. Agen hanya menerima hasilnya: nama dan path yang disetujui, tidak pernah nilainya. Lihat [Agen dan MCP](agents.md).

## Cadangan portabel dan manifes {#backup-portatil-e-manifesto}

- **Cadangan portabel** (`.vcbackup`) membawa semua versi kunci lokal, dilindungi oleh frasa pemulihan. Cadangan ini tidak membawa proyek, tautan, atau otorisasi.
- **Manifes** (`vault.toml`) hanya membawa referensi sebuah proyek: nama variabel dan path, tanpa nilai. Gunanya untuk membuat ulang tautan di mesin lain.

## Tempat data disimpan {#onde-ficam-os-dados}

- **Brankas lokal:** setiap versi disimpan di `local.sqlite3`, dengan nilai terenkripsi XChaCha20-Poly1305. Kunci acak 256 bit disimpan di keyring sistem.
- **AWS:** parameter disimpan di Parameter Store sebagai `SecureString`. VaultCenter memeriksa akun lewat STS sebelum mengakses SSM. Parameter baru memakai tingkat Standard dan kunci KMS yang dikonfigurasi untuk penulisan, atau kunci bawaan SSM.
- **Di komputer ini:** SQLite menyimpan profil berdasarkan nama, akun, wilayah, path, tautan, versi yang teramati, otorisasi, dan peristiwa. Riwayat menyimpan hingga 200 peristiwa per brankas. Di Linux, folder bawaannya `~/.local/share/vaultcenter`.
- **Kata sandi lokal** melindungi jendela dan operasi berhak istimewa di terminal. Otorisasi yang sedang berlaku tetap berfungsi saat jendela terkunci.

Program yang diotorisasi dapat membaca dan meneruskan variabel yang diterimanya. Ekspor eksplisit membuat berkas teks biasa. Batas lengkapnya ada di [model keamanan](security.md).
