---
title: الطرفية
---

# VaultCenter عالطرفية

الملف التنفيذي `vaultcenter` بيستخدم نفس الكتالوج وكلمة المرور والروابط تبع تطبيق سطح المكتب. بدون `-w`، الوجهة هي الخزنة المحلية. للعمليات المحمية، كلمة المرور بتنقرا من الطرفية بدون صدى. أول استخدام محمي بيسمح لك تضبط كلمة المرور. البيانات الوصفية وتنفيذ المهام اللي إلها تفويض ساري بيضلوا متاحين والنافذة مقفولة.

الحزمة الكاملة فيها برنامجين اختياريين. استخدم [`vaultcenter-rotate`](rotation.md) لمعالجة السياسات الموافَق عليها من قبل وإدارة حساب خدمة OpenAI. واستخدم [`vaultcenter-session`](temporary-sessions.md) لتفوّض مهمة ببيانات اعتماد AWS مؤقتة. بحزم RPM وDEB، هالبرامج بتكون بـ`/usr/lib/vaultcenter/bin`.

## الخزنة المحلية {#cofre-local}

شغّل بمجلد المشروع. النسخة بتشمل كل إصدارات المفاتيح المحلية. اختار ملف جديد برّا المشروع.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

بتثبيت خزنته فاضية، استخدم `vaultcenter recover "$HOME/VaultCenter.vcbackup"`. راجع [دليل الاسترداد](local-vault.md) قبل ما تنتقل لكمبيوتر تاني.

## التجربة بدون حساب AWS {#teste-sem-conta-aws}

بجذر المستودع، ثبّت الـ CLI بـRust المستقر.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

الملف الشخصي `demo` بيحفظ بس إصدارات وبيانات وهمية. الأمر `simular` بيحدّث الإصدار المستهلَك بدون ما يشغّل عملية. العرض التجريبي بيتجاهل مدخل `save` وبيرفض قراءة ملفات الأسرار وتصديرها.

كل أمر بيقبل `--help`. استخدم `--json` لسطر JSON واحد لكل نتيجة. البيئة الافتراضية هي `dev`. اختار حسابات AWS والعرض التجريبي بشكل صريح بـ`-w` والمشروع بـ`-p`. المجلد الحالي ما بيحدّد حساب لحاله أبداً.

## ربط حساب {#conectar-uma-conta}

الأمثلة الجاية بتستخدم أسماء وهمية. اضبط ملف شخصي بـAWS CLI v2 بأقل صلاحيات لبادئتك. استخدم `--sso` مع IAM Identity Center. شيل هالخيار إذا الملف بيستخدم `aws login`. عرّف `ACCOUNT_ID` بالـ12 رقم تبع الحساب المتوقع وقارن مع نتيجة `identify` قبل ما توصّل.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter بيتحقق من الهوية عبر STS وبيحصر المراجع بالبادئة المختارة. ملف AWS الشخصي وسياسة IAM لازم يلتزموا بهالفصل كمان. استخدم مساحات مختلفة للحسابات الشخصية والشركات والبيئات اللي بتحتاج مستويات وصول مختلفة.

## إنشاء مفتاح ومشاركته {#criar-e-compartilhar-uma-chave}

الأمر `save` بيطلب القيمة بدون صدى. ما تحط السر بالوسائط. مع `--stdin`، مرّر القيمة مباشرة عبر قناة خاصة من عملية تانية. القارئ بيشيل نهاية السطر الأخيرة وبيقبل لحد 4096 بايت. الإنشاء العادي بيفشل إذا المسار موجود أصلاً.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

جوّا مجلد كل مشروع، استخدم `init` مرة وحدة لكل بيئة. تحت، الكتلة الأولى بتخص مجلد المحرّر والتانية بتخص مجلد المفهرِس.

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

التطبيقات بتقدر تستخدم أسماء مختلفة لنفس المعامل. `bind` بيدمج المراجع. لتغيّر مسار رابط موجود، راجع المصدر واستخدم `bind --replace NOME=/caminho`. ولتشيل الرابط المحلي بس، استخدم `unbind NOME`. تغيير المجلد أو الروابط بيبطّل تفويضات التنفيذ لهديك البيئة.

