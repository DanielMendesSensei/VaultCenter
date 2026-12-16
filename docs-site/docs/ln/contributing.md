# Kosunga

VaultCenter ezali code ya polele na [lisansi MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). Salelá ba données ya lokuta mpe folda ya mwa ntango mpo na komeka. Kangisá bafichier `.env`, bafoto ya ba compte ya solo to katalogi ya SQLite te. Mpo na bibebi ya libateli, salelá [nzela ya moko](security.md#comunicar-problemas).

## Ndenge ya code {#estrutura-do-codigo}

| Folda | Contenu |
| --- | --- |
| `core/` | Ntina na Rust: esika ya kobomba bafungola, kobomba mabombi, AWS, bandingisa, masɛngi, kobongola fungola mpe sauvegarde. |
| `cli/` | CLI `vaultcenter`, serveur MCP mpe ba binaire `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` mpe `vaultcenter-session`. |
| `src-tauri/` | Desktop na Tauri 2. |
| `src/` | Interface na React, bakatalogi ya lokota mpe styles. |
| `scripts/` | Kopakisa na Linux, service ya S3, ba unité ya systemd mpe botali ya chaveiro. |
| `plugins/` | Plugin ya local na carte ya botali mpo na ba client MCP. |
| `tests/` | Botali ya interface na Playwright. |
| `docs-site/` | Mikanda oyo na MkDocs. |

## Botali na komputɛr {#verificacao-local}

Nsima ya kotia [bisengo ya kosala](install.md#compilar), salá na ebandeli:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

Botali ya chaveiro esalelaka session ya kobwaka. Salá botali na kofre na yo ya solo ata mbala moko te.

## Mikanda {#documentacao}

Lokota ya Portugɛ ya Brezílɛ ezali ebandeli. Mikanda ezali na `docs-site/docs/pt-BR/` mpe mobongoli moko na moko na folda na kode ya lokota, na bankombo moko ya bafichier. Bankombo ya nzela mpe makomi ya thème ya lokota moko na moko ezali na `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` esalaka `mkdocs.yml` mpe etiaka kaka minɔkɔ oyo mikanda nyonso ebongolami. Ntango obongoli lokasa na Portugɛ, bongisá mibongoli to eyebisa na pull request oyo etikali nsima. Batelá bamɛlɛngi ya mitó (`{#...}`), bibota ya code mpe banzela na kobongola te.

## Mibongoli ya app {#traducoes-do-app}

Ndenge ya kobongisa to kobakisa lokota ya interface ezali na [Minɔkɔ](languages.md#como-contribuir).

## Elembo {#marca}

V esangisi bibende mibale ekundolami na langi ya vert mpe menthe. Na katikati, ebongwani ya hexagone ekundolaka ndenge masini ya kofre ekangaka. Fichier ya ebandeli ezali `public/vaultcenter.png`, PNG ya 1024 × 1024 na transparence, mpe bilembo ya kokabola ebimaka na `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. Elilingi mpe code esalelaka lisansi MIT moko.

Bilembo ya mikanda oyo euti na [Lucide](https://lucide.dev/), liboke moko oyo esalelami na app, na lisansi ISC.
