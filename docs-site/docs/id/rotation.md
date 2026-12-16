---
title: Rotasi dan peringatan
---

# Rotasi dan peringatan di brankas lokal

Pembaruan mempertahankan kunci yang ada. **Tidak ada penggantian otomatis yang aktif sejak awal.** VaultCenter menampilkan usia kunci lokal dan memungkinkan Anda memilih kebijakan untuk setiap referensi. Koneksi ke Parameter Store, dengan sendirinya, tidak memberi izin untuk menerbitkan atau mencabut kredensial.

## Memantau masa berlaku {#acompanhar-vencimentos}

1. Buka **Brankas lokal → Kunci → Rotasi dan peringatan** pada kunci yang diinginkan. Periksa path, versi, dan aplikasi yang tertaut.
2. Aktifkan penjadwalan dan gunakan pengingat untuk kredensial yang diterbitkan layanan eksternal. Tentukan interval 1 sampai 365 hari dan tenggang yang lebih kecil dari interval. Anda juga bisa mengisi masa berlaku versi saat ini di penyedia.
3. Periksa peninjauan, ketik kata sandi lokal, dan setujui konfirmasi native. Riwayat kebijakan menampilkan 50 peristiwa terbaru dengan tanggal, hasil, dan versi. Riwayat nilai disimpan terpisah.

Peringatan berikutnya mempertimbangkan tenggat pertama yang tiba antara usia versi lokal dan tanggal yang Anda isi. Perhitungan usia dimulai dari penulisan lokal, yang bisa terjadi setelah penerbitan. Masa berlaku yang Anda isi berlaku sampai akhir hari di zona waktu lokal dan tidak berlaku lagi saat versinya berubah. Jangan menunggu hari terakhir untuk mengganti kredensial yang mungkin kedaluwarsa lebih awal. Layar juga menandai referensi tanpa kebijakan mulai hari ke-83, dengan peninjauan pada hari ke-90. Ini hanya peringatan usia, tanpa penghapusan atau perubahan nilai.

## Membuat rahasia untuk penggunaan internal {#gerar-um-segredo-de-uso-interno}

Gunakan **Buat rahasia internal baru** hanya jika semua pihak dalam integrasi membaca referensi yang sama dan Anda dapat memulai ulang semuanya secara terkoordinasi. Komponen terakhir path harus berupa `internal_service_token`, `internal_token`, `internal_shared_secret`, `local_service_token`, atau `landing_bff_service_token`. Nama hanyalah penyaring awal. Pastikan tujuan dan format yang diwajibkan program.

Opsi ini membuat 32 byte acak yang direpresentasikan sebagai 64 karakter heksadesimal. Brankas mengautentikasi versi saat ini, menulis kandidat, lalu membaca dan memeriksa nilainya dalam transaksi yang sama. Kesalahan membatalkan penulisan. Peninjauan mencakup proyek, lingkungan, dan variabel yang tertaut. Perubahan pada versi atau tautan memerlukan peninjauan baru. Untuk mempercepat pergantian, gunakan **Rotasi sekarang** pada kebijakan pembuatan yang sudah disetujui.

**Mulai ulang para konsumen.** Proses yang ada mempertahankan lingkungan lama. Pemeriksaan lokal melindungi penulisan, tetapi tidak menguji layanan eksternal. Hindari mengotomatiskan integrasi yang tidak mentoleransi transisi antarversi. Untuk JWT, enkripsi data, webhook, basis data, dan kata sandi pihak ketiga, gunakan pengingat dan prosedur dari penerbitnya.

## OpenAI dengan akun layanan {#openai-com-conta-de-servico}

