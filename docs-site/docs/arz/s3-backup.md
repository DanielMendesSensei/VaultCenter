---
title: النسخ الاحتياطي على S3
---

# نسخ احتياطية محمولة على S3 من Linux

الخدمة بتتابع الخزنة المحلية طول ما المستخدم متسجّل دخول. بعد الكتابة في SQLite، بتستنى ثانيتين، وبتقارن الحالة بآخر إرسال متأكّد، وبتعمل نسخة لما يكون فيه تغييرات. الفحص كمان بيشتغل بعد تسجيل الدخول وتقريبًا كل خمس دقايق. التغييرات السريعة ممكن تطلّع نسخة واحدة فيها نسخ مفاتيح كتير.

الملف بيفضل بصيغة `VCBACK01`. استخدم نفس عبارة الاسترجاع بتاعة النسخة اللي اخترتها لما فعّلت السلسلة. عشان تسترجع، نزّل النسخة اللي عايزها وافتح **استرجع نسخة احتياطية** في خزنة فاضية. النسخة فيها المراجع والقيم وسجل النسخ. بيانات المشاريع وصلاحيات التنفيذ بتفضل منفصلة. الخدمة مبتنسخش قاعدة SQLite ولا بيانات المصادقة ولا مدخلات سلسلة المفاتيح لـ AWS.

## أول تثبيت {#primeira-instalacao}

