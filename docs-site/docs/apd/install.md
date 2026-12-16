# التثبيت

VaultCenter بتوزّع لـ Linux x86-64. الحزم بتنزل من [صفحة الإصدارات في GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases)، ودائمًا معاها ملف `SHA256SUMS` عشان تتأكد من التنزيلات.

!!! tip "عايز الذكاء الاصطناعي يثبّت ليك؟"
    لو بتستخدم وكيل بشغّل أوامر، زي Claude Code أو Codex، انسخ [طلب التثبيت](ai-setup.md) والصقو في المحادثة. الوكيل بعمل الخطوات الفي الصفحة دي وبقف عند الحاجة البتقدر تعملها إنت بس.

## المتطلبات {#requisitos}

| البند | عشان شنو |
| --- | --- |
| Linux x86-64 مع glibc 2.39 أو أحدث | النسخ المنشورة بتشترط الإصدار دا. Fedora 40+ وUbuntu 24.04+ وDebian 13+ بيستوفوه. |
| جلسة رسومية مع Secret Service مفتوح القفل، زي GNOME Keyring | بحفظ مفتاح تشفير الخزنة المحلية. من غير حلقة مفاتيح، التطبيق بيرفض يحفظ القيم. |
| Zenity | نوافذ تأكيد النظام ومحدّد المشروع في MCP. حزم RPM وDEB بتثبّتو معاها تلقائي كاعتمادية. |
| AWS CLI v2 (اختياري) | عشان تربط حسابات AWS وتعرض البروفايلات وتفتح تسجيل الدخول بس. |
| Python 3 وsystemd للمستخدم (اختياري) | عشان [النسخ الاحتياطي التلقائي في S3](s3-backup.md) و[مشغّل البرامج المحلية](local-apps.md) بس. |

## اختار الحزمة {#escolher-o-pacote}

| الملف | المحتوى |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | تطبيق سطح المكتب لـ Fedora ومشتقاتها. فيهو كمان واجهة الأوامر والبرامج الاختيارية في `/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | نفس المحتوى لـ Debian وUbuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | حزمة كاملة من غير مثبّت: `vaultcenter-desktop` و`vaultcenter` و`vaultcenter-app` و`vaultcenter-backup` و`vaultcenter-rotate` و`vaultcenter-session` وسكربتات S3 ووحدات systemd. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | MCP App كإضافة محلية لـ Codex وChatGPT Desktop. في Claude، نفس البطاقة بتجي من خادم `vaultcenter mcp`، من غير حزمة زيادة. شوف [الوكلاء وMCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | مجاميع التحقق لكل الملفات الفوق. |

## اتأكد من التنزيلات {#conferir-os-downloads}

نزّل `SHA256SUMS` في نفس مجلد الحزم وشغّل:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

كل ملف نزّلتو لازم يظهر بـ `OK`. المجموع بأكّد إنو النسخة سليمة، لكن ما بقول منو اللي عملها. الحزم بتتبنى محليًا عند المطوّر وما عندها توقيع رقمي. قسم [التوزيع](security.md#distribuicao) بشرح كيف تتأكد من الإثبات لما يكون موجود.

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

    اتأكد إنو `~/.local/bin` موجود في `PATH`. تطبيق سطح المكتب بيفتح بـ `vaultcenter-desktop`.

بدّل `0.7.1` بالإصدار الإنت نزّلتو. بعد التثبيت، افتح VaultCenter من قائمة التطبيقات وكمّل بـ[الخطوات الأولى](quickstart.md).

!!! note "واجهة الأوامر في حزم RPM وDEB"
    حزم النظام بتحط واجهة الأوامر في `/usr/lib/vaultcenter/bin`، برة `PATH`. عشان تستخدم `vaultcenter` في الطرفية، اعمل رابط في مجلدك الشخصي:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## التحديث {#atualizar}

ثبّت الحزمة الجديدة فوق القديمة. الفهرس وكلمة السر والمشاريع والروابط بتفضل زي ما هي. قبل تحديث كبير، اعمل [نسخة احتياطية مشفّرة](local-vault.md#criar-uma-copia). ملاحظات كل إصدار في [الإصدارات](releases.md).

## وين بتكون الملفات {#onde-ficam-os-arquivos}

في Linux، الفهرس بيكون في `~/.local/share/vaultcenter`، أو في `$XDG_DATA_HOME/vaultcenter` لو المتغيّر دا معرّف. عشان تفصل تثبيتين عن بعض، عرّف `VAULTCENTER_HOME` بمسار مطلق قبل ما تفتح التطبيق أو واجهة الأوامر. [دليل الخزنة المحلية](local-vault.md#recuperar-em-outro-computador) فيهو مثال.

## البناء من الكود {#compilar}

ثبّت Rust المستقر وNode.js 22.12 أو أحدث من سلسلة 22 و[متطلبات Tauri 2](https://v2.tauri.app/start/prerequisites/). في Linux، ثبّت كمان ملفات التطوير الخاصة بـ D-Bus وWebKitGTK 4.1 وGTK 3.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

عشان تبني حزم Linux x86-64، شغّل الأوامر دي في جذر المشروع. متغيّرات إعادة التعيين بتمنع إنو مسار مجلدك الشخصي يتحفظ جوة الملفات التنفيذية.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

الملفات التنفيذية بتكون في `target/release`. المجلد `$out` بستلم الحزم الأربعة وملف `SHA256SUMS`. واجهة الأوامر بس، من غير تطبيق سطح المكتب:

```sh
cargo install --locked --path cli
```

## الإزالة {#desinstalar}

اسم الحزمة في النظام `vault-center`. شيلها بـ `sudo dnf remove vault-center` أو `sudo apt remove vault-center`. الفهرس في `~/.local/share/vaultcenter` والمدخل في حلقة المفاتيح بيفضلوا في الكمبيوتر. قبل ما تمسح المجلد دا، اتأكد إنو عندك نسخة احتياطية تقدر تسترجع منها: من غيرها القيم ما بترجع.
