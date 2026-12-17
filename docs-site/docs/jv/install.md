# Instalasi

VaultCenter disebarake kanggo Linux x86-64. Paket-paketé metu saka [kaca versi ing GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), tansah nganggo file `SHA256SUMS` kanggo mriksa unduhan.

!!! tip "Luwih seneng AI sing nginstal?"
    Yen sampeyan nggunakake agen sing bisa mbukak perintah, kayata Claude Code utawa Codex, salinen [panjaluk instalasi](ai-setup.md) lan tempelna ing obrolan. Agen bakal nindakake langkah-langkah ing kaca iki lan mandheg ing panggonan sing mung bisa ditindakake sampeyan dhewe.

## Syarat {#requisitos}

| Item | Kanggo apa |
| --- | --- |
| Linux x86-64 nganggo glibc 2.39 utawa luwih anyar | Build sing diterbitake mbutuhake versi iki. Fedora 40+, Ubuntu 24.04+, lan Debian 13+ wis cukup. |
| Sesi grafis nganggo Secret Service sing wis dibukak, kayata GNOME Keyring | Nyimpen kunci enkripsi brankas lokal. Tanpa gantungan kunci, app ora gelem nyimpen nilai. |
| Zenity | Jendela konfirmasi sistem lan pamilih proyek MCP. Paket RPM lan DEB wis nginstal minangka dependensi. |
| AWS CLI v2 (ora wajib) | Mung kanggo nyambungake akun AWS, nampilake profil, lan mbukak login. |
| Python 3 lan systemd pangguna (ora wajib) | Mung kanggo [serep otomatis menyang S3](s3-backup.md) lan [peluncur program lokal](local-apps.md). |

## Milih paket {#escolher-o-pacote}

| File | Isi |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Desktop kanggo Fedora lan turunane. Uga nggawa CLI lan program ora wajib ing `/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | Isi sing padha kanggo Debian lan Ubuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | Paket lengkap tanpa installer: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, skrip S3, lan unit systemd. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | MCP App minangka plugin lokal kanggo Codex lan ChatGPT Desktop. Ing Claude, kertu sing padha teka saka server `vaultcenter mcp`, tanpa paket tambahan. Waca [Agen lan MCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | Jumlah verifikasi kanggo kabeh file ing dhuwur. |

## Mriksa unduhan {#conferir-os-downloads}

Undhuhen `SHA256SUMS` ing folder sing padha karo paket-paket, banjur jalanna:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

Saben file sing diundhuh kudu katon nganggo `OK`. Jumlah verifikasi mung mesthekake salinan iku utuh, ora ngandhani sapa sing nggawe. Paket-paket dikompilasi sacara lokal dening penulis lan ora duwe tandha tangan digital. Bagean [Distribusi](security.md#distribuicao) nerangake carane mriksa atestasi yen wis ana.

## Instal {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.3-1.x86_64.rpm
    ```

=== "Debian lan Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.3_amd64.deb
    ```

=== "Paket lengkap (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.3-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.3-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    Priksa manawa `~/.local/bin` ana ing `PATH`. Desktop dibukak nganggo `vaultcenter-desktop`.

Ganti `0.7.3` nganggo versi sing sampeyan undhuh. Sawise instalasi, bukak VaultCenter saka menu aplikasi lan tutugna [langkah pisanan](quickstart.md).

!!! note "CLI ing paket RPM lan DEB"
    Paket sistem nyelehake CLI ing `/usr/lib/vaultcenter/bin`, ing njaba `PATH`. Kanggo nggunakake `vaultcenter` ing terminal, gawe pranala ing folder pribadi sampeyan:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## Nganyari {#atualizar}

Instal paket anyar ing ndhuwur sing sadurunge. Katalog, sandhi, proyek, lan gandhengan tetep ing panggonane. Sadurunge nganyari sing gedhe, gawe [serep sing dienkripsi](local-vault.md#criar-uma-copia). Cathetan saben versi ana ing [Versi](releases.md).

## Ngendi file disimpen {#onde-ficam-os-arquivos}

Ing Linux, katalog ana ing `~/.local/share/vaultcenter`, utawa ing `$XDG_DATA_HOME/vaultcenter` yen variabel iku disetel. Kanggo misahake rong instalasi, setel `VAULTCENTER_HOME` nganggo jalur absolut sadurunge mbukak app utawa CLI. [Pandhuan brankas lokal](local-vault.md#recuperar-em-outro-computador) nuduhake conto.

## Kompilasi saka kode {#compilar}

Instal Rust stabil, Node.js 22.12 utawa luwih anyar saka seri 22, lan [prasyarat Tauri 2](https://v2.tauri.app/start/prerequisites/). Ing Linux, instal uga file pangembangan D-Bus, WebKitGTK 4.1, lan GTK 3.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Kanggo nggawe paket Linux x86-64, jalanna ing oyod proyek. Variabel pemetaan nyegah jalur folder pribadi sampeyan kaserat ing binari.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

File sing bisa dieksekusi ana ing `target/release`. Folder `$out` nampa papat paket lan `SHA256SUMS`. Yen mung CLI, tanpa desktop:

```sh
cargo install --locked --path cli
```

## Mbusak instalasi {#desinstalar}

Jeneng paket ing sistem yaiku `vault-center`. Busaken nganggo `sudo dnf remove vault-center` utawa `sudo apt remove vault-center`. Katalog ing `~/.local/share/vaultcenter` lan entri ing gantungan kunci tetep ana ing komputer. Sadurunge mbusak folder iku, priksa manawa sampeyan duwe serep sing bisa dipulihake: tanpa iku, nilai-nilai ora bakal bali.
