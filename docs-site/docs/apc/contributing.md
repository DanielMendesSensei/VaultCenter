# المساهمة

VaultCenter مفتوح المصدر برخصة [MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). استخدم بيانات وهمية ومجلد مؤقت للاختبار. ما ترفق ملفات `.env` ولا لقطات حسابات حقيقية ولا كتالوجات SQLite. للثغرات الأمنية، استخدم [القناة الخاصة](security.md#comunicar-problemas).

## هيكل الشيفرة {#estrutura-do-codigo}

| المجلد | المحتوى |
| --- | --- |
| `core/` | النواة بـRust: الخزنة المحلية والتشفير وAWS والتفويضات والطلبات والتدوير والنسخ الاحتياطي. |
| `cli/` | الـ CLI `vaultcenter`، وخادم MCP، والملفات التنفيذية `vaultcenter-app` و`vaultcenter-backup` و`vaultcenter-rotate` و`vaultcenter-session`. |
| `src-tauri/` | تطبيق سطح المكتب بـTauri 2. |
| `src/` | الواجهة بـReact وكتالوجات اللغات والأنماط. |
| `scripts/` | حزم Linux وخدمة S3 ووحدات systemd واختبارات سلسلة المفاتيح. |
| `plugins/` | الإضافة المحلية مع بطاقة المراجعة لعملاء MCP. |
| `tests/` | اختبارات الواجهة بـPlaywright. |
| `docs-site/` | هالتوثيق بـMkDocs. |

## التحقق المحلي {#verificacao-local}

بعد ما تثبّت [متطلبات البناء](install.md#compilar)، شغّل بالجذر:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

اختبارات سلسلة المفاتيح بتستخدم جلسة مؤقتة. ما تشغّل اختبارات على خزنتك الحقيقية أبداً.

## التوثيق {#documentacao}

البرتغالية البرازيلية هي لغة المصدر. الصفحات بـ`docs-site/docs/pt-BR/` وكل ترجمة بمجلد باسم رمز اللغة، بنفس أسماء الملفات. تسميات التنقل ونصوص السمة لكل لغة بتكون بـ`docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

الـ `build_config.py` بيولّد `mkdocs.yml` وبيضم بس اللغات اللي كل صفحاتها مترجمة. لما تغيّر صفحة بالبرتغالية، حدّث الترجمات أو نبّه بالـ pull request أي منها تأخّرت. حافظ على معرّفات العناوين (`{#...}`) وكتل الشيفرة والمسارات بدون ترجمة.

## ترجمات التطبيق {#traducoes-do-app}

الإجراء لتصحيح لغة واجهة أو إضافتها موجود بـ[اللغات](languages.md#como-contribuir).

## العلامة {#marca}

الـ V بيجمع شريطين مطويين بالأخضر والنعناعي. بالنص، القصّة السداسية بتذكّر بتركيب آلية الخزنة. الملف الأصلي هو `public/vaultcenter.png`، صورة PNG بحجم 1024 × 1024 مع شفافية، وأيقونات التوزيع بتطلع من `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. التصميم والشيفرة بيستخدموا نفس رخصة MIT.

أيقونات هالتوثيق جاية من [Lucide](https://lucide.dev/)، نفس المجموعة المستخدمة بالتطبيق، برخصة ISC.
