---
title: Program lokal
---

# Program lokal ing Linux

Binari `vaultcenter-app` sing ora wajib miwiti program sing digandhengake karo proyek pangembangan ing brankas lokal. Pamriksan ditindakake dening pemilik brankas ing terminal. Idin iki mandhiri saka persetujuan perintah MCP lan ora nambah piranti ing server MCP.

## Sadurunge nggunakake {#antes-de-usar}

Gunakna mung ing sesi pribadi lan nganggo adaptor sing kodene wis sampeyan priksa. Saben adaptor yaiku program Python lokal. Adaptor nampa nilai variabel liwat lingkungan. Kode aplikasi lan proses anak bisa duwe aksès marang kredensial. Pilih mung jeneng sing perlu lan busaken variabel saka lingkungan subproses sing ora nggunakake. Proses apa wae saka pangguna sing padha sing bisa nglakokake peluncur bisa njaluk profil sing wis diidini. Lindhungi uga akun sistem iku.

Peluncur mriksa jalur, identitas folder, gandhengan, interpreter, adaptor, lan file sing kadhaptar ing profil. Pamriksan ora kanthi otomatis nyakup kabeh dependensi lan ora nyegah pertukaran file bebarengan dening proses liya saka akun sing padha. Gunakna folder pribadi lan aja nggunakake proyek sing nglakokake kode pihak katelu tanpa dipriksa. Isolasi jaringan kudu dileksanakake ing verifikator saben proyek. Opsi `check` nutup input standar lan mbuwang output.

## Nyiyapake profil {#preparar-um-perfil}

Kompilasi nganggo `cargo build --release --locked -p vaultcenter --bin vaultcenter-app`. Instal binari ing folder pribadi sing dilindhungi. Gawe folder pribadi ing `~/.local/lib/vaultcenter/consumers/` kanggo adaptor sampeyan. Saben file kudu nduweni ijin `0600` utawa `0700`. Python sistem nglakokake file nganggo `-I -B`. Ora ana interpreter perintah ing antarane peluncur lan adaptor.

Simpen rencana ing JSON pribadi, ing njaba repositori. Gunakna jalur absolut nyata. Conto nganggep proyek wis kadaftar ing lingkungan `dev`.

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

Kolom `names` sing ora ana utawa kosong nyakup kabeh gandhengan. Kolom `source` nuduhake file sing digunakake ing pambandhingan wiwitan. Yen `forward` diuripake, adaptor kudu mriksa validitas argumen sadurunge nggunakake. Aja nampa program sembarang, perintah shell, direktori plugin, utawa file konfigurasi sing dipilih dening panelpon. Aja nglebokake kredensial ing argumen.

## Mriksa lan ngidini {#conferir-e-autorizar}

Ing persetujuan lokal, ketik `ATIVAR` lan gunakna sandhi VaultCenter. Ketikan didhelikake. Sampeyan bisa nyoba nganti kaping telu saben pamriksan utawa mencet Enter nganggo kolom kosong kanggo mbatalake.

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

Opsi `--compare` mriksa nilai-nilai sing digandhengake ing brankas lan ing file asli sadurunge nyathet otorisasi. Prabeda mbatalake kabeh kumpulan. Tes sing migunani kudu mbukak pamuat aplikasi nganggo salinan pribadi konfigurasi tanpa baris-baris sing wis dipindhah. Priksa asile sadurunge mbusak baris-baris iku saka asline. Simpen salinan sing dienkripsi lan baleni tes sawise ngganti.

Kanggo nyakup profil panggunaan normal, priksa rencana sing padha lan setujuni tanpa `--checks-only`. Wektu berlaku standare yaiku 24 jam. Opsi eksplisit `--until-revoked` njaga profil tetep diidini nganti dicabut utawa gandhengan owah. Sawise file diresiki, aja nganggo `--compare` nalika nganyari. Owah-owahan ing file sing dikancing ngalangi eksekusi nganti ana pamriksan anyar.

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

Pencabutan mung mengaruhi eksekusi anyar. Proses sing wis ana bisa terus nganggo kredensial sadurunge nganti diwiwiti maneh. Profil ora melu ing salinan portabel brankas. Jaga rencana lan adaptor kanthi kapisah lan priksa ijin nalika mulihake instalasi.

## Nambah pengenal sawise migrasi {#acrescentar-identificadores-depois-da-migracao}

Yen pengenal umum nduweni teks sing padha karo kredensial tes, jaga referensi tetep beda. Kanthi mangkono, ngganti kredensial ora ngowahi pengenal. Siyapna rencana nganggo kabeh profil saka siji proyek, folder sing padha, lan file sumber sing padha. Gunakna `review` sadurunge `approve` nganggo opsi `--add-id=EXAMPLE_CLIENT_ID`. Opsi iki bisa dibaleni kanggo jeneng sing mungkasi nganggo `_CLIENT_ID` utawa `_ACCESS_KEY_ID`. Saben variabel entuk referensi dhewe ing `/local/<projeto>/dev/`.

Pamriksan nuduhake jeneng lan tujuan. File kudu tetep padha nganti konfirmasi. Revisi proyek anyar mbatalake otorisasi sadurunge lan mung nyathet profil sing disarujuki. Operasi iki ora mbusak baris saka file sumber. Baleni tes nganggo konfigurasi sing resik sadurunge nyunting file. Anyarana manifes lan salinan sawise owah-owahan.
