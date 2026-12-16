---
title: Keamanan
---

# Keamanan VaultCenter

VaultCenter ora duwe sertifikasi keamanan independen. Cobanen pemulihan nganggo data fiktif sadurunge ngandelake brankas. Kanggo AWS sing ora wajib, gunakna identitas pangembangan nganggo hak istimewa minimal lan pisahna akun, lingkungan, lan tim.

## Watesan kapercayan {#limites-de-confianca}

- Gunakna pangguna sistem sampeyan dhewe, kunci layar, enkripsi disk, lan sesi AWS sauntara. Aja nggunakake akun root. App ngandelake sistem operasi, binari sing diinstal, profil AWS, lan integritas folder proyek.
- Antarmuka lan terminal nggunakake verifikator Argon2id sing padha nganggo salt acak lan sandhi paling ora 12 karakter. Jendela dikunci sawise limang menit tanpa aktivitas lan mbatesi percobaan sing salah. CLI mbutuhake autentikasi interaktif kanggo panulisan, persetujuan, pambandhingan, lan ekspor. Metadata, panjaluk aksès, lan eksekusi sing wis diidini tetep kasedhiya. Ngunci jendela ora nyabut ijin-ijin iki.
- Ing [brankas lokal](local-vault.md), sistem nyimpen kunci enkripsi. Aplikasi liya nganggo ijin pangguna sing padha bisa duwe aksès marang gantungan kunci, file, utawa sesi AWS. Kanggo agen sing ora dipercaya, pisahna pangguna lan kredensial lan batesana aksès menyang sistem file. Protokol MCP lan lingkungan proses sing dikurangi dudu sandbox.
- Katalog ngemot metadata sing bisa sensitif, kalebu argumen persis saka tugas. Aja nglebokake token, sandhi, utawa nilai lingkungan ing jeneng, jalur, utawa argumen. Lindhungi uga salinan serep lan manifes.
- Server MCP mung bisa nglakokake siji tugas tetep sing wis disarujuki sadurunge. Yen agen nduweni aksès mandhiri menyang terminal, profil AWS, utawa file pangguna, aksès-aksès iku tetep kasedhiya ing njaba MCP.
- Ing Linux, [peluncur program lokal sing ora wajib](local-apps.md) nduweni persetujuan dhewe, standare 24 jam utawa nganti dicabut yen pemilik milih kanthi eksplisit. Persetujuan iku ora ngaktifake piranti MCP. Proses saka akun sing padha bisa nelpon profil sing wis disarujuki. Adaptor sing nampa argumen kudu mriksa validitase sadurunge miwiti aplikasi. File sing dikancing dipriksa miturut jalur lan hash sadurunge eksekusi, tanpa jaminan ora owah antarane pamriksan lan pambukaan dening interpreter.
- Saben otorisasi ngenali brankas, revisi proyek, lingkungan, gandhengan, folder, program, SHA-256-ne, lan argumen. Inti program mbuwang konfirmasi sing diowahi, baleni, utawa luwih saka limang menit. Ijin tahan 1 nganti 1440 menit, nganggo 60 minangka standar. Ngganti kunci njaga gandhengan lan ngidini tugas maca versi anyar ing eksekusi sabanjure. Ngganti folder utawa gandhengan mbatalake persetujuan.
- Pamriksan file sing bisa dieksekusi ora nyakup kabeh sing dimuat. Priksa skrip, kode proyek, pustaka, lan dependensi. Program lan anak-anake bisa ngirim nilai-nilai. Nyabut tugas ngalangi eksekusi anyar, tanpa mbalekake nilai sing wis diwenehake. Ing Linux, binari ELF diwiwiti liwat deskriptor sing wis dipriksa. Skrip isih gumantung marang integritas jalur.
- Demonstrasi kasedhiya sadurunge mbukak kunci. Aja nggunakake jeneng utawa data pribadi liyane ing kono.

## Rotasi lan sesi sauntara {#rotacao-e-sessoes-temporarias}

