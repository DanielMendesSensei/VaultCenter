---
title: AWS Parameter Store
---

# AWS Parameter Store

الخزنة المحلية تكفي اللي يخدم وحدو. باش تشارك المفاتيح مع فريق، اربط بادئة في AWS Systems Manager Parameter Store. VaultCenter يخدم بمعلَمات هرمية من نوع `SecureString` وما ينقلش أبدًا القيم بين الخزنة المحلية وAWS.

## اربط من التطبيق {#conectar-pelo-app}

1. ظبّط بروفايل AWS CLI v2 بـ[وصول محدود لبادئة المشروع](#exemplo-de-politica-de-leitura). افتح محدّد الخزن وخيّر ربط حساب. حدّد البروفايل والمنطقة.
2. تأكّد من الحساب اللي عرفو STS. عطي إسم للخزنة وحدّد مجلّد، مثلًا `/equipe/dev`. استعمل خزن مختلفة للحساب الشخصي وحساب المؤسسة.
3. في **المفاتيح**، خيّر معلَم موجود ولا أنشئ `SecureString`. في **المشاريع**، سجّل المجلّد والبيئة. استعمل **ربط** باش تربط المسار بالإسم اللي ينتظرو البرنامج.
4. باش تنتقل من ملف، افتح **استورد ملف .env**. راجع الأسماء والمكرّرات والوجهات. الملف الأصلي يبقى كيما هو، والاستيراد يرفض يعوّض قيمة مختلفة.
5. صرّح بأمر موثوق وشغّلو. العملية تستقبل المتغيّرات في البيئة، وفي التشغيل الجاي الإصدارات المحدّثة.

معلَم واحد يقدر يخدم أكثر من مشروع في نفس الخزنة.

| المشروع | المتغيّر المستلم | المصدر في SSM |
| --- | --- | --- |
| المحرّر | `MODEL_KEY` | `/equipe/dev/shared/model` |
| المفهرس | `API_KEY` | `/equipe/dev/shared/model` |

مقارنة المكرّرات اختيارية وتصرا في الذاكرة. الاستعلام العادي على المفاتيح يجيب غير البيانات الوصفية. السجل يسمح باسترجاع إصدار قديم كإصدار جديد. التبديل في SSM ما يصدرش ولا يلغي المفتاح عند المزود الخارجي. نفس الخطوات من الطرفية في [VaultCenter في الطرفية](cli.md#conectar-uma-conta).

## لقى المعلَمات في الكونسول {#encontrar-os-parametros-no-console}

Parameter Store هو جزء من AWS Systems Manager (SSM). في [كونسول Systems Manager](https://console.aws.amazon.com/systems-manager/parameters/)، خيّر نفس الحساب ونفس المنطقة تاع الخزنة وافتح **Parameter Store**.

## البروفايلات {#perfis}

استعمل هوية تطوير بأذونات محدودة. مع IAM Identity Center، ظبّط البروفايل بـ `aws configure sso` وجدّد الجلسة بـ `aws sso login --profile equipe-dev`. بروفايلات تسجيل الدخول عبر الكونسول تستعمل `aws login --profile equipe-dev` كي تكون متوافقة مع تثبيت AWS CLI v2 تاعك.

سطح المكتب يستعمل AWS CLI اللي في `PATH` باش يعدّ البروفايلات ويفتح تسجيل الدخول. SDK تاع Rust يحلّ البروفايل المخيّر ويتأكد من الحساب عبر STS. البروفايلات اللي تعتمد على `credential_process` ما هيش مدعومة. استعمل مناطق تجارية من القسم `aws`. نقاط STS وSSM يحدّدها التطبيق. ما تستعملش نقاط مخصّصة ولا مناطق الصين.

## مثال سياسة قراءة {#exemplo-de-politica-de-leitura}

المثال يستعمل حساب وهمي. بدّل المنطقة والحساب والبادئة قبل ما تعطي الأذونات. ابدا في بيئة تجريبية. راجع الأذونات اللي عطاتها سياسات أخرى من قبل.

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

الإجراء [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) يحتاج `Resource: "*"`. حتى كي الشاشة تفلتر النتائج، هاذ الإذن يسمح بالاستعلام عن بيانات وصفية تاع معلَمات أخرى في المنطقة برا التطبيق. ما تحطّش أسرار في الأسماء ولا الأوصاف. إذا الأسماء نفسها تحتاج عزل، فرّق بين الحسابات.

- باش تستعلم وتسترجع الإصدارات، زيد `ssm:GetParameterHistory` للكتلة الثانية. هاذ الإذن يقدر كذلك يكشف الإصدار الحالي. تعامل معاه كوصول قراءة للأسرار.
- باش تنشئ ولا تستورد ولا تحدّث ولا تسترجع، زيد `ssm:PutParameter` للكتلة الثانية. التحقق من الكتابة يتطلب قراءة. حتى تدفق ما يتطلب إذن حذف.
- المقارنة والتشغيل يستعملو `GetParameter` لكل معلَم. ما تحتاجش تفتح `GetParametersByPath` ولا وصول واسع لكل المسارات.
- للمعلَمات المحمية بمفتاح KMS يسيّرو العميل، راجع كذلك سياسة هاذ المفتاح. حدّد الأذونات في المفتاح الصحيح. القراءة تتطلب `kms:Decrypt`، والكتابة Standard تستعمل `kms:Encrypt` والمتقدّمة تستعمل `kms:GenerateDataKey`. شوف [وثائق تشفير Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html).
- المعلَمات الجديدة تستعمل الطبقة Standard. باش تفرض مفتاح خاص في الكتابة، دخّل ARN الكامل تاع مفتاح KMS كي تربط المساحة، ولا استعمل `connect --kms-key-id ARN`. لازم المفتاح يكون تابع للمنطقة والحساب المخيّرين. إذا ARN ناقص، الافتراضي في الإنشاء هو `alias/aws/ssm`. التحديثات تحافظ على المفتاح والطبقة الموجودين وتترفض إذا المعرّف يختلف على ARN المطلوب. الخيار ما ينقلش المعلَمات الموجودة وما يقيّدش القراءات بـ KMS. طبّق قيد القراءة عبر IAM وسياسة المفتاح. حد الكتابة في التطبيق هو 4096 بايت.

التطبيق ما ينشئش مستخدمين ولا يبدّل سياسات IAM ولا يعطي وصول بين الحسابات ولا يجهّز مفاتيح KMS. راجع [إرشادات الوصول لـ Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html) قبل ما تفعّل الكتابة.
