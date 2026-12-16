---
title: Terminal
---

# VaultCenter ing terminal

Binari `vaultcenter` nggunakake katalog, sandhi, lan gandhengan sing padha karo desktop. Tanpa `-w`, tujuane yaiku brankas lokal. Kanggo operasi sing dilindhungi, sandhi diwaca saka terminal tanpa echo. Panggunaan pisanan sing dilindhungi ngidini nyetel sandhi. Metadata lan eksekusi tugas sing otorisasine isih berlaku tetep kasedhiya sanajan jendela dikunci.

Paket lengkap ngemot rong program ora wajib. Gunakna [`vaultcenter-rotate`](rotation.md) kanggo ngolah kabijakan sing wis disarujuki lan ngatur akun layanan OpenAI. Gunakna [`vaultcenter-session`](temporary-sessions.md) kanggo ngidini tugas nganggo kredensial AWS sauntara. Ing paket RPM lan DEB, program-program iki ana ing `/usr/lib/vaultcenter/bin`.

## Brankas lokal {#cofre-local}

Jalanna ing folder proyek. Salinan ngemot kabeh versi kunci lokal. Pilih file anyar ing njaba proyek.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

Ing instalasi sing brankase kosong, gunakna `vaultcenter recover "$HOME/VaultCenter.vcbackup"`. Waca [pandhuan pemulihan](local-vault.md) sadurunge ganti komputer.

## Tes tanpa akun AWS {#teste-sem-conta-aws}

Ing oyod repositori, instal CLI nganggo Rust stabil.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

Profil `demo` mung nyimpen versi lan data fiktif. Perintah `simular` nganyari versi sing digunakake tanpa miwiti proses. Demonstrasi ora nggatekake input `save` lan nolak maca lan ngekspor file rahasia.

Saben perintah nampa `--help`. Gunakna `--json` kanggo siji baris JSON saben asil. Lingkungan standare yaiku `dev`. Pilih akun AWS lan demonstrasi sacara eksplisit nganggo `-w` lan proyek nganggo `-p`. Direktori saiki ora tau nemtokake akun dhewe.

## Nyambungake akun {#conectar-uma-conta}

Conto-conto sabanjure nggunakake jeneng fiktif. Setel profil ing AWS CLI v2 nganggo ijin minimal kanggo prefiks sampeyan. Gunakna `--sso` karo IAM Identity Center. Busak opsi iku yen profil nggunakake `aws login`. Setel `ACCOUNT_ID` nganggo 12 digit akun sing dikarepake lan bandhingna karo asil `identify` sadurunge nyambung.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter mriksa validitas identitas ing STS lan mbatesi referensi ing prefiks sing dipilih. Profil AWS lan kabijakan IAM uga kudu ngetutake pamisahan iki. Gunakna ruang kerja beda kanggo akun pribadi, perusahaan, lan lingkungan sing mbutuhake tingkat aksès beda.

## Nggawe lan nuduhake kunci {#criar-e-compartilhar-uma-chave}

Perintah `save` njaluk nilai tanpa echo. Aja nglebokake rahasia ing argumen. Nganggo `--stdin`, wenehna nilai langsung liwat saluran pribadi saka proses liya. Pamaca mbusak jeda baris pungkasan lan nampa nganti 4096 bita. Panggawean biasa gagal yen jalure wis ana.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

Ing njero folder saben proyek, gunakna `init` sapisan saben lingkungan. Ing ngisor, blok pisanan kanggo folder editor lan blok kaloro kanggo folder indeksir.

```sh
vaultcenter -w equipe -p editor init
vaultcenter -w equipe -p editor bind MODEL_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p editor doctor
```

```sh
vaultcenter -w equipe -p indexador init
vaultcenter -w equipe -p indexador bind API_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p indexador doctor
```

Aplikasi bisa nggunakake jeneng beda kanggo siji parameter. `bind` nggabungake referensi. Kanggo ngganti jalur gandhengan sing wis ana, priksa sumbere lan gunakna `bind --replace NOME=/caminho`. Kanggo mbusak gandhengan lokal wae, gunakna `unbind NOME`. Owah-owahan folder utawa gandhengan mbatalake otorisasi eksekusi ing lingkungan iku.

