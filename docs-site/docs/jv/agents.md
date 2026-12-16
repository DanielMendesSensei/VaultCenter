---
title: Agen lan MCP
---

# VaultCenter kanggo agen liwat MCP

Server iki nganggo [MCP liwat stdio](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports). Sampeyan nemtokake ruang kerja, proyek, lingkungan lan, yen perlu, siji tugas ing konfigurasi klien. AI bisa njaluk owah-owahan gandhengan. Persetujuane ditindakake ing aplikasi. Aja tau ngirim kredensial liwat chat.

[Rotasi](rotation.md) lan [sesi STS](temporary-sessions.md) mbutuhake persetujuan lokal ing njaba MCP. Agen ora bisa nyetel jadwal, ngetokake sesi AWS, utawa nampa kunci administratif. Tugas sing wis diidini sadurunge nggunakake versi sing berlaku ing eksekusi sabanjure. Priksa program lan dependensine sadurunge ngidini aksès iki.

## Nggunakake akeh proyek lokal nganggo siji konfigurasi {#usar-varios-projetos-locais-com-uma-configuracao}

Yen klien miwiti proses MCP ing folder proyek, daftarna siji server nganggo `vaultcenter mcp --project-map /caminho/absoluto/projetos.json`. Mode iki mung nggunakake brankas lokal, ing lingkungan `dev`, tanpa nglakokake perintah. Server nolak `-w`, `-p`, lingkungan liya, lan tugas sawise `--`.

Simpen peta ing folder pribadi ing njaba repositori. Ing Unix, file kudu kagungane pangguna sampeyan, nduweni ijin `0600`, lan dadi file biasa tanpa pranala. Gunakna jalur absolut kanonik, kaya sing metu saka `pwd -P`, lan siji pengenal unik saben folder. Lebokna mung oyod sing arep sampeyan idini. Watesan file yaiku 1 MiB.

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

Ing klien sing nduweni bagean `mcpServers`, konfigurasine kaya iki.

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

Proses milih oyod sing paling spesifik nalika diwiwiti. Ing conto, `editor/api/src` nggunakake `editor-api`, `editor/docs` nggunakake `editor`, lan `editor-old` ora melu peta. Yen ora ana sing cocog, MCP nyambung nganggo dhaptar piranti kosong, tanpa mbukak katalog. Ora ana file ing njero repositori sing milih cakupan. Agen ora bisa ngowahi cakupan liwat argumen. Pendaftaran nganggo identitas sing padha ing folder liya bakal mungkasi sambungan.

Standare, saben entri kalebu subfolder-e. Gunakna `"exact": true` ing folder sing ngumpulake proyek-proyek mandhiri. Ing conto, `site` diidini lan `site/cliente` ora duwe piranti, sanajan ana oyod sing luwih amba ing peta. Entri eksplisit sing luwih jero tetep berlaku. Yen sawijining folder dibusak, rute liyane tetep kasedhiya. Busak entri lawas supaya jalur iku ora digunakake maneh.

Sadurunge pendaftaran pisanan, papat jinis panjaluk ing antrean, pitakon resi, lan pamriksan lokal kasedhiya. Priksa ing app nggawe proyek, folder, lan gandhengan pisanan. Nalika disarujuki, app nulis proyek lan gandhengan bebarengan. Yen ditolak utawa dibiyarake kadaluwarsa, folder tetep ora kadaftar. Sawise disarujuki, sesi asli isih bisa takon resi. Sambungna maneh kanggo nyambut gawe nganggo gandhengan anyar.

Cakupan ngetutake folder proses nalika diwiwiti. Yen ngganti proyek utawa ngowahi peta, mungkasi proses lan sambungna maneh. Yen klien tansah miwiti ing folder tetep utawa nggunakake maneh proses sing padha ing antarane proyek, gunakna pamilih lokal utawa setel server eksplisit saben proyek.

### Milih proyek saben panjaluk ing Linux {#escolher-o-projeto-a-cada-pedido-no-linux}

Ing klien tanpa folder kerja sing dipercaya, kayata Claude Desktop, gunakna argumen iki minangka gantine sing sadurunge.

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

Pamilih ora nggatekake folder saiki. Kanggo saben panjaluk gawe, ndaftar kunci, impor, utawa gandhengan, VaultCenter mbukak dhaptar proyek lokal liwat `/usr/bin/zenity`. Priksa proyek lan folder. Milih tujuan mung nglebokake panjaluk ing antrean. Persetujuan tetep ing aplikasi. Mbatalake, ninggalake jendela mbukak sajrone 45 detik, utawa nyoba tanpa antarmuka grafis bakal mungkasi panjaluk.

