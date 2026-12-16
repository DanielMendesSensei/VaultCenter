# المساهمة

VaultCenter مفتوح المصدر تحت [رخصة MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). استخدم بيانات وهمية ومجلد مؤقت للتجربة. متضيفش ملفات `.env` ولا لقطات شاشة لحسابات حقيقية ولا كتالوجات SQLite. لثغرات الأمان، استخدم [القناة الخاصة](security.md#comunicar-problemas).

## هيكل الكود {#estrutura-do-codigo}

| المجلد | المحتوى |
| --- | --- |
| `core/` | النواة بـ Rust: الخزنة المحلية والتشفير وAWS والتصاريح والطلبات والتدوير والنسخ الاحتياطي. |
| `cli/` | أداة سطر الأوامر `vaultcenter` وسيرفر MCP والملفات التنفيذية `vaultcenter-app` و`vaultcenter-backup` و`vaultcenter-rotate` و`vaultcenter-session`. |
| `src-tauri/` | سطح المكتب بـ Tauri 2. |
| `src/` | الواجهة بـ React وكتالوجات اللغات والأنماط. |
| `scripts/` | تجميع حزم Linux وخدمة S3 ووحدات systemd واختبارات سلسلة المفاتيح. |
| `plugins/` | الإضافة المحلية بكارت المراجعة لعملاء MCP. |
| `tests/` | اختبارات الواجهة بـ Playwright. |
| `docs-site/` | التوثيق ده بـ MkDocs. |

## الفحص المحلي {#verificacao-local}

بعد ما تثبّت [متطلبات البناء](install.md#compilar)، شغّل في الجذر:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

اختبارات سلسلة المفاتيح بتستخدم جلسة تتشال بعد الاستخدام. متشغّلش اختبارات على خزنتك الحقيقية أبدًا.

## التوثيق {#documentacao}

البرتغالي البرازيلي هو لغة المصدر. الصفحات في `docs-site/docs/pt-BR/` وكل ترجمة في مجلد باسم كود اللغة، بنفس أسماء الملفات. تسميات التنقل ونصوص السمة لكل لغة في `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` بيطلّع `mkdocs.yml` وبيضم اللغات اللي كل صفحاتها مترجمة بس. لما تغيّر صفحة بالبرتغالي، حدّث الترجمات أو قول في الـ pull request أنهي ترجمات اتأخرت. سيب معرّفات العناوين (`{#...}`) وكتل الكود والمسارات من غير ترجمة.

## ترجمات التطبيق {#traducoes-do-app}

خطوات تصحيح لغة الواجهة أو إضافة لغة جديدة موجودة في [اللغات](languages.md#como-contribuir).

## العلامة {#marca}

حرف V بيجمع شريطين مطويين بالأخضر والنعناعي. في الوسط، القطع السداسي بيفكّرك بتركيبة آلية الخزنة. الملف الأصلي هو `public/vaultcenter.png`، صورة PNG مقاس 1024 × 1024 بشفافية، وأيقونات التوزيع بتطلع من `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. التصميم والكود بيستخدموا نفس رخصة MIT.

أيقونات التوثيق ده جاية من [Lucide](https://lucide.dev/)، نفس المجموعة المستخدمة في التطبيق، تحت رخصة ISC.
