# योगदान द्या

VaultCenter हे [MIT परवान्याखालील](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE) ओपन सोर्स आहे. चाचणीसाठी काल्पनिक डेटा आणि तात्पुरते फोल्डर वापरा. `.env` फाइल्स, खऱ्या खात्यांचे स्क्रीनशॉट किंवा SQLite कॅटलॉग जोडू नका. सुरक्षा त्रुटींसाठी [खासगी चॅनेल](security.md#comunicar-problemas) वापरा.

## कोडची रचना {#estrutura-do-codigo}

| फोल्डर | आशय |
| --- | --- |
| `core/` | Rust मधील कोअर: स्थानिक तिजोरी, एन्क्रिप्शन, AWS, परवानग्या, विनंत्या, कळ बदलणे आणि बॅकअप. |
| `cli/` | `vaultcenter` CLI, MCP सर्व्हर आणि `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` व `vaultcenter-session` बायनरी. |
| `src-tauri/` | Tauri 2 मधील डेस्कटॉप. |
| `src/` | React मधील इंटरफेस, भाषा कॅटलॉग आणि स्टाइल्स. |
| `scripts/` | Linux पॅकेजिंग, S3 सेवा, systemd युनिट्स आणि कीरिंगच्या चाचण्या. |
| `plugins/` | MCP क्लायंटसाठी पुनरावलोकन कार्ड असलेला स्थानिक प्लगइन. |
| `tests/` | Playwright सह इंटरफेसच्या चाचण्या. |
| `docs-site/` | MkDocs मधील हे दस्तऐवजीकरण. |

## स्थानिक पडताळणी {#verificacao-local}

[कंपाइल करण्याच्या पूर्वअटी](install.md#compilar) इंस्टॉल केल्यावर, रूटमध्ये चालवा:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

कीरिंगच्या चाचण्या टाकाऊ सत्र वापरतात. चाचण्या कधीही तुमच्या खऱ्या तिजोरीवर चालवू नका.

## दस्तऐवजीकरण {#documentacao}

ब्राझीलियन पोर्तुगीज ही मूळ भाषा आहे. पृष्ठे `docs-site/docs/pt-BR/` मध्ये असतात आणि प्रत्येक भाषांतर भाषेच्या कोडच्या फोल्डरमध्ये, तीच फाइलनावे घेऊन. प्रत्येक भाषेची नेव्हिगेशन लेबले आणि थीमचे मजकूर `docs-site/i18n/<código>.json` मध्ये असतात.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` `mkdocs.yml` तयार करतो आणि ज्या भाषांची सर्व पृष्ठे भाषांतरित आहेत फक्त त्याच भाषा त्यात घेतो. पोर्तुगीज पृष्ठ बदलले की भाषांतरे अद्ययावत करा, किंवा कोणती मागे राहिली ते pull request मध्ये कळवा. शीर्षकांचे अभिज्ञापक (`{#...}`), कोड ब्लॉक आणि मार्ग भाषांतर न करता तसेच ठेवा.

## अॅपचे भाषांतर {#traducoes-do-app}

इंटरफेसची भाषा दुरुस्त करण्याची किंवा नवीन जोडण्याची प्रक्रिया [भाषा](languages.md#como-contribuir) मध्ये आहे.

## ब्रँड {#marca}

V हे हिरव्या आणि पुदिन्याच्या रंगातील दोन दुमडलेल्या पट्ट्या एकत्र करते. मध्यभागी षटकोनी कापलेला भाग तिजोरीच्या यंत्रणेच्या जोडणीची आठवण करून देतो. मूळ फाइल `public/vaultcenter.png` आहे, पारदर्शकतेसह 1024 × 1024 चा PNG, आणि वितरणाचे आयकॉन्स `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` मधून तयार होतात. डिझाइन आणि कोड यांना तोच MIT परवाना आहे.

या दस्तऐवजीकरणातील आयकॉन्स [Lucide](https://lucide.dev/) कडून आले आहेत, अॅपमध्ये वापरला जाणारा तोच संच, ISC परवान्याखाली.
