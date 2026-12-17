# Langkah pisanan

Pandhuan iki nuntun saka mbukak kunci pisanan nganti program nampa kunci sing bener. Kira-kira sepuluh menit. Yen luwih seneng ndeleng app mlaku disik, wiwiti saka [demonstrasi nganggo data sampel](#experimentar-com-dados-de-exemplo).

## Nggawe sandhi lokal {#criar-a-senha-local}

Bukak VaultCenter ing sesi grafis sampeyan lan gawe sandhi paling ora 12 karakter. Sandhi iki mbukak kunci jendela lan nglindhungi operasi sensitif, ing app lan ing terminal. Sing wis nggunakake versi 0.1 mlebu nganggo sandhi sing padha.

Basa ngetutake basa sistem nalika dibukak pisanan. Kanggo ngganti, gunakna pamilih ing layar mlebu utawa, sawise iku, ing **Setelan**.

## Nyimpen kunci pisanan {#guardar-a-primeira-chave}

1. Ing **Brankas lokal**, bukak **Kunci** lan klik **Kunci anyar**. Yen brankas isih kosong, tombole jenenge **Gawe kunci**.
2. Ing **Jalur brankas**, pilih jeneng sing nuduhake gunane kunci, contone `/local/shared/model`. Tempelna nilaine ing **Nilai kunci**.
3. Simpen. Kunci katon ing dhaftar nganggo versi `v1`.

Kanggo mriksa nilaine mengko, **Tampilake kunci** nuduhake isine sajrone 15 detik, lan **Salin kunci** nyoba mbusak salinan ing clipboard sawise 30 detik. Kalorone njaluk sandhi lokal.

Kanggo nggawa sak file, gunakna **Impor file .env**. App nuduhake jenenge variabel, nuduhake duplikat, lan ngidini sampeyan milih tujuan saben variabel. File asline tetep ing panggonane, lan impor ora gelem ngganti nilai beda sing wis disimpen.

!!! warning "Gantungan kunci kudu kasedhiya"
    Ing Linux, brankas nggunakake Secret Service sesi, kayata GNOME Keyring. Yen app ngabari manawa gantungan kunci ora kasedhiya, bukak kunci gantungan kunci lan coba maneh. Waca [Ngatasi masalah](troubleshooting.md#chaveiro-indisponivel).

## Nggandhengake kunci karo proyek {#ligar-a-chave-a-um-projeto}

1. Ing **Proyek**, daftarna folder proyek lan lingkungane, biasane `dev`.
2. Klik **Gandhengake** lan gandhengna jeneng sing dibutuhake program, kayata `MODEL_KEY`, karo jalur `/local/shared/model`.
3. Baleni ing proyek liya, yen sampeyan kepengin. Saben proyek bisa nggunakake jeneng beda kanggo kunci sing padha.

| Proyek | Variabel sing ditampa | Sumber |
| --- | --- | --- |
| Editor | `MODEL_KEY` | `/local/shared/model` |
| Indeksir | `API_KEY` | `/local/shared/model` |

## Ngidini lan mbukak {#autorizar-e-executar}

VaultCenter mung maringake nilai marang perintah sing wis sampeyan priksa. Priksa file sing bisa dieksekusi, folder, lan argumen sadurunge ngidini. Idin iki mung berlaku sauntara lan gugur dhewe yen sampeyan ngganti folder utawa gandhengan proyek.

Liwat terminal, alure kaya iki:

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

Program nampa variabel ing lingkungane. Yen kunci entuk versi anyar, program nampa versi anyar ing eksekusi sabanjure. Perintah `vaultcenter -p editor doctor` nuduhake sapa sing isih nganggo versi lawas. Rinciane ana ing [VaultCenter ing terminal](cli.md#autorizar-e-executar).

## Nggawe serep pisanan {#criar-o-primeiro-backup}

Bukak **Setelan → Nggawe serep**, konfirmasi sandhi lan pilih frasa pemulihan paling ora 16 karakter. Simpen file `.vcbackup` ing piranti liya lan frasane ing panggonan liya.

!!! danger "Sandhi piyambak ora bisa mulihake apa-apa"
    Nilai-nilai gumantung marang kunci sing disimpen ing gantungan kunci sistem. Yen gantungan kunci asli ilang lan ora ana serep sing bisa dipulihake, sandhi VaultCenter ora bisa mbalekake nilai-nilai. [Pandhuan brankas lokal](local-vault.md#criar-uma-copia) nerangake carane nyoba pemulihan.

## Nyoba nganggo data sampel {#experimentar-com-dados-de-exemplo}

Ing layar pisanan, pilih **Coba karo data sampel**. Demonstrasi nggunakake nilai sintetis, ora nelpon AWS, ora mbukak file rahasia, lan ora miwiti program.

1. Pilih **OpenAI**. Rong proyek nggunakake kunci sing padha nganggo jeneng beda.
2. Klik **Simulasi rotasi**. Versi kunci maju lan rong proyek kasebut ditandhani wis lawas.
3. Klik **Miwiti maneh** ing siji proyek wae. Bandhingna versi-versine lan bukak **Riwayat** kanggo nyimulasi pemulihan.

Demonstrasi nyimpen kahanan antarsesi. Skenario sing padha ana ing terminal:

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## Langkah sabanjure {#proximos-passos}

- Mangertia kosakata app ing [Konsep](concepts.md).
- Sambungna akun AWS kanggo nuduhake kunci karo tim ing [AWS Parameter Store](aws.md).
- Ayo agen AI njaluk kunci tanpa ndeleng nilaine ing [Agen lan MCP](agents.md).
- Atur pangeling kadaluwarsa ing [Rotasi lan pangeling](rotation.md).
