# Installation

VaultCenter is distributed for Linux x86-64. Packages are published on the [GitHub releases page](https://github.com/DanielMendesSensei/VaultCenter/releases), always with a `SHA256SUMS` file so you can verify the downloads.

!!! tip "Would you rather have your AI install it?"
    If you use an agent that runs commands, such as Claude Code or Codex, copy the [installation prompt](ai-setup.md) and paste it into the conversation. The agent follows the steps on this page and stops wherever only you can act.

## Requirements {#requisitos}

| Item | What it is for |
| --- | --- |
| Linux x86-64 with glibc 2.39 or newer | The published builds require this version. Fedora 40+, Ubuntu 24.04+ and Debian 13+ meet it. |
| Graphical session with an unlocked Secret Service, such as GNOME Keyring | Stores the encryption key of the local vault. Without a keyring, the app refuses to save values. |
| Zenity | System confirmation dialogs and the MCP project picker. The RPM and DEB packages already install it as a dependency. |
| AWS CLI v2 (optional) | Only needed to connect AWS accounts, list profiles and open sign-in. |
| Python 3 and user systemd (optional) | Only needed for [automatic backup to S3](s3-backup.md) and the [local program launcher](local-apps.md). |

## Choose a package {#escolher-o-pacote}

| File | Contents |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Desktop app for Fedora and derivatives. Also includes the CLI and the optional programs in `/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | The same contents for Debian and Ubuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | Full package without an installer: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, S3 scripts and systemd units. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | The MCP App as a local plugin for Codex and ChatGPT Desktop. In Claude, the same card comes from the `vaultcenter mcp` server, with no extra package. See [Agents and MCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | Checksums for all the files above. |

## Verify the downloads {#conferir-os-downloads}

Download `SHA256SUMS` into the same folder as the packages and run:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

Every downloaded file must show `OK`. The checksum confirms that the copy is intact, but it does not tell you who produced it. The packages are built locally by the author and have no digital signature. The [Distribution](security.md#distribuicao) section explains how to verify an attestation when one is available.

## Install {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.3-1.x86_64.rpm
    ```

=== "Debian and Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.3_amd64.deb
    ```

=== "Full package (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.3-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.3-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    Make sure `~/.local/bin` is in your `PATH`. The desktop app opens with `vaultcenter-desktop`.

Replace `0.7.3` with the version you downloaded. After installing, open VaultCenter from the applications menu and follow the [quickstart](quickstart.md).

!!! note "CLI in the RPM and DEB packages"
    The system packages put the CLI in `/usr/lib/vaultcenter/bin`, outside the `PATH`. To use `vaultcenter` in the terminal, create a symlink in your home folder:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## Update {#atualizar}

Install the new package over the previous one. The catalog, the password, the projects and the links stay where they were. Before a major update, create an [encrypted backup](local-vault.md#criar-uma-copia). The notes for each version are in [Releases](releases.md).

## Where the files live {#onde-ficam-os-arquivos}

On Linux, the catalog lives in `~/.local/share/vaultcenter`, or in `$XDG_DATA_HOME/vaultcenter` when that variable is set. To keep two installations separate, set `VAULTCENTER_HOME` to an absolute path before opening the app or the CLI. The [local vault guide](local-vault.md#recuperar-em-outro-computador) shows an example.

## Build from source {#compilar}

Install stable Rust, Node.js 22.12 or newer from the 22 series, and the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/). On Linux, also install the development files for D-Bus, WebKitGTK 4.1 and GTK 3.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

To build the Linux x86-64 packages, run the following from the project root. The path-mapping variables keep your home folder path from being recorded in the binaries.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

The executables end up in `target/release`. The `$out` folder receives the four packages and `SHA256SUMS`. To build only the CLI, without the desktop app:

```sh
cargo install --locked --path cli
```

## Uninstall {#desinstalar}

The system package is named `vault-center`. Remove it with `sudo dnf remove vault-center` or `sudo apt remove vault-center`. The catalog in `~/.local/share/vaultcenter` and the keyring entry stay on the computer. Before deleting that folder, make sure you have a backup you can restore: without it, the values cannot be recovered.
