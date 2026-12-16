# ಕೊಡುಗೆ ನೀಡಿ

VaultCenter [MIT ಪರವಾನಗಿ](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE) ಅಡಿಯಲ್ಲಿ ಮುಕ್ತ ಮೂಲ. ಪರೀಕ್ಷಿಸಲು ಕಾಲ್ಪನಿಕ ಡೇಟಾ ಮತ್ತು ತಾತ್ಕಾಲಿಕ ಫೋಲ್ಡರ್ ಬಳಸಿ. `.env` ಫೈಲ್‌ಗಳು, ನಿಜವಾದ ಖಾತೆಗಳ ಸ್ಕ್ರೀನ್‌ಶಾಟ್‌ಗಳು ಅಥವಾ SQLite ಕ್ಯಾಟಲಾಗ್‌ಗಳನ್ನು ಲಗತ್ತಿಸಬೇಡಿ. ಭದ್ರತಾ ದೋಷಗಳಿಗೆ [ಖಾಸಗಿ ಚಾನೆಲ್](security.md#comunicar-problemas) ಬಳಸಿ.

## ಕೋಡ್‌ನ ರಚನೆ {#estrutura-do-codigo}

| ಫೋಲ್ಡರ್ | ವಿಷಯ |
| --- | --- |
| `core/` | Rust ಕೋರ್: ಸ್ಥಳೀಯ ಭದ್ರಕೋಶ, ಗೂಢಲಿಪೀಕರಣ, AWS, ಅಧಿಕಾರಗಳು, ವಿನಂತಿಗಳು, ಕೀಲಿ ಬದಲಾವಣೆ ಮತ್ತು ಬ್ಯಾಕ್ಅಪ್. |
| `cli/` | `vaultcenter` CLI, MCP ಸರ್ವರ್ ಮತ್ತು `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` ಹಾಗೂ `vaultcenter-session` ಬೈನರಿಗಳು. |
| `src-tauri/` | Tauri 2 ಡೆಸ್ಕ್‌ಟಾಪ್. |
| `src/` | React ಇಂಟರ್ಫೇಸ್, ಭಾಷಾ ಕ್ಯಾಟಲಾಗ್‌ಗಳು ಮತ್ತು ಶೈಲಿಗಳು. |
| `scripts/` | Linux ಪ್ಯಾಕೇಜಿಂಗ್, S3 ಸೇವೆ, systemd ಯೂನಿಟ್‌ಗಳು ಮತ್ತು ಕೀರಿಂಗ್ ಪರೀಕ್ಷೆಗಳು. |
| `plugins/` | MCP ಕ್ಲೈಂಟ್‌ಗಳಿಗೆ ವಿಮರ್ಶೆ ಕಾರ್ಡ್ ಇರುವ ಸ್ಥಳೀಯ ಪ್ಲಗಿನ್. |
| `tests/` | Playwright ನೊಂದಿಗೆ ಇಂಟರ್ಫೇಸ್ ಪರೀಕ್ಷೆಗಳು. |
| `docs-site/` | MkDocs ನಲ್ಲಿರುವ ಈ ದಾಖಲೆಗಳು. |

## ಸ್ಥಳೀಯ ಪರಿಶೀಲನೆ {#verificacao-local}

[ಕಂಪೈಲ್ ಪೂರ್ವಾಪೇಕ್ಷಿತಗಳನ್ನು](install.md#compilar) ಸ್ಥಾಪಿಸಿದ ನಂತರ ಮೂಲ ಫೋಲ್ಡರ್‌ನಲ್ಲಿ ಚಲಾಯಿಸಿ:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

ಕೀರಿಂಗ್ ಪರೀಕ್ಷೆಗಳು ತಾತ್ಕಾಲಿಕ ಸೆಷನ್ ಅನ್ನು ಬಳಸುತ್ತವೆ. ನಿಮ್ಮ ನಿಜವಾದ ಭದ್ರಕೋಶದ ವಿರುದ್ಧ ಪರೀಕ್ಷೆಗಳನ್ನು ಎಂದಿಗೂ ಚಲಾಯಿಸಬೇಡಿ.

## ದಾಖಲೆಗಳು {#documentacao}

ಬ್ರೆಜಿಲ್‌ನ ಪೋರ್ಚುಗೀಸ್ ಮೂಲ ಭಾಷೆ. ಪುಟಗಳು `docs-site/docs/pt-BR/` ನಲ್ಲಿವೆ, ಮತ್ತು ಪ್ರತಿ ಅನುವಾದ ಅದೇ ಫೈಲ್ ಹೆಸರುಗಳೊಂದಿಗೆ ಭಾಷೆಯ ಕೋಡ್ ಇರುವ ಫೋಲ್ಡರ್‌ನಲ್ಲಿರುತ್ತದೆ. ಪ್ರತಿ ಭಾಷೆಯ ನ್ಯಾವಿಗೇಶನ್ ಲೇಬಲ್‌ಗಳು ಮತ್ತು ಥೀಮ್ ಪಠ್ಯಗಳು `docs-site/i18n/<código>.json` ನಲ್ಲಿವೆ.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` `mkdocs.yml` ಅನ್ನು ರಚಿಸುತ್ತದೆ ಮತ್ತು ಎಲ್ಲ ಪುಟಗಳು ಅನುವಾದವಾಗಿರುವ ಭಾಷೆಗಳನ್ನು ಮಾತ್ರ ಸೇರಿಸುತ್ತದೆ. ಪೋರ್ಚುಗೀಸ್ ಪುಟವನ್ನು ಬದಲಿಸಿದಾಗ ಅನುವಾದಗಳನ್ನು ನವೀಕರಿಸಿ, ಅಥವಾ ಯಾವುದು ಹಿಂದುಳಿದಿದೆ ಎಂದು ಪುಲ್ ರಿಕ್ವೆಸ್ಟ್‌ನಲ್ಲಿ ತಿಳಿಸಿ. ಶೀರ್ಷಿಕೆ ಗುರುತುಗಳು (`{#...}`), ಕೋಡ್ ಬ್ಲಾಕ್‌ಗಳು ಮತ್ತು ಪಥಗಳನ್ನು ಅನುವಾದಿಸದೆ ಇಡಿ.

## ಆ್ಯಪ್‌ನ ಅನುವಾದಗಳು {#traducoes-do-app}

ಇಂಟರ್ಫೇಸ್‌ನ ಭಾಷೆಯನ್ನು ಸರಿಪಡಿಸುವ ಅಥವಾ ಸೇರಿಸುವ ಪ್ರಕ್ರಿಯೆ [ಭಾಷೆಗಳು](languages.md#como-contribuir) ನಲ್ಲಿದೆ.

## ಲೋಗೋ {#marca}

V ಎರಡು ಮಡಿಸಿದ ಪಟ್ಟಿಗಳನ್ನು ಹಸಿರು ಮತ್ತು ಪುದೀನಾ ಬಣ್ಣಗಳಲ್ಲಿ ಸಂಯೋಜಿಸುತ್ತದೆ. ಮಧ್ಯದಲ್ಲಿ ಷಟ್ಕೋನ ಕಟ್ ಭದ್ರಕೋಶದ ಯಾಂತ್ರಿಕತೆಯ ಜೋಡಣೆಯನ್ನು ನೆನಪಿಸುತ್ತದೆ. ಮೂಲ ಫೈಲ್ `public/vaultcenter.png`, ಪಾರದರ್ಶಕತೆಯಿರುವ 1024 × 1024 PNG, ಮತ್ತು ವಿತರಣೆಯ ಐಕಾನ್‌ಗಳು `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` ನಿಂದ ಬರುತ್ತವೆ. ವಿನ್ಯಾಸ ಮತ್ತು ಕೋಡ್ ಒಂದೇ MIT ಪರವಾನಗಿಯನ್ನು ಬಳಸುತ್ತವೆ.

ಈ ದಾಖಲೆಗಳ ಐಕಾನ್‌ಗಳು ಆ್ಯಪ್‌ನಲ್ಲಿ ಬಳಸುವ ಅದೇ ಸೆಟ್ ಆದ [Lucide](https://lucide.dev/) ನಿಂದ ಬಂದಿವೆ, ISC ಪರವಾನಗಿ ಅಡಿಯಲ್ಲಿ.
