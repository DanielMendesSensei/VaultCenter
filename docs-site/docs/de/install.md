# Installation

VaultCenter wird für Linux x86-64 bereitgestellt. Die Pakete stehen auf der [Releases-Seite auf GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), immer mit einer Datei `SHA256SUMS`, mit der Sie die Downloads prüfen können.

!!! tip "Lieber von der KI installieren lassen?"
    Wenn Sie einen Agenten verwenden, der Befehle ausführt, etwa Claude Code oder Codex, kopieren Sie die [Installationsanfrage](ai-setup.md) und fügen Sie sie in die Unterhaltung ein. Er führt die Schritte dieser Seite aus und hält dort an, wo nur Sie handeln können.

## Voraussetzungen {#requisitos}

| Punkt | Wofür |
| --- | --- |
| Linux x86-64 mit glibc 2.39 oder neuer | Die veröffentlichten Builds verlangen diese Version. Fedora 40+, Ubuntu 24.04+ und Debian 13+ erfüllen sie. |
| Grafische Sitzung mit entsperrtem Secret Service, etwa GNOME Keyring | Bewahrt den Verschlüsselungsschlüssel des lokalen Tresors auf. Ohne Schlüsselbund weigert sich die App, Werte zu speichern. |
| Zenity | Systemdialoge zur Bestätigung und die Projektauswahl des MCP. Die RPM- und DEB-Pakete installieren es als Abhängigkeit mit. |
| AWS CLI v2 (optional) | Nur zum Verbinden von AWS-Konten, zum Auflisten von Profilen und zum Öffnen der Anmeldung. |
| Python 3 und systemd für Benutzer (optional) | Nur für das [automatische Backup in S3](s3-backup.md) und den [Starter für lokale Programme](local-apps.md). |

## Das Paket wählen {#escolher-o-pacote}

| Datei | Inhalt |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Desktop-App für Fedora und Derivate. Enthält auch die CLI und die optionalen Programme in `/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | Derselbe Inhalt für Debian und Ubuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | Vollständiges Paket ohne Installer: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, S3-Skripte und systemd-Units. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | Die MCP App als lokales Plugin für Codex und ChatGPT Desktop. In Claude kommt dieselbe Karte vom Server `vaultcenter mcp`, ohne zusätzliches Paket. Siehe [Agenten und MCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | Prüfsummen aller oben genannten Dateien. |

## Die Downloads prüfen {#conferir-os-downloads}

Laden Sie `SHA256SUMS` in denselben Ordner wie die Pakete und führen Sie aus:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

Jede heruntergeladene Datei muss mit `OK` erscheinen. Die Summe bestätigt, dass die Kopie unversehrt ist, sagt aber nicht, wer sie erstellt hat. Die Pakete werden vom Autor lokal kompiliert und haben keine digitale Signatur. Der Abschnitt [Verteilung](security.md#distribuicao) erklärt, wie Sie eine Attestierung prüfen, sobald es eine gibt.

## Installieren {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.1-1.x86_64.rpm
    ```

=== "Debian und Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.1_amd64.deb
    ```

=== "Vollständiges Paket (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.1-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.1-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    Prüfen Sie, ob `~/.local/bin` im `PATH` liegt. Die Desktop-App startet mit `vaultcenter-desktop`.

Ersetzen Sie `0.7.1` durch die Version, die Sie heruntergeladen haben. Öffnen Sie VaultCenter nach der Installation über das Anwendungsmenü und folgen Sie den [ersten Schritten](quickstart.md).

!!! note "CLI in den RPM- und DEB-Paketen"
    Die Systempakete legen die CLI in `/usr/lib/vaultcenter/bin` ab, außerhalb des `PATH`. Um `vaultcenter` im Terminal zu verwenden, legen Sie in Ihrem Home-Verzeichnis einen Link an:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## Aktualisieren {#atualizar}

Installieren Sie das neue Paket über das vorherige. Katalog, Passwort, Projekte und Verknüpfungen bleiben, wo sie waren. Erstellen Sie vor einem größeren Update ein [verschlüsseltes Backup](local-vault.md#criar-uma-copia). Die Hinweise zu jeder Version stehen unter [Versionen](releases.md).

## Wo die Dateien liegen {#onde-ficam-os-arquivos}

Unter Linux liegt der Katalog in `~/.local/share/vaultcenter`, oder in `$XDG_DATA_HOME/vaultcenter`, wenn diese Variable gesetzt ist. Um zwei Installationen getrennt zu halten, setzen Sie `VAULTCENTER_HOME` auf einen absoluten Pfad, bevor Sie die App oder die CLI öffnen. Die [Anleitung zum lokalen Tresor](local-vault.md#recuperar-em-outro-computador) zeigt ein Beispiel.

## Aus dem Quellcode kompilieren {#compilar}

Installieren Sie Rust stable, Node.js 22.12 oder neuer aus der Serie 22 und die [Voraussetzungen für Tauri 2](https://v2.tauri.app/start/prerequisites/). Installieren Sie unter Linux außerdem die Entwicklungsdateien für D-Bus, WebKitGTK 4.1 und GTK 3.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Um die Linux-x86-64-Pakete zu erzeugen, führen Sie im Projektstamm Folgendes aus. Die Mapping-Variablen verhindern, dass der Pfad Ihres Home-Verzeichnisses in den Binärdateien gespeichert wird.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

Die ausführbaren Dateien liegen in `target/release`. Der Ordner `$out` erhält die vier Pakete und `SHA256SUMS`. Nur die CLI, ohne Desktop-App:

```sh
cargo install --locked --path cli
```

## Deinstallieren {#desinstalar}

Der Paketname im System ist `vault-center`. Entfernen Sie es mit `sudo dnf remove vault-center` oder `sudo apt remove vault-center`. Der Katalog in `~/.local/share/vaultcenter` und der Eintrag im Schlüsselbund bleiben auf dem Computer. Prüfen Sie vor dem Löschen dieses Ordners, ob Sie ein wiederherstellbares Backup haben: Ohne es kommen die Werte nicht zurück.
