---
title: النسخ في S3
---

# نسخ احتياطية محمولة في S3 من Linux

الخدمة بتتابع الخزنة المحلية طول ما المستخدم داخل. بعد أي كتابة في SQLite، بتنتظر ثانيتين، وبتقارن الحالة مع آخر إرسال مؤكّد، وبتعمل نسخة لو في تغييرات. الفحص كمان بيتم بعد تسجيل الدخول وتقريبًا كل خمس دقايق. التغييرات السريعة ممكن تطلّع نسخة واحدة فيها إصدارات كتيرة من المفاتيح.

الملف بفضل بصيغة `VCBACK01`. استخدم نفس عبارة الاسترداد الاخترتها لما فعّلت السلسلة. عشان تسترجع، نزّل الإصدار المطلوب وافتح **استرجع نسخة احتياطية** في خزنة فاضية. النسخة فيها المراجع والقيم وسجل الإصدارات. بيانات المشاريع وأذونات التشغيل بتفضل منفصلة. الخدمة ما بتنسخ قاعدة SQLite ولا بيانات المصادقة ولا مدخلات حلقة المفاتيح لـ AWS.

## أول تثبيت {#primeira-instalacao}

الإعداد دا اختياري. المثبّت ما بنشئ حسابات ولا حاويات ولا مستخدمي IAM. بستخدم الخزنة المحلية الافتراضية في جلسة رسومية لـ Linux مع systemd للمستخدم وSecret Service مفتوح القفل. لو الجهاز عندو الخدمة من قبل، راجع حالتها في قسم [التشغيل](#operacao-no-computador-configurado). ما تعيد التثبيت فوق إعداد موجود.

1. في VaultCenter، اعمل نسخة محمولة حديثة واتأكد من الاسترجاع في خزنة فاضية. خلّي العبارة منفصلة. لحدّي ما تخلّص الإعداد، تجنّب تعديل المفاتيح.
2. في حساب AWS الوجهة، جهّز حاوية S3 خاصة للاستخدام العام، مع تعطيل ACLs، وكل حواجز الوصول العام، وSSE-S3 و[تفعيل الإصدارات](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html). انتظر 15 دقيقة بعد ما تفعّل الإصدارات أول مرة. استخدم اسم من غير نقاط. الكائن `portable/VaultCenter.vcbackup` لازم يكون فاضي. استخدم حاوية مختلفة لكل خزنة.
3. اعمل مستخدم IAM مخصّص للإرسال، من غير مسار مخصّص أو دخول كونسول أو مجموعات أو صلاحيات تانية. بدّل `meu-bucket-de-backup` تحت بالاسم الاخترتو وربط السياسة بالمستخدم. اعمل مفتاح وصول مخصّص وجهّز نفسك تكتبو في الطرفية. ما تستخدم بيانات اعتماد إدارية.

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

4. اتأكد إنو عندك Python 3.11 أو أحدث و`/usr/bin/secret-tool` و`/usr/bin/systemctl` وAWS CLI v2 في `~/.local/bin/aws`. لو أصلًا بتستخدم AWS CLI v2 في مسار تاني، اعمل رابط للملف التنفيذي دا في المكان المتوقّع. استخدم نفس حساب Linux المالك للخزنة، من غير `sudo`.
5. مع RPM أو DEB المثبّت، ادخل `/usr/lib/vaultcenter`. مع الحزمة الكاملة `.tar.gz`، ادخل المجلد المفكوك الفيهو `bin/` و`scripts/`. شغّل الأمر الجاي في Bash. الحقول الأربعة الأولى بتحدّد الوجهة. ولا واحد منها هو معرّف مفتاح الوصول.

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

راجع الوجهة، واكتب `ATIVAR` وادخل كلمة السر المحلية وعبارة النسخة في الخانات المخفية. بعدين، اكتب معرّف مفتاح الوصول IAM والمفتاح السري في الخانتين المخفيتين في المثبّت. ما تحط القيم دي في سطر الأوامر أبدًا. أول إرسال بستخدم النسخة نفسها الراجعتها. المراقب ما بتفعّل إلا بعد ما S3 يأكّد الكتابة.

لو المثبّت قال إنو ممكن تكمّل، كرّر الأمر بنفس المُعامِلات و`--resume` في نفس التوزيعة. لو الكائن موجود من غير إيصال محلي، راجع الإصدار والملف في AWS قبل أي محاولة جديدة. أول إرسال ما بستبدل كائن موجود أبدًا.

## الإذن والحدود {#autorizacao-e-limites}

- الإذن محلي ومستقل عن MCP. الأمر `vaultcenter-backup enable` بطلب تأكيد في الطرفية وكلمة السر المحلية وعبارة نسخة اتجرّبت من قبل. بصادق على الملف وبقارن محتواه مع الخزنة قبل ما يسمح.
- السلسلة بتستخدم salt جديد لـ Argon2id. VaultCenter بحفظ الـ salt والمفتاح المشتق للسلسلة بس، مشفّرين بمفتاح النظام ومربوطين بهوية الخزنة ووجهة S3. كل ملف بستخدم nonce عشوائي 192 بت وXChaCha20-Poly1305. كلمة السر وعبارة الاسترداد بيفضلوا برة الإعدادات.
- المفتاح المشتق بسمح بفتح النسخ التلقائية لتلك السلسلة. احمي الجلسة المحلية وحلقة المفاتيح. العملية البتولّد الملفات لازم توصل للقيم في الذاكرة. تكامل S3 بستلم الملف المشفّر.
- الإذن بدوم لحدي ما تلغيهو. عمل نسخة يدوية جديدة أو تغيير كلمة السر المحلية ما بغيّر عبارة السلسلة التلقائية. عشان تبدّل العبارة، ألغِ الوصول وسمح بسلسلة جديدة بنسخة حديثة من نفس الخزنة. الإصدارات القديمة بتفضل بتحتاج العبارة الولّدتها.
- المرسِل بستخدم بيانات اعتماد مخصّصة في Secret Service ومعرّف مجهول مختوم لـ AWS CLI. ما بستخدم بروفايل الجهاز الإداري. تفويض IAM المطلوب هو `s3:PutObject` على الكائن `portable/VaultCenter.vcbackup`، مع HTTPS وSSE-S3 AES256. ما تدي المرسِل قراءة أو عرض أو حذف. الاسترجاع بحتاج تسجيل دخول منفصل بصلاحية قراءة.
- استخدم حاوية خاصة، مع ACLs معطّلة، والإصدارات مفعّلة، وحجب الوصول العام. النظام بتحقق من الحساب والمستخدم عن طريق STS، ومالك الحاوية المتوقّع، ورد checksum SHA-256، ومعرّف الإصدار. الملف والإيصال المحليين بتحدّثوا بعد تأكيد S3 بس. رد ضايع ممكن يعمل إصدار جديد عند إعادة الإرسال.
- الإصدارات بتحافظ على الأجيال القديمة. زول عندو صلاحية إدارية لسه بقدر يشيلها. الخدمة ما بتستخدم Object Lock وما بتحدّد انتهاء ولا حذف تلقائي.

## التشغيل في الجهاز المضبوط {#operacao-no-computador-configurado}

الأمر المساعد `vaultcenter-backup` بيتبني منفصل في Linux. تثبيت الخدمة اختياري ومحلي. التطبيق الافتراضي ما بفعّل حساب AWS ولا بنشئ موارد في السحابة.

| المكوّن | المكان |
| --- | --- |
| أمر الإذن | `~/.local/bin/vaultcenter-backup` |
| المولّد والمرسِل | `~/.local/libexec/vaultcenter-backup` و`~/.local/libexec/vaultcenter-s3.py` |
| الإعدادات الخاصة | `~/.config/vaultcenter-s3/config.json` |
| آخر نسخة مؤكّدة | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| إيصال S3 | `~/.local/state/vaultcenter-s3/latest.json` |
| وحدات المستخدم | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

الإيصال بسجّل تاريخ UTC والأعداد ومعرّف إصدار S3 والوجهة وdigest الملف المشفّر. العلامة `~/.local/state/vaultcenter-s3/pending` بتدل على فشل في آخر محاولة. والجلسة مفتوحة، الخدمة بتعرض إشعار فشل مرة واحدة في الساعة على الأكتر. النسخة من غير تغييرات ما بتولّد حركة لـ AWS.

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

عشان تكمّل والإذن لسه ساري، استخدم

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

عشان تلغي السلسلة، وقّف الإرسال وشغّل `vaultcenter-backup revoke` في الطرفية المحلية. الأمر بشيل الإذن المشفّر. النسخ القديمة بتفضل. عند سحب الجهاز نهائيًا، عطّل كمان بيانات الاعتماد المخصّصة في IAM وشيل المدخل من Secret Service. إلغاء الوصول المحلي ما بعطّل بيانات اعتماد الشبكة.

## اختبار معزول {#teste-isolado}

الاختبار بستخدم مجلد مؤقت في الذاكرة، وحلقة مفاتيح تانية، ومحاكاة لـ API الخاص بـ S3 من غير اتصال شبكة. بحتاج Linux وBubblewrap وSecret Service بتاع GNOME وD-Bus وPython 3 وpexpect.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
