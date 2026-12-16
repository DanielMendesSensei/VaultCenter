# المساهمة

VaultCenter مفتوح المصدر برخصة [MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). استعمل بيانات وهمية ومجلّد مؤقت باش تجرّب. ما ترفقش ملفات `.env` ولا لقطات شاشة تاع حسابات حقيقية ولا كتالوجات SQLite. إذا لقيت ثغرة أمنية، استعمل [القناة الخاصة](security.md#comunicar-problemas).

## هيكل الكود {#estrutura-do-codigo}

| المجلّد | المحتوى |
| --- | --- |
| `core/` | النواة بـ Rust: الخزنة المحلية والتشفير وAWS والأذونات والطلبات والتدوير والنسخ الاحتياطي. |
| `cli/` | أداة `vaultcenter` وخادم MCP والملفات التنفيذية `vaultcenter-app` و`vaultcenter-backup` و`vaultcenter-rotate` و`vaultcenter-session`. |
| `src-tauri/` | سطح المكتب بـ Tauri 2. |
| `src/` | الواجهة بـ React وكتالوجات اللغات والأنماط. |
| `scripts/` | تغليف Linux وخدمة S3 ووحدات systemd واختبارات حلقة المفاتيح. |
| `plugins/` | الإضافة المحلية اللي فيها بطاقة المراجعة لعملاء MCP. |
| `tests/` | اختبارات الواجهة بـ Playwright. |
| `docs-site/` | هاذ الوثائق بـ MkDocs. |

## التحقق المحلي {#verificacao-local}

بعد ما تثبّت [متطلبات البناء](install.md#compilar)، شغّل في الجذر:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

اختبارات حلقة المفاتيح تستعمل جلسة تنتهي بعد الاستعمال. ما تشغّل أبدًا الاختبارات على خزنتك الحقيقية.

## الوثائق {#documentacao}

البرتغالية البرازيلية هي لغة المصدر. الصفحات في `docs-site/docs/pt-BR/` وكل ترجمة في مجلّد بكود اللغة، بنفس أسماء الملفات. تسميات التنقّل ونصوص السمة لكل لغة في `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` ينشئ `mkdocs.yml` ويدخل غير اللغات اللي كل صفحاتها مترجمة. كي تبدّل صفحة بالبرتغالية، حدّث الترجمات ولا نبّه في pull request على اللي تأخّرو. خلّي معرّفات العناوين (`{#...}`) وكتل الكود والمسارات بلا ترجمة.

## ترجمات التطبيق {#traducoes-do-app}

طريقة تصحيح لغة الواجهة ولا زيادة لغة جديدة في [اللغات](languages.md#como-contribuir).

## العلامة {#marca}

الحرف V يجمع شريطين مطويين بالأخضر والنعناعي. في الوسط، القطع السداسي يذكّر بآلية قفل الخزنة. الملف الأصلي هو `public/vaultcenter.png`، صورة PNG بحجم 1024 × 1024 بخلفية شفافة، وأيقونات التوزيع تتولّد من `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. الرسم والكود يستعملو نفس رخصة MIT.

أيقونات هاذ الوثائق من [Lucide](https://lucide.dev/)، نفس المجموعة اللي يستعملها التطبيق، برخصة ISC.
