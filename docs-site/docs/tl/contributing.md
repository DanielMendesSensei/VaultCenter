# Mag-ambag

Open source ang VaultCenter sa ilalim ng [lisensyang MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). Gumamit ng mga kathang-isip na data at pansamantalang folder para sa pagsubok. Huwag mag-attach ng mga `.env` file, screenshot ng mga totoong account o SQLite catalog. Para sa mga kahinaan sa seguridad, gamitin ang [pribadong channel](security.md#comunicar-problemas).

## Istruktura ng code {#estrutura-do-codigo}

| Folder | Nilalaman |
| --- | --- |
| `core/` | Core sa Rust: lokal na vault, encryption, AWS, mga pahintulot, mga kahilingan, pagpapalit at backup. |
| `cli/` | Ang `vaultcenter` CLI, ang MCP server at ang mga binary na `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` at `vaultcenter-session`. |
| `src-tauri/` | Ang desktop sa Tauri 2. |
| `src/` | Ang interface sa React, ang mga catalog ng wika at ang mga style. |
| `scripts/` | Pag-package sa Linux, serbisyo ng S3, mga unit ng systemd at mga pagsubok sa keyring. |
| `plugins/` | Ang lokal na plugin na may review card para sa mga MCP client. |
| `tests/` | Mga pagsubok sa interface gamit ang Playwright. |
| `docs-site/` | Ang dokumentasyong ito sa MkDocs. |

## Lokal na pagpapatunay {#verificacao-local}

Kapag naka-install na ang [mga prerequisite sa pag-compile](install.md#compilar), patakbuhin sa ugat:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

Gumagamit ng disposable na session ang mga pagsubok sa keyring. Huwag kailanman magpatakbo ng mga pagsubok laban sa totoong vault mo.

## Dokumentasyon {#documentacao}

Ang Portuges ng Brazil ang wikang pinagmulan. Nasa `docs-site/docs/pt-BR/` ang mga pahina at ang bawat salin ay nasa folder na may code ng wika, na may parehong pangalan ng file. Ang mga label ng nabigasyon at ang mga teksto ng tema ng bawat wika ay nasa `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

Gumagawa ang `build_config.py` ng `mkdocs.yml` at isinasama lang ang mga wikang naisalin na ang lahat ng pahina. Kapag nagbago ka ng pahina sa Portuges, i-update ang mga salin o ipaalam sa pull request kung alin ang naiwan. Panatilihing hindi isinasalin ang mga identifier ng heading (`{#...}`), ang mga code block at ang mga path.

## Mga salin ng app {#traducoes-do-app}

Nasa [Mga wika](languages.md#como-contribuir) ang proseso para itama o magdagdag ng wika ng interface.

## Brand {#marca}

Pinagsasama ng V ang dalawang nakatuping guhit na berde at mint. Sa gitna, ipinapaalala ng hexagonal na putol ang pagkakasalpak ng mekanismo ng isang vault. Ang orihinal na file ay `public/vaultcenter.png`, isang 1024 × 1024 na PNG na may transparency, at ang mga icon ng distribusyon ay nagmumula sa `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. Iisang lisensyang MIT ang gamit ng disenyo at ng code.

Galing sa [Lucide](https://lucide.dev/) ang mga icon ng dokumentasyong ito, ang parehong set na ginagamit sa app, sa ilalim ng lisensyang ISC.
