# المساهمة

VaultCenter مفتوح المصدر برخصة [MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). استخدم بيانات وهمية ومجلد مؤقت للتجربة. ما ترفق ملفات `.env` ولا لقطات من حسابات حقيقية ولا فهارس SQLite. للثغرات الأمنية، استخدم [القناة الخاصة](security.md#comunicar-problemas).

## هيكل الكود {#estrutura-do-codigo}

| المجلد | المحتوى |
| --- | --- |
| `core/` | النواة بلغة Rust: الخزنة المحلية والتشفير وAWS والأذونات والطلبات والتدوير والنسخ الاحتياطي. |
| `cli/` | واجهة الأوامر `vaultcenter` وخادم MCP والملفات التنفيذية `vaultcenter-app` و`vaultcenter-backup` و`vaultcenter-rotate` و`vaultcenter-session`. |
| `src-tauri/` | تطبيق سطح المكتب بـ Tauri 2. |
| `src/` | الواجهة بـ React وكتالوجات اللغات والأنماط. |
| `scripts/` | تغليف Linux وخدمة S3 ووحدات systemd واختبارات حلقة المفاتيح. |
| `plugins/` | الإضافة المحلية مع بطاقة المراجعة لعملاء MCP. |
| `tests/` | اختبارات الواجهة بـ Playwright. |
| `docs-site/` | التوثيق دا بـ MkDocs. |

## التحقق المحلي {#verificacao-local}

بعد ما تثبّت [متطلبات البناء](install.md#compilar)، شغّل في الجذر:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

اختبارات حلقة المفاتيح بتستخدم جلسة مؤقتة بتتشال بعد الاختبار. ما تشغّل اختبارات على خزنتك الحقيقية أبدًا.

## التوثيق {#documentacao}

البرتغالية البرازيلية هي اللغة الأصلية. الصفحات بتكون في `docs-site/docs/pt-BR/` وكل ترجمة في مجلد باسم رمز اللغة، بنفس أسماء الملفات. تسميات التنقل ونصوص السمة لكل لغة بتكون في `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` بولّد `mkdocs.yml` وبضمّ اللغات الصفحاتها كلها مترجمة بس. لما تغيّر صفحة بالبرتغالية، حدّث الترجمات أو نبّه في الـ pull request منو الترجمات البفضلت وراء. خلّي معرّفات العناوين (`{#...}`) وكتل الكود والمسارات من غير ترجمة.

## ترجمات التطبيق {#traducoes-do-app}

خطوات تصحيح أو إضافة لغة للواجهة في [اللغات](languages.md#como-contribuir).

## العلامة {#marca}

حرف V بجمع شريطين مطويين بالأخضر والنعناعي. في النص، القطع السداسي بفكّرك بتركيب آلية الخزنة. الملف الأصلي `public/vaultcenter.png`، وهو PNG بحجم 1024 × 1024 مع شفافية، وأيقونات التوزيع بتطلع من `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. التصميم والكود بستخدموا نفس رخصة MIT.

أيقونات التوثيق دا جاية من [Lucide](https://lucide.dev/)، نفس المجموعة المستخدمة في التطبيق، برخصة ISC.