Integrasi ini bersifat opsional dan memerlukan akun layanan khusus di sebuah proyek OpenAI. Utamakan [federasi identitas](https://developers.openai.com/api/docs/guides/workload-identity-federation) bila lingkungan Anda dapat tidak memakai kredensial administratif permanen. VaultCenter 0.7.0 memakai [Admin API](https://developers.openai.com/api/docs/guides/api-keys) untuk membuat referensi baru. Ia tidak mengadopsi kunci pribadi atau yang sudah ada. Periksa izin organisasi dan batas masa berlaku sebelum mengaktifkan.

Contoh memakai pengenal fiktif dan hanya memberi akses baca model. Untuk aplikasi nyata, tinjau cakupan yang diperlukan dan ulangi `--scope` untuk setiap izin tambahan. Peran akun dan kunci harus mengizinkan `api.model.read`. Jangan pernah menaruh kredensial administratif di argumen, berkas proyek, atau obrolan.

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. Periksa rencana di terminal lokal. Persetujuan dengan `ATIVAR` dan kata sandi brankas mengotorisasi penerbitan pertama segera dan pergantian berikutnya. Masukkan kunci administratif hanya di kolom tersembunyi. Kunci itu tersimpan terenkripsi di instalasi ini dan berada di luar tautan, MCP, dan cadangan portabel.
2. Klien meminta konfirmasi masa berlaku, memeriksa proyek, pemilik, dan statusnya, serta menguji autentikasi dengan mendaftar model. Pemeriksaan ini tidak menjalankan inferensi. Penyedia dapat menghilangkan cakupan dari responsnya. Tinjau juga izin di panel sebelum mengubah kebijakan akses.
3. Tautkan `/local/managed/openai/exemplo` di aplikasi. Uji perintah yang diotorisasi di setiap proyek dan lingkungan yang benar-benar memakai integrasi ini. Di peluncur lokal, gunakan pemeriksaan yang menerima semua tautan. Siklus pertama menunggu setidaknya satu tautan dan catatan keberhasilan dengan versi saat ini.
4. Pada waktunya, VaultCenter menerbitkan, memvalidasi, dan menulis versi lain. Versi sebelumnya berstatus tertunda. Mulai ulang proses lain sebelum menyelesaikan pemeriksaan. **Satu perintah dengan keluaran nol per proyek dan lingkungan tidak membuktikan bahwa semua proses sudah bermigrasi.** Pemeriksaan ulang autentikasi dan tautan mendahului pencabutan khusus kunci sebelumnya yang dibuat oleh VaultCenter.
5. Masa berlaku di penyedia tetap berjalan bila komputer mati, jaringan gagal, keyring terkunci, atau ada konsumen yang tertunda. Pilih masa berlaku yang lebih panjang dari interval, dengan ruang yang cukup untuk pengujian. Tidak akan ada penerbitan lain selama pergantian sebelumnya masih tertunda.

### Menghentikan atau merekonsiliasi kegagalan {#interromper-ou-reconciliar-uma-falha}

Jika penyedia tidak mengonfirmasi penerbitan atau penghapusan, otomasi menghentikan percobaan baru untuk operasi tersebut. Periksa di panel akun layanan dan nama `VaultCenter-<alias>-v<N>`. Respons yang tidak lengkap bisa berarti sebuah kunci sudah dibuat. Tentukan versi mana yang sedang dipakai sebelum menarik kredensial. Jangan pernah mengulang penerbitan secara membabi buta.

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

Penonaktifan memerlukan konfirmasi dan kata sandi. Ia menghapus otorisasi administratif lokal dan mempertahankan kunci yang sudah diterbitkan. Untuk memulai ulang setelah penonaktifan, tinjau penyedia, gunakan alias lain, dan migrasikan tautan. Setelah memulihkan cadangan di instalasi lain, riwayat terenkripsi tetap tersedia tanpa mengimpor kebijakan atau otorisasi dari mesin sebelumnya.

## Kapan penjadwal berjalan {#quando-o-agendador-roda}

Saat desktop terbuka, penjadwal memeriksa kebijakan ketika dimulai dan kemudian setiap 15 menit. Jendela boleh terkunci. Keyring sesi harus tersedia. Menutup aplikasi menghentikan penjadwal ini. Di Linux, timer pengguna opsional memeriksa setiap jam, termasuk saat desktop tertutup. Tidak ada timer yang dipasang atau dinyalakan oleh pembaruan.

Perintah `vaultcenter-rotate tick --notify` memproses aksi terotorisasi yang sudah jatuh tempo. **Perintah ini dapat melakukan pergantian nyata.** Keluarannya hanya berisi jumlah. Notifikasi opsional memakai `/usr/bin/notify-send`. Kedua cara eksekusi memakai kunci yang sama untuk menghindari siklus serentak.

Untuk memasang timer opsional dengan berkas dari paket RPM atau DEB, periksa isi unit sebelum mengaktifkannya. Pada paket portabel, ganti baris pertama dengan folder hasil ekstraksi. Jika sudah ada berkas eksekusi dengan nama sama di `~/.local/bin`, periksa asalnya sebelum menggantinya.

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

Untuk menghentikan timer, jalankan `systemctl --user disable --now vaultcenter-rotate.timer`. Nonaktifkan juga kebijakan setiap kunci untuk menghentikan eksekusi lewat desktop. Timer yang didistribusikan mengandaikan folder data bawaan di Linux.

Lihat juga [sesi AWS sementara](temporary-sessions.md), [kapabilitas per penyedia](providers.md), dan [batas keamanan](security.md).
