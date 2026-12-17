# Installazione

VaultCenter è distribuito per Linux x86-64. I pacchetti si scaricano dalla [pagina delle versioni su GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), sempre con un file `SHA256SUMS` per verificare i download.

!!! tip "Preferisci che sia l'IA a installare?"
    Se usi un agente che esegue comandi, come Claude Code o Codex, copia la [richiesta di installazione](ai-setup.md) e incollala nella conversazione. L'agente esegue i passaggi di questa pagina e si ferma dove puoi agire solo tu.

## Requisiti {#requisitos}

| Voce | A cosa serve |
| --- | --- |
| Linux x86-64 con glibc 2.39 o più recente | I build pubblicati richiedono questa versione. Fedora 40+, Ubuntu 24.04+ e Debian 13+ la soddisfano. |
| Sessione grafica con Secret Service sbloccato, come GNOME Keyring | Conserva la chiave di crittografia del vault locale. Senza portachiavi, l'app rifiuta di salvare i valori. |
| Zenity | Finestre di conferma di sistema e selettore di progetto dell'MCP. I pacchetti RPM e DEB lo installano già come dipendenza. |
| AWS CLI v2 (opzionale) | Solo per collegare account AWS, elencare i profili e aprire l'accesso. |
| Python 3 e systemd utente (opzionali) | Solo per il [backup automatico su S3](s3-backup.md) e per l'[avvio di programmi locali](local-apps.md). |

## Scegliere il pacchetto {#escolher-o-pacote}

| File | Contenuto |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Desktop per Fedora e derivate. Include anche la CLI e i programmi opzionali in `/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | Lo stesso contenuto per Debian e Ubuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | Pacchetto completo senza installer: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, script di S3 e unità di systemd. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | L'MCP App come plugin locale per Codex e ChatGPT Desktop. In Claude la stessa scheda arriva dal server `vaultcenter mcp`, senza pacchetto aggiuntivo. Vedi [Agenti e MCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | Checksum di verifica di tutti i file qui sopra. |

## Verificare i download {#conferir-os-downloads}

Scarica `SHA256SUMS` nella stessa cartella dei pacchetti ed esegui:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

Ogni file scaricato deve comparire con `OK`. Il checksum conferma che la copia è integra, ma non dice chi l'ha prodotta. I pacchetti sono compilati in locale dall'autore e non hanno firma digitale. La sezione [Distribuzione](security.md#distribuicao) spiega come verificare un'attestazione quando ce ne sarà una.

## Installare {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.2-1.x86_64.rpm
    ```

=== "Debian e Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.2_amd64.deb
    ```

=== "Pacchetto completo (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.2-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.2-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    Controlla che `~/.local/bin` sia nel `PATH`. Il desktop si apre con `vaultcenter-desktop`.

Sostituisci `0.7.2` con la versione che hai scaricato. Dopo l'installazione, apri VaultCenter dal menu delle applicazioni e segui i [primi passi](quickstart.md).

!!! note "CLI nei pacchetti RPM e DEB"
    I pacchetti di sistema mettono la CLI in `/usr/lib/vaultcenter/bin`, fuori dal `PATH`. Per usare `vaultcenter` nel terminale, crea un collegamento nella tua cartella personale:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## Aggiornare {#atualizar}

Installa il nuovo pacchetto sopra quello precedente. Il catalogo, la password, i progetti e i collegamenti restano dove erano. Prima di un aggiornamento importante, crea un [backup crittografato](local-vault.md#criar-uma-copia). Le note di ogni versione sono in [Versioni](releases.md).

## Dove si trovano i file {#onde-ficam-os-arquivos}

Su Linux il catalogo si trova in `~/.local/share/vaultcenter`, oppure in `$XDG_DATA_HOME/vaultcenter` quando quella variabile è definita. Per tenere separate due installazioni, imposta `VAULTCENTER_HOME` con un percorso assoluto prima di aprire l'app o la CLI. La [guida al vault locale](local-vault.md#recuperar-em-outro-computador) mostra un esempio.

## Compilare dal codice {#compilar}

Installa Rust stabile, Node.js 22.12 o successivo della serie 22 e i [prerequisiti di Tauri 2](https://v2.tauri.app/start/prerequisites/). Su Linux, installa anche i file di sviluppo di D-Bus, WebKitGTK 4.1 e GTK 3.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Per generare i pacchetti Linux x86-64, esegui dalla radice del progetto. Le variabili di mappatura impediscono che il percorso della tua cartella personale resti scritto nei binari.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

Gli eseguibili finiscono in `target/release`. La cartella `$out` riceve i quattro pacchetti e `SHA256SUMS`. Per la sola CLI, senza il desktop:

```sh
cargo install --locked --path cli
```

## Disinstallare {#desinstalar}

Il nome del pacchetto nel sistema è `vault-center`. Rimuovilo con `sudo dnf remove vault-center` oppure `sudo apt remove vault-center`. Il catalogo in `~/.local/share/vaultcenter` e la voce nel portachiavi restano sul computer. Prima di cancellare quella cartella, controlla di avere un backup recuperabile: senza, i valori non tornano.
