# Contribute

VaultCenter na open source under di [MIT licence](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). Use sample data and temporary folder to test. No attach `.env` files, screenshots of real accounts or SQLite catalogues. For security failures, use di [private channel](security.md#comunicar-problemas).

## Structure of di code {#estrutura-do-codigo}

| Folder | Wetin dey inside |
| --- | --- |
| `core/` | Core for Rust: local vault, encryption, AWS, approvals, requests, key change and backup. |
| `cli/` | Di `vaultcenter` CLI, di MCP server and di binaries `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` and `vaultcenter-session`. |
| `src-tauri/` | Di desktop app for Tauri 2. |
| `src/` | Di interface for React, di language catalogues and di styles. |
| `scripts/` | Linux packaging, S3 service, systemd units and keyring tests. |
| `plugins/` | Di local plugin with di review card for MCP clients. |
| `tests/` | Interface tests with Playwright. |
| `docs-site/` | Dis documentation for MkDocs. |

## Local verification {#verificacao-local}

After you install di [build prerequisites](install.md#compilar), run am for di root:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

Di keyring tests dey use throwaway session. No ever run tests against your real vault.

## Documentation {#documentacao}

Brazilian Portuguese na di source language. Di pages dey inside `docs-site/docs/pt-BR/` and each translation dey inside folder wey get di code of di language, with di same file names. Di navigation labels and di theme texts of each language dey inside `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

Di `build_config.py` dey generate di `mkdocs.yml` and e dey include only di languages wey get all di pages translated. If you change page for Portuguese, update di translations or tell us for di pull request which ones remain behind. Keep di title identifiers (`{#...}`), di code blocks and di paths without translation.

## Translations of di app {#traducoes-do-app}

Di process to correct or add language of di interface dey for [Languages](languages.md#como-contribuir).

## Brand {#marca}

Di V dey join two folded bands for green and mint. For di centre, di hexagonal cut dey remind you of how di mechanism of vault dey lock. Di original file na `public/vaultcenter.png`, one 1024 × 1024 PNG with transparency, and di distribution icons dey come from `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. Di design and di code dey use di same MIT licence.

Di icons of dis documentation dey come from [Lucide](https://lucide.dev/), di same set wey di app dey use, under di ISC licence.
