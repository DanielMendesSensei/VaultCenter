# التثبيت

VaultCenter بيتوزّع لـ Linux x86-64. الحزم بتنزل من [صفحة النسخ على GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases)، ودايمًا معاها ملف `SHA256SUMS` عشان تتأكد من التنزيلات.

!!! tip "عايز الذكاء الاصطناعي يثبّته؟"
    لو بتستخدم وكيل بيشغّل أوامر، زي Claude Code أو Codex، انسخ [طلب التثبيت](ai-setup.md) والصقه في المحادثة. هو بيعمل خطوات الصفحة دي ويقف عند اللي إنت بس اللي تقدر تعمله.

## المتطلبات {#requisitos}

| البند | بيتطلب لإيه |
| --- | --- |
| Linux x86-64 بـ glibc 2.39 أو أحدث | البناءات المنشورة بتتطلب النسخة دي. Fedora 40+ وUbuntu 24.04+ وDebian 13+ مناسبين. |
| جلسة رسومية فيها Secret Service مفتوح القفل، زي GNOME Keyring | بيحفظ مفتاح تشفير الخزنة المحلية. من غير سلسلة مفاتيح، التطبيق بيرفض يحفظ القيم. |
| Zenity | نوافذ تأكيد النظام ومحدّد المشروع بتاع MCP. حزم RPM وDEB بتثبّته كاعتمادية. |
| AWS CLI v2 (اختياري) | لتوصيل حسابات AWS وعرض البروفايلات وفتح تسجيل الدخول بس. |
| Python 3 وsystemd المستخدم (اختياري) | لـ[النسخ الاحتياطي التلقائي على S3](s3-backup.md) و[مشغّل البرامج المحلية](local-apps.md) بس. |

## اختار الحزمة {#escolher-o-pacote}

| الملف | المحتوى |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | نسخة سطح المكتب لـ Fedora ومشتقاتها. فيها كمان أداة سطر الأوامر والبرامج الاختيارية في `/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | نفس المحتوى لـ Debian وUbuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | الحزمة الكاملة من غير مثبّت: `vaultcenter-desktop` و`vaultcenter` و`vaultcenter-app` و`vaultcenter-backup` و`vaultcenter-rotate` و`vaultcenter-session`، وسكريبتات S3 ووحدات systemd. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | الـ MCP App كإضافة محلية لـ Codex وChatGPT Desktop. في Claude، نفس الكارت بييجي من سيرفر `vaultcenter mcp`، من غير حزمة زيادة. شوف [الوكلاء وMCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | مجاميع تحقق لكل الملفات اللي فوق. |

## اتأكد من التنزيلات {#conferir-os-downloads}

نزّل `SHA256SUMS` في نفس مجلد الحزم وشغّل:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

كل ملف نزّلته لازم يظهر قدامه `OK`. المجموع بيأكّد إن النسخة سليمة، لكن مبيقولش مين اللي عملها. الحزم بتتبني محليًا عند المؤلف ومعندهاش توقيع رقمي. قسم [التوزيع](security.md#distribuicao) بيشرح إزاي تتأكد من شهادة إثبات لما تبقى موجودة.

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

    اتأكد إن `~/.local/bin` موجود في `PATH`. سطح المكتب بيتفتح بـ `vaultcenter-desktop`.

بدّل `0.7.2` بالنسخة اللي نزّلتها. بعد التثبيت، افتح VaultCenter من قايمة التطبيقات واتبع [الخطوات الأولى](quickstart.md).

!!! note "أداة سطر الأوامر في حزم RPM وDEB"
    حزم النظام بتحط الأداة في `/usr/lib/vaultcenter/bin`، بره `PATH`. عشان تستخدم `vaultcenter` في الترمنال، اعمل لينك في مجلدك الشخصي:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## التحديث {#atualizar}

ثبّت الحزمة الجديدة فوق القديمة. الكتالوج والباسورد والمشاريع والربط بيفضلوا مكانهم. قبل تحديث كبير، اعمل [نسخة احتياطية مشفّرة](local-vault.md#criar-uma-copia). ملاحظات كل نسخة في [النسخ](releases.md).

## الملفات متخزّنة فين {#onde-ficam-os-arquivos}

على Linux، الكتالوج في `~/.local/share/vaultcenter`، أو في `$XDG_DATA_HOME/vaultcenter` لو المتغيّر ده متعرّف. عشان تفصل تثبيتين عن بعض، عرّف `VAULTCENTER_HOME` بمسار مطلق قبل ما تفتح التطبيق أو أداة سطر الأوامر. [دليل الخزنة المحلية](local-vault.md#recuperar-em-outro-computador) فيه مثال.

## البناء من الكود {#compilar}

ثبّت Rust المستقر، وNode.js 22.12 أو أحدث من سلسلة 22، و[متطلبات Tauri 2](https://v2.tauri.app/start/prerequisites/). على Linux، ثبّت كمان ملفات التطوير بتاعة D-Bus وWebKitGTK 4.1 وGTK 3.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

عشان تطلّع حزم Linux x86-64، شغّل الأوامر دي في جذر المشروع. متغيّرات إعادة التعيين بتمنع مسار مجلدك الشخصي إنه يتسجّل جوه الملفات التنفيذية.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

الملفات التنفيذية بتتحط في `target/release`. والمجلد `$out` بيستلم الحزم الأربعة وملف `SHA256SUMS`. ولو عايز أداة سطر الأوامر بس، من غير سطح المكتب:

```sh
cargo install --locked --path cli
```

## إلغاء التثبيت {#desinstalar}

اسم الحزمة في النظام هو `vault-center`. شيلها بـ `sudo dnf remove vault-center` أو `sudo apt remove vault-center`. الكتالوج في `~/.local/share/vaultcenter` والمدخل في سلسلة المفاتيح بيفضلوا على الجهاز. قبل ما تمسح المجلد ده، اتأكد إن عندك نسخة احتياطية تتسترجع: من غيرها القيم مش هترجع.
