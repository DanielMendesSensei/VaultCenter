# Instalacja

VaultCenter jest dystrybuowany dla Linuksa x86-64. Pakiety pochodzą ze [strony wydań na GitHubie](https://github.com/DanielMendesSensei/VaultCenter/releases) i zawsze mają plik `SHA256SUMS`, którym sprawdzisz pobrane pliki.

!!! tip "Wolisz, żeby zainstalowała to AI?"
    Jeśli używasz agenta, który uruchamia polecenia, na przykład Claude Code lub Codex, skopiuj [prośbę o instalację](ai-setup.md) i wklej ją do rozmowy. Agent wykona kroki z tej strony i zatrzyma się tam, gdzie możesz działać tylko ty.

## Wymagania {#requisitos}

| Element | Do czego służy |
| --- | --- |
| Linux x86-64 z glibc 2.39 lub nowszą | Opublikowane buildy wymagają tej wersji. Spełniają ją Fedora 40+, Ubuntu 24.04+ i Debian 13+. |
| Sesja graficzna z odblokowanym Secret Service, na przykład GNOME Keyring | Przechowuje klucz szyfrowania sejfu lokalnego. Bez pęku kluczy aplikacja odmawia zapisywania wartości. |
| Zenity | Okna potwierdzeń systemowych i selektor projektu MCP. Pakiety RPM i DEB instalują go jako zależność. |
| AWS CLI v2 (opcjonalnie) | Tylko do łączenia kont AWS, wyświetlania profili i otwierania logowania. |
| Python 3 i systemd użytkownika (opcjonalnie) | Tylko do [automatycznej kopii zapasowej w S3](s3-backup.md) i [launchera programów lokalnych](local-apps.md). |

## Wybierz pakiet {#escolher-o-pacote}

| Plik | Zawartość |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Aplikacja desktopowa dla Fedory i pochodnych. Zawiera też CLI i programy opcjonalne w `/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | Ta sama zawartość dla Debiana i Ubuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | Pełny pakiet bez instalatora: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, skrypty S3 i jednostki systemd. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | MCP App jako lokalna wtyczka dla Codex i ChatGPT Desktop. W Claude ta sama karta pochodzi z serwera `vaultcenter mcp`, bez dodatkowego pakietu. Zobacz [Agenci i MCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | Sumy kontrolne wszystkich powyższych plików. |

## Sprawdź pobrane pliki {#conferir-os-downloads}

Pobierz `SHA256SUMS` do tego samego folderu co pakiety i uruchom:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

Każdy pobrany plik musi pojawić się z `OK`. Suma potwierdza, że kopia jest nienaruszona, ale nie mówi, kto ją wytworzył. Pakiety są kompilowane lokalnie przez autora i nie mają podpisu cyfrowego. Sekcja [Dystrybucja](security.md#distribuicao) wyjaśnia, jak sprawdzić atestację, gdy się pojawi.

## Zainstaluj {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.3-1.x86_64.rpm
    ```

=== "Debian i Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.3_amd64.deb
    ```

=== "Pełny pakiet (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.3-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.3-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    Upewnij się, że `~/.local/bin` jest w `PATH`. Aplikację desktopową uruchamia `vaultcenter-desktop`.

Zamień `0.7.3` na pobraną wersję. Po instalacji otwórz VaultCenter z menu aplikacji i przejdź przez [pierwsze kroki](quickstart.md).

!!! note "CLI w pakietach RPM i DEB"
    Pakiety systemowe umieszczają CLI w `/usr/lib/vaultcenter/bin`, poza `PATH`. Aby używać `vaultcenter` w terminalu, utwórz dowiązanie w swoim folderze domowym:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## Aktualizacja {#atualizar}

Zainstaluj nowy pakiet na poprzednim. Katalog, hasło, projekty i powiązania zostają tam, gdzie były. Przed większą aktualizacją utwórz [szyfrowaną kopię zapasową](local-vault.md#criar-uma-copia). Notatki do każdej wersji są w [Wersjach](releases.md).

## Gdzie są pliki {#onde-ficam-os-arquivos}

W Linuksie katalog jest w `~/.local/share/vaultcenter` albo w `$XDG_DATA_HOME/vaultcenter`, gdy ta zmienna jest ustawiona. Aby rozdzielić dwie instalacje, ustaw `VAULTCENTER_HOME` na ścieżkę bezwzględną, zanim otworzysz aplikację lub CLI. [Przewodnik po sejfie lokalnym](local-vault.md#recuperar-em-outro-computador) pokazuje przykład.

## Kompilacja ze źródeł {#compilar}

Zainstaluj stabilnego Rusta, Node.js 22.12 lub nowszego z serii 22 i [wymagania Tauri 2](https://v2.tauri.app/start/prerequisites/). W Linuksie zainstaluj też pliki deweloperskie D-Bus, WebKitGTK 4.1 i GTK 3.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Aby zbudować pakiety dla Linuksa x86-64, uruchom to w katalogu głównym projektu. Zmienne mapowania sprawiają, że ścieżka Twojego folderu domowego nie zostaje zapisana w plikach binarnych.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

Pliki wykonywalne trafiają do `target/release`. Folder `$out` otrzymuje cztery pakiety i `SHA256SUMS`. Tylko CLI, bez aplikacji desktopowej:

```sh
cargo install --locked --path cli
```

## Odinstalowanie {#desinstalar}

Nazwa pakietu w systemie to `vault-center`. Usuń go poleceniem `sudo dnf remove vault-center` lub `sudo apt remove vault-center`. Katalog w `~/.local/share/vaultcenter` i wpis w pęku kluczy zostają na komputerze. Zanim skasujesz ten folder, upewnij się, że masz kopię zapasową, którą da się odzyskać: bez niej wartości nie wrócą.
