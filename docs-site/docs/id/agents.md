---
title: Agen dan MCP
---

# VaultCenter untuk agen lewat MCP

Server ini berbicara [MCP lewat stdio](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports). Anda menetapkan ruang kerja, proyek, lingkungan, dan, bila perlu, satu tugas tunggal di konfigurasi klien. AI dapat meminta perubahan pada tautan. Persetujuan terjadi di aplikasi. Jangan pernah mengirim kredensial lewat obrolan.

[Rotasi](rotation.md) dan [sesi STS](temporary-sessions.md) memerlukan persetujuan lokal di luar MCP. Agen tidak dapat mengatur jadwal, menerbitkan sesi AWS, atau menerima kunci administratif. Tugas yang sudah diotorisasi sebelumnya memakai versi yang berlaku pada eksekusi berikutnya. Periksa program dan dependensinya sebelum mengizinkan akses itu.

## Memakai beberapa proyek lokal dengan satu konfigurasi {#usar-varios-projetos-locais-com-uma-configuracao}

Jika klien memulai proses MCP di folder proyek, daftarkan satu server dengan `vaultcenter mcp --project-map /caminho/absoluto/projetos.json`. Mode ini hanya memakai brankas lokal, di lingkungan `dev`, tanpa eksekusi perintah. Server menolak `-w`, `-p`, lingkungan lain, dan tugas setelah `--`.

Simpan peta itu di folder pribadi di luar repositori. Di Unix, berkas harus dimiliki pengguna Anda, berizin `0600`, dan berupa berkas biasa tanpa tautan. Gunakan path absolut kanonis, seperti yang dihasilkan `pwd -P`, dan satu pengenal unik untuk setiap folder. Sertakan hanya root yang ingin Anda otorisasi. Batas ukuran berkas adalah 1 MiB.

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

Pada klien dengan bagian `mcpServers`, konfigurasinya menjadi seperti berikut.

```json
{
  "mcpServers": {
    "vaultcenter": {
      "command": "/opt/tools/vaultcenter",
      "args": ["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json"]
    }
  }
}
```

Proses memilih root yang paling spesifik saat dimulai. Pada contoh di atas, `editor/api/src` memakai `editor-api`, `editor/docs` memakai `editor`, dan `editor-old` berada di luar peta. Tanpa kecocokan, MCP terhubung dengan daftar alat yang kosong, tanpa membuka katalog. Tidak ada berkas di dalam repositori yang menentukan cakupan. Agen tidak dapat mengubahnya lewat argumen. Pendaftaran dengan identitas yang sama di folder lain akan memutus koneksi.

Secara bawaan, setiap entri mencakup subfoldernya. Gunakan `"exact": true` pada folder yang mengelompokkan proyek-proyek independen. Pada contoh, `site` diotorisasi dan `site/cliente` tidak memiliki alat, meskipun ada root yang lebih luas di dalam peta. Entri eksplisit yang lebih dalam tetap berlaku. Jika sebuah folder dihapus, rute lainnya tetap tersedia. Hapus entri lama agar path itu tidak dipakai lagi.

Sebelum pendaftaran pertama, tersedia empat jenis permintaan antrean, pemeriksaan tanda terima, dan peninjauan lokal. Periksa di aplikasi pembuatan proyek, folder, dan tautan pertamanya. Saat menyetujui, aplikasi menyimpan proyek dan tautan sekaligus. Menolak atau membiarkan kedaluwarsa membuat folder tetap tidak terdaftar. Setelah persetujuan, sesi awal masih dapat memeriksa tanda terima. Sambungkan ulang untuk bekerja dengan tautan baru.

Cakupan mengikuti folder proses saat dimulai. Saat berpindah proyek atau mengedit peta, akhiri proses lalu sambungkan ulang. Jika klien selalu mulai di folder tetap atau memakai ulang proses yang sama untuk beberapa proyek, gunakan pemilih lokal atau konfigurasikan server eksplisit untuk setiap proyek.