الإعداد ده اختياري. المثبّت مبيعملش حسابات ولا buckets ولا مستخدمين IAM. هو بيستخدم الخزنة المحلية الافتراضية في جلسة رسومية على Linux بـ systemd المستخدم وSecret Service مفتوح القفل. لو الجهاز عنده الخدمة بالفعل، اتأكد من حالتها في قسم [التشغيل](#operacao-no-computador-configurado). متعيدش التثبيت فوق إعداد موجود.

1. في VaultCenter، اعمل نسخة محمولة حديثة واتأكد من الاسترجاع في خزنة فاضية. احفظ العبارة لوحدها. لحد ما تخلّص الإعداد، متعدّلش المفاتيح.
2. في حساب AWS الوجهة، جهّز bucket على S3 خاص للاستخدام العام، بـ ACLs معطّلة، وكل حظر الوصول العام، وSSE-S3، و[تفعيل الإصدارات](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html). استنى 15 دقيقة بعد تفعيل الإصدارات أول مرة. استخدم اسم من غير نقط. الكائن `portable/VaultCenter.vcbackup` لازم يكون فاضي. استخدم bucket مختلف لكل خزنة.
3. اعمل مستخدم IAM مخصّص للإرسال، من غير مسار مخصّص ولا تسجيل دخول للكونسول ولا مجموعات ولا صلاحيات تانية. بدّل `meu-bucket-de-backup` اللي تحت بالاسم اللي اخترته واربط السياسة بالمستخدم. اعمل مفتاح وصول مخصّص وكن جاهز تكتبه في الترمنال. متستخدمش بيانات اعتماد إدارية.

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

4. اتأكد إن عندك Python 3.11 أو أحدث، و`/usr/bin/secret-tool` و`/usr/bin/systemctl` وAWS CLI v2 في `~/.local/bin/aws`. لو بتستخدم AWS CLI v2 في مسار تاني، اعمل لينك للملف التنفيذي ده في المكان المتوقع. استخدم نفس حساب Linux اللي بيملك الخزنة، من غير `sudo`.
5. لو RPM أو DEB متثبّت، ادخل `/usr/lib/vaultcenter`. ولو الحزمة الكاملة `.tar.gz`، ادخل المجلد المفكوك اللي فيه `bin/` و`scripts/`. شغّل الأمر اللي تحت في Bash. أول أربع حقول بتحدد الوجهة. ولا واحد فيهم هو معرّف مفتاح الوصول.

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

راجع الوجهة، واكتب `ATIVAR` وادخل الباسورد المحلي وعبارة النسخة في الخانات المخفية. بعد كده اكتب معرّف مفتاح الوصول IAM والمفتاح السري في الخانتين المخفيتين بتوع المثبّت. متحطش القيم دي في سطر الأوامر أبدًا. أول إرسال بيستخدم النسخة نفسها اللي اتفحصت. المراقب مبيتفعّلش غير بعد ما S3 يأكّد الكتابة.

لو المثبّت قال إن الاستئناف ممكن، كرّر الأمر بنفس المعاملات و`--resume` على نفس التوزيعة. ولو الكائن موجود من غير إيصال محلي، اتأكد من النسخة والملف في AWS قبل أي محاولة جديدة. أول إرسال مبيستبدلش كائن موجود أبدًا.

## التصريح والحدود {#autorizacao-e-limites}

- التصريح محلي ومستقل عن MCP. الأمر `vaultcenter-backup enable` بيطلب تأكيد في الترمنال والباسورد المحلي وعبارة نسخة اتجرّبت قبل كده. هو بيوثّق الملف وبيقارن محتواه بالخزنة قبل ما يصرّح.
- السلسلة بتستخدم salt جديد لـ Argon2id. VaultCenter بيحفظ الـ salt والمفتاح المشتق للسلسلة بس، مشفّرين بمفتاح النظام ومربوطين بهوية الخزنة ووجهة S3. كل ملف بيستخدم nonce عشوائي 192 بت وXChaCha20-Poly1305. الباسورد وعبارة الاسترجاع بيفضلوا بره الإعدادات.
- المفتاح المشتق بيسمح بفتح النسخ التلقائية لتلك السلسلة. احمي الجلسة المحلية وسلسلة المفاتيح. العملية اللي بتعمل الملفات لازم توصل للقيم في الذاكرة. تكامل S3 بيستلم الملف المشفّر.
- التصريح بيفضل لحد ما يتلغي. عمل نسخة احتياطية يدوية جديدة أو تغيير الباسورد المحلي مبيغيّرش عبارة السلسلة التلقائية. عشان تغيّر العبارة، الغي الوصول وصرّح بسلسلة جديدة بنسخة حديثة من نفس الخزنة. النسخ القديمة بتفضل بتطلب العبارة اللي أنشأتها.
- المرسل بيستخدم بيانات اعتماد مخصّصة في Secret Service وواصف مجهول مختوم لـ AWS CLI. مبيستخدمش البروفايل الإداري للجهاز. تصريح IAM المطلوب هو `s3:PutObject` على الكائن `portable/VaultCenter.vcbackup`، بـ HTTPS وSSE-S3 AES256. متدّيش المرسل قراءة أو عرض أو حذف. الاسترجاع بيتطلب تسجيل دخول منفصل بصلاحية قراءة.
- استخدم bucket خاص، بـ ACLs معطّلة وإصدارات مفعّلة وحظر وصول عام. النظام بيتحقق من الحساب والمستخدم عن طريق STS، ومالك الـ bucket المتوقع، ورد checksum SHA-256، ومعرّف النسخة. الملف والإيصال المحلي بيتحدّثوا بعد تأكيد S3 بس. رد ضايع ممكن يعمل نسخة جديدة عند إعادة الإرسال.
- الإصدارات بتحافظ على الأجيال اللي فاتت. شخص بصلاحية إدارية لسه يقدر يشيلها. الخدمة مبتستخدمش Object Lock ومبتحددش انتهاء ولا حذف أوتوماتيك.

## التشغيل على الجهاز المظبوط {#operacao-no-computador-configurado}

الأمر المساعد `vaultcenter-backup` بيتبني لوحده على Linux. تثبيت الخدمة اختياري ومحلي. التطبيق الافتراضي مبيفعّلش حساب AWS ومبيعملش موارد في السحابة.

| المكوّن | المكان |
| --- | --- |
| أمر التصريح | `~/.local/bin/vaultcenter-backup` |
| المولّد والمرسل | `~/.local/libexec/vaultcenter-backup` و`~/.local/libexec/vaultcenter-s3.py` |
| الإعداد الخاص | `~/.config/vaultcenter-s3/config.json` |
| آخر نسخة متأكّدة | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| إيصال S3 | `~/.local/state/vaultcenter-s3/latest.json` |
| وحدات المستخدم | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

الإيصال بيسجّل تاريخ UTC والأعداد ومعرّف نسخة S3 والوجهة وبصمة الملف المشفّر. العلامة `~/.local/state/vaultcenter-s3/pending` بتدل على فشل آخر محاولة. والجلسة مفتوحة، الخدمة بتعرض إشعار فشل مرة في الساعة على الأكتر. نسخة من غير تغييرات مبتعملش حركة لـ AWS.

عشان تتأكد من المراقب والمحاولات الأخيرة، استخدم

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

عشان توقّف الإرسال مؤقتًا، استخدم

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

عشان تكمّل والتصريح لسه صالح، استخدم

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

عشان تلغي السلسلة، وقّف الإرسال وشغّل `vaultcenter-backup revoke` في الترمنال المحلي. الأمر بيشيل التصريح المشفّر. النسخ اللي قبلها بتفضل. عند سحب الجهاز نهائيًا، عطّل كمان بيانات الاعتماد المخصّصة في IAM وشيل المدخل من Secret Service. إلغاء الوصول المحلي مبيبطّلش بيانات اعتماد الشبكة.

## اختبار معزول {#teste-isolado}

الاختبار بيستخدم مجلد مؤقت في الذاكرة وسلسلة مفاتيح تانية ومحاكاة لـ API بتاع S3 من غير اتصال شبكة. بيتطلب Linux وBubblewrap وSecret Service بتاع GNOME وD-Bus وPython 3 وpexpect.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
