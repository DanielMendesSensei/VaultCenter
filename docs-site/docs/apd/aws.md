---
title: AWS Parameter Store
---

# AWS Parameter Store

الخزنة المحلية كافية للبشتغل براهو. عشان تتشارك المفاتيح مع فريق، اربط بادئة مسار في AWS Systems Manager Parameter Store. VaultCenter بشتغل مع معلَمات هرمية من نوع `SecureString` وما بنقل قيم بين الخزنة المحلية وAWS أبدًا.

## اربط من التطبيق {#conectar-pelo-app}

1. اضبط بروفايل AWS CLI v2 بـ[وصول محدود لبادئة المشروع](#exemplo-de-politica-de-leitura). افتح محدّد الخزن واختار ربط حساب. اختار البروفايل والمنطقة.
2. راجع الحساب الحدّدو STS. سمّي الخزنة وأدخل مجلد، مثلًا `/equipe/dev`. استخدم خزن مختلفة للحساب الشخصي وحساب المنظمة.
3. في **المفاتيح**، اختار معلَمة موجودة أو اعمل `SecureString`. في **المشاريع**، سجّل المجلد والبيئة. استخدم **ربط** عشان تربط المسار بالاسم الببحث عنو البرنامج.
4. عشان تنقل من ملف، افتح **استورد ملف .env**. راجع الأسماء والمكرّر والوجهات. الملف الأصلي بفضل زي ما هو، والاستيراد بيرفض يستبدل قيمة مختلفة.
5. اسمح لأمر موثوق وشغّلو. العملية بتستلم المتغيّرات في بيئتها، وفي التشغيل الجاي بتستلم الإصدارات المحدّثة.

معلَمة واحدة بتقدر تخدم أكتر من مشروع في نفس الخزنة.

| المشروع | المتغيّر المستلَم | المصدر في SSM |
| --- | --- | --- |
| المحرّر | `MODEL_KEY` | `/equipe/dev/shared/model` |
| المفهرس | `API_KEY` | `/equipe/dev/shared/model` |

مقارنة المكرّر اختيارية وبتتم في الذاكرة. الاستعلام العادي عن المفاتيح بجيب البيانات الوصفية بس. السجل بسمح باسترجاع إصدار قديم كإصدار جديد. التغيير في SSM ما بصدر المفتاح ولا بلغيهو في المزوّد الخارجي. نفس الخطوات من الطرفية في [VaultCenter في الطرفية](cli.md#conectar-uma-conta).

## دوّر على المعلَمات في الكونسول {#encontrar-os-parametros-no-console}

Parameter Store جزء من AWS Systems Manager (SSM). في [كونسول Systems Manager](https://console.aws.amazon.com/systems-manager/parameters/)، اختار نفس الحساب ونفس المنطقة بتاعة الخزنة وافتح **Parameter Store**.

## البروفايلات {#perfis}

استخدم هوية تطوير بصلاحيات محدودة. لـ IAM Identity Center، اضبط البروفايل بـ `aws configure sso` وجدّد الجلسة بـ `aws sso login --profile equipe-dev`. بروفايلات تسجيل الدخول عن طريق الكونسول بتستخدم `aws login --profile equipe-dev` لما تكون متوافقة مع تثبيت AWS CLI v2.

تطبيق سطح المكتب بستخدم AWS CLI الموجودة في `PATH` عشان يعدّد البروفايلات ويفتح تسجيل الدخول. SDK بتاع Rust بحلّ البروفايل المختار وبتحقق من الحساب عن طريق STS. البروفايلات البتعتمد على `credential_process` ما مدعومة. استخدم مناطق تجارية من قسم `aws`. نقاط نهاية STS وSSM بحدّدها التطبيق. ما تستخدم نقاط نهاية مخصّصة أو مناطق الصين.

## مثال لسياسة قراءة {#exemplo-de-politica-de-leitura}

المثال بستخدم حساب وهمي. عدّل المنطقة والحساب والبادئة قبل ما تدي الصلاحيات. ابدأ في بيئة اختبار. راجع الصلاحيات المعطاة من قبل بسياسات تانية.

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

الإجراء [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) بحتاج `Resource: "*"`. حتى لو الشاشة بتفلتر النتائج، الصلاحية دي بتسمح بالاستعلام عن البيانات الوصفية لمعلَمات تانية في المنطقة برة التطبيق. ما تحط أسرار في الأسماء أو الأوصاف. لو الأسماء نفسها محتاجة عزل، افصل الحسابات.

- عشان تستعلم عن الإصدارات وتسترجعها، أضف `ssm:GetParameterHistory` للبلوك التاني. الصلاحية دي ممكن تكشف كمان الإصدار الحالي. تعامل معاها كصلاحية قراءة للأسرار.
- عشان تنشئ أو تستورد أو تحدّث أو تسترجع، أضف `ssm:PutParameter` للبلوك التاني. التحقق من الكتابة بحتاج قراءة. ما في مسار بحتاج صلاحية حذف.
- المقارنة والتشغيل بستخدموا `GetParameter` لكل معلَمة براها. ما محتاج تسمح بـ `GetParametersByPath`، ولا بوصول واسع لكل المسارات.
- للمعلَمات المحمية بمفتاح KMS بتديرو إنت، راجع كمان سياسة المفتاح دا. حدّد الصلاحيات للمفتاح الصاح. القراءة بتحتاج `kms:Decrypt`، والكتابة Standard بتستخدم `kms:Encrypt` والمتقدمة بتستخدم `kms:GenerateDataKey`. شوف [توثيق تشفير Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html).
- المعلَمات الجديدة بتستخدم الطبقة Standard. عشان تشترط مفتاح خاص عند الكتابة، أدخل ARN الكامل لمفتاح KMS لما تربط المساحة، أو استخدم `connect --kms-key-id ARN`. المفتاح لازم يتبع المنطقة والحساب المختارين. لو ARN ما موجود، الافتراضي عند الإنشاء `alias/aws/ssm`. التحديثات بتحافظ على المفتاح والطبقة الموجودين وبتترفض لو المعرّف اختلف عن ARN المطلوب. الخيار دا ما بنقل معلَمات موجودة ولا بقيّد القراءة عن طريق KMS. طبّق قيد القراءة عن طريق IAM وسياسة المفتاح. حدّ الكتابة في التطبيق 4096 بايت.

التطبيق ما بنشئ مستخدمين، ولا بعدّل سياسات IAM، ولا بدي وصول بين حسابات، ولا بجهّز مفاتيح KMS. راجع [إرشادات الوصول لـ Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html) قبل ما تفعّل الكتابة.