### Memilih proyek pada setiap permintaan di Linux {#escolher-o-projeto-a-cada-pedido-no-linux}

Pada klien tanpa folder kerja yang tepercaya, seperti Claude Desktop, gunakan argumen berikut sebagai ganti yang sebelumnya.

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

Pemilih mengabaikan folder saat ini. Untuk setiap permintaan pembuatan, pendaftaran kunci, impor, atau tautan, VaultCenter membuka daftar proyek lokal lewat `/usr/bin/zenity`. Periksa proyek dan foldernya. Memilih tujuan hanya menaruh permintaan di antrean. Persetujuan tetap terjadi di aplikasi. Membatalkan, membiarkan jendela terbuka selama 45 detik, atau mencoba tanpa antarmuka grafis akan menghentikan permintaan.

Klien menerima pengenal, status, dan batas waktu. Kartu juga menampilkan jumlah setelah persetujuan. Peta dan tautan tidak ada di dalam respons. Pemeriksaan hanya menerima 50 pengenal terbaru yang diterbitkan oleh koneksi yang sama. Menyambung ulang mengakhiri pemeriksaan itu. Pada mode ini tidak ada diagnosis umum, permintaan akses lepas, atau eksekusi tugas.

## MCP App dan peninjauan sekaligus {#widget-e-revisao-em-lote}

