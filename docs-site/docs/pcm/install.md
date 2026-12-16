# Installation

Dem dey distribute VaultCenter for Linux x86-64. Di packages dey come from di [releases page for GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), always with one `SHA256SUMS` file to check di downloads.

!!! tip "You prefer make AI install am?"
    If you dey use agent wey fit run commands, like Claude Code or Codex, copy di [installation request](ai-setup.md) and paste am for di conversation. E go do di steps for dis page and e go stop for where only you fit act.

## Requirements {#requisitos}

| Item | Wetin e dey for |
| --- | --- |
| Linux x86-64 with glibc 2.39 or newer | Di builds wey dem publish need dis version. Fedora 40+, Ubuntu 24.04+ and Debian 13+ meet am. |
| Graphical session with Secret Service wey dey unlocked, like GNOME Keyring | E dey keep di encryption key of di local vault. Without keyring, di app go refuse to save values. |
| Zenity | System confirmation windows and di MCP project picker. Di RPM and DEB packages dey already install am as dependency. |
| AWS CLI v2 (if you want) | Only to connect AWS accounts, list profiles and open di login. |
| Python 3 and user systemd (if you want) | Only for di [automatic backup to S3](s3-backup.md) and for di [launcher for local programs](local-apps.md). |

## Choose di package {#escolher-o-pacote}

| File | Wetin dey inside |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Desktop app for Fedora and di ones wey come from am. E carry di CLI and di optional programs for `/usr/lib/vaultcenter/bin` too. |
| `VaultCenter_<versão>_amd64.deb` | Di same content for Debian and Ubuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | Complete package without installer: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, S3 scripts and systemd units. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | Di MCP App as local plugin for Codex and ChatGPT Desktop. For Claude, di same card dey come from di `vaultcenter mcp` server, without extra package. See [Agents and MCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | Checksums of all di files for top. |

## Check di downloads {#conferir-os-downloads}

Download di `SHA256SUMS` inside di same folder with di packages and run:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

Each file wey you download must show with `OK`. Di checksum confirm say di copy no spoil, but e no tell you who make am. Di author dey compile di packages for im own computer and dem no get digital signature. Di section [Distribution](security.md#distribuicao) explain how to check attestation wen e dey.

## Install am {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.1-1.x86_64.rpm
    ```

=== "Debian and Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.1_amd64.deb
    ```

=== "Complete package (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.1-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.1-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    Make sure say `~/.local/bin` dey inside `PATH`. Di desktop app dey open with `vaultcenter-desktop`.

Change `0.7.1` to di version wey you download. After you install am, open VaultCenter from di applications menu and follow di [first steps](quickstart.md).

!!! note "CLI for RPM and DEB packages"
    Di system packages dey put di CLI for `/usr/lib/vaultcenter/bin`, outside `PATH`. To use `vaultcenter` for terminal, create link inside your home folder:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## Update am {#atualizar}

Install di new package on top of di old one. Di catalogue, di password, di projects and di links go stay where dem dey. Before big update, make [encrypted backup](local-vault.md#criar-uma-copia). Di notes of each version dey for [Versions](releases.md).

## Where di files dey {#onde-ficam-os-arquivos}

For Linux, di catalogue dey inside `~/.local/share/vaultcenter`, or inside `$XDG_DATA_HOME/vaultcenter` wen dat variable dey set. To keep two installations separate, set `VAULTCENTER_HOME` with full path before you open di app or di CLI. Di [local vault guide](local-vault.md#recuperar-em-outro-computador) show one example.

## Build am from di source code {#compilar}

Install stable Rust, Node.js 22.12 or newer for di 22 series and di [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/). For Linux, install di development files of D-Bus, WebKitGTK 4.1 and GTK 3 too.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

To generate di Linux x86-64 packages, run am from di root of di project. Di mapping variables dey stop di path of your home folder from enter di binaries.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

Di executable files dey inside `target/release`. Di `$out` folder go receive di four packages and di `SHA256SUMS`. If you want only di CLI, without di desktop app:

```sh
cargo install --locked --path cli
```

## Uninstall am {#desinstalar}

Di name of di package for di system na `vault-center`. Remove am with `sudo dnf remove vault-center` or `sudo apt remove vault-center`. Di catalogue inside `~/.local/share/vaultcenter` and di entry inside di keyring go still dey for di computer. Before you delete dat folder, check say you get backup wey you fit recover: without am, di values no go come back.