Kanggo nyelidiki duplikat sing wis disimpen ing jalur beda, gunakna `vaultcenter -w equipe compare --confirm`. Konfirmasi ngidini maca sing didekripsi nganti 60 parameter sing digandhengake ing akun iku. Pambandhingan ditindakake ing memori lan mung mulangake klompok jalur sing padha. Ora ana referensi sing diganti kanthi otomatis.

## Ngimpor lan ngekspor {#importar-e-exportar}

Ing oyod proyek, gunakna `scan` kanggo nampilake jeneng file lokal lan `import` tanpa `--apply` kanggo maca pratinjau. Priksa jeneng, tandha data sensitif, lan duplikat. Klasifikasi miturut jeneng iku mung bantuan kanggo pamriksan.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- Pamaca nampa file biasa UTF-8 nganti 1 MiB, nganti 512 variabel, ing format `.env`, `.env.sufixo`, lan `nome.env`. Impor mbutuhake file ing njero proyek. Ora ana eksekusi shell lan ora ana ekspansi variabel.
- Baleni `--map` kanggo milih akeh variabel. Nganggo `--apply`, CLI maca maneh file, mriksa konsistensi pamacan iku nalika panulisan, lan nggunakake nilai sing ana ing eksekusi iku. Pratinjau sadurunge ora nyimpen versi file.
- Nilai sing padha ing tujuan bisa digunakake maneh. Nilai sing beda ngalangi impor. Gagal jaringan ing tengah pirang-pirang panggawean bisa ninggalake sawetara parameter ing SSM. Priksa `list` lan `audit` sadurunge mbaleni. File asli tetep utuh.
- Ekspor mung yen program mbutuhake data ing disk. `vaultcenter -w equipe -p editor export .env.local --confirm` nggawe file teks biasa anyar ing folder proyek, nganggo mode `0600` ing Unix. File sing wis ana ora diganti. Priksa ijin direktori lan aturan pangecualian Git.

## Ngidini lan mbukak {#autorizar-e-executar}

Priksa file sing bisa dieksekusi, direktori, skrip, lan dependensi. Gunakna jalur absolut yen bisa. Nyarujuki pangurus paket uga maringi aksès marang kode sing diwiwiti. Argumen dadi bagean pendaftaran lokal lan ora kena ngemot rahasia.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

Persetujuan njaluk sandhi lan konfirmasi ing terminal. Berlaku 60 menit minangka standar, saka 1 nganti 1440 menit. Panelpon kudu mbaleni perintah lan argumen sing persis sawise `--`. Inti program mriksa revisi, folder, gandhengan, lan SHA-256 file sing bisa dieksekusi. Skrip sing dimuat dening interpreter lan dependensi tetep dadi tanggung jawab sampeyan.

Yen telung aliran disambungake menyang terminal interaktif, program nampa terminal iku. Yen ana aliran sing dialihake, mode winates saka [agen](agents.md) berlaku, tanpa input utawa output lan nganggo wates limang menit. Perintah `run` mulangake kode metu program yen ana ing antarane 0 lan 255.

## Ngganti kunci lan nemokake konsumen {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

Gunakna nomer nyata saka riwayat. Pemulihan nggawe versi liya ing SSM. Layanan ora nyedhiyakake pertukaran kondisional atomik antarane pamriksan lan panulisan. Yen ana prabeda utawa gagal, waca riwayat sadurunge mbaleni. Nganyari parameter ora nggawe utawa nyabut kredensial ing panyedhiya njaba.

Diagnosis mbandhingake parameter sing kasedhiya karo eksekusi pungkasan sing dicathet VaultCenter. Kunci anyar mung tekan program ing wiwitan sabanjure. `doctor` metu nganggo 0 yen kabeh wis anyar, 2 yen ana jeneng sing ilang utawa versi lawas, lan 1 yen pitakon gagal.

## Mindhah referensi wae {#transportar-apenas-referencias}

Kanggo nggawe `vault.toml` anyar ing folder saiki, jalanna `vaultcenter -w equipe -p editor manifest write`. Manifes ngemot lingkungan proyek sing wis kadaftar. Kanggo proyek nganggo siji lingkungan, file bisa kaya iki.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

