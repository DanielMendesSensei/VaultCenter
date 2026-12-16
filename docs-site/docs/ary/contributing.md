# المساهمة

VaultCenter مفتوح المصدر برخصة [MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). استعمل بيانات وهمية ومجلد مؤقت باش تجرب. ما تلصقش ملفات `.env` ولا لقطات شاشة د حسابات حقيقية ولا كتالوجات SQLite. للثغرات الأمنية، استعمل [القناة الخاصة](security.md#comunicar-problemas).

## هيكل الكود {#estrutura-do-codigo}

| المجلد | المحتوى |
| --- | --- |
| `core/` | النواة بـ Rust: الخزنة المحلية، التشفير، AWS، الأذونات، الطلبات، التدوير والنسخ الاحتياطي. |
| `cli/` | الـ CLI `vaultcenter`، سيرفر MCP والملفات التنفيذية `vaultcenter-app` و`vaultcenter-backup` و`vaultcenter-rotate` و`vaultcenter-session`. |
| `src-tauri/` | السطح المكتبي بـ Tauri 2. |
| `src/` | الواجهة بـ React، كتالوجات اللغات والأنماط. |
| `scripts/` | تحزيم Linux، خدمة S3، وحدات systemd واختبارات سلسلة المفاتيح. |
| `plugins/` | الـ plugin المحلي مع بطاقة المراجعة لعملاء MCP. |
| `tests/` | اختبارات الواجهة بـ Playwright. |
| `docs-site/` | هاد الوثائق بـ MkDocs. |

## التحقق المحلي {#verificacao-local}

مع [متطلبات البناء](install.md#compilar) مثبّتة، شغل فالجذر:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

اختبارات سلسلة المفاتيح كتستعمل جلسة تتحيد من بعد. عمرك ما تشغل الاختبارات على الخزنة الحقيقية ديالك.

## الوثائق {#documentacao}

البرتغالية د البرازيل هي اللغة الأصلية. الصفحات كتبقى فـ `docs-site/docs/pt-BR/` وكل ترجمة فمجلد بكود اللغة، بنفس سميات الملفات. تسميات التنقل ونصوص الثيم د كل لغة كتبقى فـ `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` كيصايب `mkdocs.yml` وكيدخل غير اللغات اللي كل صفحاتها مترجمة. ملي كتبدل صفحة بالبرتغالية، حدّث الترجمات ولا نبه فـ pull request على شكون تأخر. حافظ على معرفات العناوين (`{#...}`) وكتل الكود والمسارات بلا ترجمة.

## ترجمات التطبيق {#traducoes-do-app}

المسار باش تصحح ولا تزيد لغة د الواجهة كاين فـ [اللغات](languages.md#como-contribuir).

## العلامة {#marca}

الحرف V كيجمع جوج شرائط مطوية بالأخضر والنعناعي. فالوسط، القطع السداسي كيفكر فآلية تركيب الخزنة. الملف الأصلي هو `public/vaultcenter.png`، PNG بحجم 1024 × 1024 بشفافية، وأيقونات التوزيع كتخرج من `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. التصميم والكود كيستعملو نفس رخصة MIT.

أيقونات هاد الوثائق جايين من [Lucide](https://lucide.dev/)، نفس المجموعة المستعملة فالتطبيق، برخصة ISC.
