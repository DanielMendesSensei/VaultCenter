# التثبيت

VaultCenter كيتوزع لـ Linux x86-64. الحزم كتخرج من [صفحة الإصدارات فـ GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases)، ديما معاها ملف `SHA256SUMS` باش تتأكد من التحميلات.

!!! tip "بغيتي الذكاء الاصطناعي يثبّت ليك؟"
    إلا كنتي كتستعمل وكيل كيشغل الأوامر، بحال Claude Code ولا Codex، نسخ [طلب التثبيت](ai-setup.md) ولصقو فمحادثة. هو كيدير الخطوات د هاد الصفحة وكيوقف فين غير نتا اللي تقدر تدير.

## المتطلبات {#requisitos}

| العنصر | علاش |
| --- | --- |
| Linux x86-64 مع glibc 2.39 ولا أحدث | الإصدارات المنشورة كتطلب هاد النسخة. Fedora 40+ وUbuntu 24.04+ وDebian 13+ كيناسبو. |
| جلسة رسومية مع Secret Service مفتوح، بحال GNOME Keyring | كيحفظ مفتاح التشفير د الخزنة المحلية. بلا سلسلة مفاتيح، التطبيق كيرفض يحفظ القيم. |
| Zenity | نوافذ التأكيد د النظام ومحدد المشروع د MCP. حزم RPM وDEB كيثبتوه بحال تبعية. |
| AWS CLI v2 (اختياري) | غير باش تربط حسابات AWS، تعرض البروفايلات وتحل تسجيل الدخول. |
| Python 3 وsystemd د المستخدم (اختياري) | غير لـ [النسخ الاحتياطي التلقائي فـ S3](s3-backup.md) ولـ [مشغل البرامج المحلية](local-apps.md). |

## ختار الحزمة {#escolher-o-pacote}

| الملف | المحتوى |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | السطح المكتبي لـ Fedora ومشتقاتها. كيجيب معاه حتى الـ CLI والبرامج الاختيارية فـ `/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | نفس المحتوى لـ Debian وUbuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | الحزمة الكاملة بلا مثبّت: `vaultcenter-desktop` و`vaultcenter` و`vaultcenter-app` و`vaultcenter-backup` و`vaultcenter-rotate` و`vaultcenter-session` وسكريبتات S3 ووحدات systemd. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | MCP App بحال plugin محلي لـ Codex وChatGPT Desktop. فـ Claude، نفس البطاقة كتجي من السيرفر `vaultcenter mcp`، بلا حزمة زايدة. شوف [الوكلاء وMCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | مجاميع التحقق د كل الملفات اللي فوق. |

## تحقق من التحميلات {#conferir-os-downloads}

حمّل `SHA256SUMS` فنفس المجلد د الحزم وشغل:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

كل ملف محمّل خاصو يبان بـ `OK`. المجموع كيأكد أن النسخة سليمة، ولكن ما كيقولش شكون صايبها. الحزم كيتجمعو محليا من عند المؤلف وما عندهومش توقيع رقمي. القسم [التوزيع](security.md#distribuicao) كيشرح كيفاش تتحقق من شهادة إلا كانت.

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

    تأكد أن `~/.local/bin` كاين فـ `PATH`. السطح المكتبي كيتحل بـ `vaultcenter-desktop`.

بدل `0.7.2` بالإصدار اللي حملتي. من بعد التثبيت، حل VaultCenter من قائمة التطبيقات وتبع [الخطوات الأولى](quickstart.md).

!!! note "الـ CLI فحزم RPM وDEB"
    حزم النظام كتحط الـ CLI فـ `/usr/lib/vaultcenter/bin`، برا `PATH`. باش تستعمل `vaultcenter` فالطرفية، صايب رابط فالمجلد الشخصي ديالك:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## التحديث {#atualizar}

ثبّت الحزمة الجديدة فوق القديمة. الكتالوج وكلمة السر والمشاريع والروابط كيبقاو فبلاصتهم. قبل تحديث كبير، صايب [نسخة احتياطية مشفرة](local-vault.md#criar-uma-copia). ملاحظات كل إصدار كاينين فـ [الإصدارات](releases.md).

## فين كيبقاو الملفات {#onde-ficam-os-arquivos}

فـ Linux، الكتالوج كيبقى فـ `~/.local/share/vaultcenter`، ولا فـ `$XDG_DATA_HOME/vaultcenter` ملي هاد المتغير كيكون محدد. باش تفرق بين جوج تثبيتات، حدد `VAULTCENTER_HOME` بمسار مطلق قبل ما تحل التطبيق ولا الـ CLI. [دليل الخزنة المحلية](local-vault.md#recuperar-em-outro-computador) كيعطي مثال.

## البناء من الكود {#compilar}

ثبّت Rust المستقر وNode.js 22.12 ولا أحدث من سلسلة 22 و[متطلبات Tauri 2](https://v2.tauri.app/start/prerequisites/). فـ Linux، ثبّت حتى ملفات التطوير د D-Bus وWebKitGTK 4.1 وGTK 3.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

باش تصايب حزم Linux x86-64، شغل فجذر المشروع. متغيرات الخريطة كتمنع مسار المجلد الشخصي ديالك يبقى مكتوب فالملفات التنفيذية.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

الملفات التنفيذية كتبقى فـ `target/release`. المجلد `$out` كيتوصل بالحزم الأربعة وبـ `SHA256SUMS`. الـ CLI وحدها، بلا السطح المكتبي:

```sh
cargo install --locked --path cli
```

## إلغاء التثبيت {#desinstalar}

سمية الحزمة فالنظام هي `vault-center`. حيدها بـ `sudo dnf remove vault-center` ولا `sudo apt remove vault-center`. الكتالوج فـ `~/.local/share/vaultcenter` والمدخل فسلسلة المفاتيح كيبقاو فالكمبيوتر. قبل ما تمسح هاد المجلد، تأكد أن عندك نسخة احتياطية قابلة للاسترجاع: بلاها، القيم ما كترجعش.
