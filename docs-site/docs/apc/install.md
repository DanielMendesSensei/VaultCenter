# التثبيت

VaultCenter بيتوزّع لـLinux x86-64. الحزم بتنزل من [صفحة الإصدارات على GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases)، ودايماً معها ملف `SHA256SUMS` لتتحقق من التنزيلات.

!!! tip "بتفضّل الذكاء الاصطناعي يثبّت عنك؟"
    إذا بتستخدم وكيل بيشغّل أوامر، مثل Claude Code أو Codex، انسخ [طلب التثبيت](ai-setup.md) والصقه بالمحادثة. هو بيعمل خطوات هالصفحة وبيوقف عند اللي إنت لحالك بتقدر تعمله.

## المتطلبات {#requisitos}

| البند | لأي غرض |
| --- | --- |
| Linux x86-64 مع glibc 2.39 أو أحدث | الإصدارات المنشورة بتتطلب هالنسخة. Fedora 40+ وUbuntu 24.04+ وDebian 13+ بتحقّقها. |
| جلسة رسومية مع Secret Service مفتوح القفل، مثل GNOME Keyring | بتحفظ مفتاح تشفير الخزنة المحلية. بدون سلسلة مفاتيح، التطبيق بيرفض يحفظ القيم. |
| Zenity | نوافذ تأكيد النظام ومحدّد المشروع بـMCP. حزم RPM وDEB بتثبّته كاعتمادية. |
| AWS CLI v2 (اختياري) | بس لربط حسابات AWS وعرض الملفات الشخصية وفتح تسجيل الدخول. |
| Python 3 وsystemd للمستخدم (اختياري) | بس لـ[النسخ الاحتياطي التلقائي على S3](s3-backup.md) ولـ[مشغّل البرامج المحلية](local-apps.md). |

## اختيار الحزمة {#escolher-o-pacote}

| الملف | المحتوى |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | تطبيق سطح المكتب لـFedora ومشتقاتها. بيجيب معه كمان الـ CLI والبرامج الاختيارية بـ`/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | نفس المحتوى لـDebian وUbuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | حزمة كاملة بدون مثبّت: `vaultcenter-desktop` و`vaultcenter` و`vaultcenter-app` و`vaultcenter-backup` و`vaultcenter-rotate` و`vaultcenter-session` وسكربتات S3 ووحدات systemd. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | الـ MCP App كإضافة محلية لـCodex وChatGPT Desktop. بـClaude، نفس البطاقة بتجي من الخادم `vaultcenter mcp`، بدون حزمة زيادة. شوف [الوكلاء وMCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | مجاميع تحقق لكل الملفات اللي فوق. |

## التحقق من التنزيلات {#conferir-os-downloads}

نزّل `SHA256SUMS` بنفس مجلد الحزم وشغّل:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

كل ملف نزّلته لازم يظهر مع `OK`. المجموع بيأكد إنو النسخة سليمة، بس ما بيقول مين أنتجها. الحزم بتنبني محلياً عند المطوّر وما عليها توقيع رقمي. قسم [التوزيع](security.md#distribuicao) بيشرح كيف تتحقق من شهادة إثبات لما تتوفر.

## التثبيت {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.2-1.x86_64.rpm
    ```

=== "Debian وUbuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.2_amd64.deb
    ```

=== "الحزمة الكاملة (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.2-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.2-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    تأكد إنو `~/.local/bin` موجود بالـ `PATH`. التطبيق بيفتح بـ`vaultcenter-desktop`.

بدّل `0.7.2` بالإصدار اللي نزّلته. بعد التثبيت، افتح VaultCenter من قائمة التطبيقات وكمّل مع [الخطوات الأولى](quickstart.md).

!!! note "الـ CLI بحزم RPM وDEB"
    حزم النظام بتحط الـ CLI بـ`/usr/lib/vaultcenter/bin`، برّا الـ `PATH`. لتستخدم `vaultcenter` عالطرفية، اعمل رابط بمجلدك الشخصي:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## التحديث {#atualizar}

ثبّت الحزمة الجديدة فوق القديمة. الكتالوج وكلمة المرور والمشاريع والروابط بتضل مكانها. قبل تحديث كبير، اعمل [نسخة احتياطية مشفّرة](local-vault.md#criar-uma-copia). ملاحظات كل إصدار بـ[الإصدارات](releases.md).

## وين بتنحط الملفات {#onde-ficam-os-arquivos}

على Linux، الكتالوج بيكون بـ`~/.local/share/vaultcenter`، أو بـ`$XDG_DATA_HOME/vaultcenter` إذا كان هالمتغيّر معرّف. لتفصل تثبيتين عن بعض، عرّف `VAULTCENTER_HOME` بمسار مطلق قبل ما تفتح التطبيق أو الـ CLI. [دليل الخزنة المحلية](local-vault.md#recuperar-em-outro-computador) فيه مثال.

## البناء من الشيفرة {#compilar}

ثبّت Rust المستقر، وNode.js 22.12 أو أحدث من سلسلة 22، و[متطلبات Tauri 2](https://v2.tauri.app/start/prerequisites/). على Linux، ثبّت كمان ملفات التطوير الخاصة بـD-Bus وWebKitGTK 4.1 وGTK 3.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

لتبني حزم Linux x86-64، شغّل هالأوامر من جذر المشروع. متغيّرات إعادة التعيين بتمنع إنو مسار مجلدك الشخصي ينحفظ جوّا الملفات التنفيذية.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

الملفات التنفيذية بتطلع بـ`target/release`. والمجلد `$out` بيستلم الحزم الأربعة و`SHA256SUMS`. وإذا بدّك الـ CLI بس، بدون التطبيق:

```sh
cargo install --locked --path cli
```

## الإزالة {#desinstalar}

اسم الحزمة بالنظام هو `vault-center`. أزلها بـ`sudo dnf remove vault-center` أو `sudo apt remove vault-center`. الكتالوج بـ`~/.local/share/vaultcenter` والمدخل بسلسلة المفاتيح بيضلوا عالكمبيوتر. قبل ما تمسح هالمجلد، تأكد إنو عندك نسخة احتياطية بتنفع للاسترداد: بدونها القيم ما بترجع.
