# Instalasi

VaultCenter didistribusikan untuk Linux x86-64. Paketnya tersedia di [halaman rilis GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), selalu disertai berkas `SHA256SUMS` untuk memeriksa unduhan.

!!! tip "Ingin AI yang menginstal?"
    Jika Anda memakai agen yang menjalankan perintah, seperti Claude Code atau Codex, salin [permintaan instalasi](ai-setup.md) dan tempelkan ke percakapan. Agen akan menjalankan langkah-langkah di halaman ini dan berhenti di bagian yang hanya bisa Anda lakukan.

## Persyaratan {#requisitos}

| Item | Untuk apa |
| --- | --- |
| Linux x86-64 dengan glibc 2.39 atau lebih baru | Build yang dirilis membutuhkan versi ini. Fedora 40+, Ubuntu 24.04+, dan Debian 13+ memenuhinya. |
| Sesi grafis dengan Secret Service yang terbuka kuncinya, seperti GNOME Keyring | Menyimpan kunci enkripsi brankas lokal. Tanpa keyring, aplikasi menolak menyimpan nilai. |
| Zenity | Jendela konfirmasi sistem dan pemilih proyek MCP. Paket RPM dan DEB sudah memasangnya sebagai dependensi. |
| AWS CLI v2 (opsional) | Hanya untuk menghubungkan akun AWS, mendaftar profil, dan membuka proses login. |
| Python 3 dan systemd pengguna (opsional) | Hanya untuk [cadangan otomatis ke S3](s3-backup.md) dan [peluncur program lokal](local-apps.md). |

## Memilih paket {#escolher-o-pacote}

| Berkas | Isi |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Desktop untuk Fedora dan turunannya. Juga memuat CLI dan program opsional di `/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | Isi yang sama untuk Debian dan Ubuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | Paket lengkap tanpa pemasang: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, skrip S3, dan unit systemd. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | MCP App sebagai plugin lokal untuk Codex dan ChatGPT Desktop. Di Claude, kartu yang sama datang dari server `vaultcenter mcp`, tanpa paket tambahan. Lihat [Agen dan MCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | Checksum untuk semua berkas di atas. |

## Memeriksa unduhan {#conferir-os-downloads}

Unduh `SHA256SUMS` ke folder yang sama dengan paket, lalu jalankan:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

Setiap berkas yang diunduh harus muncul dengan `OK`. Checksum memastikan salinannya utuh, tetapi tidak menunjukkan siapa yang membuatnya. Paket dikompilasi secara lokal oleh pembuatnya dan tidak memiliki tanda tangan digital. Bagian [Distribusi](security.md#distribuicao) menjelaskan cara memeriksa atestasi bila sudah tersedia.

## Menginstal {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.1-1.x86_64.rpm
    ```

=== "Debian dan Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.1_amd64.deb
    ```

=== "Paket lengkap (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.1-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.1-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    Pastikan `~/.local/bin` ada di `PATH`. Desktop dibuka dengan `vaultcenter-desktop`.

Ganti `0.7.1` dengan versi yang Anda unduh. Setelah menginstal, buka VaultCenter dari menu aplikasi dan ikuti [langkah pertama](quickstart.md).

!!! note "CLI pada paket RPM dan DEB"
    Paket sistem menaruh CLI di `/usr/lib/vaultcenter/bin`, di luar `PATH`. Untuk memakai `vaultcenter` di terminal, buat tautan di folder pribadi Anda:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## Memperbarui {#atualizar}

Instal paket baru di atas paket sebelumnya. Katalog, kata sandi, proyek, dan tautan tetap di tempatnya. Sebelum pembaruan besar, buat [cadangan terenkripsi](local-vault.md#criar-uma-copia). Catatan setiap versi ada di [Rilis](releases.md).

## Lokasi berkas {#onde-ficam-os-arquivos}

Di Linux, katalog berada di `~/.local/share/vaultcenter`, atau di `$XDG_DATA_HOME/vaultcenter` bila variabel itu didefinisikan. Untuk memisahkan dua instalasi, definisikan `VAULTCENTER_HOME` dengan path absolut sebelum membuka aplikasi atau CLI. [Panduan brankas lokal](local-vault.md#recuperar-em-outro-computador) menunjukkan contohnya.

## Mengompilasi dari kode sumber {#compilar}

Instal Rust stabil, Node.js 22.12 atau yang lebih baru dari seri 22, dan [prasyarat Tauri 2](https://v2.tauri.app/start/prerequisites/). Di Linux, instal juga berkas pengembangan D-Bus, WebKitGTK 4.1, dan GTK 3.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Untuk membuat paket Linux x86-64, jalankan di root proyek. Variabel pemetaan mencegah path folder pribadi Anda tertulis di dalam biner.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

Berkas eksekusi berada di `target/release`. Folder `$out` menerima keempat paket dan `SHA256SUMS`. Untuk CLI saja, tanpa desktop:

```sh
cargo install --locked --path cli
```

## Mencopot instalasi {#desinstalar}

Nama paket di sistem adalah `vault-center`. Hapus dengan `sudo dnf remove vault-center` atau `sudo apt remove vault-center`. Katalog di `~/.local/share/vaultcenter` dan entri di keyring tetap ada di komputer. Sebelum menghapus folder itu, pastikan Anda punya cadangan yang bisa dipulihkan: tanpanya, nilai-nilai tidak dapat dikembalikan.
