---
title: Serep ing S3
---

# Serep portabel ing S3 liwat Linux

Layanan ngetutake brankas lokal nalika pangguna mlebu. Sawise panulisan ing SQLite, layanan ngenteni rong detik, mbandhingake kahanan karo kiriman pungkasan sing wis dikonfirmasi, lan nggawe salinan yen ana owah-owahan. Pamriksan uga mlaku sawise login lan kira-kira saben limang menit. Owah-owahan sing cepet bisa ngasilake mung siji salinan nganggo pirang-pirang versi kunci.

File tetep nganggo format `VCBACK01`. Gunakna frasa pemulihan sing padha karo salinan sing sampeyan pilih nalika ngaktifake seri. Kanggo mulihake, undhuhen versi sing dikarepake lan bukak **Nguripake cadangan** ing brankas kosong. Salinan ngemot referensi, nilai, lan riwayat versi. Manifes proyek lan ijin eksekusi disimpen kapisah. Layanan ora nyalin basis data SQLite, data autentikasi, utawa entri gantungan kunci menyang AWS.

## Instalasi pisanan {#primeira-instalacao}

Konfigurasi iki ora wajib. Installer ora nggawe akun, bucket, utawa pangguna IAM. Installer nggunakake brankas lokal standar ing sesi grafis Linux nganggo systemd pangguna lan Secret Service sing wis dibukak kuncine. Yen mesin wis duwe layanan, priksa kahanane ing bagean [Operasi](#operacao-no-computador-configurado). Aja mbaleni instalasi ing ndhuwur konfigurasi sing wis ana.

1. Ing VaultCenter, gawe salinan portabel sing anyar lan priksa pemulihan ing brankas kosong. Simpen frasa kanthi kapisah. Nganti konfigurasi rampung, aja nyunting kunci.
2. Ing akun AWS tujuan, siyapna bucket S3 pribadi kanggo panggunaan umum, nganggo ACL dipateni, kabeh pamblokiran aksès umum, SSE-S3, lan [versioning aktif](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html). Entenana 15 menit sawise ngaktifake versioning pisanan. Gunakna jeneng tanpa titik. Obyek `portable/VaultCenter.vcbackup` kudu bebas. Gunakna bucket beda kanggo saben brankas.
3. Gawe pangguna IAM eksklusif kanggo ngirim, tanpa jalur khusus, login konsol, klompok, utawa ijin liyane. Ganti `meu-bucket-de-backup` ing ngisor nganggo jeneng sing dipilih lan pasangna kabijakan marang pangguna. Gawe kunci aksès eksklusif lan siyapna ngetik ing terminal. Aja nggunakake kredensial administratif.

```json
{
  "Version": "2012-10-17",
  "Statement": [{
    "Effect": "Allow",
    "Action": "s3:PutObject",
    "Resource": "arn:aws:s3:::meu-bucket-de-backup/portable/VaultCenter.vcbackup",
    "Condition": {
      "Bool": { "aws:SecureTransport": "true" },
      "StringEquals": { "s3:x-amz-server-side-encryption": "AES256" }
    }
  }]
}
```

4. Priksa manawa sampeyan duwe Python 3.11 utawa luwih anyar, `/usr/bin/secret-tool`, `/usr/bin/systemctl`, lan AWS CLI v2 ing `~/.local/bin/aws`. Yen sampeyan wis nggunakake AWS CLI v2 ing jalur liya, gawe pranala menyang file sing bisa dieksekusi iku ing panggonan sing dikarepake. Gunakna akun Linux sing padha sing nduweni brankas, tanpa `sudo`.
5. Yen RPM utawa DEB wis diinstal, mlebua ing `/usr/lib/vaultcenter`. Karo paket lengkap `.tar.gz`, mlebua ing folder sing wis diekstrak sing ngemot `bin/` lan `scripts/`. Jalanna perintah ing ngisor ing Bash. Papat kolom pisanan nemtokake tujuan. Ora ana siji-sijia sing dadi ID kunci aksès.

```bash
read -r -p 'Nome do bucket S3: ' bucket
read -r -p 'Número da conta AWS (12 dígitos): ' account
read -r -p 'Região do bucket: ' region
read -r -p 'Nome do usuário IAM exclusivo: ' uploader
read -r -p 'Caminho absoluto do backup portátil: ' backup
python3 -I -B scripts/install-portable-s3.py \
  --bucket "$bucket" --account "$account" --region "$region" \
  --user "$uploader" --backup "$backup"
```

Priksa tujuan, ketik `ATIVAR` lan wenehna sandhi lokal lan frasa salinan ing kolom sing didhelikake. Sawise iku, ketik ID lan kunci rahasia aksès IAM ing rong kolom sing didhelikake saka installer. Aja nglebokake nilai-nilai iki ing baris perintah. Kiriman pisanan nggunakake salinan sing wis dipriksa. Monitor mung diuripake sawise S3 ngonfirmasi panulisan.

Yen installer nuduhake manawa bisa diterusake, baleni perintah nganggo parameter sing padha lan `--resume` ing distribusi sing padha. Yen obyek wis ana tanpa resi lokal, priksa versi lan file ing AWS sadurunge nyoba maneh. Kiriman pisanan ora tau ngganti obyek sing wis ana.

## Otorisasi lan watesan {#autorizacao-e-limites}

- Otorisasi iku lokal lan mandhiri saka MCP. Perintah `vaultcenter-backup enable` njaluk konfirmasi ing terminal, sandhi lokal, lan frasa saka serep sing wis dites. Perintah ngautentikasi file lan mbandhingake isine karo brankas sadurunge ngidini.
- Seri nggunakake salt Argon2id anyar. VaultCenter mung nyimpen salt lan kunci turunan seri, dienkripsi nganggo kunci sistem lan digandhengake karo identitas brankas lan tujuan S3. Saben file nggunakake nonce acak 192 bit lan XChaCha20-Poly1305. Sandhi lan frasa pemulihan ana ing njaba konfigurasi.
- Kunci turunan ngidini mbukak salinan otomatis saka seri iku. Lindhungi sesi lokal lan gantungan kunci. Proses sing nggawe file kudu ngakses nilai ing memori. Integrasi karo S3 nampa file sing wis dienkripsi.
- Otorisasi tahan nganti dicabut. Nggawe serep manual anyar utawa ngganti sandhi lokal ora ngowahi frasa seri otomatis. Kanggo ngganti frasa, cabut aksès lan idinana seri anyar nganggo salinan anyar saka brankas sing padha. Versi lawas tetep mbutuhake frasa sing nggawe.
- Pangirim nggunakake kredensial khusus ing Secret Service lan deskriptor anonim sing disegel kanggo AWS CLI. Ora nggunakake profil administratif mesin. Otorisasi IAM sing dibutuhake yaiku `s3:PutObject` ing obyek `portable/VaultCenter.vcbackup`, nganggo HTTPS lan SSE-S3 AES256. Aja maringi ijin maca, nampilake dhaptar, utawa mbusak marang pangirim. Pemulihan mbutuhake login kapisah nganggo ijin maca.
- Gunakna bucket pribadi, nganggo ACL dipateni, versioning aktif, lan pamblokiran aksès umum. Sistem mriksa akun lan pangguna liwat STS, pemilik bucket sing dikarepake, wangsulan checksum SHA-256, lan pengenal versi. File lan resi lokal dianyari mung sawise konfirmasi S3. Wangsulan sing ilang bisa nyebabake versi anyar nalika dikirim maneh.
- Versioning njaga generasi sadurunge. Wong sing duwe kuwasa administratif isih bisa mbusak. Layanan ora nggunakake Object Lock lan ora nemtokake kadaluwarsa utawa pambusakan otomatis.

## Operasi ing komputer sing wis disetel {#operacao-no-computador-configurado}

Perintah bantu `vaultcenter-backup` dikompilasi kapisah ing Linux. Instalasi layanan iku ora wajib lan lokal. Aplikasi standar ora ngaktifake akun AWS lan ora nggawe sumber daya ing awan.

| Komponen | Panggonan |
| --- | --- |
| Perintah otorisasi | `~/.local/bin/vaultcenter-backup` |
| Generator lan pangirim | `~/.local/libexec/vaultcenter-backup` lan `~/.local/libexec/vaultcenter-s3.py` |
| Konfigurasi pribadi | `~/.config/vaultcenter-s3/config.json` |
| Salinan pungkasan sing wis dikonfirmasi | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| Resi S3 | `~/.local/state/vaultcenter-s3/latest.json` |
| Unit pangguna | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

Resi nyathet tanggal UTC, cacahan, pengenal versi S3, tujuan, lan digest file sing dienkripsi. Panandha `~/.local/state/vaultcenter-s3/pending` nuduhake kegagalan ing upaya pungkasan. Nalika sesi mbukak, layanan nampilake notifikasi kegagalan paling akeh sapisan saben jam. Salinan tanpa owah-owahan ora nggawe lalu lintas menyang AWS.

Kanggo mriksa monitor lan upaya pungkasan, gunakna

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

Kanggo ngendheg kiriman, gunakna

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

Kanggo nerusake nalika otorisasi isih berlaku, gunakna

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

Kanggo mbatalake seri, endhegna kiriman lan jalanna `vaultcenter-backup revoke` ing terminal lokal. Perintah mbusak otorisasi sing dienkripsi. Serep sadurunge tetep ana. Nalika mesin disingkirake kanthi tetep, pateni uga kredensial khusus ing IAM lan busak entri ing Secret Service. Nyabut aksès lokal ora mbatalake kredensial jaringan.

## Tes kapisah {#teste-isolado}

Tes nggunakake folder sementara ing memori, gantungan kunci liyane, lan simulasi API S3 tanpa sambungan jaringan. Mbutuhake Linux, Bubblewrap, Secret Service GNOME, D-Bus, Python 3, lan pexpect.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