Sejak versi 0.5.0, VaultCenter menyertakan [MCP App](https://modelcontextprotocol.io/extensions/apps/overview) di server lokal: kartu peninjauan yang muncul di dalam percakapan. Pada versi sebelumnya namanya widget. Sumber daya `ui://vaultcenter/review.html` memakai protokol MCP Apps dan menerima jembatan widget OpenAI, sehingga kartu yang sama melayani Claude dan Codex. Kartu ini berfungsi tanpa server HTTP, terowongan, atau akun cloud. Tampilannya bergantung pada klien dan versinya: di terminal, permintaan muncul sebagai teks. Konfigurasi lokal lewat `stdio` harus berada di komputer yang memiliki brankas. Konfigurasi itu tidak menghubungkan obrolan jarak jauh ke komputer tersebut.

Kartu memakai warna, font, dan ikon aplikasi serta mengikuti tema terang atau gelap klien. Kartu menampilkan status permintaan, batas waktu, dan jumlah yang disetujui, tidak pernah nama variabel, path, atau nilai.

![Kartu MCP App dengan permintaan fiktif yang menunggu dan tombol Tinjau di komputer ini](../assets/images/review-widget.png)

1. Minta impor per proyek atau tautan dari referensi yang sudah ada. Permintaan kedaluwarsa dalam 15 menit. Arahkan AI ke VaultCenter dan minta agar tidak membuka berkas atau menampilkan isinya.
2. Di kartu, klik **Tinjau di komputer ini**. Jika klien hanya menampilkan teks, minta agar memanggil `vaultcenter_review` dengan pengenal permintaan, atau buka **Brankas lokal → Permintaan AI → Tinjau sekaligus**. Buka kunci brankas di jendela native. Periksa proyek yang disorot dan permintaan lain yang ikut tercakup.
3. Peninjauan mengumpulkan hingga 20 proyek lokal berbeda di `dev`. Untuk setiap impor, aplikasi mencoba `.env` di root dan, bila tidak ada, satu berkas berakhiran `.env`. Jika ragu, pilih berkas di aplikasi. Gunakan **Pilih saran** dan periksa namanya. Tautan dengan referensi eksplisit mewajibkan Anda mencentang kotak proyek atau variabelnya. Untuk memilih referensi lain atau mencari kunci yang sama di brankas, gunakan peninjauan individual.
4. Klik **Tinjau**, periksa proyek yang akan dilewati, berkas, dan tujuannya. Centang konfirmasi, ketik kata sandi lokal, dan pilih **Setujui sekaligus**. Periksa dialog sistem. Operasi berhenti pada kegagalan penulisan pertama dan mempertahankan yang sudah disetujui. Permintaan di luar pilihan tetap di antrean sampai dilayani atau kedaluwarsa.
5. Segarkan kartu untuk memeriksa permintaan itu. Alat `vaultcenter_review_status` hanya mengembalikan pengenal, status, batas waktu, dan jumlah yang disetujui. Pemeriksaan umum `vaultcenter_request_status` pada proyek tetap juga dapat mengembalikan nama dan referensi yang disetujui. Tidak ada satu pun alat ini yang memberikan nilai atau mengotorisasi perintah.

![Peninjauan di aplikasi dengan satu dari tiga proyek fiktif terpilih](../assets/images/review-batch.png)

### Menginstal di klien lokal {#instalar-nos-clientes-locais}

- **Codex dan Claude Code** dapat memakai peta per folder yang dijelaskan di atas. Mulai ulang proses MCP setelah memperbarui biner. Untuk pembukaan otomatis, instal `vaultcenter` dan `vaultcenter-desktop` dengan versi yang sama di folder tepercaya yang sama.
- **Claude Desktop** menampilkan kartu dengan konfigurasi `mcpServers` dan pemilih Linux di atas. Di Linux, berkasnya `~/.config/Claude/claude_desktop_config.json`. Berkas ini bisa menyimpan rahasia server lain, jadi edit sendiri dan jangan tempel isinya ke percakapan. Jika klien memulai ulang koneksi, pantau permintaan sebelumnya langsung di VaultCenter.
- **ChatGPT Desktop dan Codex** dengan dukungan [plugin lokal](https://developers.openai.com/plugins/deploy/desktop-only) memakai paket `vaultcenter-widget` dari halaman rilis, yang membawa MCP App sebagai plugin. Plugin meminta proyek lewat Zenity pada setiap permintaan. Buat dulu peta di `~/.config/vaultcenter/projects.json` dengan izin `0600` dan periksa paketnya lewat `SHA256SUMS`.

```sh
tar -xzf vaultcenter-widget-0.7.1-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.1"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

Buka kembali klien dan pastikan plugin aktif. Jika sudah ada server per folder, pilih salah satunya saja untuk mengirim setiap permintaan. Paket ini berisi biner dan konfigurasi publik plugin. Simpan peta pribadi di luar paket. Instal paket baru pada setiap versi. Untuk membuat paket dari kode sumber, kompilasi kedua berkas eksekusi sesuai [panduan kompilasi](install.md#compilar) dan jalankan `bash scripts/package-widget.sh` dengan folder baru di luar repositori.

## Menghubungkan proyek lokal {#conectar-um-projeto-local}

Daftarkan proyek dan lingkungan di aplikasi, atau jalankan `vaultcenter -p editor -e dev init` di folder proyek. Konfigurasikan klien MCP dengan path absolut biner yang terpasang. Contoh ini memakai brankas lokal bawaan, tanpa akses ke tugas.

```json
{
  "mcpServers": {
    "vaultcenter-editor": {
      "command": "/opt/tools/vaultcenter",
      "args": ["-p", "editor", "-e", "dev", "mcp"]
    }
  }
}
```

Gunakan pengguna dan direktori data yang sama dengan aplikasi. Untuk ruang kerja AWS yang sudah terdaftar, tambahkan `"-w", "equipe"` sebelum `"-p"`. Buat satu konfigurasi per proyek dan lingkungan.

## Menyetujui permintaan {#aprovar-um-pedido}

Misalnya, minta AI membuat `JWT_SECRET` lewat VaultCenter dan menunggu persetujuan Anda. Untuk kredensial yang diterbitkan layanan lain, minta agar AI meminta pendaftaran variabel berdasarkan namanya.

1. AI menerima pengenal, status permintaan, dan batas waktu dalam detik Unix. Permintaan dapat tiba saat aplikasi tertutup.
2. Buka ruang kerja yang sesuai di aplikasi, masuk ke **Permintaan AI**, dan periksa aksi, proyek, folder, lingkungan, dan tautannya. Untuk menolak, gunakan **Tolak**.
3. Untuk menyimpan kredensial eksternal, ketik nilainya di kolom terlindung aplikasi. Untuk mengimpor, pilih berkas di dalam proyek dan pilih variabel di pratinjau. Untuk menautkan, pilih kunci yang sudah ada atau periksa referensi yang disarankan.
4. Tinjau tujuannya dan konfirmasikan persetujuan dengan kata sandi Anda dan dialog sistem. AI dapat memeriksa tanda terima lewat pengenal. Hanya pemeriksaan permintaan yang disetujui dalam sesi proyek tetap yang menyertakan nama dan path tautan yang diotorisasi.

| Alat | Contoh masukan | Efek setelah persetujuan |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | Membuat 32 byte acak di VaultCenter, menyimpannya sebagai 64 karakter heksadesimal, dan menautkan variabelnya. |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | Menyimpan dan menautkan nilai yang Anda masukkan di aplikasi. |
| `vaultcenter_import` | `{}` | Mengimpor dan menautkan pilihan yang dibuat di aplikasi. Agen tidak memberikan path berkas dan tidak menerima pratinjaunya. |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | Menautkan kunci dari ruang kerja yang sama. AI dapat menyarankan referensi yang dikenal, misalnya `{"name":"API_KEY","reference":"/local/shared/api"}`. |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | Memeriksa permintaan di ruang kerja, proyek, dan lingkungan yang sama. Tidak menyetujui dan tidak memperpanjang permintaan. |

Untuk membuat, menyimpan, atau menautkan kunci, pilih nama variabel yang masih kosong di lingkungan tersebut. Impor mempertahankan tautan yang ada dan memungkinkan penggunaan ulang referensi bernilai sama. Di brankas lokal, pratinjau membandingkan hingga 60 kunci untuk menyarankan duplikat. Di ruang kerja AWS, pratinjau tidak menelusuri brankas untuk mencari nilai yang sama.

Pada layar di bawah, variabel pertama memakai ulang kunci yang ada, yang kedua membuat kunci, dan yang ketiga dikeluarkan dari impor. Klien MCP hanya menerima kedua tautan yang dipilih setelah persetujuan.

![Pratinjau impor di aplikasi dengan proyek fiktif dan nilai tersembunyi](../assets/images/pedidos-da-ia.png)

Permintaan dapat berstatus menunggu (`pending`), sedang berjalan (`processing`), disetujui (`approved`), ditolak (`rejected`), kedaluwarsa (`expired`), usang (`stale`), atau gagal (`failed`). Permintaan yang menunggu kedaluwarsa dalam 15 menit. Batasnya 50 permintaan terbuka per ruang kerja. Tanda terima tersedia hingga 24 jam setelah pembuatan. Jika gagal, periksa brankas sebelum mengulang operasi.

Mengubah tautan mencabut otorisasi perintah di lingkungan itu. Mulai ulang server MCP untuk bekerja dengan revisi baru. Sesi sebelumnya masih dapat memeriksa tanda terima lewat pengenal. Permintaan tidak memungkinkan membaca nilai, menyetujui, mendaftar kunci, memilih berkas, atau menyimpan nilai yang diterima lewat protokol.

## Menguji dengan data fiktif {#testar-com-dados-ficticios}

Instal [CLI](cli.md), jalankan `vaultcenter demo` sekali, dan daftarkan server lokal di klien MCP. Contoh di bawah memakai format klien dengan bagian `mcpServers`. Gunakan path absolut dari instalasi biner yang tepercaya.

```json
{
  "mcpServers": {
    "vaultcenter-demo": {
      "command": "/opt/tools/vaultcenter",
      "args": ["-w", "demo", "-p", "transcritor", "-e", "dev", "mcp", "--", "simular"]
    }
  }
}
```

Minta agen memanggil `vaultcenter_status`. Demo dimulai dengan satu variabel. Jalankan `vaultcenter -w demo save /demo/shared/openai --expected-version 1` pada profil demo yang baru untuk mensimulasikan pergantian. Diagnosis berikutnya mengidentifikasi referensi yang usang. `vaultcenter_run` memperbarui versi sintetis. Kelima alat antrean persetujuan hanya muncul di ruang kerja lokal atau AWS.

## Alat lainnya {#outras-ferramentas}

| Alat | Masukan | Efek |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | Mengembalikan `ok`, jumlah, dan nama variabel yang hilang atau usang. |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | Mencatat permintaan atas nama di aktivitas lokal. Tidak memberi akses dan tidak mengirim pesan. |
| `vaultcenter_run` | `{}` | Hanya muncul bila ada tugas tetap di konfigurasi. Mengembalikan berhasil atau gagal, tanpa keluaran proses. |

Gunakan pengenal seperti `MODEL_KEY` dalam permintaan. Alat lama `vaultcenter_request_access` hanya membuat catatan di aktivitas. Untuk meminta perubahan dengan persetujuan di aplikasi, gunakan alat-alat antrean.

## Menautkan tugas {#vincular-uma-tarefa}

Pilih program berdurasi terbatas, tanpa masukan interaktif. Periksa repositori, berkas eksekusi, skrip, dan dependensinya. Perintah menerima nilai di lingkungannya, begitu pula setiap proses anak yang mewarisinya. Perintah tetap dapat mengakses berkas dan jaringan sesuai izin sistem operasi.

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

Lalu, pakai argumen yang sama di konfigurasi server.

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

Pada setiap eksekusi, inti program memeriksa revisi proyek, identitas folder, berkas eksekusi dan SHA-256-nya, argumen, variabel, dan batas waktu. Persetujuan berlaku 60 menit secara bawaan. Tentukan rentang 1 sampai 1440 dengan `approve --ttl-minutes 15 -- ...`. Penguncian jendela tidak membatalkan otorisasi yang sedang berlaku. Server mengunci revisi saat dimulai. Jika tautan berubah, mulai ulang MCP dan tinjau kembali izinnya.

Proses dimulai dengan lingkungan bersih, hanya variabel yang diotorisasi dan, di Unix, `PATH` tetap. Mode agen menolak variabel kontrol, membuang ketiga aliran proses, dan membatasi eksekusi hingga lima menit. Agen hanya menerima hasilnya. Operasi dicatat di katalog lokal.

Untuk mencegah eksekusi baru, jalankan `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check`. Pencabutan tidak mengakhiri proses yang sudah menerima variabelnya. Mengubah tautan juga membatalkan persetujuan sebelumnya.

## Batas kepercayaan {#fronteira-de-confianca}

- Konfigurasikan server di lokasi yang dikendalikan pemiliknya, di luar repositori pihak ketiga. Gunakan satu proses per lingkungan dan identitas AWS dengan akses minimum.
- Jika agen juga memiliki akses tak terbatas ke terminal, profil AWS, atau berkas pengguna, ia dapat bertindak di luar batasan protokol. Pisahkan agen dari pengguna yang memegang kredensial setiap kali itu menjadi risikonya.
- Gunakan `vaultcenter_run` hanya dengan tugas tepercaya. Server melayani satu permintaan pada satu waktu dan menunggu tugas selesai atau mencapai batas lima menit.
- Komunikasi memakai satu pesan JSON-RPC per baris, dengan batas 64 KiB per pesan yang diterima. Klien memulai dengan `initialize` dan `notifications/initialized`. Server tidak membuka port jaringan.
