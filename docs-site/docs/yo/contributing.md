# Kópa

VaultCenter jẹ́ kóòdù ṣíṣí lábẹ́ [ìwé àṣẹ MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). Lo dátà àgbéléwò àti àpò fún ìgbà díẹ̀ láti dán an wò. Má ṣe so àwọn fáìlì `.env`, àwòrán àkáǹtì gidi tàbí àwọn àkójọ SQLite mọ́ ọn. Fún àwọn àṣìṣe ààbò, lo [ọ̀nà ìkọ̀kọ̀](security.md#comunicar-problemas).

## Ìgbékalẹ̀ kóòdù {#estrutura-do-codigo}

| Àpò | Àkóónú |
| --- | --- |
| `core/` | Ọkàn ètò nínú Rust: àpótí ààbò lórí ẹ̀rọ, fífi pamọ́, AWS, àwọn àṣẹ, àwọn ìbéèrè, pípààrọ̀ kọ́kọ́rọ́ àti afẹyinti. |
| `cli/` | CLI `vaultcenter`, olùpèsè MCP àti àwọn fáìlì ìṣiṣẹ́ `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` àti `vaultcenter-session`. |
| `src-tauri/` | Ẹ̀rọ orí tábìlì nínú Tauri 2. |
| `src/` | Ojú ìwé React, àwọn àkójọ èdè àti àwọn ìrísí. |
| `scripts/` | Ìkópọ̀ Linux, iṣẹ́ S3, àwọn ẹyọ systemd àti àwọn ìdánwò ibi ìpamọ́ kọ́kọ́rọ́. |
| `plugins/` | Plugin lórí ẹ̀rọ pẹ̀lú káàdì àyẹ̀wò fún àwọn oníbàárà MCP. |
| `tests/` | Àwọn ìdánwò ojú ìwé pẹ̀lú Playwright. |
| `docs-site/` | Ìwé yìí nínú MkDocs. |

## Ìṣàyẹ̀wò lórí ẹ̀rọ {#verificacao-local}

Pẹ̀lú [àwọn ohun tí a nílò láti kọ́](install.md#compilar) tí a ti fi sórí ẹ̀rọ, ṣe èyí ní gbòǹgbò:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

Àwọn ìdánwò ibi ìpamọ́ kọ́kọ́rọ́ ń lo àkókò tí a lè sọ nù. Má ṣe ṣe àwọn ìdánwò lórí àpótí ààbò gidi rẹ láé.

## Ìwé {#documentacao}

Potogí ti Brazil ni èdè orísun. Àwọn ojú ìwé wà ní `docs-site/docs/pt-BR/`, ìtumọ̀ kọ̀ọ̀kan sì wà nínú àpò pẹ̀lú kóòdù èdè, pẹ̀lú àwọn orúkọ fáìlì kan náà. Àwọn àmì ìtọ́sọ́nà àti àwọn ọ̀rọ̀ àkòrí ti èdè kọ̀ọ̀kan wà ní `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` ń ṣẹ̀dá `mkdocs.yml` ó sì ń fi àwọn èdè tí gbogbo ojú ìwé wọn ti túmọ̀ nìkan kún un. Nígbà tí o bá yí ojú ìwé Potogí padà, ṣe ìmúdójúìwọ̀n àwọn ìtumọ̀ tàbí sọ nínú pull request èwo ni ó ṣẹ́kù. Pa àwọn ìdámọ̀ àkòrí (`{#...}`), àwọn àkójọ kóòdù àti àwọn ọ̀nà mọ́ láìtúmọ̀.

## Àwọn ìtumọ̀ ohun èlò {#traducoes-do-app}

Ìlànà láti ṣàtúnṣe tàbí fi èdè ojú ìwé kún un wà nínú [Àwọn èdè](languages.md#como-contribuir).

## Àmì ọjà {#marca}

V náà so àwọn ìlà méjì tí a ṣẹ́ pọ̀ ní àwọ̀ ewé àti mint pọ̀. Ní àárín, gígé onígun mẹ́fà rán ni létí bí ẹ̀rọ àpótí ààbò ṣe ń dé síbi rẹ̀. Fáìlì àtilẹ̀wá ni `public/vaultcenter.png`, PNG 1024 × 1024 pẹ̀lú ìfarahàn, àwọn àmì ìpín sì wá láti `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. Àwòrán àti kóòdù ń lo ìwé àṣẹ MIT kan náà.

Àwọn àmì inú ìwé yìí wá láti [Lucide](https://lucide.dev/), àkójọ kan náà tí ohun èlò náà ń lò, lábẹ́ ìwé àṣẹ ISC.
