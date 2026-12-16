# Kotia

VaultCenter ebimisami mpo na Linux x86-64. Ba paki ebimaka na [lokasa ya bakopi na GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), ntango nyonso na fichier `SHA256SUMS` mpo na kotala oyo okitisi.

!!! tip "Olingi ete AI atia yango?"
    Soki osalelaka ajɛnti oyo ezali kosala ba commande, lokola Claude Code to Codex, kopiá [masɛngi ya kotia](ai-setup.md) mpe tiká yango na lisolo. Asalaka matambi ya lokasa oyo mpe atɛlɛmaka esika kaka yo okoki kosala.

## Bisengo {#requisitos}

| Eloko | Mpo na nini |
| --- | --- |
| Linux x86-64 na glibc 2.39 to ya sika koleka | Ba build oyo ebimisami esɛngaka kopi oyo. Fedora 40+, Ubuntu 24.04+ mpe Debian 13+ ebongi. |
| Session ya graphique na Secret Service efungwami, lokola GNOME Keyring | Ebombaka fungola ya kobomba mabombi ya esika ya kobomba bafungola. Soki chaveiro ezali te, app ekoboya kobomba ntalo. |
| Zenity | Bafenɛtɛlɛ ya ndimisi ya système mpe sélécteur ya mosala ya MCP. Ba paki RPM mpe DEB etiaka yango na ndenge ya dépendance. |
| AWS CLI v2 (soki olingi) | Mpo na kokangisa ba compte ya AWS, kotánga ba profil mpe kofungola login kaka. |
| Python 3 mpe systemd ya mosaleli (soki olingi) | Mpo na [sauvegarde ya otomatikɛ na S3](s3-backup.md) mpe [mobandisi ya baprogramɛ ya local](local-apps.md) kaka. |

## Poná paki {#escolher-o-pacote}

| Fichier | Contenu |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Desktop mpo na Fedora mpe oyo euti na yango. Ememi mpe CLI mpe baprogramɛ ya soki olingi na `/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | Contenu moko mpo na Debian mpe Ubuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | Paki mobimba na installateur te: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, ba script ya S3 mpe ba unité ya systemd. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | MCP App lokola plugin ya local mpo na Codex mpe ChatGPT Desktop. Na Claude, carte moko euti na serveur `vaultcenter mcp`, paki mosusu te. Tala [Bajɛnti mpe MCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | Motuya ya botali ya fichier nyonso ya likolo. |

## Tala oyo okitisi {#conferir-os-downloads}

Kitisá `SHA256SUMS` na folda moko na ba paki mpe salá:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

Fichier nyonso oyo okitisi esengeli komonana na `OK`. Motuya ya botali elakisi ete kopi ezali mobimba, kasi elakisi te nani asalaki yango. Ba paki esalemaka na komputɛr ya mokomi mpe ezali na sinyatiire ya numérique te. Eteni [Kokabola](security.md#distribuicao) elimboli ndenge ya kotala atestation ntango ekozala.

## Kotia {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.1-1.x86_64.rpm
    ```

=== "Debian mpe Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.1_amd64.deb
    ```

=== "Paki mobimba (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.1-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.1-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    Talá soki `~/.local/bin` ezali na `PATH`. Desktop efungwami na `vaultcenter-desktop`.

Bongolá `0.7.1` na kopi oyo okitisi. Nsima ya kotia, fungolá VaultCenter na menu ya baapp mpe landá [mikano ya liboso](quickstart.md).

!!! note "CLI na ba paki RPM mpe DEB"
    Ba paki ya système etiaka CLI na `/usr/lib/vaultcenter/bin`, libanda ya `PATH`. Mpo na kosalela `vaultcenter` na terminal, salá lien na folda na yo moko:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## Kobongisa na kopi ya sika {#atualizar}

Tiá paki ya sika likolo ya ya kala. Katalogi, mot de passe, misala mpe baliyanganisi ekotikala esika bazalaki. Liboso ya kobongisa monene, salá [sauvegarde ebombami na kobomba mabombi](local-vault.md#criar-uma-copia). Mikanda ya kopi nyonso ezali na [Bakopi](releases.md).

## Esika bafichier ezali {#onde-ficam-os-arquivos}

Na Linux, katalogi ezali na `~/.local/share/vaultcenter`, to na `$XDG_DATA_HOME/vaultcenter` soki variable yango etiami. Mpo na kobatela ba installation mibale mosika na mosusu, pesá `VAULTCENTER_HOME` nzela ya mobimba liboso ya kofungola app to CLI. [Motambwisi ya esika ya kobomba bafungola](local-vault.md#recuperar-em-outro-computador) emonisi ndakisa.

## Kosala uta na code {#compilar}

Tiá Rust stable, Node.js 22.12 to ya sika ya série 22 mpe [bisengo ya Tauri 2](https://v2.tauri.app/start/prerequisites/). Na Linux, tiá mpe bafichier ya développement ya D-Bus, WebKitGTK 4.1 mpe GTK 3.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Mpo na kosala ba paki ya Linux x86-64, salá na ebandeli ya mosala. Ba variable ya mapping ekangaka ete nzela ya folda na yo ekomama na ba binaire te.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

Bafichier ya kosala ezali na `target/release`. Folda `$out` ezwi ba paki minei mpe `SHA256SUMS`. CLI kaka, desktop te:

```sh
cargo install --locked --path cli
```

## Kolongola {#desinstalar}

Nkombo ya paki na système ezali `vault-center`. Longolá na `sudo dnf remove vault-center` to `sudo apt remove vault-center`. Katalogi na `~/.local/share/vaultcenter` mpe eloko na chaveiro etikalaka na komputɛr. Liboso ya kolongola folda yango, talá soki ozali na sauvegarde oyo ekoki kozongisama: soki ezali te, ntalo ekozonga te.
