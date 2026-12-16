---
title: الطرفية
---

# VaultCenter فالطرفية

الملف التنفيذي `vaultcenter` كيستعمل نفس الكتالوج وكلمة السر والروابط د السطح المكتبي. بلا `-w`، الوجهة هي الخزنة المحلية. للعمليات المحمية، كلمة السر كتتقرا من الطرفية بلا صدى. أول استعمال محمي كيسمح ليك تظبط كلمة السر. الميتاداتا وتنفيذ المهام اللي عندها إذن ساري كيبقاو متوفرين والنافذة مقفولة.

الحزمة الكاملة فيها جوج برامج اختيارية. استعمل [`vaultcenter-rotate`](rotation.md) باش تعالج السياسات الموافق عليها من قبل وتسير حساب خدمة OpenAI. استعمل [`vaultcenter-session`](temporary-sessions.md) باش تأذن لمهمة ببيانات اعتماد AWS مؤقتة. فحزم RPM وDEB، هاد البرامج كيبقاو فـ `/usr/lib/vaultcenter/bin`.

## الخزنة المحلية {#cofre-local}

شغل فمجلد المشروع. النسخة كتشمل كاع إصدارات المفاتيح المحلية. ختار ملف جديد برا المشروع.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

فتثبيت بخزنة خاوية، استعمل `vaultcenter recover "$HOME/VaultCenter.vcbackup"`. راجع [دليل الاسترجاع](local-vault.md) قبل ما تبدل الكمبيوتر.

## تجربة بلا حساب AWS {#teste-sem-conta-aws}

فجذر المستودع، ثبّت الـ CLI بـ Rust المستقر.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

البروفايل `demo` كيحفظ غير إصدارات وبيانات وهمية. الأمر `simular` كيحدث الإصدار المستهلك بلا ما يشغل عملية. العرض التجريبي كيتجاهل مدخل `save` وكيرفض قراءة وتصدير ملفات الأسرار.

كل أمر كيقبل `--help`. استعمل `--json` لسطر JSON واحد فكل نتيجة. البيئة الافتراضية هي `dev`. ختار حسابات AWS والعرض التجريبي بشكل صريح بـ `-w` والمشروع بـ `-p`. المجلد الحالي عمرو ما كيحدد حساب بوحدو.

## ربط حساب {#conectar-uma-conta}

الأمثلة التالية كتستعمل سميات وهمية. ظبط بروفايل فـ AWS CLI v2 بأقل صلاحيات للبريفيكس ديالك. استعمل `--sso` مع IAM Identity Center. حيد هاد الخيار إلا كان البروفايل كيستعمل `aws login`. عرّف `ACCOUNT_ID` بالـ 12 رقم د الحساب المتسنى وقارنو مع نتيجة `identify` قبل ما تربط.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter كيتحقق من الهوية فـ STS وكيحصر المراجع فالبريفيكس المختار. بروفايل AWS وسياسة IAM خاصهم يتبعو هاد الفصل حتى هوما. استعمل مساحات مختلفة للحسابات الشخصية والشركات والبيئات اللي كتطلب مستويات وصول مختلفة.

## صايب وقاسم مفتاح {#criar-e-compartilhar-uma-chave}

الأمر `save` كيطلب القيمة بلا صدى. ما تحطش السر فالوسائط. بـ `--stdin`، عطي القيمة مباشرة عبر قناة خاصة من عملية أخرى. القارئ كيحيد فاصل السطر الأخير وكيقبل حتى 4096 بايت. إنشاء عادي كيفشل إلا كان المسار موجود.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

داخل مجلد كل مشروع، استعمل `init` مرة وحدة لكل بيئة. تحت، الكتلة الأولى كتخص مجلد المحرر والتانية مجلد المفهرس.

```sh
vaultcenter -w equipe -p editor init
vaultcenter -w equipe -p editor bind MODEL_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p editor doctor
```

```sh
vaultcenter -w equipe -p indexador init
vaultcenter -w equipe -p indexador bind API_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p indexador doctor
```

التطبيقات يقدرو يستعملو سميات مختلفة لنفس المعامل. `bind` كيدمج المراجع. باش تبدل مسار رابط موجود، راجع المصدر واستعمل `bind --replace NOME=/caminho`. باش تحيد غير الرابط المحلي، استعمل `unbind NOME`. تغيير فالمجلد ولا الروابط كيبطل أذونات التنفيذ د داك البيئة.

