# Installation

VaultCenter est distribué pour Linux x86-64. Les paquets sont publiés sur la [page des versions de GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), toujours accompagnés d’un fichier `SHA256SUMS` pour vérifier les téléchargements.

!!! tip "Vous préférez que l’IA installe ?"
    Si vous utilisez un agent qui exécute des commandes, comme Claude Code ou Codex, copiez la [demande d’installation](ai-setup.md) et collez-la dans la conversation. Il suit les étapes de cette page et s’arrête là où vous seul pouvez agir.

## Prérequis {#requisitos}

| Élément | À quoi il sert |
| --- | --- |
| Linux x86-64 avec glibc 2.39 ou plus récente | Les builds publiés exigent cette version. Fedora 40+, Ubuntu 24.04+ et Debian 13+ conviennent. |
| Session graphique avec Secret Service déverrouillé, comme GNOME Keyring | Conserve la clé de chiffrement du coffre local. Sans trousseau, l’application refuse d’enregistrer des valeurs. |
| Zenity | Fenêtres de confirmation du système et sélecteur de projet de MCP. Les paquets RPM et DEB l’installent déjà comme dépendance. |
| AWS CLI v2 (facultatif) | Uniquement pour connecter des comptes AWS, lister les profils et ouvrir la connexion. |
| Python 3 et systemd utilisateur (facultatif) | Uniquement pour la [sauvegarde automatique sur S3](s3-backup.md) et pour le [lanceur de programmes locaux](local-apps.md). |

## Choisir le paquet {#escolher-o-pacote}

| Fichier | Contenu |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Bureau pour Fedora et dérivées. Inclut aussi la CLI et les programmes facultatifs dans `/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | Le même contenu pour Debian et Ubuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | Paquet complet sans installateur : `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, scripts S3 et unités systemd. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | La MCP App comme plugin local pour Codex et ChatGPT Desktop. Dans Claude, la même carte vient du serveur `vaultcenter mcp`, sans paquet supplémentaire. Voir [Agents et MCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | Sommes de contrôle de tous les fichiers ci-dessus. |

## Vérifier les téléchargements {#conferir-os-downloads}

Téléchargez `SHA256SUMS` dans le même dossier que les paquets et exécutez :

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

Chaque fichier téléchargé doit apparaître avec `OK`. La somme confirme que la copie est intacte, mais ne dit pas qui l’a produite. Les paquets sont compilés localement par l’auteur et n’ont pas de signature numérique. La section [Distribution](security.md#distribuicao) explique comment vérifier une attestation quand il y en aura une.

## Installer {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.3-1.x86_64.rpm
    ```

=== "Debian et Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.3_amd64.deb
    ```

=== "Paquet complet (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.3-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.3-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    Vérifiez que `~/.local/bin` figure dans le `PATH`. Le bureau s’ouvre avec `vaultcenter-desktop`.

Remplacez `0.7.3` par la version que vous avez téléchargée. Après l’installation, ouvrez VaultCenter depuis le menu des applications et suivez les [premiers pas](quickstart.md).

!!! note "CLI dans les paquets RPM et DEB"
    Les paquets système placent la CLI dans `/usr/lib/vaultcenter/bin`, hors du `PATH`. Pour utiliser `vaultcenter` dans le terminal, créez un lien dans votre dossier personnel :

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## Mettre à jour {#atualizar}

Installez le nouveau paquet par-dessus l’ancien. Le catalogue, le mot de passe, les projets et les liens restent en place. Avant une mise à jour importante, créez une [sauvegarde chiffrée](local-vault.md#criar-uma-copia). Les notes de chaque version se trouvent dans [Versions](releases.md).

## Où se trouvent les fichiers {#onde-ficam-os-arquivos}

Sous Linux, le catalogue se trouve dans `~/.local/share/vaultcenter`, ou dans `$XDG_DATA_HOME/vaultcenter` quand cette variable est définie. Pour séparer deux installations, définissez `VAULTCENTER_HOME` avec un chemin absolu avant d’ouvrir l’application ou la CLI. Le [guide du coffre local](local-vault.md#recuperar-em-outro-computador) en donne un exemple.

## Compiler depuis le code source {#compilar}

Installez Rust stable, Node.js 22.12 ou plus récent de la série 22 et les [prérequis de Tauri 2](https://v2.tauri.app/start/prerequisites/). Sous Linux, installez aussi les fichiers de développement de D-Bus, de WebKitGTK 4.1 et de GTK 3.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Pour générer les paquets Linux x86-64, exécutez ceci à la racine du projet. Les variables de remappage évitent que le chemin de votre dossier personnel soit gravé dans les binaires.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

Les exécutables se trouvent dans `target/release`. Le dossier `$out` reçoit les quatre paquets et le `SHA256SUMS`. Pour la CLI seule, sans le bureau :

```sh
cargo install --locked --path cli
```

## Désinstaller {#desinstalar}

Le nom du paquet dans le système est `vault-center`. Supprimez-le avec `sudo dnf remove vault-center` ou `sudo apt remove vault-center`. Le catalogue dans `~/.local/share/vaultcenter` et l’entrée du trousseau restent sur l’ordinateur. Avant d’effacer ce dossier, vérifiez que vous disposez d’une sauvegarde récupérable : sans elle, les valeurs ne reviennent pas.
