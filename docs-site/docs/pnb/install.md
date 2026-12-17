# انسٹالیشن

VaultCenter Linux x86-64 لئی ونڈیا جاندا اے۔ پیکیج [GitHub دے ورجن پنے](https://github.com/DanielMendesSensei/VaultCenter/releases) توں ملدے نیں، ہمیشہ اک `SHA256SUMS` فائل نال، تاں جے ڈاؤنلوڈ پرکھے جا سکن۔

!!! tip "چاہندے او AI انسٹال کرے؟"
    جے تسیں کوئی ایجنٹ ورتدے او جیہڑا کمانڈاں چلا سکدا اے، جیویں Claude Code جاں Codex، تاں [انسٹالیشن دی درخواست](ai-setup.md) کاپی کر کے گلبات وچ چپکا دیو۔ اوہ ایس پنے دے قدم کردا اے تے اوتھے رک جاندا اے جتھے صرف تسیں کم کر سکدے او۔

## لوڑاں {#requisitos}

| شے | کس لئی |
| --- | --- |
| Linux x86-64 جس وچ glibc 2.39 جاں نواں ہووے | چھپے ہوئے بلڈ ایہ ورجن منگدے نیں۔ Fedora 40+، Ubuntu 24.04+ تے Debian 13+ ایہ پوری کردے نیں۔ |
| کھلھے Secret Service والا گرافک سیشن، جیویں GNOME Keyring | مقامی تجوری دی اینکرپشن کنجی سانبھدا اے۔ کنجی گچھے توں بغیر ایپ ویلیوز سانبھن توں انکار کردی اے۔ |
| Zenity | سسٹم دیاں تصدیق دیاں ونڈواں تے MCP دا پروجیکٹ چݨن والا۔ RPM تے DEB پیکیج ایہنوں آپے انسٹال کر دیندے نیں۔ |
| AWS CLI v2 (اختیاری) | صرف AWS اکاؤنٹ جوڑݨ، پروفائل دیکھݨ تے لاگ ان کھولݨ لئی۔ |
| Python 3 تے یوزر systemd (اختیاری) | صرف [S3 وچ آپے بیک اپ](s3-backup.md) تے [مقامی پروگرام چلاؤݨ والے](local-apps.md) لئی۔ |

## پیکیج چݨو {#escolher-o-pacote}

| فائل | کی ہے |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Fedora تے اوہدے ورگیاں لئی ڈیسکٹاپ۔ CLI تے اختیاری پروگرام وی `/usr/lib/vaultcenter/bin` وچ لیاؤندا اے۔ |
| `VaultCenter_<versão>_amd64.deb` | Debian تے Ubuntu لئی اوہو مواد۔ |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | انسٹالر توں بغیر پورا پیکیج: `vaultcenter-desktop`، `vaultcenter`، `vaultcenter-app`، `vaultcenter-backup`، `vaultcenter-rotate`، `vaultcenter-session`، S3 دیاں سکرپٹاں تے systemd دیاں یونٹاں۔ |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | Codex تے ChatGPT Desktop لئی مقامی پلگ اِن دے طور اُتے MCP App۔ Claude وچ اوہو کارڈ `vaultcenter mcp` سرور توں آؤندا اے، بغیر کسے ہور پیکیج دے۔ [ایجنٹ تے MCP](agents.md#widget-e-revisao-em-lote) ویکھو۔ |
| `SHA256SUMS` | اُتے دتیاں ساریاں فائلاں دیاں تصدیقی جوڑاں۔ |

## ڈاؤنلوڈ پرکھو {#conferir-os-downloads}

`SHA256SUMS` نوں پیکیجاں والے ای فولڈر وچ لاہو تے چلاؤ:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

لاہی گئی ہر فائل `OK` نال دسݨی چاہیدی اے۔ جوڑ ایہ پکا کردی اے کہ کاپی پوری اے، پر ایہ نہیں دسدی کہ اوہ کس بݨائی۔ پیکیج مصنف دے اپنے کمپیوٹر اُتے بݨدے نیں تے ڈیجیٹل دستخط توں بغیر نیں۔ [ونڈ](security.md#distribuicao) حصہ دسدا اے کہ جدوں تصدیق ہووے تاں اوہنوں کِنج پرکھݨا اے۔

## انسٹال کرو {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.2-1.x86_64.rpm
    ```

=== "Debian تے Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.2_amd64.deb
    ```

=== "پورا پیکیج (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.2-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.2-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    ویکھ لوو کہ `~/.local/bin` `PATH` وچ اے۔ ڈیسکٹاپ `vaultcenter-desktop` نال کھلدا اے۔

`0.7.2` دی تھاں اوہ ورجن لکھو جیہڑا تسیں ڈاؤنلوڈ کیتا۔ انسٹال پچھوں ایپلیکیشناں دے مینو توں VaultCenter کھولو تے [پہلے قدم](quickstart.md) پچھے چلو۔

!!! note "RPM تے DEB پیکیجاں وچ CLI"
    سسٹم دے پیکیج CLI نوں `/usr/lib/vaultcenter/bin` وچ رکھدے نیں، جیہڑا `PATH` توں باہر اے۔ ٹرمینل وچ `vaultcenter` ورتݨ لئی اپنے ہوم فولڈر وچ لنک بݨاؤ:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## اپڈیٹ کرو {#atualizar}

نواں پیکیج پچھلے دے اُتے انسٹال کرو۔ کیٹالاگ، پاس ورڈ، پروجیکٹ تے جوڑ اپنی تھاں رہندے نیں۔ وڈی اپڈیٹ توں پہلاں اک [اینکرپٹڈ بیک اپ](local-vault.md#criar-uma-copia) بݨا لوو۔ ہر ورجن دے نوٹ [ورجن](releases.md) وچ نیں۔

## فائلاں کتھے رہندیاں نیں {#onde-ficam-os-arquivos}

Linux اُتے کیٹالاگ `~/.local/share/vaultcenter` وچ رہندا اے، جاں `$XDG_DATA_HOME/vaultcenter` وچ جدوں ایہ ویری ایبل ہووے۔ دو انسٹالیشناں وکھرو وکھری رکھݨ لئی، ایپ جاں CLI کھولݨ توں پہلاں `VAULTCENTER_HOME` نوں پورے رستے نال سیٹ کرو۔ [مقامی تجوری دی گائیڈ](local-vault.md#recuperar-em-outro-computador) وچ اک مثال اے۔

## کوڈ توں بݨاؤ {#compilar}

مستحکم Rust، سیریز 22 دا Node.js 22.12 جاں نواں تے [Tauri 2 دیاں شرطاں](https://v2.tauri.app/start/prerequisites/) انسٹال کرو۔ Linux اُتے D-Bus، WebKitGTK 4.1 تے GTK 3 دیاں ڈویلپمنٹ فائلاں وی انسٹال کرو۔

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Linux x86-64 پیکیج بݨاؤݨ لئی پروجیکٹ دی جڑ وچ چلاؤ۔ میپنگ والے ویری ایبل ایہ یقینی بݨاندے نیں کہ تہاڈے ہوم فولڈر دا رستہ بائنریاں وچ نہ لکھیا جاوے۔

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

ایگزیکیوٹیبل `target/release` وچ رہندے نیں۔ `$out` فولڈر چار پیکیج تے `SHA256SUMS` لیندا اے۔ ڈیسکٹاپ توں بغیر صرف CLI:

```sh
cargo install --locked --path cli
```

## ہٹاؤ {#desinstalar}

سسٹم وچ پیکیج دا ناں `vault-center` اے۔ `sudo dnf remove vault-center` جاں `sudo apt remove vault-center` نال ہٹاؤ۔ `~/.local/share/vaultcenter` وچ کیٹالاگ تے کنجی گچھے دی اندراج کمپیوٹر اُتے رہندے نیں۔ ایہ فولڈر مٹاؤݨ توں پہلاں ویکھ لوو کہ تہاڈے کول بحال ہو سکݨ والا بیک اپ اے: اوہدے توں بغیر ویلیوز واپس نہیں آؤندیاں۔