لتتحقق من مكرر محفوظ أصلاً بمسارات مختلفة، استخدم `vaultcenter -w equipe compare --confirm`. التأكيد بيفوّض قراءة غير مشفّرة للحد 60 معامل مربوط بهالحساب. المقارنة بتصير بالذاكرة وبترجّع بس مجموعات المسارات المتساوية. ما في مرجع بينبدّل تلقائياً.

## الاستيراد والتصدير {#importar-e-exportar}

بجذر المشروع، استخدم `scan` لتعرض أسماء الملفات المحلية، و`import` بدون `--apply` لتقرا المعاينة. راجع الأسماء ومؤشرات البيانات الحساسة والمكرر. التصنيف حسب الاسم هو مساعدة للمراجعة.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- القارئ بيقبل ملفات عادية UTF-8 لحد 1 MiB، وبحد أقصى 512 متغيّر، بصيغ `.env` و`.env.sufixo` و`nome.env`. الاستيراد بيتطلب ملف جوّا المشروع. ما في تنفيذ shell ولا توسيع متغيّرات.
- كرّر `--map` لتختار عدّة متغيّرات. مع `--apply`، الـ CLI بتقرا الملف من جديد، وبتتأكد من اتساق هالقراءة أثناء الكتابة، وبتستخدم القيم الموجودة بهالتنفيذ. معاينة سابقة ما بتحجز نسخة الملف.
- القيمة المتساوية بالوجهة ممكن إعادة استخدامها. القيمة المختلفة بتمنع الاستيراد. فشل شبكة بنص عدّة عمليات إنشاء ممكن يخلّي جزء من المعاملات بـSSM. تأكد من `list` و`audit` قبل ما تعيد. الملف الأصلي بيضل سليم.
- ما تصدّر إلا إذا البرنامج بيطلب البيانات عالقرص. `vaultcenter -w equipe -p editor export .env.local --confirm` بينشئ ملف نص عادي جديد بمجلد المشروع، بصلاحية `0600` على Unix. الملفات الموجودة ما بتنستبدل. تأكد من صلاحيات المجلد وقواعد الاستثناء بـGit.

## التفويض والتشغيل {#autorizar-e-executar}

راجع الملف التنفيذي والمجلد والسكربتات والاعتماديات. استخدم مسار مطلق إذا أمكن. الموافقة على مدير حزم بتعطي كمان وصول للشيفرة اللي بيشغّلها. الوسائط جزء من السجل المحلي وما لازم تحتوي أسرار أبداً.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

الموافقة بتطلب كلمة المرور وتأكيد بالطرفية. بتسري 60 دقيقة افتراضياً، من 1 لـ1440 دقيقة. لازم الاستدعاء يكرّر الأمر والوسائط بالضبط بعد `--`. النواة بتتحقق من المراجعة والمجلد والروابط وSHA-256 للملف التنفيذي. السكربتات اللي بيحمّلها مفسّر والاعتماديات بتضل مسؤوليتك.

لما التدفقات التلاتة بتكون موصولة بطرفية تفاعلية، البرنامج بيستلم هالطرفية. وإذا أي تدفق معاد توجيهه، بيسري الوضع المقيّد تبع [الوكلاء](agents.md)، بدون إدخال أو إخراج وبحدّ خمس دقايق. الأمر `run` بيرجّع رمز خروج البرنامج إذا كان بين 0 و255.

## تدوير المفتاح ولقاء المستهلكين {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

استخدم الأرقام الحقيقية من السجل. الاسترجاع بينشئ إصدار تاني بـSSM. الخدمة ما بتوفّر تبديل شرطي ذرّي بين الفحص والكتابة. عند تعارض أو فشل، راجع السجل قبل ما تعيد. تحديث المعامل ما بينشئ ولا بيلغي بيانات الاعتماد عند المزوّد الخارجي.

التشخيص بيقارن المعاملات المتاحة مع آخر تشغيل سجّله VaultCenter. المفتاح الجديد ما بيوصل للبرنامج إلا بالتشغيل الجاي. `doctor` بيخرج بـ0 إذا كل شي محدّث، وبـ2 إذا في أسماء ناقصة أو إصدارات قديمة، وبـ1 إذا فشل الاستعلام.

## نقل المراجع بس {#transportar-apenas-referencias}

لتنشئ `vault.toml` جديد بالمجلد الحالي، شغّل `vaultcenter -w equipe -p editor manifest write`. البيان بيشمل البيئات المسجّلة للمشروع. لمشروع ببيئة وحدة، الملف ممكن يكون هيك.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

