# Współtworzenie

VaultCenter jest oprogramowaniem open source na [licencji MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). Do testów używaj danych fikcyjnych i folderu tymczasowego. Nie załączaj plików `.env`, zrzutów z prawdziwych kont ani katalogów SQLite. W sprawie luk w bezpieczeństwie użyj [kanału prywatnego](security.md#comunicar-problemas).

## Struktura kodu {#estrutura-do-codigo}

| Folder | Zawartość |
| --- | --- |
| `core/` | Rdzeń w Rust: sejf lokalny, szyfrowanie, AWS, autoryzacje, prośby, rotacja i kopia zapasowa. |
| `cli/` | CLI `vaultcenter`, serwer MCP i pliki binarne `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` i `vaultcenter-session`. |
| `src-tauri/` | Aplikacja desktopowa w Tauri 2. |
| `src/` | Interfejs w React, katalogi językowe i style. |
| `scripts/` | Pakowanie dla Linuksa, usługa S3, jednostki systemd i testy pęku kluczy. |
| `plugins/` | Lokalna wtyczka z kartą przeglądu dla klientów MCP. |
| `tests/` | Testy interfejsu z Playwright. |
| `docs-site/` | Ta dokumentacja w MkDocs. |

## Weryfikacja lokalna {#verificacao-local}

Po zainstalowaniu [wymagań kompilacji](install.md#compilar) uruchom w katalogu głównym:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

Testy pęku kluczy używają jednorazowej sesji. Nigdy nie uruchamiaj testów na swoim prawdziwym sejfie.

## Dokumentacja {#documentacao}

Językiem źródłowym jest portugalski brazylijski. Strony są w `docs-site/docs/pt-BR/`, a każde tłumaczenie w folderze z kodem języka, z tymi samymi nazwami plików. Etykiety nawigacji i teksty motywu każdego języka są w `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` generuje `mkdocs.yml` i uwzględnia tylko języki z przetłumaczonymi wszystkimi stronami. Gdy zmieniasz stronę po portugalsku, zaktualizuj tłumaczenia albo napisz w pull requeście, które pozostały w tyle. Zachowaj identyfikatory nagłówków (`{#...}`), bloki kodu i ścieżki bez tłumaczenia.

## Tłumaczenia aplikacji {#traducoes-do-app}

Proces poprawiania lub dodawania języka interfejsu jest opisany w [Językach](languages.md#como-contribuir).

## Marka {#marca}

Litera V łączy dwie złożone wstęgi w zieleni i mięcie. W środku sześciokątne wycięcie przypomina zatrzask mechanizmu sejfu. Plik źródłowy to `public/vaultcenter.png`, PNG 1024 × 1024 z przezroczystością, a ikony dystrybucyjne powstają z `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. Projekt i kod mają tę samą licencję MIT.

Ikony w tej dokumentacji pochodzą z [Lucide](https://lucide.dev/), tego samego zestawu, który jest używany w aplikacji, na licencji ISC.
