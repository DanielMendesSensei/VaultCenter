---
title: النسخ الاحتياطي فـ S3
---

# نسخ احتياطية محمولة فـ S3 من Linux

الخدمة كتتبع الخزنة المحلية ما دام المستخدم مسجل الدخول. من بعد كتابة فـ SQLite، كتتسنى جوج ثواني، كتقارن الحالة مع آخر إرسال مؤكد وكتصايب نسخة إلا كانو تغييرات. التحقق كيدار حتى من بعد تسجيل الدخول وتقريبا كل خمس دقايق. تغييرات سريعة ممكن تعطي نسخة وحدة فيها بزاف د إصدارات المفاتيح.

الملف كيبقى بصيغة `VCBACK01`. استعمل نفس عبارة الاسترجاع د النسخة اللي اخترتي ملي فعلتي السلسلة. باش تسترجع، حمّل الإصدار اللي بغيتي وحل **استرجاع النسخة الاحتياطية** فخزنة خاوية. النسخة فيها المراجع والقيم وتاريخ الإصدارات. الـ manifests د المشاريع وصلاحيات التنفيذ كيبقاو منفصلين. الخدمة ما كتنسخش قاعدة SQLite ولا بيانات المصادقة ولا مدخلات سلسلة المفاتيح لـ AWS.

## أول تثبيت {#primeira-instalacao}

