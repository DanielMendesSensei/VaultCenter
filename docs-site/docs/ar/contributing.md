# المساهمة

VaultCenter مفتوح المصدر برخصة [MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). استخدم بيانات وهمية ومجلدًا مؤقتًا للاختبار. ولا ترفق ملفات `.env` ولا لقطات من حسابات حقيقية ولا فهارس SQLite. وللثغرات الأمنية، استخدم [القناة الخاصة](security.md#comunicar-problemas).

## بنية الشيفرة {#estrutura-do-codigo}

| المجلد | المحتوى |
| --- | --- |
| `core/` | النواة بلغة Rust: الخزنة المحلية والتشفير وAWS والأذونات والطلبات والتدوير والنسخ الاحتياطي. |
| `cli/` | واجهة سطر الأوامر `vaultcenter` وخادم MCP والملفات التنفيذية `vaultcenter-app` و`vaultcenter-backup` و`vaultcenter-rotate` و`vaultcenter-session`. |
| `src-tauri/` | سطح المكتب بـ Tauri 2. |
| `src/` | الواجهة بـ React وفهارس اللغات والأنماط. |
| `scripts/` | حزم Linux وخدمة S3 ووحدات systemd واختبارات حلقة المفاتيح. |
| `plugins/` | الإضافة المحلية ببطاقة المراجعة لعملاء MCP. |
| `tests/` | اختبارات الواجهة بـ Playwright. |
| `docs-site/` | هذه الوثائق بـ MkDocs. |

## التحقق المحلي {#verificacao-local}

بعد تثبيت [متطلبات البناء](install.md#compilar)، نفّذ في الجذر:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

تستخدم اختبارات حلقة المفاتيح جلسة مؤقتة. ولا تشغّل الاختبارات على خزنتك الحقيقية أبدًا.

## الوثائق {#documentacao}

البرتغالية البرازيلية هي لغة المصدر. وتوجد الصفحات في `docs-site/docs/pt-BR/`، ولكل ترجمة مجلد برمز اللغة، بأسماء الملفات نفسها. وتوجد تسميات التنقل ونصوص السمة لكل لغة في `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

ينشئ `build_config.py` الملف `mkdocs.yml` ويضم اللغات التي ترجمت جميع صفحاتها فقط. وعند تغيير صفحة بالبرتغالية، حدّث الترجمات أو اذكر في pull request أيها تخلّف. وحافظ على معرّفات العناوين (`{#...}`) وكتل الشيفرة والمسارات من دون ترجمة.

## ترجمات التطبيق {#traducoes-do-app}

عملية تصحيح لغة في الواجهة أو إضافتها موصوفة في [اللغات](languages.md#como-contribuir).

## العلامة {#marca}

يجمع الحرف V شريطين مطويين بالأخضر والنعناعي. وفي الوسط يذكّر القطع السداسي بتعشيق آلية الخزنة. والملف الأصلي هو `public/vaultcenter.png`، وهو PNG بحجم 1024 × 1024 بخلفية شفافة، وتُنتج أيقونات التوزيع بالأمر `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. ويستخدم التصميم والشيفرة رخصة MIT نفسها.

أيقونات هذه الوثائق من [Lucide](https://lucide.dev/)، وهي المجموعة نفسها المستخدمة في التطبيق، برخصة ISC.