Priksa sensitivitas jeneng lan jalur sadurunge nuduhake file. File iki ora ngemot nilai, jalur eksekusi lokal, utawa otorisasi. Ing mesin liya, daftarna ruang kerja, mlebu folder proyek, lan lakokna pamriksan.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

Baris kaloro ngganti gandhengan lokal **saka lingkungan iku** nganggo sing ana ing file nalika iku. Ora ana perintah sing maca manifes kanthi otomatis. Priksa maneh tugas sadurunge ngidini eksekusi.

## Referensi perintah {#referencia-de-comandos}

Opsi sing berlaku kanggo kabeh perintah:

| Opsi | Efek |
| --- | --- |
| `-w`, `--workspace` | Milih brankas. Tanpa iku, brankas lokal sing berlaku. Kanggo AWS lan demonstrasi, pilihan tansah eksplisit. |
| `-p`, `--project` | Proyek sing kadaftar ing VaultCenter. |
| `-e`, `--env` | Lingkungan proyek. Standare yaiku `dev`. |
| `--json` | Siji baris JSON saben asil, kanggo skrip. |

| Perintah | Apa sing ditindakake |
| --- | --- |
| `demo` | Nyiyapake demonstrasi sing kapisah, tanpa ngakses AWS. |
| `profiles` | Nampilake profil lokal AWS CLI. |
| `login --profile P --region R [--sso]` | Mbukak autentikasi profil ing browser. |
| `identify --profile P --region R` | Mriksa akun profil liwat STS. |
| `workspaces` | Nampilake brankas sing kadaftar. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | Nyambungake brankas saka `-w` menyang akun, wilayah, lan prefiks, sawise validasi sesi. |
| `list` | Nampilake metadata kunci wae. |
| `compare --confirm` | Mbandhingake ing memori nganti 60 kunci sing digandhengake lan mung nuduhake jalur duplikat. |
| `save CAMINHO [--expected-version N] [--stdin]` | Nggawe kunci utawa nulis versi anyar. Maca nilai tanpa echo. |
| `history CAMINHO` | Nampilake versi-versi, tanpa nilai. |
| `restore CAMINHO --version N --expected-version M --confirm` | Nyalin versi lawas minangka versi anyar. |
| `projects` | Nampilake proyek lan gandhengan. |
| `init` | Ndaftarake folder saiki kanggo `-w`, `-p`, lan `-e`. |
| `bind NOME=/caminho... [--replace]` | Nambah gandhengan. Owah-owahan nyabut otorisasi lingkungan. |
| `unbind NOME...` | Mbusak gandhengan lokal tanpa mbusak kunci. |
| `manifest write` / `manifest apply [--confirm]` | Nulis utawa nerapake `vault.toml` saka folder saiki. |
| `scan` | Nampilake file `.env` ing folder saiki, tanpa mbukak. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | Nuduhake pratinjau impor. Mung nulis nganggo `--map` lan `--apply`. |
| `doctor` | Nuduhake jeneng sing ilang lan versi lawas. Metu nganggo 2 yen ana sing durung rampung. |
| `export ARQUIVO --confirm` | Nulis nilai-nilai ing teks biasa menyang file anyar, nganggo ijin winates. |
| `backup ARQUIVO` | Nggawe salinan sing dienkripsi saka kabeh versi brankas lokal. |
| `recover ARQUIVO` | Mulihake salinan ing brankas lokal sing kosong. |
| `approve [--ttl-minutes N] -- COMANDO...` | Ngidini siji perintah sing persis, 1 nganti 1440 menit (standare 60). |
| `revoke -- COMANDO...` | Nyabut otorisasi siji perintah sing persis. |
| `run -- COMANDO...` | Nglakokake tugas sing wis diidini. |
| `audit` | Nuduhake acara lokal, tanpa nilai. |
| `request NOME` | Nyathet panjaluk ing aktivitas lokal, tanpa maringi aksès. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | Miwiti server MCP liwat stdio. Waca [Agen lan MCP](agents.md). |

Saben perintah nampa `--help` nganggo katrangan lengkap opsi-opsine.
