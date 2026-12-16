---
title: Program lokal
---

# Program lokal di Linux

Biner opsional `vaultcenter-app` menjalankan program yang terhubung ke proyek pengembangan di brankas lokal. Peninjauan dilakukan oleh pemilik brankas di terminal. Izin ini berdiri sendiri, terpisah dari persetujuan perintah MCP, dan tidak menambah alat ke server MCP.

## Sebelum dipakai {#antes-de-usar}

Gunakan hanya di sesi pribadi dan dengan adaptor yang kodenya sudah Anda tinjau. Setiap adaptor adalah program Python lokal. Ia menerima nilai variabel lewat lingkungan. Kode aplikasi dan proses anaknya dapat memiliki akses ke kredensial. Pilih hanya nama yang diperlukan dan hapus variabel dari lingkungan subproses yang tidak memakainya. Proses mana pun milik pengguna yang sama yang dapat menjalankan peluncur bisa meminta profil yang diotorisasi. Lindungi juga akun sistem itu.

Peluncur memeriksa path, identitas folder, tautan, interpreter, adaptor, dan berkas yang tercantum di profil. Pemeriksaan ini tidak otomatis mencakup semua dependensi dan tidak mencegah pertukaran berkas serentak oleh proses lain dari akun yang sama. Gunakan folder pribadi dan hindari proyek yang menjalankan kode pihak ketiga tanpa peninjauan. Isolasi jaringan harus diterapkan di pemverifikasi setiap proyek. Opsi `check` menutup masukan standar dan membuang keluarannya.

## Menyiapkan profil {#preparar-um-perfil}

Kompilasi dengan `cargo build --release --locked -p vaultcenter --bin vaultcenter-app`. Instal biner di folder pribadi yang terlindungi. Buat folder pribadi di `~/.local/lib/vaultcenter/consumers/` untuk adaptor Anda. Setiap berkas harus berizin `0600` atau `0700`. Python sistem menjalankan berkas dengan `-I -B`. Tidak ada interpreter perintah di antara peluncur dan adaptor.

Simpan rencananya dalam JSON pribadi, di luar repositori. Gunakan path absolut yang nyata. Contoh mengandaikan proyek sudah terdaftar di lingkungan `dev`.

```json
[
  {
    "id": "exemplo-check",
    "project": "exemplo",
    "dir": "/home/usuario/projeto",
    "source": ".env",
    "script": "/home/usuario/.local/lib/vaultcenter/consumers/conferir.py",
    "args": [],
    "files": ["/home/usuario/projeto/carregador.py"],
    "forward": false,
    "check": true,
    "names": ["EXAMPLE_TOKEN"]
  }
]
```

Bidang `names` yang tidak ada atau kosong mencakup semua tautan. Bidang `source` menunjukkan berkas yang dipakai pada perbandingan awal. Bila `forward` aktif, adaptor harus memvalidasi argumen sebelum memakainya. Jangan pernah menerima program sembarang, perintah shell, direktori plugin, atau berkas konfigurasi yang dipilih oleh pemanggil. Jangan menyertakan kredensial di argumen.

## Memeriksa dan mengotorisasi {#conferir-e-autorizar}

Pada persetujuan lokal, ketik `ATIVAR` dan gunakan kata sandi VaultCenter. Ketikannya tersembunyi. Anda bisa mencoba hingga tiga kali per peninjauan atau menekan Enter dengan kolom kosong untuk membatalkan.

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

Opsi `--compare` membandingkan nilai tertaut di brankas dengan berkas aslinya sebelum mencatat otorisasi. Satu perbedaan saja membatalkan seluruh kelompok. Uji yang berguna harus membuka pemuat aplikasi dengan salinan pribadi konfigurasi tanpa baris yang sudah dimigrasikan. Periksa hasilnya sebelum menghapus baris-baris itu dari berkas asli. Simpan salinan terenkripsi dan ulangi uji setelah pergantian.

Untuk menyertakan profil pemakaian normal, tinjau rencana yang sama dan setujui tanpa `--checks-only`. Masa berlaku bawaannya 24 jam. Opsi eksplisit `--until-revoked` mempertahankan profil tetap terotorisasi sampai dicabut atau tautannya berubah. Setelah berkas dibersihkan, hilangkan `--compare` saat memperbarui. Perubahan pada berkas yang disematkan menghalangi eksekusi sampai ada peninjauan baru.

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

Pencabutan memengaruhi eksekusi baru. Proses yang sudah ada dapat terus memakai kredensial sebelumnya sampai dimulai ulang. Profil tidak ikut dalam salinan portabel brankas. Simpan rencana dan adaptor secara terpisah dan tinjau izinnya saat memulihkan instalasi.

## Menambahkan pengenal setelah migrasi {#acrescentar-identificadores-depois-da-migracao}

Bila pengenal publik memiliki teks yang sama dengan kredensial uji, pertahankan referensi yang terpisah. Dengan begitu, mengganti kredensial tidak mengubah pengenalnya. Siapkan rencana dengan semua profil dari satu proyek, folder yang sama, dan berkas sumber yang sama. Gunakan `review` sebelum `approve` dengan opsi `--add-id=EXAMPLE_CLIENT_ID`. Opsi ini dapat diulang untuk nama yang berakhiran `_CLIENT_ID` atau `_ACCESS_KEY_ID`. Setiap variabel mendapat referensi sendiri di `/local/<projeto>/dev/`.

Peninjauan menampilkan nama dan tujuannya. Berkas harus tetap sama sampai konfirmasi. Revisi proyek yang baru membatalkan otorisasi sebelumnya dan hanya mencatat profil yang disetujui. Operasi ini tidak menghapus baris dari berkas sumber. Ulangi uji dengan konfigurasi bersih sebelum mengedit berkas. Perbarui manifes dan salinan setelah perubahan.
