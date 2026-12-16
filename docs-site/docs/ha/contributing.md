# Ba da gudummawa

VaultCenter buɗaɗɗen lamba ne ƙarƙashin [lasisin MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). Yi amfani da bayanan ƙirƙira da babban fayil na wucin gadi don gwaji. Kada ka haɗa fayilolin `.env`, hotunan allo na asusu na gaske ko kundin bayanai na SQLite. Don kurakuran tsaro, yi amfani da [tasha ta sirri](security.md#comunicar-problemas).

## Tsarin lamba {#estrutura-do-codigo}

| Babban fayil | Abin da ke ciki |
| --- | --- |
| `core/` | Cibiyar Rust: ma'ajiyar gida, ɓoyewa, AWS, izini, buƙatu, sauya maɓalli da madadin. |
| `cli/` | CLI ɗin `vaultcenter`, sabar MCP da binaries `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` da `vaultcenter-session`. |
| `src-tauri/` | Tebur a Tauri 2. |
| `src/` | Hanyar sadarwa a React, kundin harsuna da salo. |
| `scripts/` | Haɗa fakitin Linux, sabis na S3, rukunin systemd da gwajin keyring. |
| `plugins/` | Plugin na gida mai katin dubawa ga abokan ciniki na MCP. |
| `tests/` | Gwajin hanyar sadarwa da Playwright. |
| `docs-site/` | Wannan takardu a MkDocs. |

## Dubawa a gida {#verificacao-local}

Bayan shigar da [abubuwan da ake buƙata don haɗawa](install.md#compilar), gudanar a tushe:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

Gwajin keyring yana amfani da zaman da ake zubarwa. Kada ka taɓa gudanar da gwaji a kan ma'ajiyarka ta gaske.

## Takardu {#documentacao}

Portuguese na Brazil shi ne harshen asali. Shafuka suna a `docs-site/docs/pt-BR/`, kowace fassara kuma tana a babban fayil mai lambar harshe, da sunayen fayil iri ɗaya. Alamomin kewayawa da rubutun jigon kowane harshe suna a `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` yana ƙirƙirar `mkdocs.yml` kuma yana saka harsunan da aka fassara dukkan shafukansu kaɗai. Idan ka canza shafi a Portuguese, sabunta fassarori ko ka sanar a pull request waɗanda suka rage a baya. Kiyaye masu gano kanun labarai (`{#...}`), tubalan lamba da hanyoyi ba tare da fassara ba.

## Fassarar manhaja {#traducoes-do-app}

Tsarin gyara ko ƙara harshen hanyar sadarwa yana a [Harsuna](languages.md#como-contribuir).

## Alama {#marca}

V yana haɗa ratsi biyu da aka lanƙwasa da kore da mint. A tsakiya, yankin hexagon yana tuna da haɗin injin ma'ajiya. Fayil ɗin asali shi ne `public/vaultcenter.png`, PNG na 1024 × 1024 mai bayyana, kuma gumakan rarrabawa suna fitowa daga `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. Zane da lamba suna da lasisin MIT iri ɗaya.

Gumakan wannan takardu suna daga [Lucide](https://lucide.dev/), saitin da manhajar ke amfani da shi, ƙarƙashin lasisin ISC.
