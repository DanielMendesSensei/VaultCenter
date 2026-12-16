# مشارکت

VaultCenter متن‌باز است و تحت [مجوز MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE) منتشر می‌شود. برای آزمایش از داده‌های ساختگی و یک پوشهٔ موقت استفاده کنید. فایل `.env`، تصویر صفحهٔ حساب‌های واقعی یا فهرست‌های SQLite را ضمیمه نکنید. برای نقص‌های امنیتی از [کانال خصوصی](security.md#comunicar-problemas) استفاده کنید.

## ساختار کد {#estrutura-do-codigo}

| پوشه | محتوا |
| --- | --- |
| `core/` | هستهٔ Rust: گاوصندوق محلی، رمزنگاری، AWS، مجوزها، درخواست‌ها، تعویض کلید و پشتیبان. |
| `cli/` | خط فرمان `vaultcenter`، سرور MCP و فایل‌های اجرایی `vaultcenter-app`، `vaultcenter-backup`، `vaultcenter-rotate` و `vaultcenter-session`. |
| `src-tauri/` | دسکتاپ با Tauri 2. |
| `src/` | رابط کاربری با React، فهرست‌های زبان و سبک‌ها. |
| `scripts/` | بسته‌بندی Linux، سرویس S3، واحدهای systemd و آزمون‌های حلقه کلید. |
| `plugins/` | افزونهٔ محلی با کارت بازبینی برای کلاینت‌های MCP. |
| `tests/` | آزمون‌های رابط کاربری با Playwright. |
| `docs-site/` | همین مستندات با MkDocs. |

## بررسی محلی {#verificacao-local}

وقتی [پیش‌نیازهای ساخت](install.md#compilar) نصب شده‌اند، در ریشه اجرا کنید:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

آزمون‌های حلقه کلید از یک نشست یک‌بارمصرف استفاده می‌کنند. هرگز آزمون‌ها را روی گاوصندوق واقعی خود اجرا نکنید.

## مستندات {#documentacao}

پرتغالیِ برزیل زبان مبدأ است. صفحه‌ها در `docs-site/docs/pt-BR/` هستند و هر ترجمه در پوشه‌ای با کد زبان قرار دارد، با همان نام فایل‌ها. برچسب‌های ناوبری و متن‌های قالب هر زبان در `docs-site/i18n/<código>.json` است.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` فایل `mkdocs.yml` را می‌سازد و فقط زبان‌هایی را شامل می‌کند که همهٔ صفحه‌هایشان ترجمه شده است. وقتی صفحه‌ای به پرتغالی تغییر می‌کند، ترجمه‌ها را به‌روز کنید یا در pull request بنویسید کدام‌ها عقب مانده‌اند. شناسهٔ عنوان‌ها (`{#...}`)، بلوک‌های کد و مسیرها را بی‌ترجمه نگه دارید.

## ترجمه‌های برنامه {#traducoes-do-app}

روند اصلاح یا افزودن یک زبان رابط کاربری در [زبان‌ها](languages.md#como-contribuir) آمده است.

## نشان {#marca}

حرف V از دو نوار تاخورده به رنگ سبز و نعنایی ساخته شده است. در مرکز، برش شش‌ضلعی یادآور جاافتادن مکانیزم یک گاوصندوق است. فایل اصلی `public/vaultcenter.png` است، یک PNG با اندازهٔ 1024 × 1024 و پس‌زمینهٔ شفاف، و آیکون‌های توزیع با `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` ساخته می‌شوند. طرح و کد از همان مجوز MIT پیروی می‌کنند.

آیکون‌های این مستندات از [Lucide](https://lucide.dev/) می‌آیند، همان مجموعه‌ای که در برنامه به کار رفته است، با مجوز ISC.
