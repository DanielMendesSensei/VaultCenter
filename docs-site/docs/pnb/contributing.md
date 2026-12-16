# حصہ پاؤ

VaultCenter [MIT لائسنس](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE) تھلے کھلھا کوڈ اے۔ پرکھ لئی بناوٹی ڈیٹا تے عارضی پھولڈر ورتو۔ `.env` پھائیلاں، اصل کھاتیاں دے سکرین شاٹ جاں SQLite دے کیٹالاگ نہ جوڑو۔ سکیورٹی دیاں خامیاں لئی [نجی چینل](security.md#comunicar-problemas) ورتو۔

## کوڈ دی بݨاوٹ {#estrutura-do-codigo}

| پھولڈر | مواد |
| --- | --- |
| `core/` | Rust دا نیوکلئس: مقامی تجوری، اینکرپشن، AWS، ادھکار، درخواستاں، کنجی دی تبدیلی تے بیکءاپ۔ |
| `cli/` | `vaultcenter` CLI، MCP سرور تے `vaultcenter-app`، `vaultcenter-backup`، `vaultcenter-rotate` تے `vaultcenter-session` بائنریاں۔ |
| `src-tauri/` | Tauri 2 وچ ڈیسکٹاپ۔ |
| `src/` | React دا انٹرفیس، بولی دے کیٹالاگ تے سٹائل۔ |
| `scripts/` | Linux پیکیجنگ، S3 دی سروس، systemd دیاں یونٹاں تے کنجی گچھے دے ٹیسٹ۔ |
| `plugins/` | MCP کلائنٹاں لئی جائزے دے کارڈ والا مقامی پلگ اِن۔ |
| `tests/` | Playwright نال انٹرفیس دے ٹیسٹ۔ |
| `docs-site/` | MkDocs وچ ایہ دستاویز۔ |

## مقامی پرکھ {#verificacao-local}

[بݨاؤݨ دیاں شرطاں](install.md#compilar) انسٹال ہون پچھوں جڑ وچ چلاؤ:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

کنجی گچھے دے ٹیسٹ عارضی سیشن ورتدے نیں۔ کدی وی اپنی اصل تجوری اُتے ٹیسٹ نہ چلاؤ۔

## دستاویز {#documentacao}

برازیلی پرتگالی اصل بولی اے۔ پنے `docs-site/docs/pt-BR/` وچ نیں تے ہر ترجمہ بولی دے کوڈ والے پھولڈر وچ، اوہو پھائیل ناواں نال۔ ہر بولی دے نیویگیشن لیبل تے تھیم دا ٹیکسٹ `docs-site/i18n/<código>.json` وچ نیں۔

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` `mkdocs.yml` بݨاندا اے تے صرف اوہ بولیاں پاندا اے جنہاں دے سارے پنے ترجمہ ہو چکے ہون۔ پرتگالی دا پنا بدلݨ ویلے ترجمے اپڈیٹ کرو، جاں pull request وچ دسّو کہ کہڑے پچھے رہ گئے۔ عنوان دیاں شناختاں (`{#...}`)، کوڈ دے بلاک تے رستے ترجمے توں بغیر رکھو۔

## ایپ دے ترجمے {#traducoes-do-app}

انٹرفیس دی بولی ٹھیک کرݨ جاں شامل کرݨ دا طریقہ [بولیاں](languages.md#como-contribuir) وچ اے۔

## برانڈ {#marca}

V ہرے تے پودینے رنگ دیاں دو موڑیاں پٹیاں نوں جوڑدا اے۔ وچکار چھے کنیاں والا کٹ تجوری دے میکنزم دے بیٹھݨ دی یاد دلاندا اے۔ اصل پھائیل `public/vaultcenter.png` اے، 1024 × 1024 دی شفاف PNG، تے ونڈ دے آئیکن `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` نال بݨدے نیں۔ ڈیزائن تے کوڈ اوہو MIT لائسنس ورتدے نیں۔

ایس دستاویز دے آئیکن [Lucide](https://lucide.dev/) توں نیں، اوہو سیٹ جیہڑا ایپ وچ ورتیا گیا اے، ISC لائسنس تھلے۔
