---
title: النسخ الاحتياطي في S3
---

# نسخ احتياطية محمولة في S3 من Linux

الخدمة تتابع الخزنة المحلية طول ما المستخدم مسجّل الدخول. من بعد كتابة في SQLite، تستنى ثانيتين، تقارن الحالة بآخر إرسال مؤكّد وتنشئ نسخة كي يكون تغيير. التحقق يخدم كذلك بعد تسجيل الدخول وتقريبًا كل خمس دقايق. التغييرات السريعة تقدر تنتج نسخة وحدة فيها بزاف إصدارات من المفاتيح.

الملف يبقى بصيغة `VCBACK01`. استعمل نفس عبارة الاسترداد تاع النسخة اللي خيّرتها كي فعّلت السلسلة. باش تسترجع، حمّل الإصدار اللي تحب وافتح **استرجع نسخة احتياطية** في خزنة فارغة. النسخة تحتوي على المراجع والقيم وسجل الإصدارات. بيانات المشاريع وأذونات التشغيل تبقى منفصلة. الخدمة ما تنسخش قاعدة SQLite ولا بيانات المصادقة ولا إدخالات حلقة المفاتيح لـ AWS.

## أول تثبيت {#primeira-instalacao}

هاذ الإعداد اختياري. المثبّت ما ينشئش حسابات ولا buckets ولا مستخدمي IAM. يستعمل الخزنة المحلية الافتراضية في جلسة رسومية تاع Linux فيها systemd للمستخدم وSecret Service مفتوح القفل. إذا الحاسوب عندو الخدمة من قبل، راجع حالتها في قسم [التشغيل](#operacao-no-computador-configurado). ما تعاودش التثبيت فوق إعداد موجود.

1. في VaultCenter، دير نسخة محمولة حديثة وتأكّد من الاسترجاع في خزنة فارغة. احفظ العبارة بشكل منفصل. حتى تكمّل الإعداد، تجنّب تعديل المفاتيح.
2. في حساب AWS الوجهة، جهّز bucket S3 خاص للاستعمال العام، بـ ACLs معطّلة وكل حجوبات الوصول العام وSSE-S3 و[الإصدارات مفعّلة](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html). استنى 15 دقيقة بعد ما تفعّل الإصدارات لأول مرّة. استعمل إسم بلا نقاط. الكائن `portable/VaultCenter.vcbackup` لازم يكون حر. استعمل bucket مختلف لكل خزنة.
3. أنشئ مستخدم IAM مخصّص للإرسال، بلا مسار مخصّص ولا دخول كونسول ولا مجموعات ولا أذونات أخرى. بدّل `meu-bucket-de-backup` اللي تحت بالإسم اللي خيّرتو وعطي السياسة للمستخدم. أنشئ مفتاح وصول مخصّص وكون جاهز تكتبو في الطرفية. ما تستعملش بيانات اعتماد إدارية.

```json
{
  "Version": "2012-10-17",
  "Statement": [{
    "Effect": "Allow",
    "Action": "s3:PutObject",
    "Resource": "arn:aws:s3:::meu-bucket-de-backup/portable/VaultCenter.vcbackup",
    "Condition": {
      "Bool": { "aws:SecureTransport": "true" },
      "StringEquals": { "s3:x-amz-server-side-encryption": "AES256" }
    }
  }]
}
```

4. تأكّد بلي عندك Python 3.11 ولا أحدث و`/usr/bin/secret-tool` و`/usr/bin/systemctl` وAWS CLI v2 في `~/.local/bin/aws`. إذا تستعمل AWS CLI v2 في مسار آخر، دير رابط لهاذ الملف التنفيذي في المكان المنتظر. استعمل نفس حساب Linux اللي يملك الخزنة، بلا `sudo`.
5. مع RPM ولا DEB مثبّت، ادخل لـ `/usr/lib/vaultcenter`. مع الحزمة الكاملة `.tar.gz`، ادخل للمجلّد المستخرج اللي فيه `bin/` و`scripts/`. شغّل الأمر اللي تحت في Bash. الحقول الأربعة الأولى تحدّد الوجهة. ما فيهم حتى واحد هو معرّف مفتاح الوصول.

```bash
read -r -p 'Nome do bucket S3: ' bucket
read -r -p 'Número da conta AWS (12 dígitos): ' account
read -r -p 'Região do bucket: ' region
read -r -p 'Nome do usuário IAM exclusivo: ' uploader
read -r -p 'Caminho absoluto do backup portátil: ' backup
python3 -I -B scripts/install-portable-s3.py \
  --bucket "$bucket" --account "$account" --region "$region" \
  --user "$uploader" --backup "$backup"
```

راجع الوجهة، اكتب `ATIVAR` ودخّل كلمة السر المحلية وعبارة النسخة في الحقول المخفية. من بعد، اكتب معرّف مفتاح الوصول والمفتاح السري تاع IAM في الحقلين المخفيين تاع المثبّت. ما تحطّش أبدًا هاذ القيم في سطر الأوامر. أول إرسال يستعمل النسخة المراجعة نفسها. المراقب ما يتفعّلش حتى S3 يأكّد الكتابة.

إذا المثبّت قال بلي تقدر تكمّل، عاود الأمر بنفس المُعامِلات و`--resume` في نفس التوزيعة. إذا الكائن موجود بلا إيصال محلي، راجع الإصدار والملف في AWS قبل أي محاولة جديدة. أول إرسال ما يعوّضش أبدًا كائن موجود.

## الإذن والحدود {#autorizacao-e-limites}

- الإذن محلي ومستقل على MCP. الأمر `vaultcenter-backup enable` يطلب تأكيد في الطرفية وكلمة السر المحلية وعبارة نسخة جرّبتها من قبل. يصادق على الملف ويقارن محتواه بالخزنة قبل ما يصرّح.
- السلسلة تستعمل salt Argon2id جديد. VaultCenter يحفظ غير الـ salt والمفتاح المشتق تاع السلسلة، مشفّرين بمفتاح النظام ومربوطين بهوية الخزنة ووجهة S3. كل ملف يستعمل nonce عشوائي 192 بت وXChaCha20-Poly1305. كلمة السر وعبارة الاسترداد يبقاو برا الإعداد.
- المفتاح المشتق يسمح بفتح النسخ التلقائية تاع هاديك السلسلة. احمي الجلسة المحلية وحلقة المفاتيح. العملية اللي تنتج الملفات لازم توصل للقيم في الذاكرة. تكامل S3 يستقبل الملف المشفّر.
- الإذن يدوم حتى الإلغاء. دير نسخة يدوية جديدة ولا بدّل كلمة السر المحلية ما يبدّلش عبارة السلسلة التلقائية. باش تعوّض العبارة، ألغي الوصول وصرّح بسلسلة جديدة بنسخة حديثة من نفس الخزنة. النسخ القديمة تبقى تتطلب العبارة اللي أنتجتها.
- المرسِل يستعمل بيانات اعتماد مخصّصة في Secret Service ووصف مجهول مختوم لـ AWS CLI. ما يستعملش بروفايل الإدارة تاع الحاسوب. إذن IAM الضروري هو `s3:PutObject` على الكائن `portable/VaultCenter.vcbackup`، بـ HTTPS وSSE-S3 AES256. ما تعطيش للمرسِل قراءة ولا عرض ولا مسح. الاسترجاع يتطلب تسجيل دخول منفصل بإذن قراءة.
- استعمل bucket خاص، بـ ACLs معطّلة وإصدارات مفعّلة وحجب الوصول العام. النظام يتحقق من الحساب والمستخدم عبر STS ومالك الـ bucket المنتظر ورد checksum SHA-256 ومعرّف الإصدار. الملف والإيصال المحليين يتحدّثو غير بعد تأكيد S3. رد ضايع يقدر يسبّب إصدار جديد عند إعادة الإرسال.
- الإصدارات تحفظ الأجيال السابقة. واحد عندو صلاحيات إدارية يقدر يمسحها. الخدمة ما تستعملش Object Lock وما تحدّدش انتهاء ولا مسح تلقائي.

## التشغيل في الحاسوب المظبوط {#operacao-no-computador-configurado}

الأمر المساعد `vaultcenter-backup` يتبنى بشكل منفصل في Linux. تثبيت الخدمة اختياري ومحلي. التطبيق الافتراضي ما يفعّلش حساب AWS وما ينشئش موارد سحابية.

| المكوّن | المكان |
| --- | --- |
| أمر الإذن | `~/.local/bin/vaultcenter-backup` |
| المولّد والمرسِل | `~/.local/libexec/vaultcenter-backup` و`~/.local/libexec/vaultcenter-s3.py` |
| الإعداد الخاص | `~/.config/vaultcenter-s3/config.json` |
| آخر نسخة مؤكّدة | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| إيصال S3 | `~/.local/state/vaultcenter-s3/latest.json` |
| وحدات المستخدم | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

الإيصال يسجّل تاريخ UTC والأعداد ومعرّف إصدار S3 والوجهة وdigest الملف المشفّر. العلامة `~/.local/state/vaultcenter-s3/pending` تدل على فشل في آخر محاولة. والجلسة مفتوحة، الخدمة تعرض إشعار فشل مرّة وحدة في الساعة على الأكثر. نسخة بلا تغييرات ما تخلق حتى حركة مع AWS.

باش تراجع المراقب والمحاولات الأخيرة، استعمل

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

باش توقف الإرسال مؤقتًا، استعمل

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

باش تكمّل والإذن باقي ساري، استعمل

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

باش تلغي السلسلة، أوقف الإرسال وشغّل `vaultcenter-backup revoke` في الطرفية المحلية. الأمر يمسح الإذن المشفّر. النسخ اللي قبل تبقى. عند سحب الحاسوب نهائيًا، عطّل كذلك بيانات الاعتماد المخصّصة في IAM وامسح الإدخال من Secret Service. إلغاء الوصول المحلي ما يبطّلش بيانات اعتماد الشبكة.

## اختبار معزول {#teste-isolado}

الاختبار يستعمل مجلّد مؤقت في الذاكرة وحلقة مفاتيح أخرى ومحاكاة لـ API تاع S3 بلا اتصال شبكة. يتطلب Linux وBubblewrap وSecret Service تاع GNOME وD-Bus وPython 3 وpexpect.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
