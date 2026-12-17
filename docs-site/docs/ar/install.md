# التثبيت

يُوزَّع VaultCenter لنظام Linux x86-64. وتُنزَّل الحزم من [صفحة الإصدارات على GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases)، ومعها دائمًا ملف `SHA256SUMS` للتحقق من التنزيلات.

!!! tip "تفضّل أن يثبّت الذكاء الاصطناعي عنك؟"
    إذا كنت تستخدم وكيلًا ينفّذ الأوامر، مثل Claude Code أو Codex، فانسخ [طلب التثبيت](ai-setup.md) والصقه في المحادثة. سينفّذ خطوات هذه الصفحة ويتوقف عند ما لا يستطيع فعله إلا أنت.

## المتطلبات {#requisitos}

| العنصر | الغرض |
| --- | --- |
| Linux x86-64 مع glibc 2.39 أو أحدث | تتطلب الإصدارات المنشورة هذا الإصدار. ويلبّيه Fedora 40+ وUbuntu 24.04+ وDebian 13+. |
| جلسة رسومية مع Secret Service مفتوح القفل، مثل GNOME Keyring | يحفظ مفتاح تشفير الخزنة المحلية. وبلا حلقة مفاتيح يرفض التطبيق حفظ القيم. |
| Zenity | نوافذ تأكيد النظام ومحدّد مشروع MCP. وتثبّته حزمتا RPM وDEB تلقائيًا بوصفه تبعية. |
| AWS CLI v2 (اختياري) | فقط لوصل حسابات AWS وسرد ملفات التعريف وفتح تسجيل الدخول. |
| Python 3 وsystemd للمستخدم (اختياري) | فقط لـ[النسخ الاحتياطي التلقائي إلى S3](s3-backup.md) ولـ[مشغّل البرامج المحلية](local-apps.md). |

## اختيار الحزمة {#escolher-o-pacote}

| الملف | المحتوى |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | سطح المكتب لـ Fedora ومشتقاته. ويضم أيضًا واجهة سطر الأوامر والبرامج الاختيارية في `/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | المحتوى نفسه لـ Debian وUbuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | الحزمة الكاملة من دون مثبّت: `vaultcenter-desktop` و`vaultcenter` و`vaultcenter-app` و`vaultcenter-backup` و`vaultcenter-rotate` و`vaultcenter-session` وسكربتات S3 ووحدات systemd. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | MCP App بوصفه إضافة محلية لـ Codex وChatGPT Desktop. وفي Claude تأتي البطاقة نفسها من الخادم `vaultcenter mcp` من دون حزمة إضافية. راجع [الوكلاء وMCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | مجاميع التحقق لجميع الملفات أعلاه. |

## التحقق من التنزيلات {#conferir-os-downloads}

نزّل `SHA256SUMS` في المجلد نفسه الذي فيه الحزم ونفّذ:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

يجب أن يظهر كل ملف منزَّل مع `OK`. المجموع يؤكد أن النسخة سليمة، لكنه لا يخبرك من أنتجها. الحزم يبنيها المؤلف محليًا وليس لها توقيع رقمي. ويشرح قسم [التوزيع](security.md#distribuicao) كيف تتحقق من شهادة إثبات عند توفرها.

## التثبيت {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.3-1.x86_64.rpm
    ```

=== "Debian وUbuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.3_amd64.deb
    ```

=== "الحزمة الكاملة (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.3-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.3-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    تأكد من أن `~/.local/bin` ضمن `PATH`. ويُفتح سطح المكتب بالأمر `vaultcenter-desktop`.

استبدل `0.7.3` بالإصدار الذي نزّلته. وبعد التثبيت افتح VaultCenter من قائمة التطبيقات واتبع [الخطوات الأولى](quickstart.md).

!!! note "واجهة سطر الأوامر في حزمتي RPM وDEB"
    تضع حزم النظام واجهة سطر الأوامر في `/usr/lib/vaultcenter/bin`، خارج `PATH`. لاستخدام `vaultcenter` في الطرفية، أنشئ رابطًا في مجلدك الشخصي:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## التحديث {#atualizar}

ثبّت الحزمة الجديدة فوق السابقة. يبقى الفهرس وكلمة المرور والمشاريع والروابط حيث كانت. وقبل تحديث كبير، أنشئ [نسخة احتياطية مشفّرة](local-vault.md#criar-uma-copia). وملاحظات كل إصدار في [الإصدارات](releases.md).

## أين تُحفظ الملفات {#onde-ficam-os-arquivos}

في Linux يقع الفهرس في `~/.local/share/vaultcenter`، أو في `$XDG_DATA_HOME/vaultcenter` عندما يكون هذا المتغير معرَّفًا. وللإبقاء على تثبيتين منفصلين، عرّف `VAULTCENTER_HOME` بمسار مطلق قبل فتح التطبيق أو واجهة سطر الأوامر. ويعرض [دليل الخزنة المحلية](local-vault.md#recuperar-em-outro-computador) مثالًا على ذلك.

## البناء من الشيفرة المصدرية {#compilar}

ثبّت Rust المستقر وNode.js 22.12 أو أحدث من السلسلة 22 و[متطلبات Tauri 2](https://v2.tauri.app/start/prerequisites/). وفي Linux ثبّت أيضًا ملفات التطوير الخاصة بـ D-Bus وWebKitGTK 4.1 وGTK 3.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

لإنشاء حزم Linux x86-64، نفّذ الأوامر التالية في جذر المشروع. وتمنع متغيرات إعادة تعيين المسارات أن يُكتب مسار مجلدك الشخصي داخل الملفات التنفيذية.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

تقع الملفات التنفيذية في `target/release`. ويتلقى المجلد `$out` الحزم الأربع و`SHA256SUMS`. ولبناء واجهة سطر الأوامر فقط، من دون سطح المكتب:

```sh
cargo install --locked --path cli
```

## إلغاء التثبيت {#desinstalar}

اسم الحزمة في النظام هو `vault-center`. أزِلها بالأمر `sudo dnf remove vault-center` أو `sudo apt remove vault-center`. ويبقى الفهرس في `~/.local/share/vaultcenter` والمدخل في حلقة المفاتيح على الحاسوب. وقبل حذف هذا المجلد، تأكد من وجود نسخة احتياطية قابلة للاستعادة: فبدونها لا تعود القيم.
