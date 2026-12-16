# സംഭാവന ചെയ്യുക

VaultCenter [MIT ലൈസൻസിന്](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE) കീഴിലുള്ള ഓപ്പൺ സോഴ്സ് ആണ്. പരീക്ഷിക്കാൻ സാങ്കൽപ്പിക ഡാറ്റയും താൽക്കാലിക ഫോൾഡറും ഉപയോഗിക്കുക. `.env` ഫയലുകളോ യഥാർത്ഥ അക്കൗണ്ടുകളുടെ സ്ക്രീൻഷോട്ടുകളോ SQLite കാറ്റലോഗുകളോ അറ്റാച്ച് ചെയ്യരുത്. സുരക്ഷാ പിഴവുകൾക്ക് [സ്വകാര്യ ചാനൽ](security.md#comunicar-problemas) ഉപയോഗിക്കുക.

## കോഡിന്റെ ഘടന {#estrutura-do-codigo}

| ഫോൾഡർ | ഉള്ളടക്കം |
| --- | --- |
| `core/` | Rust-ലെ കോർ: ലോക്കൽ വോൾട്ട്, ക്രിപ്റ്റോഗ്രഫി, AWS, അംഗീകാരങ്ങൾ, അഭ്യർത്ഥനകൾ, കീ മാറ്റൽ, ബാക്കപ്പ്. |
| `cli/` | `vaultcenter` CLI, MCP സെർവർ, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session` ബൈനറികൾ. |
| `src-tauri/` | Tauri 2-ലെ ഡെസ്ക്ടോപ്പ്. |
| `src/` | React-ലെ ഇന്റർഫേസ്, ഭാഷാ കാറ്റലോഗുകൾ, സ്റ്റൈലുകൾ. |
| `scripts/` | Linux പാക്കേജിംഗ്, S3 സേവനം, systemd യൂണിറ്റുകൾ, കീച്ചെയിൻ പരീക്ഷണങ്ങൾ. |
| `plugins/` | MCP ക്ലയന്റുകൾക്കുള്ള റിവ്യൂ കാർഡുള്ള ലോക്കൽ പ്ലഗിൻ. |
| `tests/` | Playwright ഉപയോഗിച്ചുള്ള ഇന്റർഫേസ് പരീക്ഷണങ്ങൾ. |
| `docs-site/` | MkDocs-ലെ ഈ ഡോക്യുമെന്റേഷൻ. |

## ലോക്കൽ പരിശോധന {#verificacao-local}

[കംപൈലേഷൻ മുൻവ്യവസ്ഥകൾ](install.md#compilar) ഇൻസ്റ്റാൾ ചെയ്ത ശേഷം, റൂട്ടിൽ പ്രവർത്തിപ്പിക്കുക:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

കീച്ചെയിൻ പരീക്ഷണങ്ങൾ ഉപേക്ഷിക്കാവുന്ന ഒരു സെഷൻ ഉപയോഗിക്കുന്നു. നിങ്ങളുടെ യഥാർത്ഥ വോൾട്ടിനെതിരെ ഒരിക്കലും പരീക്ഷണങ്ങൾ പ്രവർത്തിപ്പിക്കരുത്.

## ഡോക്യുമെന്റേഷൻ {#documentacao}

ബ്രസീലിയൻ പോർച്ചുഗീസ് ആണ് ഉറവിട ഭാഷ. പേജുകൾ `docs-site/docs/pt-BR/`-ൽ ഇരിക്കുന്നു, ഓരോ പരിഭാഷയും ഭാഷയുടെ കോഡുള്ള ഫോൾഡറിൽ, ഒരേ ഫയൽ പേരുകളോടെ. ഓരോ ഭാഷയിലെയും നാവിഗേഷൻ ലേബലുകളും തീമിന്റെ ടെക്സ്റ്റുകളും `docs-site/i18n/<código>.json`-ൽ ഉണ്ട്.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` `mkdocs.yml` ഉണ്ടാക്കുന്നു, എല്ലാ പേജുകളും പരിഭാഷപ്പെടുത്തിയ ഭാഷകൾ മാത്രം ഉൾപ്പെടുത്തുന്നു. പോർച്ചുഗീസിലെ ഒരു പേജ് മാറ്റുമ്പോൾ, പരിഭാഷകൾ പുതുക്കുക, അല്ലെങ്കിൽ ഏതൊക്കെ പിന്നിലായെന്ന് പുൾ റിക്വസ്റ്റിൽ അറിയിക്കുക. തലക്കെട്ട് ഐഡന്റിഫയറുകൾ (`{#...}`), കോഡ് ബ്ലോക്കുകൾ, പാത്തുകൾ എന്നിവ പരിഭാഷപ്പെടുത്താതെ നിലനിർത്തുക.

## ആപ്പിന്റെ പരിഭാഷകൾ {#traducoes-do-app}

ഇന്റർഫേസിന്റെ ഒരു ഭാഷ തിരുത്താനോ ചേർക്കാനോ ഉള്ള നടപടിക്രമം [ഭാഷകൾ](languages.md#como-contribuir)-ൽ ഉണ്ട്.

## ബ്രാൻഡ് {#marca}

V പച്ചയിലും പുതിനയിലും മടക്കിയ രണ്ട് വരകളെ ചേർക്കുന്നു. നടുവിലെ ഷഡ്ഭുജാകൃതിയിലുള്ള വെട്ട് ഒരു സേഫിന്റെ സംവിധാനത്തിന്റെ ചേർച്ചയെ ഓർമ്മിപ്പിക്കുന്നു. യഥാർത്ഥ ഫയൽ `public/vaultcenter.png` ആണ്, സുതാര്യതയുള്ള 1024 × 1024 PNG, വിതരണത്തിനുള്ള ഐക്കണുകൾ `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` ഉപയോഗിച്ച് ഉണ്ടാക്കുന്നു. ഡിസൈനും കോഡും ഒരേ MIT ലൈസൻസ് ഉപയോഗിക്കുന്നു.

ഈ ഡോക്യുമെന്റേഷനിലെ ഐക്കണുകൾ ആപ്പിൽ ഉപയോഗിക്കുന്ന അതേ ശേഖരമായ [Lucide](https://lucide.dev/)-ൽ നിന്നുള്ളതാണ്, ISC ലൈസൻസിന് കീഴിൽ.
