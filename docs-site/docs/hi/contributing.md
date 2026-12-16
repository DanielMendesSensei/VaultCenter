# योगदान करें

VaultCenter [MIT लाइसेंस](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE) के तहत ओपन सोर्स है। परीक्षण के लिए काल्पनिक डेटा और अस्थायी फ़ोल्डर इस्तेमाल करें। `.env` फ़ाइलें, असली खातों के स्क्रीनशॉट या SQLite कैटलॉग संलग्न न करें। सुरक्षा संबंधी खामियों के लिए [निजी चैनल](security.md#comunicar-problemas) इस्तेमाल करें।

## कोड की संरचना {#estrutura-do-codigo}

| फ़ोल्डर | सामग्री |
| --- | --- |
| `core/` | Rust में कोर: स्थानीय तिजोरी, एनक्रिप्शन, AWS, अनुमतियाँ, अनुरोध, कुंजी बदलना और बैकअप। |
| `cli/` | `vaultcenter` CLI, MCP सर्वर और बाइनरी `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` और `vaultcenter-session`। |
| `src-tauri/` | Tauri 2 में डेस्कटॉप। |
| `src/` | React में इंटरफ़ेस, भाषा कैटलॉग और स्टाइल। |
| `scripts/` | Linux पैकेजिंग, S3 सेवा, systemd यूनिट और कीरिंग के परीक्षण। |
| `plugins/` | MCP क्लाइंट के लिए समीक्षा कार्ड वाला स्थानीय प्लगइन। |
| `tests/` | Playwright से इंटरफ़ेस के परीक्षण। |
| `docs-site/` | MkDocs में यह दस्तावेज़ीकरण। |

## स्थानीय जाँच {#verificacao-local}

[कंपाइल की पूर्वापेक्षाएँ](install.md#compilar) इंस्टॉल करके रूट में चलाएँ:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

कीरिंग के परीक्षण एक फेंक दिए जाने वाले सेशन का इस्तेमाल करते हैं। परीक्षण कभी अपनी असली तिजोरी पर न चलाएँ।

## दस्तावेज़ीकरण {#documentacao}

ब्राज़ीली पुर्तगाली मूल भाषा है। पेज `docs-site/docs/pt-BR/` में रहते हैं और हर अनुवाद भाषा-कोड वाले फ़ोल्डर में, उन्हीं फ़ाइल नामों के साथ। हर भाषा के नेविगेशन लेबल और थीम के टेक्स्ट `docs-site/i18n/<código>.json` में रहते हैं।

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` `mkdocs.yml` बनाता है और सिर्फ़ उन्हीं भाषाओं को शामिल करता है जिनके सभी पेज अनुवादित हैं। पुर्तगाली में कोई पेज बदलने पर अनुवाद अद्यतन करें या pull request में बताएँ कि कौन से पीछे रह गए। शीर्षक पहचानकर्ता (`{#...}`), कोड ब्लॉक और पथ अनुवाद के बिना रखें।

## ऐप के अनुवाद {#traducoes-do-app}

इंटरफ़ेस की भाषा सुधारने या जोड़ने की प्रक्रिया [भाषाएँ](languages.md#como-contribuir) में है।

## ब्रांड {#marca}

V हरे और पुदीना रंग की दो मुड़ी हुई पट्टियों को जोड़ता है। बीच का षट्कोणीय कटाव तिजोरी के तंत्र के जुड़ाव की याद दिलाता है। मूल फ़ाइल `public/vaultcenter.png` है, पारदर्शिता वाला 1024 × 1024 का PNG, और वितरण के आइकन `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` से बनते हैं। डिज़ाइन और कोड एक ही MIT लाइसेंस इस्तेमाल करते हैं।

इस दस्तावेज़ीकरण के आइकन [Lucide](https://lucide.dev/) से हैं, वही सेट जो ऐप में इस्तेमाल होता है, ISC लाइसेंस के तहत।
