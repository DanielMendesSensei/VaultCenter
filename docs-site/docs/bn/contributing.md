# অবদান রাখুন

VaultCenter [MIT লাইসেন্সের](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE) অধীনে ওপেন সোর্স। পরীক্ষায় কাল্পনিক তথ্য এবং একটি অস্থায়ী ফোল্ডার ব্যবহার করুন। `.env` ফাইল, আসল অ্যাকাউন্টের স্ক্রিনশট বা SQLite ক্যাটালগ জুড়বেন না। নিরাপত্তার ত্রুটির জন্য [ব্যক্তিগত চ্যানেল](security.md#comunicar-problemas) ব্যবহার করুন।

## কোডের কাঠামো {#estrutura-do-codigo}

| ফোল্ডার | বিষয়বস্তু |
| --- | --- |
| `core/` | Rust-এর কোর: স্থানীয় ভল্ট, এনক্রিপশন, AWS, অনুমোদন, অনুরোধ, কী বদলানো ও ব্যাক-আপ। |
| `cli/` | `vaultcenter` CLI, MCP সার্ভার এবং `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` ও `vaultcenter-session` বাইনারি। |
| `src-tauri/` | Tauri 2-এ ডেস্কটপ। |
| `src/` | React ইন্টারফেস, ভাষার ক্যাটালগ ও স্টাইল। |
| `scripts/` | Linux প্যাকেজিং, S3-র সার্ভিস, systemd ইউনিট ও কী-রিংয়ের পরীক্ষা। |
| `plugins/` | MCP ক্লায়েন্টের জন্য পর্যালোচনার কার্ডসহ স্থানীয় প্লাগইন। |
| `tests/` | Playwright-এ ইন্টারফেসের পরীক্ষা। |
| `docs-site/` | MkDocs-এ এই ডকুমেন্টেশন। |

## স্থানীয় যাচাই {#verificacao-local}

[কম্পাইলের পূর্বশর্ত](install.md#compilar) ইনস্টল থাকলে মূল ফোল্ডারে চালান:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

কী-রিংয়ের পরীক্ষা একটি ফেলে দেওয়া সেশন ব্যবহার করে। আপনার আসল ভল্টের বিরুদ্ধে কখনো পরীক্ষা চালাবেন না।

## ডকুমেন্টেশন {#documentacao}

ব্রাজিলীয় পর্তুগিজ হলো মূল ভাষা। পৃষ্ঠাগুলো `docs-site/docs/pt-BR/`-এ থাকে এবং প্রতিটি অনুবাদ ভাষার কোডের নামে একটি ফোল্ডারে, একই ফাইলের নামে। প্রতিটি ভাষার নেভিগেশন লেবেল ও থিমের টেক্সট থাকে `docs-site/i18n/<código>.json`-এ।

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` `mkdocs.yml` তৈরি করে এবং শুধু সেই ভাষাগুলো রাখে যাদের সব পৃষ্ঠা অনূদিত। পর্তুগিজে কোনো পৃষ্ঠা বদলালে অনুবাদগুলো হালনাগাদ করুন, অথবা pull request-এ জানান কোনগুলো পিছিয়ে আছে। শিরোনামের শনাক্তকারী (`{#...}`), কোডের ব্লক এবং পাথ অনুবাদ করবেন না।

## অ্যাপের অনুবাদ {#traducoes-do-app}

ইন্টারফেসের কোনো ভাষা ঠিক করার বা যোগ করার প্রক্রিয়া আছে [ভাষা](languages.md#como-contribuir)-এ।

## ব্র্যান্ড {#marca}

V অক্ষরটি সবুজ ও পুদিনা রঙের দুটি ভাঁজ করা ফিতা মিলিয়ে বানানো। মাঝখানের ষড়ভুজাকার কাটা অংশ ভল্টের কৌশলের খাপের কথা মনে করায়। মূল ফাইল `public/vaultcenter.png`, স্বচ্ছতাসহ 1024 × 1024-এর একটি PNG, আর বিতরণের আইকনগুলো আসে `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` থেকে। নকশা ও কোড একই MIT লাইসেন্সে।

এই ডকুমেন্টেশনের আইকনগুলো এসেছে [Lucide](https://lucide.dev/) থেকে, অ্যাপে ব্যবহৃত একই সেট, ISC লাইসেন্সের অধীনে।
