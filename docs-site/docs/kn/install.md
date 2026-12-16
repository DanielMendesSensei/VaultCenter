# ಸ್ಥಾಪನೆ

VaultCenter ಅನ್ನು Linux x86-64 ಗಾಗಿ ವಿತರಿಸಲಾಗುತ್ತದೆ. ಪ್ಯಾಕೇಜ್‌ಗಳು [GitHub ನ ಆವೃತ್ತಿಗಳ ಪುಟ](https://github.com/DanielMendesSensei/VaultCenter/releases) ದಿಂದ ಬರುತ್ತವೆ, ಡೌನ್‌ಲೋಡ್‌ಗಳನ್ನು ಪರಿಶೀಲಿಸಲು ಯಾವಾಗಲೂ `SHA256SUMS` ಫೈಲ್‌ನೊಂದಿಗೆ.

!!! tip "AI ಸ್ಥಾಪಿಸಬೇಕೇ?"
    ಆದೇಶಗಳನ್ನು ಚಲಾಯಿಸುವ ಏಜೆಂಟ್ ಅನ್ನು, ಉದಾಹರಣೆಗೆ Claude Code ಅಥವಾ Codex, ನೀವು ಬಳಸುತ್ತಿದ್ದರೆ [ಸ್ಥಾಪನೆಯ ವಿನಂತಿ](ai-setup.md) ಯನ್ನು ನಕಲಿಸಿ ಸಂಭಾಷಣೆಯಲ್ಲಿ ಅಂಟಿಸಿ. ಅದು ಈ ಪುಟದ ಹಂತಗಳನ್ನು ಮಾಡುತ್ತದೆ ಮತ್ತು ನೀವು ಮಾತ್ರ ಕ್ರಮ ತೆಗೆದುಕೊಳ್ಳಬಲ್ಲಲ್ಲಿ ನಿಲ್ಲುತ್ತದೆ.

## ಅವಶ್ಯಕತೆಗಳು {#requisitos}

| ಅಂಶ | ಯಾವುದಕ್ಕಾಗಿ |
| --- | --- |
| glibc 2.39 ಅಥವಾ ಹೊಸದಿರುವ Linux x86-64 | ಪ್ರಕಟಿತ ಬಿಲ್ಡ್‌ಗಳಿಗೆ ಈ ಆವೃತ್ತಿ ಬೇಕು. Fedora 40+, Ubuntu 24.04+ ಮತ್ತು Debian 13+ ಇದನ್ನು ಪೂರೈಸುತ್ತವೆ. |
| GNOME Keyring ನಂತಹ ಅನ್‌ಲಾಕ್ ಆದ Secret Service ಇರುವ ಗ್ರಾಫಿಕಲ್ ಸೆಷನ್ | ಸ್ಥಳೀಯ ಭದ್ರಕೋಶದ ಗೂಢಲಿಪೀಕರಣ ಕೀಯನ್ನು ಉಳಿಸುತ್ತದೆ. ಕೀರಿಂಗ್ ಇಲ್ಲದಿದ್ದರೆ ಆ್ಯಪ್ ಮೌಲ್ಯಗಳನ್ನು ಉಳಿಸಲು ನಿರಾಕರಿಸುತ್ತದೆ. |
| Zenity | ಸಿಸ್ಟಮ್ ದೃಢೀಕರಣ ವಿಂಡೋಗಳು ಮತ್ತು MCP ಯೋಜನೆ ಆಯ್ಕೆಕಾರಕ. RPM ಮತ್ತು DEB ಪ್ಯಾಕೇಜ್‌ಗಳು ಇದನ್ನು ಅವಲಂಬನೆಯಾಗಿ ಈಗಾಗಲೇ ಸ್ಥಾಪಿಸುತ್ತವೆ. |
| AWS CLI v2 (ಐಚ್ಛಿಕ) | AWS ಖಾತೆಗಳನ್ನು ಸಂಪರ್ಕಿಸಲು, ಪ್ರೊಫೈಲ್‌ಗಳನ್ನು ಪಟ್ಟಿ ಮಾಡಲು ಮತ್ತು ಲಾಗಿನ್ ತೆರೆಯಲು ಮಾತ್ರ. |
| Python 3 ಮತ್ತು ಬಳಕೆದಾರ systemd (ಐಚ್ಛಿಕ) | [S3 ಗೆ ಸ್ವಯಂಚಾಲಿತ ಬ್ಯಾಕ್ಅಪ್](s3-backup.md) ಮತ್ತು [ಸ್ಥಳೀಯ ಪ್ರೋಗ್ರಾಮ್ ಲಾಂಚರ್](local-apps.md) ಗೆ ಮಾತ್ರ. |

## ಪ್ಯಾಕೇಜ್ ಆರಿಸಿ {#escolher-o-pacote}

| ಫೈಲ್ | ವಿಷಯ |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Fedora ಮತ್ತು ಅದರ ಉತ್ಪನ್ನಗಳಿಗೆ ಡೆಸ್ಕ್‌ಟಾಪ್. `/usr/lib/vaultcenter/bin` ನಲ್ಲಿ CLI ಮತ್ತು ಐಚ್ಛಿಕ ಪ್ರೋಗ್ರಾಮ್‌ಗಳನ್ನೂ ಒಳಗೊಂಡಿದೆ. |
| `VaultCenter_<versão>_amd64.deb` | Debian ಮತ್ತು Ubuntu ಗೆ ಅದೇ ವಿಷಯ. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | ಇನ್‌ಸ್ಟಾಲರ್ ಇಲ್ಲದ ಸಂಪೂರ್ಣ ಪ್ಯಾಕೇಜ್: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, S3 ಸ್ಕ್ರಿಪ್ಟ್‌ಗಳು ಮತ್ತು systemd ಯೂನಿಟ್‌ಗಳು. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | Codex ಮತ್ತು ChatGPT Desktop ಗೆ ಸ್ಥಳೀಯ ಪ್ಲಗಿನ್ ಆಗಿ MCP App. Claude ನಲ್ಲಿ ಅದೇ ಕಾರ್ಡ್ `vaultcenter mcp` ಸರ್ವರ್‌ನಿಂದ ಬರುತ್ತದೆ, ಹೆಚ್ಚುವರಿ ಪ್ಯಾಕೇಜ್ ಇಲ್ಲದೆ. [ಏಜೆಂಟ್‌ಗಳು ಮತ್ತು MCP](agents.md#widget-e-revisao-em-lote) ನೋಡಿ. |
| `SHA256SUMS` | ಮೇಲಿನ ಎಲ್ಲ ಫೈಲ್‌ಗಳ ಪರಿಶೀಲನಾ ಮೊತ್ತಗಳು. |

## ಡೌನ್‌ಲೋಡ್‌ಗಳನ್ನು ಪರಿಶೀಲಿಸಿ {#conferir-os-downloads}

`SHA256SUMS` ಅನ್ನು ಪ್ಯಾಕೇಜ್‌ಗಳಿರುವ ಅದೇ ಫೋಲ್ಡರ್‌ಗೆ ಡೌನ್‌ಲೋಡ್ ಮಾಡಿ ಮತ್ತು ಚಲಾಯಿಸಿ:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

ಡೌನ್‌ಲೋಡ್ ಮಾಡಿದ ಪ್ರತಿ ಫೈಲ್ `OK` ನೊಂದಿಗೆ ಕಾಣಿಸಬೇಕು. ಮೊತ್ತವು ಪ್ರತಿ ಹಾಳಾಗಿಲ್ಲ ಎಂದು ದೃಢೀಕರಿಸುತ್ತದೆ, ಆದರೆ ಅದನ್ನು ಯಾರು ತಯಾರಿಸಿದರು ಎಂದು ಹೇಳುವುದಿಲ್ಲ. ಪ್ಯಾಕೇಜ್‌ಗಳನ್ನು ಲೇಖಕರು ಸ್ಥಳೀಯವಾಗಿ ಕಂಪೈಲ್ ಮಾಡುತ್ತಾರೆ ಮತ್ತು ಅವಕ್ಕೆ ಡಿಜಿಟಲ್ ಸಹಿ ಇಲ್ಲ. ದೃಢೀಕರಣ ಲಭ್ಯವಾದಾಗ ಅದನ್ನು ಹೇಗೆ ಪರಿಶೀಲಿಸಬೇಕು ಎಂದು [ವಿತರಣೆ](security.md#distribuicao) ವಿಭಾಗ ವಿವರಿಸುತ್ತದೆ.

## ಸ್ಥಾಪಿಸಿ {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.1-1.x86_64.rpm
    ```

=== "Debian ಮತ್ತು Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.1_amd64.deb
    ```

=== "ಸಂಪೂರ್ಣ ಪ್ಯಾಕೇಜ್ (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.1-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.1-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    `~/.local/bin` `PATH` ನಲ್ಲಿದೆಯೇ ಎಂದು ಪರಿಶೀಲಿಸಿ. ಡೆಸ್ಕ್‌ಟಾಪ್ `vaultcenter-desktop` ನಿಂದ ತೆರೆಯುತ್ತದೆ.

`0.7.1` ಅನ್ನು ನೀವು ಡೌನ್‌ಲೋಡ್ ಮಾಡಿದ ಆವೃತ್ತಿಯಿಂದ ಬದಲಿಸಿ. ಸ್ಥಾಪಿಸಿದ ನಂತರ ಅಪ್ಲಿಕೇಶನ್ ಮೆನುವಿನಿಂದ VaultCenter ತೆರೆದು [ಆರಂಭಿಕ ಹಂತಗಳು](quickstart.md) ಅನ್ನು ಅನುಸರಿಸಿ.

!!! note "RPM ಮತ್ತು DEB ಪ್ಯಾಕೇಜ್‌ಗಳಲ್ಲಿ CLI"
    ಸಿಸ್ಟಮ್ ಪ್ಯಾಕೇಜ್‌ಗಳು CLI ಅನ್ನು `PATH` ನ ಹೊರಗಿರುವ `/usr/lib/vaultcenter/bin` ನಲ್ಲಿ ಇಡುತ್ತವೆ. ಟರ್ಮಿನಲ್‌ನಲ್ಲಿ `vaultcenter` ಬಳಸಲು ನಿಮ್ಮ ಹೋಮ್ ಫೋಲ್ಡರ್‌ನಲ್ಲಿ ಲಿಂಕ್ ರಚಿಸಿ:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## ನವೀಕರಿಸಿ {#atualizar}

ಹೊಸ ಪ್ಯಾಕೇಜ್ ಅನ್ನು ಹಿಂದಿನದರ ಮೇಲೆ ಸ್ಥಾಪಿಸಿ. ಕ್ಯಾಟಲಾಗ್, ಪಾಸ್‌ವರ್ಡ್, ಯೋಜನೆಗಳು ಮತ್ತು ಲಿಂಕ್‌ಗಳು ಇದ್ದಲ್ಲೇ ಇರುತ್ತವೆ. ದೊಡ್ಡ ನವೀಕರಣದ ಮೊದಲು [ಗೂಢಲಿಪೀಕೃತ ಬ್ಯಾಕ್ಅಪ್](local-vault.md#criar-uma-copia) ರಚಿಸಿ. ಪ್ರತಿ ಆವೃತ್ತಿಯ ಟಿಪ್ಪಣಿಗಳು [ಆವೃತ್ತಿಗಳು](releases.md) ನಲ್ಲಿವೆ.

## ಫೈಲ್‌ಗಳು ಎಲ್ಲಿರುತ್ತವೆ {#onde-ficam-os-arquivos}

Linux ನಲ್ಲಿ ಕ್ಯಾಟಲಾಗ್ `~/.local/share/vaultcenter` ನಲ್ಲಿರುತ್ತದೆ, ಅಥವಾ `$XDG_DATA_HOME` ಹೊಂದಿಸಿದ್ದರೆ `$XDG_DATA_HOME/vaultcenter` ನಲ್ಲಿ. ಎರಡು ಸ್ಥಾಪನೆಗಳನ್ನು ಬೇರ್ಪಡಿಸಿಡಲು ಆ್ಯಪ್ ಅಥವಾ CLI ತೆರೆಯುವ ಮೊದಲು `VAULTCENTER_HOME` ಅನ್ನು ಸಂಪೂರ್ಣ ಪಥದೊಂದಿಗೆ ಹೊಂದಿಸಿ. [ಸ್ಥಳೀಯ ಭದ್ರಕೋಶದ ಮಾರ್ಗದರ್ಶಿ](local-vault.md#recuperar-em-outro-computador) ಉದಾಹರಣೆ ತೋರಿಸುತ್ತದೆ.

## ಮೂಲ ಕೋಡ್‌ನಿಂದ ಕಂಪೈಲ್ ಮಾಡಿ {#compilar}

ಸ್ಥಿರ Rust, Node.js 22.12 ಅಥವಾ 22 ಸರಣಿಯ ಹೊಸ ಆವೃತ್ತಿ, ಮತ್ತು [Tauri 2 ಪೂರ್ವಾಪೇಕ್ಷಿತಗಳನ್ನು](https://v2.tauri.app/start/prerequisites/) ಸ್ಥಾಪಿಸಿ. Linux ನಲ್ಲಿ D-Bus, WebKitGTK 4.1 ಮತ್ತು GTK 3 ರ ಡೆವಲಪ್‌ಮೆಂಟ್ ಫೈಲ್‌ಗಳನ್ನೂ ಸ್ಥಾಪಿಸಿ.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Linux x86-64 ಪ್ಯಾಕೇಜ್‌ಗಳನ್ನು ರಚಿಸಲು ಯೋಜನೆಯ ಮೂಲ ಫೋಲ್ಡರ್‌ನಲ್ಲಿ ಚಲಾಯಿಸಿ. ಮ್ಯಾಪಿಂಗ್ ವೇರಿಯೇಬಲ್‌ಗಳು ನಿಮ್ಮ ಹೋಮ್ ಫೋಲ್ಡರ್‌ನ ಪಥ ಬೈನರಿಗಳಲ್ಲಿ ಉಳಿಯುವುದನ್ನು ತಡೆಯುತ್ತವೆ.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

ಎಕ್ಸಿಕ್ಯೂಟಬಲ್‌ಗಳು `target/release` ನಲ್ಲಿರುತ್ತವೆ. `$out` ಫೋಲ್ಡರ್ ನಾಲ್ಕು ಪ್ಯಾಕೇಜ್‌ಗಳನ್ನು ಮತ್ತು `SHA256SUMS` ಅನ್ನು ಪಡೆಯುತ್ತದೆ. ಡೆಸ್ಕ್‌ಟಾಪ್ ಇಲ್ಲದೆ CLI ಮಾತ್ರ:

```sh
cargo install --locked --path cli
```

## ಅಸ್ಥಾಪಿಸಿ {#desinstalar}

ಸಿಸ್ಟಮ್‌ನಲ್ಲಿ ಪ್ಯಾಕೇಜ್‌ನ ಹೆಸರು `vault-center`. `sudo dnf remove vault-center` ಅಥವಾ `sudo apt remove vault-center` ಮೂಲಕ ತೆಗೆಯಿರಿ. `~/.local/share/vaultcenter` ನಲ್ಲಿನ ಕ್ಯಾಟಲಾಗ್ ಮತ್ತು ಕೀರಿಂಗ್‌ನಲ್ಲಿನ ನಮೂದು ಕಂಪ್ಯೂಟರ್‌ನಲ್ಲಿ ಉಳಿಯುತ್ತವೆ. ಆ ಫೋಲ್ಡರ್ ಅಳಿಸುವ ಮೊದಲು ಮರುಪಡೆಯಬಹುದಾದ ಬ್ಯಾಕ್ಅಪ್ ಇದೆಯೇ ಎಂದು ಪರಿಶೀಲಿಸಿ: ಅದಿಲ್ಲದಿದ್ದರೆ ಮೌಲ್ಯಗಳು ಮರಳಿ ಬರುವುದಿಲ್ಲ.
