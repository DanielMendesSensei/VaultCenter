# Pag-install

Ipinapamahagi ang VaultCenter para sa Linux x86-64. Nanggagaling ang mga package sa [pahina ng mga release sa GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), laging may kasamang file na `SHA256SUMS` para suriin ang mga download.

!!! tip "Mas gusto mo bang AI ang mag-install?"
    Kung gumagamit ka ng ahenteng nagpapatakbo ng mga command, tulad ng Claude Code o Codex, kopyahin ang [prompt sa pag-install](ai-setup.md) at i-paste sa usapan. Gagawin nito ang mga hakbang sa pahinang ito at hihinto sa mga bahaging ikaw lang ang makakagawa.

## Mga kinakailangan {#requisitos}

| Item | Para saan |
| --- | --- |
| Linux x86-64 na may glibc 2.39 o mas bago | Kailangan ng mga nailabas na build ang bersyong ito. Pasok ang Fedora 40+, Ubuntu 24.04+ at Debian 13+. |
| Graphical session na may naka-unlock na Secret Service, tulad ng GNOME Keyring | Dito itinatago ang encryption key ng lokal na vault. Kung walang keyring, tumatanggi ang app na mag-save ng mga halaga. |
| Zenity | Mga window ng kumpirmasyon ng system at ang tagapili ng proyekto ng MCP. Kasama na ito bilang dependency sa mga RPM at DEB package. |
| AWS CLI v2 (opsyonal) | Para lang sa pagkonekta ng mga AWS account, pag-lista ng mga profile at pagbukas ng login. |
| Python 3 at user systemd (opsyonal) | Para lang sa [awtomatikong backup sa S3](s3-backup.md) at sa [launcher ng mga lokal na programa](local-apps.md). |

## Piliin ang package {#escolher-o-pacote}

| File | Nilalaman |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Desktop para sa Fedora at mga derivative nito. May kasama ring CLI at mga opsyonal na programa sa `/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | Parehong nilalaman para sa Debian at Ubuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | Kumpletong package na walang installer: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, mga script ng S3 at mga unit ng systemd. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | Ang MCP App bilang lokal na plugin para sa Codex at ChatGPT Desktop. Sa Claude, galing sa server na `vaultcenter mcp` ang parehong card, walang dagdag na package. Tingnan ang [Mga ahente at MCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | Mga checksum ng lahat ng file sa itaas. |

## Suriin ang mga download {#conferir-os-downloads}

I-download ang `SHA256SUMS` sa parehong folder ng mga package at patakbuhin ang:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

Dapat lumabas na `OK` ang bawat na-download na file. Kinukumpirma ng checksum na buo ang kopya, pero hindi nito sinasabi kung sino ang gumawa nito. Lokal na kino-compile ng may-akda ang mga package at wala silang digital signature. Ipinapaliwanag ng seksyong [Distribusyon](security.md#distribuicao) kung paano suriin ang attestation kapag mayroon na.

## I-install {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.1-1.x86_64.rpm
    ```

=== "Debian at Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.1_amd64.deb
    ```

=== "Kumpletong package (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.1-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.1-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    Tiyaking nasa `PATH` ang `~/.local/bin`. Bubukas ang desktop gamit ang `vaultcenter-desktop`.

Palitan ang `0.7.1` ng bersyong dinownload mo. Pagkatapos mag-install, buksan ang VaultCenter mula sa menu ng mga application at sundan ang [mga unang hakbang](quickstart.md).

!!! note "CLI sa mga RPM at DEB package"
    Inilalagay ng mga package ng system ang CLI sa `/usr/lib/vaultcenter/bin`, na wala sa `PATH`. Para magamit ang `vaultcenter` sa terminal, gumawa ng link sa personal mong folder:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## Mag-update {#atualizar}

I-install ang bagong package sa ibabaw ng dati. Mananatili kung nasaan sila ang catalog, ang password, ang mga proyekto at ang mga link. Bago ang malaking update, gumawa ng [naka-encrypt na backup](local-vault.md#criar-uma-copia). Nasa [Mga release](releases.md) ang mga tala ng bawat bersyon.

## Kung nasaan ang mga file {#onde-ficam-os-arquivos}

Sa Linux, nasa `~/.local/share/vaultcenter` ang catalog, o sa `$XDG_DATA_HOME/vaultcenter` kapag naka-define ang variable na iyon. Para panatilihing magkahiwalay ang dalawang installation, i-define ang `VAULTCENTER_HOME` gamit ang absolute path bago buksan ang app o ang CLI. May halimbawa sa [gabay sa lokal na vault](local-vault.md#recuperar-em-outro-computador).

## I-compile mula sa source code {#compilar}

I-install ang stable na Rust, Node.js 22.12 o mas bago sa seryeng 22 at ang [mga prerequisite ng Tauri 2](https://v2.tauri.app/start/prerequisites/). Sa Linux, i-install din ang mga development file ng D-Bus, WebKitGTK 4.1 at GTK 3.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Para buuin ang mga package ng Linux x86-64, patakbuhin sa ugat ng proyekto. Pinipigilan ng mga variable ng mapping na maitala sa mga binary ang path ng personal mong folder.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

Nasa `target/release` ang mga executable. Natatanggap ng folder na `$out` ang apat na package at ang `SHA256SUMS`. Para sa CLI lang, nang walang desktop:

```sh
cargo install --locked --path cli
```

## I-uninstall {#desinstalar}

Ang pangalan ng package sa system ay `vault-center`. Alisin gamit ang `sudo dnf remove vault-center` o `sudo apt remove vault-center`. Mananatili sa computer ang catalog sa `~/.local/share/vaultcenter` at ang entry sa keyring. Bago burahin ang folder na iyon, tiyaking may backup kang mababawi: kung wala, hindi na maibabalik ang mga halaga.