راجع حساسية الأسماء والمسارات قبل ما تشارك الملف. هو ما بيشمل قيم ولا مسارات تنفيذ محلية ولا تفويضات. بجهاز تاني، سجّل المساحة وادخل لمجلد المشروع وتحقق.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

السطر التاني بيستبدل الروابط المحلية **لهديك البيئة** باللي موجودة بالملف بهداك الوقت. ولا أمر بيقرا البيان تلقائياً. راجع المهمة من جديد قبل ما تفوّض التنفيذ.

## مرجع الأوامر {#referencia-de-comandos}

خيارات بتسري عكل الأوامر:

| الخيار | الأثر |
| --- | --- |
| `-w`, `--workspace` | بيختار الخزنة. بدونه، بتسري الخزنة المحلية. لـAWS والعرض التجريبي، الاختيار صريح دايماً. |
| `-p`, `--project` | مشروع مسجّل بـVaultCenter. |
| `-e`, `--env` | بيئة المشروع. الافتراضي هو `dev`. |
| `--json` | سطر JSON واحد لكل نتيجة، للسكربتات. |

| الأمر | شو بيعمل |
| --- | --- |
| `demo` | بيجهّز العرض التجريبي المعزول، بدون وصول لـAWS. |
| `profiles` | بيعرض الملفات الشخصية المحلية لـAWS CLI. |
| `login --profile P --region R [--sso]` | بيفتح مصادقة الملف الشخصي بالمتصفح. |
| `identify --profile P --region R` | بيتأكد عبر STS من حساب الملف الشخصي. |
| `workspaces` | بيعرض الخزنات المسجّلة. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | بيربط خزنة `-w` بحساب ومنطقة وبادئة، بعد التحقق من الجلسة. |
| `list` | بيعرض البيانات الوصفية للمفاتيح بس. |
| `compare --confirm` | بيقارن بالذاكرة لحد 60 مفتاح مربوط وبيعرض بس المسارات المكررة. |
| `save CAMINHO [--expected-version N] [--stdin]` | بينشئ مفتاح أو بيحفظ إصدار جديد. بيقرا القيمة بدون صدى. |
| `history CAMINHO` | بيعرض الإصدارات، بدون القيم. |
| `restore CAMINHO --version N --expected-version M --confirm` | بينسخ إصدار قديم كإصدار جديد. |
| `projects` | بيعرض المشاريع والروابط. |
| `init` | بيسجّل المجلد الحالي لـ`-w` و`-p` و`-e`. |
| `bind NOME=/caminho... [--replace]` | بيضيف روابط. التغييرات بتلغي تفويضات البيئة. |
| `unbind NOME...` | بيشيل الرابط المحلي بدون ما يمسح المفتاح. |
| `manifest write` / `manifest apply [--confirm]` | بيكتب أو بيطبّق `vault.toml` للمجلد الحالي. |
| `scan` | بيعرض ملفات `.env` بالمجلد الحالي، بدون ما يفتحها. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | بيعرض معاينة الاستيراد. ما بيكتب إلا مع `--map` و`--apply`. |
| `doctor` | بيدلّ عالأسماء الناقصة والإصدارات القديمة. بيخرج بـ2 إذا في معلّقات. |
| `export ARQUIVO --confirm` | بيكتب القيم بنص عادي بملف جديد، بصلاحية مقيّدة. |
| `backup ARQUIVO` | بينشئ نسخة مشفّرة من كل إصدارات الخزنة المحلية. |
| `recover ARQUIVO` | بيسترجع نسخة بخزنة محلية فاضية. |
| `approve [--ttl-minutes N] -- COMANDO...` | بيفوّض أمر بالضبط، من 1 لـ1440 دقيقة (60 افتراضياً). |
| `revoke -- COMANDO...` | بيلغي تفويض أمر بالضبط. |
| `run -- COMANDO...` | بينفّذ مهمة مفوَّضة. |
| `audit` | بيعرض الأحداث المحلية، بدون قيم. |
| `request NOME` | بيسجّل طلب بالنشاط المحلي، بدون ما يمنح وصول. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | بيشغّل خادم MCP عبر stdio. شوف [الوكلاء وMCP](agents.md). |

كل أمر بيقبل `--help` مع الوصف الكامل للخيارات.
