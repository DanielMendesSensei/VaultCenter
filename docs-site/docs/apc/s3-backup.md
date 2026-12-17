---
title: النسخ الاحتياطي على S3
---

# نسخ احتياطية محمولة على S3 من Linux

الخدمة بتتابع الخزنة المحلية طول ما المستخدم مسجّل دخول. بعد كتابة بـSQLite، بتستنى ثانيتين، وبتقارن الحالة مع آخر إرسال متأكَّد منه، وبتنشئ نسخة إذا في تغييرات. الفحص كمان بيشتغل بعد تسجيل الدخول وتقريباً كل خمس دقايق. التغييرات السريعة ممكن تطلّع نسخة وحدة فيها عدّة إصدارات من المفاتيح.

الملف بيضل بصيغة `VCBACK01`. استخدم نفس عبارة الاسترداد تبع النسخة اللي اخترتها لما فعّلت السلسلة. للاسترداد، نزّل الإصدار المطلوب وافتح **استرجع نسخة احتياطية** بخزنة فاضية. النسخة بتحتوي مراجع وقيم وسجل إصدارات. بيانات المشاريع وصلاحيات التنفيذ بتضل منفصلة. الخدمة ما بتنسخ قاعدة SQLite ولا بيانات المصادقة ولا مدخلات سلسلة المفاتيح لـAWS.

## أول تثبيت {#primeira-instalacao}

