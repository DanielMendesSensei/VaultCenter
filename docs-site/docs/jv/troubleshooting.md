# Ngatasi masalah

Masalah sing kerep kedadean, tegese apa, lan apa sing kudu ditindakake. Yen kasus sampeyan ora ana ing kene, bukak [issue ing GitHub](https://github.com/DanielMendesSensei/VaultCenter/issues) nganggo data fiktif. Kanggo cacat keamanan, gunakna [saluran pribadi](security.md#comunicar-problemas).

## Gantungan kunci ora kasedhiya {#chaveiro-indisponivel}

Brankas lokal nyimpen kunci enkripsi ing gantungan kunci sistem. Ing Linux, iki mbutuhake sesi grafis nganggo Secret Service, kayata GNOME Keyring.

1. Priksa manawa sampeyan mlebu liwat sesi grafis, dudu mung liwat SSH.
2. Bukak kunci gantungan kunci lan coba maneh.
3. Yen entri gantungan kunci ilang, aja mbusak katalog lan aja nginstal ulang app: iki ora bisa mulihake kunci. Jaga folder lawas lan pulihna serep ing instalasi kapisah, kaya sing dituduhake ing [pandhuan brankas lokal](local-vault.md#recuperar-em-outro-computador).

## App ora bisa dibukak: versi glibc {#o-app-nao-abre-versao-da-glibc}

Build sing diterbitake mbutuhake glibc 2.39 utawa luwih anyar. Distribusi sing luwih lawas nuduhake kesalahan nganggo `GLIBC_2.39 not found`. Anyarana distribusi utawa [kompilasi saka kode](install.md#compilar).

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

Paket RPM lan DEB nyelehake CLI ing `/usr/lib/vaultcenter/bin`, ing njaba `PATH`. Gawe pranala ing `~/.local/bin`, kaya sing dituduhake ing [instalasi](install.md#instalar).

## Agen ora weruh piranti VaultCenter {#o-agente-nao-ve-as-ferramentas}

Nganggo peta pribadi proyek, server MCP mung nawakake piranti yen proses diwiwiti ing njero folder sing kadaftar. Ing njaba peta, server tanpa piranti, kanthi sengaja.

- Priksa manawa klien mbukak sesi ing folder proyek.
- Priksa manawa folder ana ing `~/.config/vaultcenter/projects.json`.
- Sawise ngganti gandhengan, wiwitana maneh sesi MCP. Sesi lawas tetep nganggo revisi sadurunge.

Rinciane ana ing [Agen lan MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao).

## Panjaluk AI ilang {#o-pedido-da-ia-sumiu}

Panjaluk sing ngenteni kadaluwarsa ing 15 menit. Njaluka maneh marang agen lan bukak **Panjaluk AI** ing brankas sing cocog. Yen kertu pamriksan ora katon ing chat, gunakna **Brankas lokal → Panjaluk AI → Tinjau bebarengan**.

## Kertu katon tanpa tombol {#o-cartao-aparece-sem-botoes}

Ing versi 0.6.0 lan 0.7.0, kertu MCP App mandheg ing "Review in VaultCenter", tanpa **Tinjau ing komputer iki**. Klien ngalangi skrip kertu amarga hash-e ing kabijakan keamanan (CSP) kertu wis kuna ing versi-versi iku. Versi 0.7.1 mbenerake cacat iki: anyarana VaultCenter lan wiwitana maneh klien AI. Nganti nganyari, panjaluk tetep sah: bukak **Brankas lokal → Panjaluk AI** ing app lan setujuni saka kono.

## Pamilih proyek ora katon {#o-seletor-de-projeto-nao-aparece}

Mode `--choose-project`, sing digunakake ing klien tanpa folder tetep kayata Claude Desktop, mbukak pamilih liwat Zenity. Instal Zenity lan priksa manawa klien mlaku ing sesi grafis sampeyan.

## `doctor` rampung nganggo kode 2 {#doctor-termina-com-codigo-2}

Diagnosis nggunakake telung kode metu:

| Kode | Tegese |
| --- | --- |
| `0` | Kabeh wis anyar. |
| `2` | Ana jeneng sing ilang utawa ana program sing mlaku nganggo versi lawas. Wiwitana maneh program utawa priksa gandhengan. |
| `1` | Pitakon gagal, contone amarga sesi AWS kadaluwarsa. |

## Eksekusi ditolak {#a-execucao-foi-recusada}

Otorisasi gugur nalika folder, gandhengan, utawa file sing bisa dieksekusi owah. Inti program mbandhingake SHA-256 file sing bisa dieksekusi ing saben eksekusi, mula nganyari program uga njaluk persetujuan anyar. Priksa perintah lan idinana maneh.

Ing njaba terminal interaktif, eksekusi mlaku ing mode winates: tanpa input lan tanpa output, nganggo wates limang menit.

## Sesi AWS kadaluwarsa {#a-sessao-aws-expirou}

Anyarana login profil nganggo `aws sso login --profile <perfil>` utawa `aws login --profile <perfil>` lan coba maneh. Profil sing gumantung marang `credential_process` ora ditrima, lan wilayah Cina uga ora. Waca [AWS Parameter Store](aws.md#perfis).

## Impor nolak nilai {#a-importacao-recusou-um-valor}

Impor ora ngganti nilai sing beda sing wis disimpen ing tujuan. Pilih jalur liya utawa priksa endi saka kalorone sing bener sadurunge nulis versi anyar. Yen gagal jaringan mungkasi pirang-pirang panggawean ing AWS, priksa `list` lan `audit` sadurunge mbaleni.

## Terjemahan katon salah {#uma-traducao-parece-errada}

Terjemahan app lan dokumentasi iki digawe nganggo AI lan durung dipriksa penutur asli. Ing dialog app, tombol **English** nuduhake teks referensi. Sadurunge nyarujuki apa wae, priksa folder, lingkungan, tindakan, lan tujuan. Koreksi disambut kanthi apik; waca [Basa](languages.md#como-contribuir).