[Rotasi](rotation.md) tetep mlaku nalika jendela dikunci yen ana otorisasi lan aksès menyang gantungan kunci. Brankas ngautentikasi kabijakan, versi, lan, kanggo rahasia internal, kumpulan gandhengan sing disarujuki. Jeneng sing layak ora mbuktekake aplikasi nampa pertukaran. Rencanakna miwiti maneh kabeh konsumen. Umur lokal dietung saka panulisan pungkasan ing brankas, sing bisa luwih telat tinimbang penerbitan asli.

Integrasi OpenAI sing ora wajib nyimpen kredensial administratif sing dienkripsi ing njaba versi proyek lan serep portabel. Kredensial iku bisa maringi aksès amba menyang organisasi. Gunakna hak istimewa paling cilik sing kasedhiya lan luwih becik nggunakake identitas sauntara yen bisa. Versi sing diterbitake kanggo aplikasi melu ing serep. Cathetan sukses iku lokal lan nuduhake metune siji perintah saben proyek lan lingkungan. Cathetan iku ora mbuktekake panggunaan bener saben ijin utawa migrasi proses sing mandhiri. Kegagalan nganggo asil remot sing ora mesthi mbutuhake rekonsiliasi ing panyedhiya.

[Sesi AWS sauntara](temporary-sessions.md) nurunake ijin saka identitas ing IAM. Prefiks Parameter Store ora mbatesi sesi sing diwenehake marang program. Proses lan turunane bisa nyalin kredensial nganti kadaluwarsa. Gunakna peran khusus kanggo tugas lan priksa file sing bisa dieksekusi, kode sing dimuat, lan argumen.

## Serep otomatis sing ora wajib {#backup-automatico-opcional}

Nalika ngaktifake [seri serep ing S3](s3-backup.md), sampeyan ngidini proses lokal maca lan ngenkripsi isi sak brankas, kalebu versi sadurunge, anggere gantungan kunci kasedhiya. Otorisasi iku mandhiri saka MCP lan tetep aktif nganti dicabut. Program sing nduweni aksès menyang gantungan kunci lan file pangguna bisa entuk kunci turunan seri.

Kiriman nggunakake kredensial IAM khusus, disimpen ing Secret Service. Wenehna mung ijin nulis ing obyek tujuan lan jaga bucket tetep pribadi lan nganggo versioning. Saben kiriman mriksa akun lan principal ing STS, pemilik bucket, checksum file, lan versi sing dibalekake S3. Sing entuk kredensial kiriman bisa nulis versi anyar lan nyebabake biaya. Priksa serep kanthi periodik lan pateni kredensial ing IAM nalika nyingkirake instalasi.

## Panjaluk AI {#pedidos-da-ia}

[MCP](agents.md) nampa panjaluk gawe, pendaftaran, impor, lan gandhengan kanggo proyek lan lingkungan sing wis disetel. Ora ana piranti sing nampa nilai rahasia utawa file minangka input. Klien bisa nyaranake referensi ing njero brankas. Anggepen panjaluk minangka usulan saka asal sing durung diverifikasi. Priksa saben tujuan ing jendela native, sanajan sampeyan ngenali jeneng variabel.

