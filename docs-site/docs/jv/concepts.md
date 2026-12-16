# Konsep

VaultCenter misahake telung perkara sing biasane campur ing `.env`: nilai rahasia, jeneng sing dibutuhake saben program, lan idin kanggo nggunakake nilai kasebut. Kaca iki nerangake istilah sing katon ing app, CLI, lan MCP.

## Brankas {#cofre}

Brankas (ing CLI diarani ruang kerja, dipilih nganggo `-w`) yaiku panggonan kunci disimpen. Ana telung jinis:

| Brankas | Ngendi nilai disimpen | Kapan digunakake |
| --- | --- | --- |
| **Brankas lokal** | Ing file `local.sqlite3` ing komputer iki, dienkripsi nganggo kunci sing disimpen ing gantungan kunci sistem | Standar. Bisa tanpa internet. Jalure diwiwiti nganggo `/local/`. |
| **Akun AWS** | Ing AWS Systems Manager Parameter Store, minangka `SecureString` | Kanggo nuduhake kunci karo tim. Saben brankas AWS kaiket ing siji profil, akun, wilayah, lan prefiks. |
| **Demonstrasi** | Ora ing ngendi wae: nilaine sintetis | Kanggo kenal app tanpa kredensial. |

Ing CLI, yen `-w` ora disebutake, sing dipilih mesthi brankas lokal. Folder saiki ora tau milih akun AWS dhewe.

## Kunci lan versi {#chave-e-versao}

Kunci yaiku nilai rahasia sing disimpen ing sawijining jalur, kayata `/local/shared/model` utawa `/equipe/dev/shared/model`. Saben panyimpenan nggawe versi anyar (`v1`, `v2`...). Riwayat nyimpen versi-versi sadurunge, lan pemulihan nyalin versi lawas minangka versi anyar, tanpa mbusak apa-apa.

Ngganti nilai ing VaultCenter ora ngetokake utawa nyabut kredensial ing layanan asale. Bagean iku gumantung marang panyedhiya; waca [Panyedhiya](providers.md).

## Proyek, lingkungan, lan gandhengan {#projeto-ambiente-e-vinculo}

- **Proyek** yaiku folder sing didaftar nganggo jeneng, kayata `editor`.
- **Lingkungan** misahake konfigurasi saka proyek sing padha, kayata `dev` lan `prod`. Standare yaiku `dev`.
- **Gandhengan** nggandhengake jeneng variabel karo jalur kunci, contone `MODEL_KEY=/local/shared/model`.

Akeh proyek bisa nuding kunci sing padha nganggo jeneng beda. Yen kunci owah, kabeh antuk versi anyar ing eksekusi sabanjure, lan diagnosis nuduhake sapa sing isih mlaku nganggo versi sadurunge.

## Otorisasi {#autorizacao}

Otorisasi ngidini siji perintah sing persis (file sing bisa dieksekusi, argumen, lan folder) nampa nilai saka sawijining proyek lan lingkungan. Otorisasi duwe wates wektu lan gugur yen folder, gandhengan, utawa file sing bisa dieksekusi owah. Inti program mriksa SHA-256 saka file sing bisa dieksekusi sadurunge saben eksekusi.

Ana telung jalur otorisasi, saben-saben mandhiri:

| Jalur | Sapa sing nggunakake | Ing ngendi disarujuki |
| --- | --- | --- |
| Tugas CLI | `vaultcenter run` | Sandhi lan konfirmasi ing terminal, 1 nganti 1440 menit |
| Tugas tetep MCP | Agen AI, nganggo `vaultcenter_run` | Persetujuan tugas sing padha liwat CLI |
| Program lokal | `vaultcenter-app` ing Linux | Pamriksan ing terminal, standare 24 jam |

## Panjaluk AI {#pedidos-da-ia}

Agen sing disambungake liwat MCP bisa njaluk gawe, nyimpen, ngimpor, utawa nggandhengake kunci. Panjaluk mlebu antrean **Panjaluk AI** ing app lan kadaluwarsa sajrone 15 menit. Sampeyan nyarujuki nganggo sandhi lokal lan konfirmasi sistem. Agen mung antuk asile: jeneng lan jalur sing disarujuki, ora tau nilai. Waca [Agen lan MCP](agents.md).

## Serep portabel lan manifes {#backup-portatil-e-manifesto}

- **Serep portabel** (`.vcbackup`) nggawa kabeh versi kunci lokal, dilindhungi frasa pemulihan. Ora nggawa proyek, gandhengan, utawa otorisasi.
- **Manifes** (`vault.toml`) mung nggawa referensi saka sawijining proyek: jeneng variabel lan jalur, tanpa nilai. Gunane kanggo nggawe maneh gandhengan ing mesin liya.

## Ngendi data disimpen {#onde-ficam-os-dados}

- **Brankas lokal:** saben versi disimpen ing `local.sqlite3`, nilaine dienkripsi nganggo XChaCha20-Poly1305. Kunci acak 256 bit disimpen ing gantungan kunci sistem.
- **AWS:** parameter disimpen ing Parameter Store minangka `SecureString`. VaultCenter mriksa akun liwat STS sadurunge ngakses SSM. Parameter anyar nggunakake tingkat Standard lan kunci KMS sing disetel kanggo panulisan, utawa kunci standar SSM.
- **Ing komputer iki:** SQLite nyimpen profil miturut jeneng, akun, wilayah, jalur, gandhengan, versi sing wis diamati, otorisasi, lan acara. Riwayat nyimpen nganti 200 acara saben brankas. Ing Linux, folder standare yaiku `~/.local/share/vaultcenter`.
- **Sandhi lokal** nglindhungi jendela lan operasi istimewa ing terminal. Otorisasi sing isih berlaku tetep bisa digunakake nalika jendela dikunci.

Program sing wis diidini bisa maca lan ngirim variabel sing ditampa. Ekspor eksplisit nggawe file teks biasa. Watesan lengkape ana ing [model keamanan](security.md).
