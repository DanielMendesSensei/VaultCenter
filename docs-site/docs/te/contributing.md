# సహకరించండి

VaultCenter [MIT లైసెన్స్](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE) కింద ఓపెన్ సోర్స్. పరీక్షించడానికి కల్పిత డేటాను, తాత్కాలిక ఫోల్డర్‌ను వాడండి. `.env` ఫైళ్లను, నిజమైన ఖాతాల స్క్రీన్‌షాట్లను, SQLite కేటలాగ్‌లను జతచేయకండి. భద్రతా లోపాల కోసం [ప్రైవేట్ ఛానెల్](security.md#comunicar-problemas) వాడండి.

## కోడ్ నిర్మాణం {#estrutura-do-codigo}

| ఫోల్డర్ | విషయం |
| --- | --- |
| `core/` | Rust కోర్: స్థానిక భద్రాగారం, గుప్తీకరణ, AWS, అనుమతులు, అభ్యర్థనలు, కీ మార్పు, బ్యాకప్. |
| `cli/` | `vaultcenter` CLI, MCP సర్వర్, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session` బైనరీలు. |
| `src-tauri/` | Tauri 2 లో డెస్క్‌టాప్ యాప్. |
| `src/` | React ఇంటర్‌ఫేస్, భాషా కేటలాగ్‌లు, స్టైల్స్. |
| `scripts/` | Linux ప్యాకేజింగ్, S3 సర్వీస్, systemd యూనిట్లు, కీరింగ్ పరీక్షలు. |
| `plugins/` | MCP క్లయింట్ల కోసం సమీక్ష కార్డ్ ఉన్న స్థానిక ప్లగిన్. |
| `tests/` | Playwright తో ఇంటర్‌ఫేస్ పరీక్షలు. |
| `docs-site/` | MkDocs లో ఈ డాక్యుమెంటేషన్. |

## స్థానిక తనిఖీ {#verificacao-local}

[కంపైల్ ముందస్తు అవసరాలు](install.md#compilar) ఇన్‌స్టాల్ చేసిన తర్వాత, రూట్‌లో నడపండి:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

కీరింగ్ పరీక్షలు పారవేయదగిన సెషన్‌ను వాడతాయి. మీ నిజమైన భద్రాగారంపై పరీక్షలను ఎప్పుడూ నడపకండి.

## డాక్యుమెంటేషన్ {#documentacao}

బ్రెజిలియన్ పోర్చుగీస్ మూల భాష. పేజీలు `docs-site/docs/pt-BR/` లో ఉంటాయి, ప్రతి అనువాదం అదే ఫైల్ పేర్లతో భాషా కోడ్ ఉన్న ఫోల్డర్‌లో ఉంటుంది. ప్రతి భాష నావిగేషన్ లేబుళ్లు, థీమ్ టెక్స్ట్‌లు `docs-site/i18n/<código>.json` లో ఉంటాయి.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` `mkdocs.yml` ను సృష్టించి, అన్ని పేజీలూ అనువదించబడిన భాషలను మాత్రమే చేరుస్తుంది. పోర్చుగీస్ పేజీని మార్చినప్పుడు, అనువాదాలను నవీకరించండి, లేదా ఏవి వెనుకబడ్డాయో పుల్ రిక్వెస్ట్‌లో తెలియజేయండి. టైటిల్ ఐడెంటిఫైయర్లను (`{#...}`), కోడ్ బ్లాక్‌లను, మార్గాలను అనువదించకుండా ఉంచండి.

## యాప్ అనువాదాలు {#traducoes-do-app}

ఇంటర్‌ఫేస్ భాషను సరిదిద్దడానికి లేదా చేర్చడానికి ప్రక్రియ [భాషలు](languages.md#como-contribuir) లో ఉంది.

## బ్రాండ్ {#marca}

V అక్షరం ఆకుపచ్చ, పుదీనా రంగుల్లో రెండు మడిచిన పట్టీలను కలుపుతుంది. మధ్యలో షడ్భుజి కోత భద్రాగారం యంత్రాంగం అమరికను గుర్తు చేస్తుంది. అసలు ఫైల్ `public/vaultcenter.png`, పారదర్శకతతో 1024 × 1024 PNG, పంపిణీ ఐకాన్లు `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` నుంచి వస్తాయి. డిజైన్‌కు, కోడ్‌కు అదే MIT లైసెన్స్.

ఈ డాక్యుమెంటేషన్‌లోని ఐకాన్లు యాప్ వాడే సెట్ అయిన [Lucide](https://lucide.dev/) నుంచి వస్తాయి, ISC లైసెన్స్ కింద.
