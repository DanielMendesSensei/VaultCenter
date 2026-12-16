# التثبيت

VaultCenter موزّع لـ Linux x86-64. الحزم تتحمّل من [صفحة الإصدارات في GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases)، ومعاها دايمًا ملف `SHA256SUMS` باش تتأكد من التحميلات.

!!! tip "تحب الذكاء الاصطناعي يثبّت عوضك؟"
    إذا تستعمل وكيل يشغّل الأوامر، كيما Claude Code ولا Codex، انسخ [طلب التثبيت](ai-setup.md) والصقو في المحادثة. يدير خطوات هاذ الصفحة ويحبس في المواضع اللي غير نتا تقدر تدير فيها.

## المتطلبات {#requisitos}

| العنصر | لواش |
| --- | --- |
| Linux x86-64 بـ glibc 2.39 ولا أحدث | الإصدارات المنشورة تتطلب هاذ النسخة. Fedora 40+ وUbuntu 24.04+ وDebian 13+ يستجيبو. |
| جلسة رسومية فيها Secret Service مفتوح القفل، كيما GNOME Keyring | يحفظ مفتاح تشفير الخزنة المحلية. بلا حلقة مفاتيح، التطبيق يرفض يحفظ القيم. |
| Zenity | نوافذ التأكيد تاع النظام ومحدّد المشروع تاع MCP. حزم RPM وDEB تثبّتو كاعتماد. |
| AWS CLI v2 (اختياري) | غير باش تربط حسابات AWS وتعرض البروفايلات وتفتح تسجيل الدخول. |
| Python 3 وsystemd المستخدم (اختياري) | غير لـ[النسخ الاحتياطي التلقائي في S3](s3-backup.md) ولـ[مشغّل البرامج المحلية](local-apps.md). |

## خيّر الحزمة {#escolher-o-pacote}

| الملف | المحتوى |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | سطح المكتب لـ Fedora ومشتقاتها. فيه كذلك CLI والبرامج الاختيارية في `/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | نفس المحتوى لـ Debian وUbuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | حزمة كاملة بلا مثبّت: `vaultcenter-desktop` و`vaultcenter` و`vaultcenter-app` و`vaultcenter-backup` و`vaultcenter-rotate` و`vaultcenter-session` وسكريبتات S3 ووحدات systemd. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | MCP App كإضافة محلية لـ Codex وChatGPT Desktop. في Claude، نفس البطاقة تجي من الخادم `vaultcenter mcp`، بلا حزمة زايدة. شوف [الوكلاء وMCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | مجاميع التحقق تاع كل الملفات اللي فوق. |

## تأكّد من التحميلات {#conferir-os-downloads}

حمّل `SHA256SUMS` في نفس المجلّد تاع الحزم وشغّل:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

كل ملف نزّلتو لازم يظهر بـ `OK`. المجموع يأكّد بلي النسخة سليمة، لكن ما يقولش شكون أنتجها. الحزم تتبني محليًا من المطوّر وما عندهاش توقيع رقمي. القسم [التوزيع](security.md#distribuicao) يشرح كيفاش تتأكد من شهادة التصديق كي تكون موجودة.

## التثبيت {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.1-1.x86_64.rpm
    ```

=== "Debian وUbuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.1_amd64.deb
    ```

=== "الحزمة الكاملة (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.1-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.1-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    تأكّد بلي `~/.local/bin` راه في `PATH`. سطح المكتب يتفتح بـ `vaultcenter-desktop`.

بدّل `0.7.1` بالإصدار اللي حمّلتو. من بعد التثبيت، افتح VaultCenter من قائمة التطبيقات وكمّل بـ[الخطوات الأولى](quickstart.md).

!!! note "CLI في حزم RPM وDEB"
    حزم النظام تحط CLI في `/usr/lib/vaultcenter/bin`، برا `PATH`. باش تستعمل `vaultcenter` في الطرفية، دير رابط في مجلّدك الشخصي:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## التحديث {#atualizar}

ثبّت الحزمة الجديدة فوق القديمة. الكتالوج وكلمة السر والمشاريع والروابط تبقى في بلاصتها. قبل تحديث كبير، دير [نسخة احتياطية مشفّرة](local-vault.md#criar-uma-copia). ملاحظات كل إصدار في [الإصدارات](releases.md).

## وين تبقى الملفات {#onde-ficam-os-arquivos}

في Linux، الكتالوج يبقى في `~/.local/share/vaultcenter`، ولا في `$XDG_DATA_HOME/vaultcenter` كي يكون هاذ المتغيّر محدّد. باش تخلّي تثبيتين منفصلين، حدّد `VAULTCENTER_HOME` بمسار مطلق قبل ما تفتح التطبيق ولا CLI. [دليل الخزنة المحلية](local-vault.md#recuperar-em-outro-computador) يعطيك مثال.

## البناء من الكود المصدري {#compilar}

ثبّت Rust المستقر وNode.js 22.12 ولا أحدث من سلسلة 22 و[متطلبات Tauri 2](https://v2.tauri.app/start/prerequisites/). في Linux، ثبّت كذلك ملفات التطوير تاع D-Bus وWebKitGTK 4.1 وGTK 3.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

باش تنتج حزم Linux x86-64، شغّل في جذر المشروع. متغيّرات الخريطة تمنع مسار مجلّدك الشخصي باش ما يبقاش مكتوب في الملفات التنفيذية.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

الملفات التنفيذية تبقى في `target/release`. المجلّد `$out` يستقبل الحزم الأربعة و`SHA256SUMS`. وCLI وحدها، بلا سطح المكتب:

```sh
cargo install --locked --path cli
```

## الإزالة {#desinstalar}

إسم الحزمة في النظام هو `vault-center`. أزلها بـ `sudo dnf remove vault-center` ولا `sudo apt remove vault-center`. الكتالوج في `~/.local/share/vaultcenter` وإدخال حلقة المفاتيح يبقاو في الحاسوب. قبل ما تمسح هاذ المجلّد، تأكّد بلي عندك نسخة احتياطية تقدر تسترجعها: بلاها، القيم ما ترجعش.
