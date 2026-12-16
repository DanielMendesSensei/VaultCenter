---
title: الطرفية
---

# VaultCenter في الطرفية

الملف التنفيذي `vaultcenter` يستعمل نفس الكتالوج وكلمة السر والروابط تاع سطح المكتب. بلا `-w`، الوجهة هي الخزنة المحلية. للعمليات المحمية، كلمة السر تتقرا من الطرفية بلا صدى. أول استعمال محمي يخليك تظبّط كلمة السر. البيانات الوصفية وتشغيل المهام اللي عندها إذن ساري تبقى متوفرة والنافذة مقفولة.

الحزمة الكاملة فيها برنامجين اختياريين. استعمل [`vaultcenter-rotate`](rotation.md) باش تعالج سياسات موافق عليها من قبل وتسيّر حساب خدمة OpenAI. استعمل [`vaultcenter-session`](temporary-sessions.md) باش تصرّح لمهمة ببيانات اعتماد AWS مؤقتة. في حزم RPM وDEB، هاذ البرامج تبقى في `/usr/lib/vaultcenter/bin`.

## الخزنة المحلية {#cofre-local}

شغّل في مجلّد المشروع. النسخة تشمل كل إصدارات المفاتيح المحلية. خيّر ملف جديد برا المشروع.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

في تثبيت فيه خزنة فارغة، استعمل `vaultcenter recover "$HOME/VaultCenter.vcbackup"`. اقرا [دليل الاسترجاع](local-vault.md) قبل ما تبدّل الحاسوب.

## جرّب بلا حساب AWS {#teste-sem-conta-aws}

في جذر المستودع، ثبّت CLI بـ Rust المستقر.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

البروفايل `demo` يحفظ غير إصدارات وبيانات وهمية. الأمر `simular` يحدّث الإصدار المستعمل بلا ما يبدا عملية. العرض التجريبي يتجاهل مدخل `save` ويرفض قراءة وتصدير ملفات الأسرار.

كل أمر يقبل `--help`. استعمل `--json` باش تاخذ سطر JSON واحد لكل نتيجة. البيئة الافتراضية `dev`. حدّد حسابات AWS والعرض التجريبي صراحةً بـ `-w` والمشروع بـ `-p`. المجلّد الحالي ما يحدّد أبدًا حساب بروحو.

## اربط حساب {#conectar-uma-conta}

الأمثلة اللي جاية تستعمل أسماء وهمية. ظبّط بروفايل في AWS CLI v2 بأقل الأذونات لبادئتك. استعمل `--sso` مع IAM Identity Center. امسح هاذ الخيار إذا البروفايل يستعمل `aws login`. حدّد `ACCOUNT_ID` بأرقام الحساب المتوقّع الـ 12 وقارنو بنتيجة `identify` قبل ما تربط.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter يتأكد من الهوية في STS ويحصر المراجع في البادئة المخيّرة. لازم بروفايل AWS وسياسة IAM يحترمو هاذ الفصل كذلك. استعمل مساحات مختلفة للحسابات الشخصية والشركات والبيئات اللي تتطلب مستويات وصول مختلفة.

## أنشئ مفتاح وشاركو {#criar-e-compartilhar-uma-chave}

الأمر `save` يطلب القيمة بلا صدى. ما تحطّش السر في المُعامِلات. مع `--stdin`، مرّر القيمة مباشرة عبر قناة خاصة من عملية أخرى. القارئ يشيل سطر جديد في الآخر ويقبل حتى 4096 بايت. الإنشاء العادي يفشل إذا المسار موجود.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

داخل مجلّد كل مشروع، استعمل `init` مرّة لكل بيئة. تحت، الكتلة الأولى تخص مجلّد المحرّر والثانية مجلّد المفهرس.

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

التطبيقات تقدر تستعمل أسماء مختلفة لنفس المعلَم. `bind` يدمج المراجع. باش تبدّل مسار رابط موجود، راجع المصدر واستعمل `bind --replace NOME=/caminho`. باش تمسح الرابط المحلي غير، استعمل `unbind NOME`. تبديل المجلّد ولا الروابط يبطّل أذونات التشغيل تاع هاديك البيئة.

