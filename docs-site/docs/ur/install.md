# انسٹالیشن

VaultCenter Linux x86-64 کے لیے جاری ہوتا ہے۔ پیکیج [GitHub کے ورژنز کے صفحے](https://github.com/DanielMendesSensei/VaultCenter/releases) سے ملتے ہیں، ہمیشہ ایک `SHA256SUMS` فائل کے ساتھ تاکہ ڈاؤن لوڈ جانچے جا سکیں۔

!!! tip "کیا آپ چاہتے ہیں کہ AI انسٹال کرے؟"
    اگر آپ ایسا ایجنٹ استعمال کرتے ہیں جو کمانڈز چلاتا ہے، جیسے Claude Code یا Codex، تو [انسٹالیشن کی درخواست](ai-setup.md) کاپی کر کے گفتگو میں پیسٹ کریں۔ وہ اس صفحے کے مراحل خود کرتا ہے اور وہاں رک جاتا ہے جہاں صرف آپ عمل کر سکتے ہیں۔

## ضروریات {#requisitos}

| چیز | کس لیے |
| --- | --- |
| Linux x86-64 جس میں glibc 2.39 یا اس سے نیا ہو | شائع شدہ بلڈز کو یہی ورژن چاہیے۔ Fedora 40+، Ubuntu 24.04+ اور Debian 13+ پوری اترتی ہیں۔ |
| گرافیکل سیشن جس میں Secret Service کھلا ہو، جیسے GNOME Keyring | مقامی تجوری کی خفیہ کاری کی کلید رکھتا ہے۔ کی رنگ کے بغیر ایپ قدریں محفوظ کرنے سے انکار کرتی ہے۔ |
| Zenity | سسٹم کی تصدیقی ونڈوز اور MCP کا پروجیکٹ منتخب کرنے والا۔ RPM اور DEB پیکیج اسے انحصار کے طور پر انسٹال کر دیتے ہیں۔ |
| AWS CLI v2 (اختیاری) | صرف AWS اکاؤنٹس جوڑنے، پروفائلز دیکھنے اور لاگ اِن کھولنے کے لیے۔ |
| Python 3 اور یوزر systemd (اختیاری) | صرف [S3 میں خودکار بیک اپ](s3-backup.md) اور [مقامی پروگرام لانچر](local-apps.md) کے لیے۔ |

## پیکیج چنیں {#escolher-o-pacote}

| فائل | مواد |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Fedora اور اس سے ماخوذ ڈسٹروز کے لیے ڈیسک ٹاپ۔ اس کے ساتھ CLI اور اختیاری پروگرام `/usr/lib/vaultcenter/bin` میں آتے ہیں۔ |
| `VaultCenter_<versão>_amd64.deb` | Debian اور Ubuntu کے لیے وہی مواد۔ |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | انسٹالر کے بغیر مکمل پیکیج: `vaultcenter-desktop`، `vaultcenter`، `vaultcenter-app`، `vaultcenter-backup`، `vaultcenter-rotate`، `vaultcenter-session`، S3 کے اسکرپٹس اور systemd کی یونٹس۔ |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | MCP App بطور مقامی پلگ اِن، Codex اور ChatGPT Desktop کے لیے۔ Claude میں یہی کارڈ `vaultcenter mcp` سرور سے آتا ہے، کسی اضافی پیکیج کے بغیر۔ [ایجنٹس اور MCP](agents.md#widget-e-revisao-em-lote) دیکھیں۔ |
| `SHA256SUMS` | اوپر کی تمام فائلوں کے چیک سم۔ |

## ڈاؤن لوڈ جانچیں {#conferir-os-downloads}

`SHA256SUMS` کو پیکیجز والے فولڈر ہی میں ڈاؤن لوڈ کریں اور چلائیں:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

ڈاؤن لوڈ کی گئی ہر فائل کے آگے `OK` آنا چاہیے۔ چیک سم تصدیق کرتا ہے کہ کاپی مکمل ہے، لیکن یہ نہیں بتاتا کہ اسے کس نے بنایا۔ پیکیج مصنف مقامی طور پر بناتا ہے اور ان پر ڈیجیٹل دستخط نہیں ہوتے۔ [تقسیم](security.md#distribuicao) کا حصہ بتاتا ہے کہ جب تصدیقی سند موجود ہو تو اسے کیسے جانچیں۔

## انسٹال کریں {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.1-1.x86_64.rpm
    ```

=== "Debian اور Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.1_amd64.deb
    ```

=== "مکمل پیکیج (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.1-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.1-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    دیکھ لیں کہ `~/.local/bin` آپ کے `PATH` میں ہے۔ ڈیسک ٹاپ `vaultcenter-desktop` سے کھلتا ہے۔

`0.7.1` کو اس ورژن سے بدلیں جو آپ نے ڈاؤن لوڈ کیا ہے۔ انسٹال کے بعد VaultCenter کو ایپلیکیشنز کے مینو سے کھولیں اور [آغاز](quickstart.md) پر چلیں۔

!!! note "RPM اور DEB پیکیجز میں CLI"
    سسٹم کے پیکیج CLI کو `/usr/lib/vaultcenter/bin` میں رکھتے ہیں، جو `PATH` سے باہر ہے۔ ٹرمینل میں `vaultcenter` استعمال کرنے کے لیے اپنے ہوم فولڈر میں ایک لنک بنائیں:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## اپ ڈیٹ کریں {#atualizar}

نیا پیکیج پچھلے کے اوپر انسٹال کریں۔ کیٹلاگ، پاس ورڈ، پروجیکٹس اور روابط اپنی جگہ رہتے ہیں۔ بڑی اپ ڈیٹ سے پہلے [خفیہ شدہ بیک اپ](local-vault.md#criar-uma-copia) بنا لیں۔ ہر ورژن کے نوٹس [ورژنز](releases.md) میں ہیں۔

## فائلیں کہاں رہتی ہیں {#onde-ficam-os-arquivos}

Linux پر کیٹلاگ `~/.local/share/vaultcenter` میں رہتا ہے، یا `$XDG_DATA_HOME/vaultcenter` میں اگر یہ متغیر طے ہو۔ دو انسٹالیشنز الگ رکھنے کے لیے ایپ یا CLI کھولنے سے پہلے `VAULTCENTER_HOME` کو مطلق راستے پر سیٹ کریں۔ [مقامی تجوری کی گائیڈ](local-vault.md#recuperar-em-outro-computador) میں مثال ہے۔

## سورس کوڈ سے بلڈ کریں {#compilar}

مستحکم Rust، Node.js 22.12 یا سیریز 22 کا کوئی نیا ورژن اور [Tauri 2 کی پیشگی ضروریات](https://v2.tauri.app/start/prerequisites/) انسٹال کریں۔ Linux پر D-Bus، WebKitGTK 4.1 اور GTK 3 کی ڈیولپمنٹ فائلیں بھی انسٹال کریں۔

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Linux x86-64 کے پیکیج بنانے کے لیے پروجیکٹ کی جڑ میں چلائیں۔ میپنگ کے متغیرات آپ کے ہوم فولڈر کا راستہ بائنریز میں درج ہونے سے روکتے ہیں۔

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

ایگزیکیوٹیبلز `target/release` میں بنتے ہیں۔ فولڈر `$out` میں چاروں پیکیج اور `SHA256SUMS` آتے ہیں۔ ڈیسک ٹاپ کے بغیر صرف CLI کے لیے:

```sh
cargo install --locked --path cli
```

## ان انسٹال کریں {#desinstalar}

سسٹم میں پیکیج کا نام `vault-center` ہے۔ `sudo dnf remove vault-center` یا `sudo apt remove vault-center` سے ہٹائیں۔ `~/.local/share/vaultcenter` میں کیٹلاگ اور کی رنگ کی انٹری کمپیوٹر پر رہتی ہیں۔ یہ فولڈر مٹانے سے پہلے دیکھ لیں کہ آپ کے پاس قابل بحالی بیک اپ ہے: اس کے بغیر قدریں واپس نہیں آتیں۔