هالإعداد اختياري. المثبّت ما بينشئ حسابات ولا buckets ولا مستخدمي IAM. هو بيستخدم الخزنة المحلية الافتراضية بجلسة Linux رسومية مع systemd للمستخدم وSecret Service مفتوح القفل. إذا الجهاز فيه الخدمة أصلاً، تأكد من حالتها بقسم [التشغيل](#operacao-no-computador-configurado). ما تعيد التثبيت فوق إعداد موجود.

1. بـVaultCenter، اعمل نسخة محمولة حديثة وتأكد من الاسترداد بخزنة فاضية. احتفظ بالعبارة لحالها. لحد ما تخلّص الإعداد، ما تعدّل المفاتيح.
2. بحساب AWS الوجهة، جهّز S3 bucket خاص للاستخدام العام، مع ACLs معطّلة، وكل حواجز الوصول العام، وSSE-S3، و[الإصدارات مفعّلة](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html). استنى 15 دقيقة بعد ما تفعّل الإصدارات أول مرة. استخدم اسم بدون نقاط. الكائن `portable/VaultCenter.vcbackup` لازم يكون فاضي. استخدم bucket مختلف لكل خزنة.
3. أنشئ مستخدم IAM مخصّص للإرسال، بدون مسار مخصّص ولا تسجيل دخول كونسول ولا مجموعات ولا صلاحيات تانية. بدّل `meu-bucket-de-backup` تحت باسم اللي اخترته وعيّن السياسة للمستخدم. أنشئ مفتاح وصول مخصّص وكون جاهز تكتبه بالطرفية. ما تستخدم بيانات اعتماد إدارية.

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

4. تأكد إنو عندك Python 3.11 أو أحدث، و`/usr/bin/secret-tool` و`/usr/bin/systemctl` وAWS CLI v2 بـ`~/.local/bin/aws`. وإذا بتستخدم AWS CLI v2 بمسار تاني، اعمل رابط للملف التنفيذي بالمكان المتوقع. استخدم نفس حساب Linux اللي بيملك الخزنة، بدون `sudo`.
5. مع RPM أو DEB مثبّتين، ادخل على `/usr/lib/vaultcenter`. ومع الحزمة الكاملة `.tar.gz`، ادخل على المجلد المفكوك اللي فيه `bin/` و`scripts/`. شغّل الأمر التالي بـBash. الحقول الأربعة الأولى بتحدّد الوجهة. وولا واحد منها هو معرّف مفتاح الوصول.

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

تأكد من الوجهة، واكتب `ATIVAR` وأدخل كلمة المرور المحلية وعبارة النسخة بالحقول المخفية. بعدين اكتب ID ومفتاح الوصول السري تبع IAM بالحقلين المخفيين بالمثبّت. ما تحط هالقيم بسطر الأوامر أبداً. أول إرسال بيستخدم النسخة نفسها اللي تأكدت منها. والمراقب ما بيتفعّل إلا بعد ما S3 يأكد الكتابة.

إذا المثبّت قال إنو ممكن تكمّل، أعد الأمر بنفس المعاملات مع `--resume` بنفس التوزيعة. وإذا الكائن موجود بدون إيصال محلي، تأكد من الإصدار والملف بـAWS قبل أي محاولة جديدة. أول إرسال ما بيستبدل كائن موجود أبداً.

## التفويض والحدود {#autorizacao-e-limites}

- التفويض محلي ومستقل عن MCP. الأمر `vaultcenter-backup enable` بيطلب تأكيد بالطرفية وكلمة المرور المحلية وعبارة نسخة مجرَّبة من قبل. هو بيصادق عالملف وبيقارن محتواه مع الخزنة قبل ما يفوّض.
- السلسلة بتستخدم salt جديد لـArgon2id. VaultCenter بيحفظ بس الـ salt والمفتاح المشتق للسلسلة، مشفّرين بمفتاح النظام ومربوطين بهوية الخزنة ووجهة S3. كل ملف بيستخدم nonce عشوائي 192 بت وXChaCha20-Poly1305. كلمة المرور وعبارة الاسترداد بيضلوا برّا الإعداد.
- المفتاح المشتق بيسمح بفتح النسخ التلقائية لهديك السلسلة. احمِ الجلسة المحلية وسلسلة المفاتيح. العملية اللي بتولّد الملفات لازم توصل للقيم بالذاكرة. تكامل S3 بيستلم الملف المشفّر.
- التفويض بيدوم لحد ما تلغيه. نسخة يدوية جديدة أو تغيير كلمة المرور المحلية ما بيغيّر عبارة السلسلة التلقائية. لتبدّل العبارة، ألغِ الوصول وفوّض سلسلة جديدة مع نسخة حديثة من نفس الخزنة. الإصدارات القديمة بتضل بتتطلب العبارة اللي أنتجتها.
- المرسِل بيستخدم بيانات اعتماد مخصّصة بـSecret Service وواصف مجهول مختوم لـAWS CLI. ما بيستخدم الملف الإداري للجهاز. صلاحية IAM المطلوبة هي `s3:PutObject` عالكائن `portable/VaultCenter.vcbackup`، مع HTTPS وSSE-S3 AES256. ما تعطي المرسِل قراءة ولا عرض ولا حذف. الاسترداد بيحتاج تسجيل دخول منفصل بصلاحية قراءة.
- استخدم bucket خاص، مع ACLs معطّلة، والإصدارات مفعّلة، وحجب الوصول العام. النظام بيتحقق من الحساب والمستخدم عبر STS، ومن مالك الـ bucket المتوقع، ومن رد checksum SHA-256، ومن معرّف الإصدار. الملف والإيصال المحلي بيتحدّثوا بس بعد تأكيد S3. رد ضايع ممكن يسبب إصدار جديد عند إعادة الإرسال.
- الإصدارات بتحافظ عالأجيال السابقة. بس شخص بصلاحية إدارية بيقدر لسّا يشيلها. الخدمة ما بتستخدم Object Lock وما بتحدّد انتهاء ولا حذف تلقائي.

## التشغيل عالجهاز المضبوط {#operacao-no-computador-configurado}

الأمر المساعد `vaultcenter-backup` بينبني بشكل منفصل على Linux. تثبيت الخدمة اختياري ومحلي. التطبيق الافتراضي ما بيفعّل حساب AWS ولا بينشئ موارد سحابية.

| المكوّن | المكان |
| --- | --- |
| أمر التفويض | `~/.local/bin/vaultcenter-backup` |
| المولّد والمرسِل | `~/.local/libexec/vaultcenter-backup` و`~/.local/libexec/vaultcenter-s3.py` |
| الإعداد الخاص | `~/.config/vaultcenter-s3/config.json` |
| آخر نسخة متأكَّد منها | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| إيصال S3 | `~/.local/state/vaultcenter-s3/latest.json` |
| وحدات المستخدم | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

الإيصال بيسجّل التاريخ UTC والأعداد ومعرّف إصدار S3 والوجهة وبصمة الملف المشفّر. العلامة `~/.local/state/vaultcenter-s3/pending` بتدل على فشل آخر محاولة. والجلسة مفتوحة، الخدمة بتعرض إشعار فشل مرة بالساعة كحد أقصى. نسخة بدون تغييرات ما بتعمل حركة مرور لـAWS.

لتفحص المراقب والمحاولات الأخيرة، استخدم

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

لتوقف الإرسال مؤقتاً، استخدم

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

لتكمّل والتفويض لسّا ساري، استخدم

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

لتلغي السلسلة، أوقف الإرسال وشغّل `vaultcenter-backup revoke` بالطرفية المحلية. الأمر بيشيل التفويض المشفّر. النسخ السابقة بتضل. وعند سحب الجهاز نهائياً، عطّل كمان بيانات الاعتماد المخصّصة بـIAM وشيل المدخل من Secret Service. إلغاء الوصول المحلي ما بيبطّل بيانات اعتماد الشبكة.

## اختبار معزول {#teste-isolado}

الاختبار بيستخدم مجلد مؤقت بالذاكرة وسلسلة مفاتيح تانية ومحاكاة لـAPI تبع S3 بدون اتصال شبكة. بيتطلب Linux وBubblewrap وSecret Service تبع GNOME وD-Bus وPython 3 وpexpect.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
