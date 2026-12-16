# Mitwirken

VaultCenter ist Open Source unter der [MIT-Lizenz](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). Verwenden Sie zum Testen fiktive Daten und einen temporären Ordner. Hängen Sie keine `.env`-Dateien, Screenshots echter Konten oder SQLite-Kataloge an. Nutzen Sie bei Sicherheitslücken den [privaten Kanal](security.md#comunicar-problemas).

## Struktur des Codes {#estrutura-do-codigo}

| Ordner | Inhalt |
| --- | --- |
| `core/` | Kern in Rust: lokaler Tresor, Verschlüsselung, AWS, Autorisierungen, Anfragen, Rotation und Backup. |
| `cli/` | Die CLI `vaultcenter`, der MCP-Server und die Binärdateien `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` und `vaultcenter-session`. |
| `src-tauri/` | Die Desktop-App in Tauri 2. |
| `src/` | Die Oberfläche in React, die Sprachkataloge und die Stile. |
| `scripts/` | Linux-Paketierung, S3-Dienst, systemd-Units und Schlüsselbund-Tests. |
| `plugins/` | Das lokale Plugin mit der Prüfkarte für MCP-Clients. |
| `tests/` | Oberflächentests mit Playwright. |
| `docs-site/` | Diese Dokumentation in MkDocs. |

## Lokale Prüfung {#verificacao-local}

Führen Sie mit installierten [Voraussetzungen zum Kompilieren](install.md#compilar) im Stammverzeichnis aus:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

Die Schlüsselbund-Tests verwenden eine Wegwerf-Sitzung. Führen Sie Tests nie gegen Ihren echten Tresor aus.

## Dokumentation {#documentacao}

Brasilianisches Portugiesisch ist die Ausgangssprache. Die Seiten liegen in `docs-site/docs/pt-BR/`, und jede Übersetzung liegt in einem Ordner mit dem Sprachcode, mit denselben Dateinamen. Die Navigationsbezeichnungen und die Theme-Texte jeder Sprache stehen in `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` erzeugt die `mkdocs.yml` und nimmt nur Sprachen auf, deren Seiten alle übersetzt sind. Aktualisieren Sie beim Ändern einer portugiesischen Seite die Übersetzungen oder geben Sie im Pull Request an, welche zurückbleiben. Lassen Sie die Titelkennungen (`{#...}`), die Codeblöcke und die Pfade unübersetzt.

## Übersetzungen der App {#traducoes-do-app}

Wie Sie eine Oberflächensprache korrigieren oder ergänzen, steht unter [Sprachen](languages.md#como-contribuir).

## Marke {#marca}

Das V verbindet zwei gefaltete Streifen in Grün und Mint. In der Mitte erinnert der sechseckige Ausschnitt an die Passung des Mechanismus eines Tresors. Die Originaldatei ist `public/vaultcenter.png`, ein PNG mit 1024 × 1024 Pixeln und Transparenz, und die Symbole für die Verteilung entstehen mit `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. Gestaltung und Code verwenden dieselbe MIT-Lizenz.

Die Symbole dieser Dokumentation stammen von [Lucide](https://lucide.dev/), demselben Satz, den die App verwendet, unter der ISC-Lizenz.