- Antrean nyimpen metadata ing SQLite, kalebu pengenal, folder, revisi, wates wektu, operasi, lan referensi sing disaranake. Pitakon liwat MCP mbutuhake pengenal lan brankas, proyek, lan lingkungan sing padha. Resi persetujuan mung ngemot gandhengan sing dipilih. Entri ora kasedhiya maneh sawise 24 jam lan diresiki ing aksès antrean sabanjure. Aktivitas nduweni retensi kapisah.
- Pratinjau impor individual lan persetujuan mbutuhake mbukak kunci, sandhi, lan konfirmasi native. Inti program mriksa identitas folder lan revisi sadurunge panulisan. Nolak utawa mbatalake konfirmasi ora nggawe kunci. Yen dibatalake, panjaluk tetep ngenteni nganti ditolak, disarujuki, utawa kadaluwarsa.
- Impor mbutuhake file ing njero proyek. Aplikasi mriksa ing memori manawa file wis owah wiwit pratinjau. Nalika ngidini pratinjau individual lokal, sampeyan ngidini pambandhingan karo nganti 60 kunci. Pratinjau ing AWS mung mbandhingake nilai saka file. Ing impor, app mriksa konflik ing jalur sing dipilih lan verifikasi nilai anyar sawise panulisan.
- Kertu MCP Apps nampa pengenal panjaluk, kahanan, kadaluwarsa lan, sawise persetujuan, cacahan. Server mriksa validitas sesi lan tujuan sadurunge menehi tandha marang jendela. Tandha lokal mung ngemot UUID, kadaluwarsa ing sak menit, lan ora tau mbukak kunci aplikasi. Jendela mriksa antrean maneh. Anggepen panjaluk sing ora dikarepake minangka ora dipercaya.
- Ing bebarengan, jendela sing wis dibukak kuncine bisa maca file saka proyek-proyek ing pamriksan kanggo nuduhake jeneng lan tujuan. Inti program ngetung saran sacara lokal, tanpa mbandhingake nilai karo brankas. Konfirmasi mbutuhake sandhi lan dialog sistem kanggo sak pilihan. Nampa nganti 20 proyek lokal sing beda ing lingkungan `dev`. Priksa kabeh baris, kalebu sing saka panjaluk liyane sing ngenteni. Klasifikasi miturut jeneng bisa salah lan ora ngganti pamriksan manungsa.
- Pengenal pratinjau bebarengan iku sauntara lan mung sapisan. Pilihan mung bisa ngemot tujuan sing ditawakake ing pratinjau. Inti program mriksa maneh panjaluk, file, lan versi sadurunge nulis. Kegagalan nalika panulisan bisa ninggalake proyek sadurunge wis disarujuki. Operasi sing isih kari mandheg. Priksa asil saben proyek lan kunci sing wis digawe sadurunge nyoba maneh.
- Panjaluk ora ngganti kunci lan ora ngalihake gandhengan. Kanggo nyegah aksès ora langsung, VaultCenter nyegah nggawe liwat alur iki jalur sing ilang sing wis dirujuk dening proyek ing katalog. VaultCenter ora ngerti konsumen ing njaba katalog. Gandhengan sing diidini bakal maringi kunci marang proyek ing eksekusi sabanjure sing diidini.
- Panjaluk kadaluwarsa ing 15 menit yen isih ngenteni. Operasi sing wis diwiwiti bisa rampung sawise wates wektu. Sawise gangguan, aplikasi ora mbaleni panulisan kanthi dhewe. Priksa brankas lan gandhengan sadurunge nggawe panjaluk liyane.

## Operasi nganggo nilai nyata {#operacoes-com-valores-reais}

