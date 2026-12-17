# Langkah pertama

Panduan ini membawa Anda dari pembukaan kunci pertama sampai sebuah program menerima kunci yang tepat. Waktunya sekitar sepuluh menit. Jika Anda lebih suka melihat aplikasi bekerja dulu, mulailah dari [demo dengan data contoh](#experimentar-com-dados-de-exemplo).

## Membuat kata sandi lokal {#criar-a-senha-local}

Buka VaultCenter di sesi grafis Anda dan buat kata sandi minimal 12 karakter. Kata sandi ini membuka jendela dan melindungi operasi sensitif, di aplikasi maupun di terminal. Jika Anda sudah memakai versi 0.1, masuklah dengan kata sandi yang sama.

Bahasa mengikuti bahasa sistem saat pertama kali dibuka. Untuk mengubahnya, pakai pemilih di layar masuk atau, setelahnya, di **Pengaturan**.

## Menyimpan kunci pertama {#guardar-a-primeira-chave}

1. Di **Brankas lokal**, buka **Kunci** lalu klik **Kunci baru**. Bila brankas masih kosong, tombolnya bernama **Buat kunci**.
2. Di **Jalur brankas**, pilih nama yang menjelaskan kegunaan kunci, misalnya `/local/shared/model`. Tempel nilainya di **Nilai kunci**.
3. Simpan. Kunci muncul di daftar dengan versi `v1`.

Untuk memeriksa nilainya nanti, **Tampilkan kunci** menampilkan isinya selama 15 detik, dan **Salin kunci** mencoba menghapus salinan di clipboard setelah 30 detik. Kedua aksi meminta kata sandi lokal.

Untuk membawa seluruh berkas, gunakan **Impor berkas .env**. Aplikasi menampilkan nama-namanya, menunjukkan duplikat, dan membiarkan Anda memilih tujuan setiap variabel. Berkas aslinya tetap di tempat, dan impor menolak menimpa nilai berbeda yang sudah tersimpan.

!!! warning "Keyring harus tersedia"
    Di Linux, brankas memakai Secret Service dari sesi, seperti GNOME Keyring. Jika aplikasi memberi tahu bahwa keyring tidak tersedia, buka kunci keyring lalu coba lagi. Lihat [Pemecahan masalah](troubleshooting.md#chaveiro-indisponivel).

## Menautkan kunci ke proyek {#ligar-a-chave-a-um-projeto}

1. Di **Proyek**, daftarkan folder proyek dan lingkungannya, biasanya `dev`.
2. Klik **Tautkan** dan kaitkan nama yang diharapkan program, seperti `MODEL_KEY`, dengan path `/local/shared/model`.
3. Ulangi di proyek lain bila perlu. Setiap proyek boleh memakai nama berbeda untuk kunci yang sama.

| Proyek | Variabel yang diterima | Asal |
| --- | --- | --- |
| Editor | `MODEL_KEY` | `/local/shared/model` |
| Pengindeks | `API_KEY` | `/local/shared/model` |

## Mengotorisasi dan menjalankan {#autorizar-e-executar}

VaultCenter hanya menyerahkan nilai kepada perintah yang sudah Anda periksa. Periksa berkas yang dieksekusi, folder, dan argumennya sebelum mengotorisasi. Otorisasi berlaku untuk waktu terbatas dan gugur dengan sendirinya saat Anda mengubah folder atau tautan proyek.

Lewat terminal, alurnya seperti ini:

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

Program menerima variabel di lingkungannya. Ketika kunci mendapat versi baru, program menerima versi baru itu pada eksekusi berikutnya. Perintah `vaultcenter -p editor doctor` menunjukkan siapa yang masih memakai versi lama. Detailnya ada di [VaultCenter di terminal](cli.md#autorizar-e-executar).

## Membuat cadangan pertama {#criar-o-primeiro-backup}

Buka **Pengaturan → Buat salinan cadangan**, konfirmasikan kata sandi, dan pilih frasa pemulihan minimal 16 karakter. Simpan berkas `.vcbackup` di perangkat lain dan frasanya di tempat lain.

!!! danger "Kata sandi saja tidak memulihkan apa pun"
    Nilai-nilai bergantung pada kunci yang disimpan di keyring sistem. Jika keyring asli hilang dan tidak ada cadangan yang bisa dipulihkan, kata sandi VaultCenter tidak mengembalikan nilainya. [Panduan brankas lokal](local-vault.md#criar-uma-copia) menjelaskan cara menguji pemulihan.

## Mencoba dengan data contoh {#experimentar-com-dados-de-exemplo}

Di layar pertama, pilih **Coba dengan data contoh**. Demo memakai nilai sintetis, tidak memanggil AWS, tidak membuka berkas rahasia, dan tidak menjalankan program.

1. Pilih **OpenAI**. Kedua proyek memakai kunci yang sama dengan nama berbeda.
2. Klik **Simulasi rotasi**. Versi kunci maju dan kedua proyek ditandai usang.
3. Klik **Mulai ulang** pada satu proyek saja. Bandingkan versinya dan buka **Riwayat** untuk mensimulasikan pemulihan.

Demo menyimpan statusnya antarsesi. Skenario yang sama tersedia di terminal:

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## Langkah berikutnya {#proximos-passos}

- Pahami kosakata aplikasi di [Konsep](concepts.md).
- Hubungkan akun AWS untuk berbagi kunci dengan tim di [AWS Parameter Store](aws.md).
- Biarkan agen AI meminta kunci tanpa melihat nilainya di [Agen dan MCP](agents.md).
- Atur pengingat masa berlaku di [Rotasi dan peringatan](rotation.md).
