# Kuchangia

VaultCenter ni chanzo huria chini ya [leseni ya MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). Tumia data ya kubuni na folda ya muda kujaribu. Usiambatishe faili za `.env`, picha za skrini za akaunti halisi wala katalogi za SQLite. Kwa dosari za usalama, tumia [njia ya faragha](security.md#comunicar-problemas).

## Muundo wa msimbo {#estrutura-do-codigo}

| Folda | Maudhui |
| --- | --- |
| `core/` | Kiini cha Rust: hazina ya ndani, usimbaji, AWS, idhini, maombi, ubadilishaji wa funguo na nakala rudufu. |
| `cli/` | CLI ya `vaultcenter`, seva ya MCP na programu za `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` na `vaultcenter-session`. |
| `src-tauri/` | Desktop ya Tauri 2. |
| `src/` | Kiolesura cha React, katalogi za lugha na mitindo. |
| `scripts/` | Ufungashaji wa Linux, huduma ya S3, vipengele vya systemd na majaribio ya kiweka funguo. |
| `plugins/` | Programu-jalizi ya ndani yenye kadi ya ukaguzi kwa wateja wa MCP. |
| `tests/` | Majaribio ya kiolesura kwa Playwright. |
| `docs-site/` | Nyaraka hizi kwenye MkDocs. |

## Ukaguzi wa ndani {#verificacao-local}

Ukiwa umesakinisha [mahitaji ya ukusanyaji](install.md#compilar), endesha kwenye mzizi:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

Majaribio ya kiweka funguo hutumia kipindi cha kutupwa. Usiendeshe majaribio dhidi ya hazina yako halisi kamwe.

## Nyaraka {#documentacao}

Kireno cha Brazili ndiyo lugha chanzo. Kurasa ziko kwenye `docs-site/docs/pt-BR/` na kila tafsiri iko kwenye folda yenye msimbo wa lugha, yenye majina ya faili yaleyale. Lebo za urambazaji na maandishi ya mandhari ya kila lugha ziko kwenye `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` huzalisha `mkdocs.yml` na hujumuisha lugha zenye kurasa zote zilizotafsiriwa pekee. Unapobadilisha ukurasa wa Kireno, sasisha tafsiri au taja kwenye pull request ni zipi zimebaki nyuma. Weka vitambulisho vya vichwa (`{#...}`), vizuizi vya msimbo na njia bila kuvitafsiri.

## Tafsiri za programu {#traducoes-do-app}

Mchakato wa kusahihisha au kuongeza lugha ya kiolesura uko kwenye [Lugha](languages.md#como-contribuir).

## Chapa {#marca}

V huunganisha mikanda miwili iliyokunjwa kwa rangi ya kijani na nanaa. Katikati, mkato wa pembe sita unakumbusha mfumo wa kufunga wa hazina. Faili asili ni `public/vaultcenter.png`, PNG ya 1024 × 1024 yenye uwazi, na aikoni za usambazaji hutoka kwa `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. Mchoro na msimbo hutumia leseni ileile ya MIT.

Aikoni za nyaraka hizi zinatoka [Lucide](https://lucide.dev/), seti ileile inayotumika kwenye programu, chini ya leseni ya ISC.
