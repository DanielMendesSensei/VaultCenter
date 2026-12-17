# Versi

VaultCenter ngetutake versi semantik. Paket saben versi sing diterbitake ana ing [kaca versi GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), nganggo file `SHA256SUMS`. Versi 0.7.3 lan 0.7.2 metu tanggal 17/12/2026 lan versi 0.7.1 tanggal 16/12/2026; versi liyane ing ngisor iki metu tanggal 15/12/2026.

## 0.7.3 {#0-7-3}

Tinjauan pesen app.

- Pesen antarmuka ditinjau ing 20 basa. Ana tembung sing tegese salah, ukara sing surasane walikan karo asline, lan perangan sing ditulis nganggo basa baku tetanggan tinimbang ragam basa kasebut.
- Kaca-kaca dokumentasi iki saiki ngetutake label anyar ing 16 basa.

Terjemahan durung dipriksa dening penutur asli.

## 0.7.2 {#0-7-2}

Basa app lan MCP App.

- Kertu MCP App saiki tampil ing 50 basa app. Kertu ngetutake basa klien AI lan nulis saka tengen ngiwa ing basa sing mbutuhake.
- Label antarmuka dibenerake ing 46 basa. Ana tembung sing tegese salah amarga saka terjemahan mesin, lan konsep sing padha duwe jeneng loro utawa telu.
- Conto ing kolom Proyek, perintah `aws login`, file `desktop.phc`, lan nomer versi ora diterjemahake maneh.

Terjemahan durung dipriksa dening penutur asli. Kertu teka bareng `vaultcenter`. Sawise nganyari, wiwitana maneh klien AI supaya proses MCP ngemot versi anyar.

## 0.7.1 {#0-7-1}

Pembenahan MCP App.

- Kertu pamriksan bisa digunakake maneh ing Claude lan Codex. Ing versi 0.6.0 lan 0.7.0, klien ngalangi skrip kertu amarga hash-e ing kabijakan keamanan (CSP) wis kuna.
- Kertu saiki diarani MCP App lan ngetutake design system app.
- Tes anyar mbandhingake hash skrip karo CSP lan karo versi sing diterbitake, supaya cacat iku ora bali maneh.

Kertu teka bareng `vaultcenter`. Sawise nganyari, wiwitana maneh klien AI supaya proses MCP ngemot versi anyar.

## 0.7.0 {#0-7-0}

Rotasi lan kredensial sauntara.

- Pangeling kadaluwarsa lan riwayat saben kunci ing **Brankas lokal → Kunci → Rotasi lan pangeling**.
- Pambangkitan rahasia internal sing kompatibel kanthi periodik, nganggo kabijakan sing disarujuki saben kunci.
- Rotasi ora wajib kanggo kunci anyar akun layanan OpenAI.
- `vaultcenter-session`: sesi AWS STS 15 nganti 60 menit kanggo program sing disarujuki ing terminal.
- Matriks [kemampuan miturut panyedhiya](providers.md).

Otorisasi rotasi lan sesi mbutuhake konfirmasi lokal, ing njaba MCP. Kunci sing diimpor tetep mung nganggo pangeling.

## 0.6.0 {#0-6-0}

Serep otomatis menyang S3.

- Layanan ora wajib kanggo Linux sing ngirim salinan anyar sing dienkripsi saben ana owah-owahan ing brankas.
- Installer layanan saiki teka ing RPM, DEB, lan paket lengkap.
- Pembenahan: jalur dawa ora nglumpukake maneh baris kunci lan proyek.

## 0.5.0 {#0-5-0}

Pamriksan liwat chat lan bebarengan.

- Kertu MCP App sing mbukak pamriksan ing app lan nuduhake kahanan lan wates wektu panjaluk, tanpa nuduhake nilai.
- Pamriksan bebarengan nganti 20 proyek pangembangan nganggo siji sandhi lan konfirmasi.
- `vaultcenter-app`: otorisasi program lokal ing Linux, kapisah saka MCP.

## 0.4.0 {#0-4-0}

Basa lan proyek miturut folder.

- Antarmuka ing 50 basa, bisa diganti tanpa internet.
- **Setelan → Babagan VaultCenter**, nganggo versi, lisensi, lan kode sumber.
- Peta pribadi proyek kanggo nggunakake klien MCP sing padha ing akeh folder, nganggo pendaftaran sing disarujuki ing app.

## 0.3.0 {#0-3-0}

Panjaluk AI.

- Antrean **Panjaluk AI**: agen njaluk gawe, nyimpen, ngimpor, utawa nggandhengake, lan sampeyan nyarujuki nganggo sandhi lan konfirmasi sistem.
- Panjaluk kadaluwarsa sajrone 15 menit. Ngganti gandhengan nyabut otorisasi ing lingkungan iku.

## 0.2.0 {#0-2-0}

Brankas lokal minangka standar. Versi internal, tanpa paket sing diterbitake.

- Brankas lokal sing dienkripsi nganggo kunci ing gantungan kunci sistem. AWS dadi ora wajib.
- Serep portabel sing dilindhungi frasa pemulihan.
- Otorisasi lawas kanggo program nyata kadaluwarsa nalika migrasi.

## 0.1.0 {#0-1-0}

Versi pisanan: desktop ing Rust lan Tauri, CLI, lan server MCP kanggo ngatur rahasia proyek ing AWS Parameter Store.
