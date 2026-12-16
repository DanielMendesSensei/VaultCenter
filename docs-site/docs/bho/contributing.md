# योगदान करीं

VaultCenter [MIT लाइसेंस](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE) के तहत खुला सोर्स बा। जाँचे खातिर नकली डेटा आ अस्थायी फोल्डर इस्तेमाल करीं। `.env` फाइल, असली खाता के स्क्रीनशॉट भा SQLite कैटलॉग मत जोड़ीं। सुरक्षा के कमजोरी खातिर [निजी रास्ता](security.md#comunicar-problemas) इस्तेमाल करीं।

## कोड के बनावट {#estrutura-do-codigo}

| फोल्डर | सामग्री |
| --- | --- |
| `core/` | Rust के कोर: स्थानीय तिजोरी, एन्क्रिप्शन, AWS, अनुमति, निहोरा, चाभी बदलल आ बैकअप। |
| `cli/` | `vaultcenter` CLI, MCP सर्वर आ `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` आ `vaultcenter-session` बाइनरी। |
| `src-tauri/` | Tauri 2 के डेस्कटॉप। |
| `src/` | React के इंटरफेस, भाषा के कैटलॉग आ स्टाइल। |
| `scripts/` | Linux पैकेजिंग, S3 के सेवा, systemd के यूनिट आ कीरिंग के जाँच। |
| `plugins/` | MCP क्लाइंट खातिर समीक्षा कार्ड वाला स्थानीय प्लगइन। |
| `tests/` | Playwright से इंटरफेस के जाँच। |
| `docs-site/` | MkDocs में ई दस्तावेज। |

## स्थानीय जाँच {#verificacao-local}

[बिल्ड के पूर्व-शर्त](install.md#compilar) इंस्टॉल कइला के बाद जड़ में चलाईं:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

कीरिंग के जाँच एगो फेंक देवे जोग सेशन इस्तेमाल करेले। रउआ असली तिजोरी पर जाँच कबो मत चलाईं।

## दस्तावेज {#documentacao}

ब्राजील के पुर्तगाली मूल भाषा बा। पन्ना `docs-site/docs/pt-BR/` में रहेलें आ हर अनुवाद भाषा के कोड वाला फोल्डर में, ओही फाइल नाँव संगे। हर भाषा के नेविगेशन के नाँव आ थीम के टेक्स्ट `docs-site/i18n/<código>.json` में रहेलें।

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` `mkdocs.yml` बनावेला आ खाली ओही भाषा के शामिल करेला जेकर सभ पन्ना अनुवादित बा। पुर्तगाली में कौनो पन्ना बदलीं त अनुवाद अपडेट करीं भा pull request में बतावीं कि कौन पाछा रह गइल। शीर्षक के पहचान (`{#...}`), कोड के ब्लॉक आ पथ के अनुवाद मत करीं।

## ऐप के अनुवाद {#traducoes-do-app}

इंटरफेस के कौनो भाषा सुधारे भा जोड़े के तरीका [भाषा सभ](languages.md#como-contribuir) में बा।

## ब्रांड {#marca}

V हरियर आ पुदीना रंग के दू गो मुड़ल पट्टी के मिलावेला। बीच में षट्कोणीय कटाव तिजोरी के तंत्र के जुड़ाव के याद दिआवेला। मूल फाइल `public/vaultcenter.png` बा, पारदर्शिता वाला 1024 × 1024 के PNG, आ वितरण के आइकन `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` से बनेला। डिजाइन आ कोड ओही MIT लाइसेंस के हिस्सा बा।

ई दस्तावेज के आइकन [Lucide](https://lucide.dev/) से आवेलें, ओही सेट जे ऐप में इस्तेमाल होखेला, ISC लाइसेंस के तहत।
