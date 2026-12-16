---
title: Brankas lokal
---

# Brankas lokal lan pemulihan

Kanggo nyambungake program pangembangan ing Linux, waca [otorisasi aplikasi lokal](local-apps.md).

## Pambukaan pisanan {#primeira-abertura}

Bukak VaultCenter ing sesi grafis sampeyan. Sandhi lokal, paling ora 12 karakter, ngatur pambukaan kunci lan operasi sing dilindhungi. Sistem operasi nyimpen kunci enkripsi acak kanggo saben instalasi. Aplikasi ora mbutuhake pendaftaran, server, utawa profil AWS. Aksès pisanan menyang brankas bisa njaluk sampeyan mbukak kunci gantungan kunci sesi.

| Sistem | Layanan gantungan kunci | Validasi |
| --- | --- | --- |
| Linux | Secret Service liwat sesi D-Bus, kayata GNOME Keyring | Dites ing Fedora |
| macOS | Keychain | Integrasi wis disetel, tes native isih ngenteni |
| Windows | Credential Manager | Integrasi wis disetel, tes native isih ngenteni |

Yen gantungan kunci ora kasedhiya, priksa login ing sesi grafis, bukak kunci gantungan kunci, lan coba maneh. Aplikasi ora gelem nyimpen nilai tanpa pangreksan. Yen entri asli ing gantungan kunci wis ilang, jaga folder lawas lan gunakna serep ing instalasi liya. Mbusak katalog utawa nginstal ulang aplikasi ora bisa mulihake kunci.

## Nggawe salinan {#criar-uma-copia}

1. Pilih **Brankas lokal** lan bukak **Setelan → Nggawe serep**.
2. Konfirmasi sandhi lokal. Pilih frasa pemulihan sing dawa lan eksklusif, paling ora 16 karakter, lan konfirmasi.
3. Pilih file anyar nganggo ekstensi `.vcbackup`. Simpen salinan ing piranti liya lan frasane kanthi kapisah. Anyarana salinan sawise ngganti kunci.
4. Kanggo nyoba, pulihna salinan ing brankas kosong. Priksa cacahe kunci lan versi-versine liwat riwayat.

File iki ngemot jalur, nilai, nomer versi, lan tanggal saka kabeh versi lokal. Sing ora melu serep yaiku profil AWS, parameter SSM, kunci sistem, verifikator sandhi, acara, folder, proyek, gandhengan, lan perintah sing wis diidini. Gunakna [manifes referensi](cli.md#transportar-apenas-referencias) yen sampeyan uga kudu mindhah gandhengan. Priksa saben proyek sadurunge ngidini perintah maneh.

## Mulihake ing komputer liya {#recuperar-em-outro-computador}

Setel sandhi instalasi anyar. Ing layar brankas lokal sing kosong, pilih **Nguripake cadangan**. Ketik sandhi instalasi iki lan frasa sing nglindhungi salinan. Pilih file lan konfirmasi. Pemulihan mriksa keaslian file, ngenkripsi maneh kabeh versi nganggo kunci tujuan, lan nulis kabeh ing sak transaksi. Frasa sing salah, file sing rusak, utawa brankas sing wis ana kuncine bakal mungkasi operasi.

Yen komputer asli wis ora bisa ngakses gantungan kunci, jaga file lawas. Sampeyan bisa mbukak instalasi liya tanpa nimpa file kasebut. Ing Linux, pilih direktori anyar lan tansah gunakna jalur absolut sing padha nalika bali menyang instalasi iku.

```sh
install -d -m 700 "$HOME/.local/share/vaultcenter-recovery"
VAULTCENTER_HOME="$HOME/.local/share/vaultcenter-recovery" vaultcenter-desktop
```

Sandhi VaultCenter, file basis data, utawa salinan tanpa frasa ora cukup kanggo mulihake nilai-nilai. Aja nerbitake serep, sanajan wis dienkripsi.

## Salinan otomatis ing Linux {#copias-automaticas-no-linux}

[Layanan S3 sing ora wajib](s3-backup.md) nggawe salinan sing bisa dipulihake nganggo frasa sing padha ing seri. Aktivasine mbutuhake salinan sing anyar, sandhi lokal, lan otorisasi mandhiri ing terminal. Layanan kudu diinstal lan disetel kanthi kapisah.

## Nganyari saka versi 0.1 {#atualizar-da-versao-0-1}

App njaga pendaftaran akun, proyek, referensi, lan sandhi. Brankas lokal diwiwiti kosong. Yen `local` biyen jeneng akun AWS, aplikasi milih jeneng bebas sabanjure, kayata `local-2`. Ing CLI, yen `-w` ora disebutake, sing dipilih mesthi brankas piranti. Jalur lokal diwiwiti nganggo `/local/`.

Pambukaan katalog pisanan mbusak persetujuan lawas kanggo perintah nyata lan mbatesi riwayat nganti 200 acara pungkasan saben brankas. Basis data sintetis demonstrasi bisa dikurangi ijine saka 0644 dadi 0600. Kanggo katalog nyata sing dipulihake ing Linux, app njaluk folder pribadi pangguna, biasane 0700, lan file pribadi, biasane 0600. Priksa pemilik lan asale serep sadurunge mbenerake ijin. Pranala menyang file-file iki ora ditampa.

## Format versi 1 {#formato-da-versao-1}

Nilai ing SQLite nggunakake XChaCha20-Poly1305 nganggo kunci 256 bit lan nonce acak 192 bit saben panulisan. Autentikasi nggandhengake saben nilai karo identitas instalasi, jalur, versi, lan tanggal. Jeneng, versi, lan tanggal katon ing basis data lokal. Verifikasi nglindhungi rekaman sing diwaca, nanging ora nyegah wong sing nguwasani disk mbusak file utawa nglebokake maneh versi sadurunge saka kabeh basis data.

Serep nganti 64 MiB diwiwiti nganggo `VCBACK01`, salt 16 bita, lan nonce 24 bita. Salt diundi saben serep manual lan sapisan saben seri otomatis. Saben file nampa nonce acak anyar. Profil Argon2id v19 nggunakake 64 MiB, telung iterasi, siji jalur, lan output 32 bita. Kabeh isi diautentikasi nganggo XChaCha20-Poly1305. Aplikasi mbukak file ing memori lan ora nulis file sementara saka teks biasa.