Klien nampa pengenal, kahanan, lan wates wektu. Kertu uga nuduhake cacah sawise disarujuki. Peta lan gandhengan ora melu ing wangsulan. Pitakon mung nampa 50 pengenal paling anyar sing ditetepake dening sambungan sing padha. Nyambung maneh mungkasi pitakon iki. Ora ana diagnosis umum, panjaluk aksès mandhiri, utawa eksekusi tugas ing mode iki.

## MCP App lan pamriksan bebarengan {#widget-e-revisao-em-lote}

Wiwit versi 0.5.0, VaultCenter nyakup [MCP App](https://modelcontextprotocol.io/extensions/apps/overview) ing server lokal: kertu pamriksan sing katon ing njero obrolan. Ing versi sadurunge diarani widget. Sumber `ui://vaultcenter/review.html` nggunakake protokol MCP Apps lan nampa jembatan widget OpenAI, mula kertu sing padha bisa kanggo Claude lan Codex. Kertu iki makarya tanpa server HTTP, terowongan, utawa akun awan. Tampilane gumantung marang klien lan versi: ing terminal, panjaluk katon minangka teks. Konfigurasi lokal liwat `stdio` kudu ana ing komputer sing nyimpen brankas. Konfigurasi iki ora nyambungake obrolan remot menyang komputer.

Kertu nggunakake warna, font, lan ikon aplikasi lan ngetutake tema padhang utawa peteng saka klien. Kertu nuduhake kahanan panjaluk, wates wektu, lan cacah sing disarujuki, ora tau jeneng variabel, jalur, utawa nilai.

![Kertu MCP App nganggo panjaluk fiktif sing ngenteni lan tombol Priksa ing komputer iki](../assets/images/review-widget.png)

1. Njaluka impor miturut proyek utawa gandhengan referensi sing wis ana. Panjaluk kadaluwarsa sajrone 15 menit. Tuduhna AI menyang VaultCenter lan dhawuhana supaya ora mbukak file utawa nuduhake isine.
2. Ing kertu, klik **Priksa ing komputer iki**. Yen klien mung nuduhake teks, dhawuhana nelpon `vaultcenter_review` nganggo pengenal panjaluk utawa bukak **Brankas lokal → Panjaluk AI → Priksa bebarengan**. Bukak kunci brankas ing jendela native. Priksa proyek sing disorot lan panjaluk liyane sing kalebu.
3. Pamriksan nglumpukake nganti 20 proyek lokal sing beda ing `dev`. Kanggo saben impor, aplikasi nyoba `.env` ing oyod lan, yen ora ana, siji file sing pungkasane `.env`. Yen ragu, pilih file ing aplikasi. Gunakna **Pilih saran** lan priksa jenenge. Gandhengan nganggo referensi eksplisit njaluk sampeyan nandhani kothak proyek utawa variabel. Kanggo milih referensi beda utawa nggoleki kunci sing padha ing brankas, gunakna pamriksan individual.
4. Klik **Tinjauan**, priksa proyek sing ora melu, file, lan tujuan. Tandhani konfirmasi, ketik sandhi lokal, lan pilih **Sarujuki bebarengan**. Priksa dialog sistem. Operasi mandheg ing gagal nulis pisanan lan njaga apa sing wis disarujuki. Panjaluk ing njaba pilihan tetep ing antrean nganti dilayani utawa kadaluwarsa.
5. Anyarana kertu kanggo takon panjaluk iku. Piranti `vaultcenter_review_status` mung mulangake pengenal, kahanan, wates wektu, lan cacah sing disarujuki. Pitakon umum `vaultcenter_request_status` saka proyek tetep uga bisa mulangake jeneng lan referensi sing disarujuki. Ora ana piranti iki sing maringi nilai utawa ngidini perintah.

![Pamriksan ing aplikasi nganggo siji saka telung proyek fiktif sing dipilih](../assets/images/review-batch.png)

### Instal ing klien lokal {#instalar-nos-clientes-locais}

- **Codex lan Claude Code** bisa nggunakake peta miturut folder sing diterangake ing ndhuwur. Wiwitana maneh proses MCP sawise nganyari binari. Kanggo pambukaan otomatis, instal `vaultcenter` lan `vaultcenter-desktop` saka versi sing padha ing folder sing dipercaya sing padha.
- **Claude Desktop** nuduhake kertu nganggo konfigurasi `mcpServers` lan pamilih Linux ing ndhuwur. Ing Linux, filene yaiku `~/.config/Claude/claude_desktop_config.json`. File iki bisa nyimpen rahasia server liya, mula sunting dhewe lan aja tempel isine ing obrolan. Yen klien miwiti maneh sambungan, tututi panjaluk sadurunge langsung ing VaultCenter.
- **ChatGPT Desktop lan Codex** sing ndhukung [plugin lokal](https://developers.openai.com/plugins/deploy/desktop-only) nggunakake paket `vaultcenter-widget` saka kaca versi, sing nggawa MCP App minangka plugin. Plugin iki njaluk proyek liwat Zenity saben panjaluk. Gawenen disik peta ing `~/.config/vaultcenter/projects.json` nganggo ijin `0600` lan priksa paket liwat `SHA256SUMS`.

```sh
tar -xzf vaultcenter-widget-0.7.1-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.1"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

Bukak maneh klien lan priksa manawa plugin wis diuripake. Yen wis ana server miturut folder, pilih mung siji kanggo ngirim saben panjaluk. Paket ngemot binari lan konfigurasi umum plugin. Jaga peta tetep pribadi ing njabane. Instal paket anyar saben versi. Kanggo nggawe paket saka kode, kompilasi kalorone file sing bisa dieksekusi miturut [pandhuan kompilasi](install.md#compilar) lan jalanna `bash scripts/package-widget.sh` nganggo folder anyar, ing njaba repositori.

## Nyambungake proyek lokal {#conectar-um-projeto-local}

Daftarna proyek lan lingkungan ing aplikasi utawa jalanna `vaultcenter -p editor -e dev init` ing folder proyek. Setel klien MCP nganggo jalur absolut binari sing wis diinstal. Conto nggunakake brankas lokal standar, tanpa aksès menyang tugas.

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

Gunakna pangguna lan direktori data sing padha karo aplikasi. Kanggo ruang kerja AWS sing wis kadaftar, tambahana `"-w", "equipe"` sadurunge `"-p"`. Gawe siji konfigurasi saben proyek lan lingkungan.

## Nyarujuki panjaluk {#aprovar-um-pedido}

Contone, dhawuhana AI gawe `JWT_SECRET` liwat VaultCenter lan ngenteni persetujuan sampeyan. Kanggo kredensial sing ditetepake layanan liya, dhawuhana njaluk pendaftaran variabel miturut jeneng.

1. AI nampa pengenal, kahanan panjaluk, lan wates wektu ing detik Unix. Panjaluk bisa teka nalika aplikasi ditutup.
2. Bukak ruang kerja sing cocog ing aplikasi, mlebu **Panjaluk AI** lan priksa tindakan, proyek, folder, lingkungan, lan gandhengan. Kanggo nolak, gunakna **Tolak**.
3. Kanggo nyimpen kredensial njaba, ketik nilaine ing kolom sing dilindhungi ing app. Kanggo ngimpor, pilih file ing njero proyek lan pilih variabel ing pratinjau. Kanggo nggandhengake, pilih kunci sing wis ana utawa priksa referensi sing disaranake.
4. Priksa tujuan lan konfirmasi persetujuan nganggo sandhi lan dialog sistem. AI bisa takon resi nganggo pengenal. Mung pitakon panjaluk sing wis disarujuki ing sesi proyek tetep sing ngemot jeneng lan jalur gandhengan sing diidini.

| Piranti | Input conto | Efek sawise disarujuki |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | Nggawe 32 bita acak ing VaultCenter, nyimpen minangka 64 karakter heksadesimal, lan nggandhengake variabel. |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | Nyimpen lan nggandhengake nilai sing sampeyan lebokake ing app. |
| `vaultcenter_import` | `{}` | Ngimpor lan nggandhengake pilihan sing digawe ing app. Agen ora menehi jalur file lan ora nampa pratinjau. |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | Nggandhengake kunci saka ruang kerja sing padha. AI bisa nyaranake referensi sing dikenal, contone `{"name":"API_KEY","reference":"/local/shared/api"}`. |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | Takon panjaluk ing ruang kerja, proyek, lan lingkungan sing padha. Ora nyarujuki utawa nganyari panjaluk. |

Kanggo nggawe, nyimpen, utawa nggandhengake kunci, pilih jeneng variabel sing isih bebas ing lingkungan. Impor njaga gandhengan sing wis ana lan ngidini nggunakake maneh referensi sing nilaine padha. Ing brankas lokal, pratinjau mbandhingake nganti 60 kunci kanggo nyaranake duplikat. Ing ruang kerja AWS, pratinjau ora nylusuri brankas kanggo nggoleki nilai sing padha.

Ing layar ngisor iki, variabel pisanan nggunakake maneh kunci sing wis ana, kaloro nggawe kunci, lan katelu ora melu impor. Klien MCP mung nampa rong gandhengan sing dipilih sawise disarujuki.

![Pratinjau impor ing aplikasi nganggo proyek fiktif lan nilai sing didhelikake](../assets/images/pedidos-da-ia.png)

Panjaluk bisa ana ing kahanan ngenteni (`pending`), mlaku (`processing`), disarujuki (`approved`), ditolak (`rejected`), kadaluwarsa (`expired`), wis lawas (`stale`), utawa gagal (`failed`). Panjaluk sing ngenteni kadaluwarsa sajrone 15 menit. Watesane yaiku 50 panjaluk mbukak saben ruang kerja. Resi kasedhiya nganti 24 jam sawise digawe. Yen gagal, priksa brankas sadurunge mbaleni operasi.

Ngowahi gandhengan nyabut otorisasi perintah ing lingkungan iku. Wiwitana maneh server MCP kanggo nyambut gawe nganggo revisi anyar. Sesi sadurunge isih bisa takon resi nganggo pengenal. Panjaluk ora ngidini maca nilai, nyarujuki, nampilake dhaptar kunci, milih file, utawa nulis nilai sing ditampa liwat protokol.

## Nyoba nganggo data fiktif {#testar-com-dados-ficticios}

Instal [CLI](cli.md), jalanna `vaultcenter demo` sapisan, lan daftarna server lokal ing klien MCP. Conto ing ngisor nggunakake format klien nganggo bagean `mcpServers`. Gunakna jalur absolut saka instalasi binari sing dipercaya.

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

Dhawuhana agen nelpon `vaultcenter_status`. Demonstrasi diwiwiti nganggo siji variabel. Jalanna `vaultcenter -w demo save /demo/shared/openai --expected-version 1` ing profil demonstrasi anyar kanggo nyimulasi rotasi. Diagnosis sabanjure ngenali referensi sing wis lawas. `vaultcenter_run` nganyari versi sintetis. Lima piranti antrean persetujuan mung katon ing ruang kerja lokal utawa AWS.

## Piranti liyane {#outras-ferramentas}

| Piranti | Input | Efek |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | Mulangake `ok`, cacah, lan jeneng variabel sing ilang utawa wis lawas. |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | Nyathet panjaluk nominal ing aktivitas lokal. Ora maringi aksès lan ora ngirim pesen. |
| `vaultcenter_run` | `{}` | Mung katon yen ana tugas tetep ing konfigurasi. Mulangake sukses utawa gagal, tanpa output proses. |

Gunakna pengenal kayata `MODEL_KEY` ing panjaluk. Piranti lawas `vaultcenter_request_access` mung nggawe cathetan ing aktivitas. Kanggo njaluk owah-owahan nganggo persetujuan ing aplikasi, gunakna piranti antrean.

## Nggandhengake tugas {#vincular-uma-tarefa}

Pilih program sing wektune winates, tanpa input interaktif. Priksa repositori, file sing bisa dieksekusi, skrip, lan dependensi. Perintah nampa nilai ing lingkungan, kaya proses anak apa wae sing ngwarisi. Perintah isih bisa ngakses file lan jaringan miturut ijin sistem operasi.

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

Sawise iku, gunakna argumen sing padha ing konfigurasi server.

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

Saben eksekusi, inti program mriksa revisi proyek, identitas folder, file sing bisa dieksekusi lan SHA-256-ne, argumen, variabel, lan wates wektu. Persetujuan berlaku 60 menit minangka standar. Tetepna interval 1 nganti 1440 nganggo `approve --ttl-minutes 15 -- ...`. Ngunci jendela ora mbatalake otorisasi sing lagi berlaku. Server nyetel revisi nalika diwiwiti. Yen gandhengan owah, wiwitana maneh MCP lan priksa ijin.

Proses diwiwiti nganggo lingkungan resik, mung variabel sing diidini lan, ing Unix, `PATH` tetep. Mode agen nolak variabel kontrol, mbuwang telung aliran proses, lan mbatesi eksekusi nganti limang menit. Agen mung nampa asile. Operasi dicathet ing katalog lokal.

Kanggo nyegah eksekusi anyar, jalanna `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check`. Nyabut ora mungkasi proses sing wis nampa variabel. Ngowahi gandhengan uga ora ngesahake persetujuan sadurunge.

## Wates kapercayan {#fronteira-de-confianca}

- Setel server ing panggonan sing dikuwasani pemilik, ing njaba repositori pihak katelu. Gunakna siji proses saben lingkungan lan identitas AWS nganggo aksès minimal.
- Yen agen uga nduweni aksès tanpa watesan menyang terminal, profil AWS, utawa file pangguna, agen bisa tumindak ing njaba watesan protokol. Pisahna agen saka pangguna sing nyekel kredensial saben risiko iku sing dikuwatirake.
- Gunakna `vaultcenter_run` mung karo tugas sing dipercaya. Server nglayani siji panjaluk saben wektu lan ngenteni tugas rampung utawa wates limang menit.
- Komunikasi nggunakake siji pesen JSON-RPC saben baris, nganggo watesan 64 KiB saben pesen sing ditampa. Klien diwiwiti nganggo `initialize` lan `notifications/initialized`. Server ora mbukak port jaringan.