باش تقلب على مكررات محفوظة من قبل فمسارات مختلفة، استعمل `vaultcenter -w equipe compare --confirm`. التأكيد كيسمح بقراءة مفكوكة التشفير د حتى 60 معامل مربوط فهاد الحساب. المقارنة كتوقع فالذاكرة وكترجع غير مجموعات المسارات المتساوية. حتى مرجع ما كيتبدل أوتوماتيكيا.

## الاستيراد والتصدير {#importar-e-exportar}

فجذر المشروع، استعمل `scan` باش تعرض سميات الملفات المحلية و`import` بلا `--apply` باش تقرا المعاينة. راجع السميات ومؤشرات البيانات الحساسة والمكررات. التصنيف بالسمية هو غير مساعدة فالمراجعة.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- القارئ كيقبل ملفات عادية UTF-8 حتى 1 MiB، بحتى 512 متغير، بصيغ `.env` و`.env.sufixo` و`nome.env`. الاستيراد كيطلب ملف داخل المشروع. ماكاينش تنفيذ shell ولا توسيع متغيرات.
- كرر `--map` باش تختار بزاف د المتغيرات. بـ `--apply`، الـ CLI كتعاود تقرا الملف، كتتأكد من تناسق هاد القراءة وقت الكتابة وكتستعمل القيم الموجودة فهاد التشغيل. معاينة سابقة ما كتحجزش إصدار الملف.
- قيمة مساوية فالوجهة يمكن إعادة استعمالها. قيمة مختلفة كتمنع الاستيراد. فشل شبكة فنص بزاف د الإنشاءات يقدر يخلي جزء من المعاملات فـ SSM. تأكد من `list` و`audit` قبل ما تعاود. الملف الأصلي كيبقى سليم.
- صدّر غير إلا كان البرنامج كيطلب بيانات على الديسك. `vaultcenter -w equipe -p editor export .env.local --confirm` كيصايب ملف جديد بنص عادي فمجلد المشروع، بوضع `0600` فـ Unix. الملفات الموجودة ما كتتبدلش. تأكد من صلاحيات المجلد وقواعد الاستبعاد د Git.

## الإذن والتشغيل {#autorizar-e-executar}

راجع الملف التنفيذي والمجلد والسكريبتات والتبعيات. استعمل مسار مطلق ملي ممكن. الموافقة على مدير حزم كتعطي الوصول حتى للكود اللي كيبدا. الوسائط كتولي جزء من التسجيل المحلي وما خاصهاش تحتاوي على أسرار.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

الموافقة كتطلب كلمة السر وتأكيد فالطرفية. كتصلح 60 دقيقة بشكل افتراضي، من 1 حتى 1440 دقيقة. النداء خاصو يعاود الأمر والوسائط بالضبط من بعد `--`. النواة كتتحقق من المراجعة والمجلد والروابط وSHA-256 د الملف التنفيذي. السكريبتات اللي كيحملها مفسر والتبعيات كتبقى تحت مسؤوليتك.

ملي المجاري التلاتة كيكونو مربوطين بطرفية تفاعلية، البرنامج كيتوصل بهاد الطرفية. إلا كان شي مجرى متحول، كيطبق الوضع المقيد د [الوكلاء](agents.md)، بلا دخل ولا خرج وبحد خمس دقايق. الأمر `run` كيرجع كود الخروج د البرنامج ملي كيكون بين 0 و255.

## بدل المفتاح ولقا المستهلكين {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

استعمل الأرقام الحقيقية من التاريخ. الاسترجاع كيصايب إصدار آخر فـ SSM. الخدمة ما كتوفرش تبديل شرطي ذري بين التحقق والكتابة. عند تعارض ولا فشل، راجع التاريخ قبل ما تعاود. تحديث المعامل ما كيصايبش ولا كيلغيش بيانات الاعتماد عند المزوّد الخارجي.

التشخيص كيقارن المعاملات المتوفرة مع آخر تشغيل سجلو VaultCenter. المفتاح الجديد كيوصل للبرنامج غير فالتشغيل الجاي. `doctor` كيخرج بـ 0 ملي كلشي محدّث، بـ 2 إلا كانت سميات ناقصة ولا إصدارات قديمة وبـ 1 إلا فشل الاستعلام.

## نقل المراجع غير {#transportar-apenas-referencias}