هاد الإعداد اختياري. المثبّت ما كيصايبش حسابات ولا buckets ولا مستخدمي IAM. كيستعمل الخزنة المحلية الافتراضية فجلسة رسومية د Linux مع systemd د المستخدم وSecret Service مفتوح. إلا كانت الخدمة موجودة فالجهاز، تأكد من حالتها فقسم [التشغيل](#operacao-no-computador-configurado). ما تعاودش التثبيت فوق إعداد موجود.

1. فـ VaultCenter، صايب نسخة محمولة حالية وتأكد من الاسترجاع فخزنة خاوية. حفظ العبارة بوحدها. حتى تسالي الإعداد، ما تعدلش المفاتيح.
2. فحساب AWS د الوجهة، جهز bucket S3 خاص لاستعمال عام، بلا ACLs، مع كاع حظرات الوصول العمومي، وSSE-S3 و[الإصدارات مفعّلة](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html). تسنى 15 دقيقة من بعد ما تفعل الإصدارات أول مرة. استعمل سمية بلا نقط. الكائن `portable/VaultCenter.vcbackup` خاصو يكون حر. استعمل bucket مختلف لكل خزنة.
3. صايب مستخدم IAM خاص بالإرسال، بلا مسار مخصص ولا دخول console ولا مجموعات ولا صلاحيات أخرى. بدل `meu-bucket-de-backup` تحت بالسمية اللي اخترتي وعطي السياسة للمستخدم. صايب مفتاح وصول خاص وكون واجد تكتبو فالطرفية. ما تستعملش بيانات اعتماد إدارية.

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

4. تأكد أن عندك Python 3.11 ولا أحدث، و`/usr/bin/secret-tool` و`/usr/bin/systemctl` وAWS CLI v2 فـ `~/.local/bin/aws`. إلا كنتي كتستعمل AWS CLI v2 فمسار آخر، صايب رابط لداك الملف التنفيذي فالبلاصة المتسناة. استعمل نفس حساب Linux اللي كيملك الخزنة، بلا `sudo`.
5. مع RPM ولا DEB مثبّتين، دخل لـ `/usr/lib/vaultcenter`. مع الحزمة الكاملة `.tar.gz`، دخل للمجلد المستخرج اللي فيه `bin/` و`scripts/`. شغل الأمر التالي فـ Bash. الحقول الأربعة الأولى كتحدد الوجهة. حتى واحد فيهم ماشي هو ID د مفتاح الوصول.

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

تأكد من الوجهة، كتب `ATIVAR` وعطي كلمة السر المحلية وعبارة النسخة فالخانات المخبية. من بعد، كتب ID ومفتاح الوصول السري د IAM فالخانتين المخبيتين د المثبّت. عمرك ما تحط هاد القيم فسطر الأوامر. أول إرسال كيستعمل النسخة نفسها اللي تأكدتي منها. المراقب ما كيتفعلش حتى S3 يأكد الكتابة.

إلا المثبّت قال أنه ممكن تكمل، عاود الأمر بنفس المعاملات و`--resume` فنفس التوزيعة. إلا كان الكائن موجود بلا وصل محلي، تأكد من الإصدار والملف فـ AWS قبل أي محاولة جديدة. أول إرسال عمرو ما كيبدل كائن موجود.

## الإذن والحدود {#autorizacao-e-limites}

- الإذن محلي ومستقل على MCP. الأمر `vaultcenter-backup enable` كيطلب تأكيد فالطرفية وكلمة السر المحلية وعبارة نسخة تجربات من قبل. كيصادق على الملف وكيقارن محتواه مع الخزنة قبل ما يأذن.
- السلسلة كتستعمل salt جديد د Argon2id. VaultCenter كيحفظ غير الـ salt والمفتاح المشتق د السلسلة، مشفرين بمفتاح النظام ومربوطين بهوية الخزنة ووجهة S3. كل ملف كيستعمل nonce عشوائي د 192 بت وXChaCha20-Poly1305. كلمة السر وعبارة الاسترجاع كيبقاو برا الإعداد.
- المفتاح المشتق كيسمح بفتح النسخ التلقائية د داك السلسلة. حمي الجلسة المحلية وسلسلة المفاتيح. العملية اللي كتصايب الملفات خاصها توصل للقيم فالذاكرة. تكامل S3 كيتوصل بالملف المشفر.
- الإذن كيدوم حتى كيتلغى. صايب نسخة يدوية جديدة ولا بدل كلمة السر المحلية ما كيبدلش عبارة السلسلة التلقائية. باش تبدل العبارة، لغي الوصول وأذن سلسلة جديدة بنسخة حديثة د نفس الخزنة. الإصدارات القديمة كتبقى كتطلب العبارة اللي صايباتها.
- المرسل كيستعمل بيانات اعتماد مخصصة فـ Secret Service وواصف مجهول مختوم لـ AWS CLI. ما كيستعملش بروفايل الإدارة د الجهاز. صلاحية IAM المطلوبة هي `s3:PutObject` فالكائن `portable/VaultCenter.vcbackup`، مع HTTPS وSSE-S3 AES256. ما تعطيش للمرسل قراءة ولا سرد ولا حذف. الاسترجاع كيطلب تسجيل دخول منفصل بصلاحية قراءة.
- استعمل bucket خاص، بلا ACLs، مع الإصدارات مفعلة وحظر الوصول العمومي. النظام كيتحقق من الحساب والمستخدم عبر STS، ومن المالك المتسنى د الـ bucket، ومن جواب checksum SHA-256 ومعرف الإصدار. الملف والوصل المحليين كيتحدثو غير من بعد تأكيد S3. جواب ضايع ممكن يعطي إصدار جديد عند إعادة الإرسال.
- الإصدارات كتحافظ على الأجيال اللي قبل. شي واحد عندو سلطة إدارية يقدر يحيدهم. الخدمة ما كتستعملش Object Lock وما كتحددش انتهاء ولا حذف تلقائي.

## التشغيل فالكمبيوتر المظبوط {#operacao-no-computador-configurado}

الأمر المساعد `vaultcenter-backup` كيتكومبايل بشكل منفصل فـ Linux. تثبيت الخدمة اختياري ومحلي. التطبيق الافتراضي ما كيفعلش حساب AWS وما كيصايبش موارد فالسحابة.

| المكون | البلاصة |
| --- | --- |
| أمر الإذن | `~/.local/bin/vaultcenter-backup` |
| المولد والمرسل | `~/.local/libexec/vaultcenter-backup` و`~/.local/libexec/vaultcenter-s3.py` |
| الإعداد الخاص | `~/.config/vaultcenter-s3/config.json` |
| آخر نسخة مؤكدة | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| وصل S3 | `~/.local/state/vaultcenter-s3/latest.json` |
| وحدات المستخدم | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

الوصل كيسجل تاريخ UTC والأعداد ومعرف إصدار S3 والوجهة وdigest د الملف المشفر. العلامة `~/.local/state/vaultcenter-s3/pending` كتدل على فشل فآخر محاولة. والجلسة مفتوحة، الخدمة كتعرض إشعار فشل مرة وحدة فالساعة على الأكثر. نسخة بلا تغييرات ما كتصايبش حركة لـ AWS.

باش تتأكد من المراقب والمحاولات الأخيرة، استعمل

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

باش توقف الإرسالات مؤقتا، استعمل

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

باش تكمل والإذن باقي صالح، استعمل

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

باش تلغي السلسلة، وقف الإرسالات وشغل `vaultcenter-backup revoke` فالطرفية المحلية. الأمر كيحيد الإذن المشفر. النسخ اللي قبل كتبقى. فالسحب النهائي د الجهاز، عطل حتى بيانات الاعتماد المخصصة فـ IAM وحيد مدخل Secret Service. إلغاء الوصول المحلي ما كيبطلش بيانات اعتماد الشبكة.

## اختبار معزول {#teste-isolado}

الاختبار كيستعمل مجلد مؤقت فالذاكرة، سلسلة مفاتيح أخرى ومحاكاة د S3 API بلا اتصال شبكة. كيطلب Linux وBubblewrap وSecret Service د GNOME وD-Bus وPython 3 وpexpect.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