باش تحقّق في مكرّرات محفوظة من قبل في مسارات مختلفة، استعمل `vaultcenter -w equipe compare --confirm`. التأكيد يسمح بقراءة مفكوكة التشفير لحد 60 معلَم مربوط في هاذ الحساب. المقارنة تصرا في الذاكرة وترجّع غير مجموعات المسارات المتساوية. ما يتبدّل حتى مرجع تلقائيًا.

## الاستيراد والتصدير {#importar-e-exportar}

في جذر المشروع، استعمل `scan` باش تعرض أسماء الملفات المحلية و`import` بلا `--apply` باش تقرا المعاينة. راجع الأسماء ومؤشرات البيانات الحسّاسة والمكرّرات. التصنيف حسب الإسم مساعدة للمراجعة.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- القارئ يقبل ملفات عادية UTF-8 حتى 1 MiB، وحتى 512 متغيّر، بالصيغ `.env` و`.env.sufixo` و`nome.env`. الاستيراد يتطلب ملف داخل المشروع. ما كاينش تشغيل shell ولا توسيع للمتغيّرات.
- كرّر `--map` باش تخيّر بزاف متغيّرات. مع `--apply`، CLI تقرا الملف من جديد، تتأكد من تناسق هاذ القراءة وقت الكتابة وتستعمل القيم الموجودة في هاذ التشغيل. معاينة سابقة ما تحجزش نسخة الملف.
- قيمة مساوية في الوجهة تقدر تتعاود استعمالها. قيمة مختلفة توقف الاستيراد. فشل في الشبكة في وسط بزاف عمليات إنشاء يقدر يخلّي جزء من المعلَمات في SSM. راجع `list` و`audit` قبل ما تعاود. الملف الأصلي يبقى سليم.
- صدّر غير إذا البرنامج يتطلب بيانات في الديسك. `vaultcenter -w equipe -p editor export .env.local --confirm` ينشئ ملف نص عادي جديد في مجلّد المشروع، بصلاحية `0600` في Unix. الملفات الموجودة ما تتعوّضش. راجع صلاحيات المجلّد وقواعد الاستثناء تاع Git.

## صرّح وشغّل {#autorizar-e-executar}

راجع الملف التنفيذي والمجلّد والسكريبتات والتبعيات. استعمل مسار مطلق كل ما كان ممكن. الموافقة على مدير حزم تعطي كذلك وصول للكود اللي يشغّلو. المُعامِلات تدخل في التسجيل المحلي وما لازمش تحمل أسرار أبدًا.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

الموافقة تطلب كلمة السر وتأكيد في الطرفية. تدوم 60 دقيقة افتراضيًا، من 1 حتى 1440 دقيقة. الاستدعاء لازم يعاود الأمر والمُعامِلات بالضبط بعد `--`. النواة تتأكد من المراجعة والمجلّد والروابط وSHA-256 تاع الملف التنفيذي. السكريبتات اللي يحمّلها مفسّر والتبعيات تبقى تحت مسؤوليتك.

كي التدفقات الثلاثة تكون مربوطة بطرفية تفاعلية، البرنامج يستقبل هاذ الطرفية. إذا تدفق واحد محوّل، يسري الوضع المقيّد تاع [الوكلاء](agents.md)، بلا إدخال ولا إخراج وبحد خمس دقايق. الأمر `run` يرجّع كود خروج البرنامج كي يكون بين 0 و255.

## بدّل المفتاح والقى المستهلكين {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

استعمل الأرقام الحقيقية من السجل. الاسترجاع ينشئ إصدار آخر في SSM. الخدمة ما تعطيش تبديل شرطي ذرّي بين التحقق والكتابة. كي يكون عدم تطابق ولا فشل، راجع السجل قبل ما تعاود. تحديث المعلَم ما ينشئش ولا يلغي بيانات الاعتماد عند المزود الخارجي.

التشخيص يقارن المعلَمات المتوفرة بآخر تشغيل سجّلو VaultCenter. المفتاح الجديد يوصل للبرنامج غير في التشغيل الجاي. `doctor` يخرج بـ 0 كي يكون كلش محدّث، وبـ 2 إذا كاين أسماء ناقصة ولا إصدارات قديمة، وبـ 1 إذا فشل الاستعلام.

## انقل المراجع غير {#transportar-apenas-referencias}

باش تنشئ `vault.toml` جديد في المجلّد الحالي، شغّل `vaultcenter -w equipe -p editor manifest write`. البيان يشمل بيئات المشروع المسجّلة. لمشروع ببيئة وحدة، الملف يقدر يكون هكا.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

