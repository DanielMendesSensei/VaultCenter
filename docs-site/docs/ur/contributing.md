# حصہ ڈالیں

VaultCenter [MIT لائسنس](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE) کے تحت اوپن سورس ہے۔ ٹیسٹ کے لیے فرضی ڈیٹا اور عارضی فولڈر استعمال کریں۔ `.env` فائلیں، حقیقی اکاؤنٹس کے اسکرین شاٹس یا SQLite کیٹلاگ منسلک نہ کریں۔ سیکیورٹی کی خرابیوں کے لیے [نجی چینل](security.md#comunicar-problemas) استعمال کریں۔

## کوڈ کی ساخت {#estrutura-do-codigo}

| فولڈر | مواد |
| --- | --- |
| `core/` | Rust کا کور: مقامی تجوری، خفیہ کاری، AWS، اجازتیں، درخواستیں، کلید کی تبدیلی اور بیک اپ۔ |
| `cli/` | `vaultcenter` CLI، MCP سرور اور بائنریز `vaultcenter-app`، `vaultcenter-backup`، `vaultcenter-rotate` اور `vaultcenter-session`۔ |
| `src-tauri/` | Tauri 2 میں ڈیسک ٹاپ۔ |
| `src/` | React میں انٹرفیس، زبانوں کے کیٹلاگ اور اسٹائلز۔ |
| `scripts/` | Linux پیکیجنگ، S3 کی سروس، systemd کی یونٹس اور کی رنگ کے ٹیسٹ۔ |
| `plugins/` | MCP کلائنٹس کے لیے جائزے کے کارڈ والا مقامی پلگ اِن۔ |
| `tests/` | Playwright کے انٹرفیس ٹیسٹ۔ |
| `docs-site/` | MkDocs میں یہ دستاویزات۔ |

## مقامی جانچ {#verificacao-local}

[بلڈ کی پیشگی ضروریات](install.md#compilar) انسٹال ہونے کے بعد جڑ میں چلائیں:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

کی رنگ کے ٹیسٹ ایک ڈسپوزیبل سیشن استعمال کرتے ہیں۔ ٹیسٹ کبھی اپنی اصل تجوری پر نہ چلائیں۔

## دستاویزات {#documentacao}

برازیلی پرتگالی اصل زبان ہے۔ صفحات `docs-site/docs/pt-BR/` میں ہیں اور ہر ترجمہ زبان کے کوڈ والے فولڈر میں، انہی فائل ناموں کے ساتھ۔ نیویگیشن کے لیبل اور ہر زبان کے تھیم کے متن `docs-site/i18n/<código>.json` میں ہیں۔

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` فائل `mkdocs.yml` بناتا ہے اور صرف وہ زبانیں شامل کرتا ہے جن کے تمام صفحات ترجمہ ہو چکے ہوں۔ پرتگالی صفحہ بدلتے وقت تراجم اپ ڈیٹ کریں یا pull request میں بتائیں کہ کون سے پیچھے رہ گئے۔ عنوان کی شناختیں (`{#...}`)، کوڈ کے بلاکس اور راستے بغیر ترجمے کے رکھیں۔

## ایپ کے تراجم {#traducoes-do-app}

انٹرفیس کی کسی زبان کو درست کرنے یا شامل کرنے کا عمل [زبانیں](languages.md#como-contribuir) میں ہے۔

## برانڈ {#marca}

V سبز اور پودینے کی دو مڑی ہوئی پٹیوں کو ملاتا ہے۔ وسط میں چھے کونوں والا کٹاؤ تجوری کے میکانزم کے جوڑ کی یاد دلاتا ہے۔ اصل فائل `public/vaultcenter.png` ہے، شفافیت کے ساتھ 1024 × 1024 کا PNG، اور تقسیم کے آئیکنز `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` سے بنتے ہیں۔ ڈیزائن اور کوڈ ایک ہی MIT لائسنس استعمال کرتے ہیں۔

اس دستاویز کے آئیکنز [Lucide](https://lucide.dev/) سے ہیں، وہی سیٹ جو ایپ میں ہے، ISC لائسنس کے تحت۔
