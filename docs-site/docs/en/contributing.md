# Contributing

VaultCenter is open source under the [MIT license](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). Use fictitious data and a temporary folder for testing. Do not attach `.env` files, screenshots of real accounts or SQLite catalogs. For security flaws, use the [private channel](security.md#comunicar-problemas).

## Code layout {#estrutura-do-codigo}

| Folder | Contents |
| --- | --- |
| `core/` | Rust core: local vault, cryptography, AWS, authorizations, requests, rotation and backup. |
| `cli/` | The `vaultcenter` CLI, the MCP server and the `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` and `vaultcenter-session` binaries. |
| `src-tauri/` | The Tauri 2 desktop app. |
| `src/` | The React interface, the language catalogs and the styles. |
| `scripts/` | Linux packaging, the S3 service, systemd units and keyring tests. |
| `plugins/` | The local plugin with the review card for MCP clients. |
| `tests/` | Interface tests with Playwright. |
| `docs-site/` | This MkDocs documentation. |

## Local checks {#verificacao-local}

With the [build prerequisites](install.md#compilar) installed, run from the repository root:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

The keyring tests use a disposable session. Never run tests against your real vault.

## Documentation {#documentacao}

Brazilian Portuguese is the source language. The pages live in `docs-site/docs/pt-BR/`, and each translation lives in a folder named after the language code, with the same file names. Each language's navigation labels and theme strings live in `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` generates `mkdocs.yml` and includes only the languages that have every page translated. When you change a page in Portuguese, update the translations or say in the pull request which ones are now out of date. Keep heading identifiers (`{#...}`), code blocks and paths untranslated.

## App translations {#traducoes-do-app}

The process for fixing or adding an interface language is described in [Languages](languages.md#como-contribuir).

## Brand {#marca}

The V combines two folded bands in green and mint. In the center, the hexagonal cutout recalls the fitting of a vault's locking mechanism. The original file is `public/vaultcenter.png`, a 1024 × 1024 PNG with transparency, and the distribution icons are generated with `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. The design and the code share the same MIT license.

The icons in this documentation come from [Lucide](https://lucide.dev/), the same set used in the app, under the ISC license.
