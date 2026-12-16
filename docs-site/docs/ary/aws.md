---
title: AWS Parameter Store
---

# AWS Parameter Store

الخزنة المحلية كافية لمن كيخدم بوحدو. باش تقاسم المفاتيح مع فريق، رابط بريفيكس د AWS Systems Manager Parameter Store. VaultCenter كيخدم بمعاملات هرمية من نوع `SecureString` وعمرو ما كينقل القيم بين الخزنة المحلية وAWS.

## الربط من التطبيق {#conectar-pelo-app}

1. ظبط بروفايل د AWS CLI v2 بـ [وصول محدود لبريفيكس المشروع](#exemplo-de-politica-de-leitura). حل محدد الخزنات وختار ربط حساب. ختار البروفايل والمنطقة.
2. تأكد من الحساب اللي عرف STS. عطي سمية للخزنة وحدد مجلد، مثلا `/equipe/dev`. استعمل خزنات مختلفة للحساب الشخصي وحساب المؤسسة.
3. فـ **المفاتيح**، ختار معامل موجود ولا صايب `SecureString`. فـ **المشاريع**، سجل المجلد والبيئة. استعمل **الرابط** باش تربط المسار بالسمية اللي كيتسناها البرنامج.
4. باش تهاجر من ملف، حل **دورد ملف .env**. راجع السميات والمكررات والوجهات. الملف الأصلي كيتحافظ عليه، والاستيراد كيرفض يبدل قيمة مختلفة.
5. أذن لأمر موثوق وشغلو. العملية كتتوصل بالمتغيرات فالبيئة، وفالتشغيل الجاي كتتوصل بالإصدارات المحدثة.

معامل واحد يقدر يخدم أكثر من مشروع فنفس الخزنة.

| المشروع | المتغير اللي كيتوصل | المصدر فـ SSM |
| --- | --- | --- |
| المحرر | `MODEL_KEY` | `/equipe/dev/shared/model` |
| المفهرس | `API_KEY` | `/equipe/dev/shared/model` |

مقارنة المكررات اختيارية وكتوقع فالذاكرة. الاستعلام العادي على المفاتيح كيجيب غير الميتاداتا. التاريخ كيسمح باسترجاع إصدار قديم بحال إصدار جديد. التبديل فـ SSM ما كيصدرش ولا كيلغيش المفتاح عند المزوّد الخارجي. نفس الخطوات فالطرفية كاينين فـ [VaultCenter فالطرفية](cli.md#conectar-uma-conta).

## لقا المعاملات فالـ console {#encontrar-os-parametros-no-console}

Parameter Store جزء من AWS Systems Manager (SSM). فـ [console د Systems Manager](https://console.aws.amazon.com/systems-manager/parameters/)، ختار نفس الحساب ونفس المنطقة د الخزنة وحل **Parameter Store**.

## البروفايلات {#perfis}

استعمل هوية تطوير بصلاحيات محدودة. لـ IAM Identity Center، ظبط البروفايل بـ `aws configure sso` وجدد الجلسة بـ `aws sso login --profile equipe-dev`. بروفايلات الدخول عبر console كتستعمل `aws login --profile equipe-dev` ملي كيكونو متوافقين مع تثبيت AWS CLI v2.

السطح المكتبي كيستعمل AWS CLI اللي فـ `PATH` باش يعدد البروفايلات ويحل تسجيل الدخول. Rust SDK كيحل البروفايل المختار وكيتأكد من الحساب عبر STS. البروفايلات اللي كتعتمد على `credential_process` ما مدعومينش. استعمل مناطق تجارية د القسم `aws`. نقط نهاية STS وSSM كيحددهم التطبيق. ما تستعملش نقط نهاية مخصصة ولا مناطق الصين.

## مثال د سياسة القراءة {#exemplo-de-politica-de-leitura}

المثال كيستعمل حساب وهمي. بدل المنطقة والحساب والبريفيكس قبل ما تعطي الصلاحيات. بدا فبيئة تجريبية. تأكد من الصلاحيات اللي ممنوحة من قبل بسياسات أخرى.

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Sid": "ListMetadataInRegion",
      "Effect": "Allow",
      "Action": "ssm:DescribeParameters",
      "Resource": "*",
      "Condition": { "StringEquals": { "aws:RequestedRegion": "us-east-1" } }
    },
    {
      "Sid": "ReadOnlyProjectParameters",
      "Effect": "Allow",
      "Action": ["ssm:GetParameter"],
      "Resource": "arn:aws:ssm:us-east-1:123456789012:parameter/equipe/dev/*"
    }
  ]
}
```

الإجراء [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) كيحتاج `Resource: "*"`. حتى لو الشاشة كتفلتر النتائج، هاد الصلاحية كتسمح بالاستعلام على ميتاداتا معاملات أخرى فالمنطقة برا التطبيق. ما تحطش أسرار فالسميات ولا الأوصاف. إلا كانت السميات نفسها خاصها عزل، فرق الحسابات.

- باش تستشير الإصدارات وتسترجعهم، زيد `ssm:GetParameterHistory` للكتلة التانية. هاد الصلاحية ممكن تكشف حتى الإصدار الحالي. عاملها بحال وصول قراءة للأسرار.
- باش تصايب، تدخل، تحدث ولا تسترجع، زيد `ssm:PutParameter` للكتلة التانية. التحقق من الكتابة كيطلب القراءة. ماكاين حتى سيناريو كيطلب صلاحية الحذف.
- المقارنة والتنفيذ كيستعملو `GetParameter` واحد واحد. ما خاصكش تحل `GetParametersByPath`، ولا وصول واسع لكل المسارات.
- للمعاملات المحمية بمفتاح KMS مدار من العميل، تأكد حتى من سياسة داك المفتاح. حصر الصلاحيات فالمفتاح الصحيح. القراءة كتطلب `kms:Decrypt`، الكتابة Standard كتستعمل `kms:Encrypt` والمتقدمة كتستعمل `kms:GenerateDataKey`. شوف [وثائق تشفير Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html).
- المعاملات الجديدة كتستعمل الطبقة Standard. باش تفرض مفتاح خاص فالكتابات، عطي ARN كامل د مفتاح KMS ملي كتربط المساحة، ولا استعمل `connect --kms-key-id ARN`. المفتاح خاصو يكون ديال المنطقة والحساب المختارين. إلا غاب ARN، الافتراضي عند الإنشاء هو `alias/aws/ssm`. التحديثات كتحافظ على المفتاح والطبقة الموجودين وكتترفض إلا المعرف ما طابقش ARN المطلوب. هاد الخيار ما كيهاجرش معاملات موجودة وما كيقيدش القراءات بـ KMS. طبق تقييد القراءة عبر IAM وسياسة المفتاح. حد الكتابة فالتطبيق هو 4096 بايت.

التطبيق ما كيصايبش مستخدمين، ما كيبدلش سياسات IAM، ما كيعطيش وصول بين الحسابات وما كيوفرش مفاتيح KMS. راجع [إرشادات الوصول لـ Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html) قبل ما تفعل الكتابة.
