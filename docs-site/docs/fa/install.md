# نصب

VaultCenter برای Linux x86-64 منتشر می‌شود. بسته‌ها از [صفحهٔ نسخه‌ها در GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases) می‌آیند، همیشه همراه فایل `SHA256SUMS` برای بررسی دانلودها.

!!! tip "ترجیح می‌دهید هوش مصنوعی نصب کند؟"
    اگر از عاملی استفاده می‌کنید که فرمان اجرا می‌کند، مثل Claude Code یا Codex، [درخواست نصب](ai-setup.md) را کپی کنید و در گفتگو بچسبانید. عامل مراحل این صفحه را انجام می‌دهد و فقط جایی می‌ایستد که کار فقط از شما برمی‌آید.

## نیازمندی‌ها {#requisitos}

| مورد | برای چه | 
| --- | --- |
| Linux x86-64 با glibc نسخهٔ 2.39 یا جدیدتر | بیلدهای منتشرشده این نسخه را لازم دارند. Fedora 40+، Ubuntu 24.04+ و Debian 13+ شرط را برآورده می‌کنند. |
| نشست گرافیکی با Secret Service بازشده، مثل GNOME Keyring | کلید رمزگذاری گاوصندوق محلی را نگه می‌دارد. بدون حلقه کلید، برنامه از ذخیرهٔ مقدارها خودداری می‌کند. |
| Zenity | پنجره‌های تأیید سیستم و انتخابگر پروژهٔ MCP. بسته‌های RPM و DEB آن را به‌عنوان وابستگی نصب می‌کنند. |
| AWS CLI v2 (اختیاری) | فقط برای وصل‌کردن حساب‌های AWS، فهرست‌کردن پروفایل‌ها و باز کردن ورود. |
| Python 3 و systemd کاربر (اختیاری) | فقط برای [پشتیبان‌گیری خودکار در S3](s3-backup.md) و [راه‌انداز برنامه‌های محلی](local-apps.md). |

## انتخاب بسته {#escolher-o-pacote}

| فایل | محتوا |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | دسکتاپ برای Fedora و مشتقات آن. خط فرمان و برنامه‌های اختیاری را هم در `/usr/lib/vaultcenter/bin` می‌آورد. |
| `VaultCenter_<versão>_amd64.deb` | همان محتوا برای Debian و Ubuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | بستهٔ کامل بدون نصب‌کننده: `vaultcenter-desktop`، `vaultcenter`، `vaultcenter-app`، `vaultcenter-backup`، `vaultcenter-rotate`، `vaultcenter-session`، اسکریپت‌های S3 و واحدهای systemd. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | MCP App به‌صورت افزونهٔ محلی برای Codex و ChatGPT Desktop. در Claude همین کارت از سرور `vaultcenter mcp` می‌آید و بستهٔ اضافه لازم نیست. [عامل‌ها و MCP](agents.md#widget-e-revisao-em-lote) را ببینید. |
| `SHA256SUMS` | مجموع‌های کنترلی همهٔ فایل‌های بالا. |

## بررسی دانلودها {#conferir-os-downloads}

`SHA256SUMS` را در همان پوشه‌ای دانلود کنید که بسته‌ها هستند و این را اجرا کنید:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

هر فایل دانلودشده باید با `OK` ظاهر شود. این مجموع تأیید می‌کند که نسخه سالم است، اما نمی‌گوید چه کسی آن را ساخته. بسته‌ها را نویسنده به‌صورت محلی می‌سازد و امضای دیجیتال ندارند. بخش [توزیع](security.md#distribuicao) توضیح می‌دهد وقتی گواهی‌ای باشد چطور بررسی‌اش کنید.

## نصب {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.2-1.x86_64.rpm
    ```

=== "Debian و Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.2_amd64.deb
    ```

=== "بستهٔ کامل (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.2-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.2-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    مطمئن شوید `~/.local/bin` در `PATH` است. دسکتاپ با `vaultcenter-desktop` باز می‌شود.

عدد `0.7.2` را با نسخه‌ای که دانلود کرده‌اید عوض کنید. پس از نصب، VaultCenter را از منوی برنامه‌ها باز کنید و [گام‌های اول](quickstart.md) را دنبال کنید.

!!! note "خط فرمان در بسته‌های RPM و DEB"
    بسته‌های سیستمی خط فرمان را در `/usr/lib/vaultcenter/bin` می‌گذارند، بیرون از `PATH`. برای استفاده از `vaultcenter` در پایانه، در پوشهٔ شخصی خود یک پیوند بسازید:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## به‌روزرسانی {#atualizar}

بستهٔ جدید را روی بستهٔ قبلی نصب کنید. فهرست داده‌ها، گذرواژه، پروژه‌ها و پیوندها همان‌جا که بودند می‌مانند. پیش از یک به‌روزرسانی بزرگ، یک [پشتیبان رمزگذاری‌شده](local-vault.md#criar-uma-copia) بسازید. یادداشت‌های هر نسخه در [نسخه‌ها](releases.md) است.

## فایل‌ها کجا هستند {#onde-ficam-os-arquivos}

در Linux، فهرست داده‌ها در `~/.local/share/vaultcenter` است، یا در `$XDG_DATA_HOME/vaultcenter` اگر آن متغیر تعریف شده باشد. برای جدا نگه‌داشتن دو نصب، پیش از باز کردن برنامه یا خط فرمان، `VAULTCENTER_HOME` را با یک مسیر مطلق تعریف کنید. [راهنمای گاوصندوق محلی](local-vault.md#recuperar-em-outro-computador) یک نمونه نشان می‌دهد.

## ساخت از روی کد {#compilar}

Rust پایدار، Node.js نسخهٔ 22.12 یا جدیدتر از سری 22 و [پیش‌نیازهای Tauri 2](https://v2.tauri.app/start/prerequisites/) را نصب کنید. در Linux، فایل‌های توسعهٔ D-Bus، WebKitGTK 4.1 و GTK 3 را هم نصب کنید.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

برای ساخت بسته‌های Linux x86-64، در ریشهٔ پروژه این را اجرا کنید. متغیرهای نگاشت جلوگیری می‌کنند مسیر پوشهٔ شخصی شما در فایل‌های اجرایی ثبت شود.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

فایل‌های اجرایی در `target/release` قرار می‌گیرند. پوشهٔ `$out` چهار بسته و `SHA256SUMS` را می‌گیرد. فقط خط فرمان، بدون دسکتاپ:

```sh
cargo install --locked --path cli
```

## حذف نصب {#desinstalar}

نام بسته در سیستم `vault-center` است. با `sudo dnf remove vault-center` یا `sudo apt remove vault-center` حذفش کنید. فهرست داده‌ها در `~/.local/share/vaultcenter` و ورودی حلقه کلید روی رایانه می‌مانند. پیش از پاک‌کردن آن پوشه مطمئن شوید پشتیبان قابل‌بازیابی دارید: بدون آن، مقدارها برنمی‌گردند.