- Brankas lokal ora nelpon AWS. Saben ruang kerja AWS digandhengake karo profil, akun sing dikarepake, wilayah, lan prefiks. STS lan SSM nampa kredensial sing padha sing diselesaikan SDK ing saben operasi. Ijin IAM minangka pager sing nyata. Waca [AWS lan IAM](aws.md).
- Dhaptar nggunakake metadata. Maca nilai ditindakake ing operasi sing mbutuhake, kalebu pambandhingan, eksekusi, ekspor, pemulihan, verifikasi panulisan, lan pamriksan konflik ing impor. Nilai-nilai liwat memori komponen sing melu. Ora ana jaminan salinan sing digawe dening pustaka, sistem operasi, utawa WebView diresiki.
- Nampilake lan nyalin njaluk maneh sandhi jendela. Penampilan tahan nganti 15 detik lan didhelikake nalika kelangan fokus. App nyoba ngresiki salinan sawise 30 detik utawa nalika ngunci lan metu, yen isine tetep padha. Manajer liyane bisa nyimpen riwayat.
- Ekspor nggawe file teks biasa anyar ing folder proyek, nganggo ijin `0600` ing Unix. Jaga ing njaba Git lan sinkronisasi. Impor ora mbusak file asli. Priksa format tandha kutip lan escape saka pamaca tujuan. Aja nglakokake file variabel minangka skrip.
- Impor lokal nulis kumpulan nilai ing siji transaksi. Pendaftaran gandhengan iku langkah kapisah. Yen langkah iku gagal, priksa kunci sing wis kaserat lan baleni pratinjau.
- Ing SSM, panggawean nggunakake `Overwrite=false`. Kanggo ngganti kunci, app takon versi sadurunge nulis, njaga pengenal KMS, lan mriksa versi sing kaserat kanthi maca maneh. SSM ora nyedhiyakake operasi atomik mbandhingake lan ngganti. Aja nyunting bebarengan. Sawise gagal, waca riwayat sadurunge nyoba maneh. Impor akeh kunci bisa rampung mung sebagian.
- Mulihake nggawe versi parameter liyane. Wektu berlaku kredensial gumantung marang sing ngetokake. Yen ana curiga kapapar, cabut ing asal, terbitna panggantine, lan wiwitana maneh konsumen. Pangeling 90 dina mung dadi pangeling.
- Aktivitas nyimpen 200 acara pungkasan saben brankas lan bisa diowahi dening pangguna sistem. Gunakna kontrol audit akun AWS kanggo penyelidikan independen.

## Distribusi {#distribuicao}

Ing verifikasi lokal versi 0.7.0 tanggal 15/12/2026, `cargo audit` nyathet telung pangeling pangreksan ing `Cargo.lock` kanggo `zbus_names`, `zvariant`, lan `zvariant_derive`. Wit dependensi build Linux x86-64 nggunakake `dbus-secret-service` lan ora nyakup telung pustaka iku. Priksa maneh nalika ganti platform utawa ngaktifake backend gantungan kunci asinkron.

Paket resmi dikompilasi lan dites sacara lokal. Penerbitan tag utawa pull request ora micu build. File `SHA256SUMS` ngiringi distribusi kanggo Linux. Undhuhen bareng paket-paket lan jalanna `sha256sum --check --ignore-missing SHA256SUMS` ing folder unduhan. Bandhingna jeneng lan asil saben file sing diundhuh.

Kanggo sing njaga fork nganggo GitHub Actions, alur `checks.yml` sing ora wajib mung nampa pemicu manual. Alur iki ngunci aksi miturut commit, takon npm lan RustSec, lan nyoba gantungan kunci sing bisa dibuwang. Eksekusi manual ing tag versi uga bisa ngasilake atestasi. Penerbitan lokal ora nampa atestasi iki. Priksa asal sing diterangake ing cathetan versi.

Kanggo paket sing disebarake nganggo atestasi, priksa file lan tag sing dikarepake nganggo GitHub CLI. Ganti kolom nganggo kolom saka versi sing sampeyan undhuh.

```sh
gh attestation verify ARQUIVO --repo DanielMendesSensei/VaultCenter --source-ref refs/tags/vVERSAO --signer-workflow DanielMendesSensei/VaultCenter/.github/workflows/checks.yml
```

Bandhingna commit sing diatestasi karo revisi sing arep sampeyan instal. Checksum piyambak mung mesthekake integritas salinan, tanpa ngenali sapa sing nggawe.

## Nglaporake masalah {#comunicar-problemas}

Gunakna [saluran keamanan pribadi GitHub](https://github.com/DanielMendesSensei/VaultCenter/security/advisories/new) kanggo njlentrehake versi, dampak, lan reproduksi nganggo data fiktif. Aja nerbitake kunci, pengenal akun nyata, file konfigurasi, basis data lokal, log lengkap, utawa tangkapan layar profil pribadi ing issue.