باش تصايب `vault.toml` جديد فالمجلد الحالي، شغل `vaultcenter -w equipe -p editor manifest write`. الـ manifest كيشمل البيئات المسجلة د المشروع. لمشروع ببيئة وحدة، الملف يقدر يكون هكا.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

راجع حساسية السميات والمسارات قبل ما تشارك الملف. ما فيهش قيم ولا مسارات تنفيذ محلية ولا أذونات. فجهاز آخر، سجل المساحة، دخل لمجلد المشروع وداير المراجعة.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

السطر التاني كيبدل الروابط المحلية د **داك البيئة** بالروابط اللي فالملف فداك الوقت. حتى أمر ما كيقرا الـ manifest أوتوماتيكيا. راجع المهمة من جديد قبل ما تأذن بالتنفيذ.

## مرجع الأوامر {#referencia-de-comandos}

الخيارات اللي كتصلح لكاع الأوامر:

| الخيار | الأثر |
| --- | --- |
| `-w`, `--workspace` | كيختار الخزنة. بلاه، كتصلح الخزنة المحلية. لـ AWS والعرض التجريبي، الاختيار ديما صريح. |
| `-p`, `--project` | مشروع مسجل فـ VaultCenter. |
| `-e`, `--env` | بيئة المشروع. الافتراضي هو `dev`. |
| `--json` | سطر JSON واحد لكل نتيجة، للسكريبتات. |

| الأمر | شنو كيدير |
| --- | --- |
| `demo` | كيجهز العرض التجريبي المعزول، بلا وصول لـ AWS. |
| `profiles` | كيعرض بروفايلات AWS CLI المحلية. |
| `login --profile P --region R [--sso]` | كيحل مصادقة البروفايل فالمتصفح. |
| `identify --profile P --region R` | كيتحقق عبر STS من حساب البروفايل. |
| `workspaces` | كيعرض الخزنات المسجلة. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | كيربط خزنة `-w` بحساب ومنطقة وبريفيكس، من بعد ما يتحقق من الجلسة. |
| `list` | كيعرض غير ميتاداتا المفاتيح. |
| `compare --confirm` | كيقارن فالذاكرة حتى 60 مفتاح مربوط وكيبين غير المسارات المكررة. |
| `save CAMINHO [--expected-version N] [--stdin]` | كيصايب مفتاح ولا كيكتب إصدار جديد. كيقرا القيمة بلا صدى. |
| `history CAMINHO` | كيعرض الإصدارات، بلا القيم. |
| `restore CAMINHO --version N --expected-version M --confirm` | كينسخ إصدار قديم بحال إصدار جديد. |
| `projects` | كيعرض المشاريع والروابط. |
| `init` | كيسجل المجلد الحالي لـ `-w` و`-p` و`-e`. |
| `bind NOME=/caminho... [--replace]` | كيزيد روابط. التغييرات كتلغي أذونات البيئة. |
| `unbind NOME...` | كيحيد الرابط المحلي بلا ما يمسح المفتاح. |
| `manifest write` / `manifest apply [--confirm]` | كيكتب ولا كيطبق `vault.toml` د المجلد الحالي. |
| `scan` | كيعرض ملفات `.env` د المجلد الحالي، بلا ما يحلهم. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | كيبين معاينة الاستيراد. ما كيكتب غير بـ `--map` و`--apply`. |
| `doctor` | كيبين السميات الناقصة والإصدارات القديمة. كيخرج بـ 2 إلا كاين شي معلق. |
| `export ARQUIVO --confirm` | كيكتب القيم بنص عادي فملف جديد، بصلاحية مقيدة. |
| `backup ARQUIVO` | كيصايب نسخة مشفرة د كاع إصدارات الخزنة المحلية. |
| `recover ARQUIVO` | كيسترجع نسخة فخزنة محلية خاوية. |
| `approve [--ttl-minutes N] -- COMANDO...` | كيأذن لأمر بالضبط، من 1 حتى 1440 دقيقة (60 افتراضيا). |
| `revoke -- COMANDO...` | كيلغي إذن أمر بالضبط. |
| `run -- COMANDO...` | كيشغل مهمة مأذون ليها. |
| `audit` | كيبين الأحداث المحلية، بلا قيم. |
| `request NOME` | كيسجل طلب فالنشاط المحلي، بلا ما يعطي وصول. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | كيبدا سيرفر MCP عبر stdio. شوف [الوكلاء وMCP](agents.md). |

كل أمر كيقبل `--help` بالوصف الكامل د الخيارات.
