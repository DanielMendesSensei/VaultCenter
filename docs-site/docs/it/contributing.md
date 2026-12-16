# Contribuire

VaultCenter è open source con [licenza MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). Usa dati fittizi e una cartella temporanea per i test. Non allegare file `.env`, schermate di account reali né cataloghi SQLite. Per i problemi di sicurezza, usa il [canale privato](security.md#comunicar-problemas).

## Struttura del codice {#estrutura-do-codigo}

| Cartella | Contenuto |
| --- | --- |
| `core/` | Nucleo in Rust: vault locale, crittografia, AWS, autorizzazioni, richieste, rotazione e backup. |
| `cli/` | La CLI `vaultcenter`, il server MCP e i binari `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` e `vaultcenter-session`. |
| `src-tauri/` | Il desktop in Tauri 2. |
| `src/` | L'interfaccia in React, i cataloghi delle lingue e gli stili. |
| `scripts/` | Pacchettizzazione Linux, servizio S3, unità di systemd e test del portachiavi. |
| `plugins/` | Il plugin locale con la scheda di revisione per i client MCP. |
| `tests/` | Test dell'interfaccia con Playwright. |
| `docs-site/` | Questa documentazione in MkDocs. |

## Verifica locale {#verificacao-local}

Con i [prerequisiti di compilazione](install.md#compilar) installati, esegui dalla radice:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

I test del portachiavi usano una sessione usa e getta. Non eseguire mai i test sul tuo vault reale.

## Documentazione {#documentacao}

Il portoghese del Brasile è la lingua di origine. Le pagine stanno in `docs-site/docs/pt-BR/` e ogni traduzione in una cartella con il codice della lingua, con gli stessi nomi di file. Le etichette di navigazione e i testi del tema di ogni lingua stanno in `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` genera `mkdocs.yml` e include solo le lingue con tutte le pagine tradotte. Quando modifichi una pagina in portoghese, aggiorna le traduzioni oppure segnala nella pull request quali sono rimaste indietro. Mantieni gli identificatori dei titoli (`{#...}`), i blocchi di codice e i percorsi senza traduzione.

## Traduzioni dell'app {#traducoes-do-app}

Il processo per correggere o aggiungere una lingua dell'interfaccia è descritto in [Lingue](languages.md#como-contribuir).

## Marchio {#marca}

La V combina due strisce piegate in verde e menta. Al centro, il ritaglio esagonale ricorda l'incastro del meccanismo di una cassaforte. Il file originale è `public/vaultcenter.png`, un PNG da 1024 × 1024 con trasparenza, e le icone di distribuzione si generano con `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. Il disegno e il codice usano la stessa licenza MIT.

Le icone di questa documentazione provengono da [Lucide](https://lucide.dev/), lo stesso set usato nell'app, con licenza ISC.