راجع حساسية الأسماء والمسارات قبل ما تشارك الملف. ما فيهش قيم ولا مسارات تشغيل محلية ولا أذونات. في جهاز آخر، سجّل المساحة، ادخل لمجلّد المشروع وراجع.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

السطر الثاني يعوّض الروابط المحلية **تاع هاديك البيئة** بالروابط اللي في الملف في هاذ اللحظة. حتى أمر ما يقرا البيان تلقائيًا. راجع المهمة من جديد قبل ما تصرّح بالتشغيل.

## مرجع الأوامر {#referencia-de-comandos}

الخيارات اللي تسري على كل الأوامر:

| الخيار | الأثر |
| --- | --- |
| `-w`, `--workspace` | يخيّر الخزنة. بلاه، تسري الخزنة المحلية. في AWS والعرض التجريبي، الاختيار دايمًا صريح. |
| `-p`, `--project` | مشروع مسجّل في VaultCenter. |
| `-e`, `--env` | بيئة المشروع. الافتراضي `dev`. |
| `--json` | سطر JSON واحد لكل نتيجة، للسكريبتات. |

| الأمر | واش يدير |
| --- | --- |
| `demo` | يجهّز العرض التجريبي المعزول، بلا الوصول لـ AWS. |
| `profiles` | يعرض بروفايلات AWS CLI المحلية. |
| `login --profile P --region R [--sso]` | يفتح مصادقة البروفايل في المتصفح. |
| `identify --profile P --region R` | يتأكد عبر STS من حساب البروفايل. |
| `workspaces` | يعرض الخزن المسجّلة. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | يربط خزنة `-w` بحساب ومنطقة وبادئة، بعد ما يتحقق من الجلسة. |
| `list` | يعرض غير البيانات الوصفية تاع المفاتيح. |
| `compare --confirm` | يقارن في الذاكرة حتى 60 مفتاح مربوط ويبيّن غير المسارات المكرّرة. |
| `save CAMINHO [--expected-version N] [--stdin]` | ينشئ مفتاح ولا يحفظ إصدار جديد. يقرا القيمة بلا صدى. |
| `history CAMINHO` | يعرض الإصدارات، بلا القيم. |
| `restore CAMINHO --version N --expected-version M --confirm` | ينسخ إصدار قديم كإصدار جديد. |
| `projects` | يعرض المشاريع والروابط. |
| `init` | يسجّل المجلّد الحالي لـ `-w` و`-p` و`-e`. |
| `bind NOME=/caminho... [--replace]` | يزيد روابط. التغييرات تلغي أذونات البيئة. |
| `unbind NOME...` | يمسح الرابط المحلي بلا ما يمسح المفتاح. |
| `manifest write` / `manifest apply [--confirm]` | يكتب ولا يطبّق `vault.toml` تاع المجلّد الحالي. |
| `scan` | يعرض ملفات `.env` في المجلّد الحالي، بلا ما يفتحها. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | يبيّن معاينة الاستيراد. يكتب غير مع `--map` و`--apply`. |
| `doctor` | يشير للأسماء الناقصة والإصدارات القديمة. يخرج بـ 2 إذا كاين معلّقات. |
| `export ARQUIVO --confirm` | يكتب القيم بنص عادي في ملف جديد، بصلاحية مقيّدة. |
| `backup ARQUIVO` | ينشئ نسخة مشفّرة من كل إصدارات الخزنة المحلية. |
| `recover ARQUIVO` | يسترجع نسخة في خزنة محلية فارغة. |
| `approve [--ttl-minutes N] -- COMANDO...` | يصرّح بأمر بالضبط، من 1 حتى 1440 دقيقة (60 افتراضيًا). |
| `revoke -- COMANDO...` | يلغي الإذن تاع أمر بالضبط. |
| `run -- COMANDO...` | يشغّل مهمة مصرّح بيها. |
| `audit` | يبيّن الأحداث المحلية، بلا قيم. |
| `request NOME` | يسجّل طلب في النشاط المحلي، بلا ما يعطي وصول. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | يشغّل خادم MCP عبر stdio. شوف [الوكلاء وMCP](agents.md). |

كل أمر يقبل `--help` بالوصف الكامل للخيارات.
