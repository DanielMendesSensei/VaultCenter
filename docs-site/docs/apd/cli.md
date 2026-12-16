---
title: الطرفية
---

# VaultCenter في الطرفية

الملف التنفيذي `vaultcenter` بستخدم نفس الفهرس وكلمة السر والروابط بتاعة تطبيق سطح المكتب. لو ما كتبت `-w`، الوجهة هي الخزنة المحلية. في العمليات المحمية، كلمة السر بتتقرا من الطرفية من غير ما تظهر. أول استخدام محمي بخليك تضبط كلمة السر. البيانات الوصفية وتشغيل المهام الليها إذن ساري بتفضل متوفّرة والنافذة مقفولة.

الحزمة الكاملة فيها برنامجين اختياريين. استخدم [`vaultcenter-rotate`](rotation.md) عشان تعالج سياسات اتوافق عليها من قبل وتدير حساب خدمة OpenAI. استخدم [`vaultcenter-session`](temporary-sessions.md) عشان تسمح لمهمة ببيانات اعتماد AWS مؤقتة. في حزم RPM وDEB، البرنامجين دي بفضلوا في `/usr/lib/vaultcenter/bin`.

## الخزنة المحلية {#cofre-local}

شغّل في مجلد المشروع. النسخة بتشمل كل إصدارات المفاتيح المحلية. اختار ملف جديد برة المشروع.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

في تثبيت خزنتو فاضية، استخدم `vaultcenter recover "$HOME/VaultCenter.vcbackup"`. راجع [دليل الاسترجاع](local-vault.md) قبل ما تنقل لكمبيوتر تاني.

## جرّب من غير حساب AWS {#teste-sem-conta-aws}

في جذر المستودع، ثبّت واجهة الأوامر بـ Rust المستقر.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

بروفايل `demo` بحفظ إصدارات وبيانات وهمية بس. الأمر `simular` بحدّث الإصدار المستهلَك من غير ما يبدأ عملية. العرض التجريبي بتجاهل إدخال `save` وبرفض قراءة وتصدير ملفات الأسرار.

كل أمر بقبل `--help`. استخدم `--json` عشان تاخد سطر JSON واحد لكل نتيجة. البيئة الافتراضية `dev`. اختار حسابات AWS والعرض التجريبي صراحةً بـ `-w` والمشروع بـ `-p`. المجلد الحالي ما بحدّد حساب براهو أبدًا.

## اربط حساب {#conectar-uma-conta}

الأمثلة الجاية بتستخدم أسماء وهمية. اضبط بروفايل في AWS CLI v2 بأقل صلاحيات لبادئتك. استخدم `--sso` مع IAM Identity Center. شيل الخيار دا لو البروفايل بستخدم `aws login`. عرّف `ACCOUNT_ID` بالـ 12 رقم بتاعة الحساب المتوقّع وقارنو بنتيجة `identify` قبل ما تربط.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter بتحقق من الهوية في STS وبحصر المراجع في البادئة المختارة. بروفايل AWS وسياسة IAM لازم يتبعوا الفصل دا كمان. استخدم مساحات مختلفة للحسابات الشخصية والشركات والبيئات البتطلب مستويات وصول مختلفة.

## اعمل مفتاح وشاركو {#criar-e-compartilhar-uma-chave}

الأمر `save` بطلب القيمة من غير ما تظهر. ما تحط السر في المُعامِلات. مع `--stdin`، ادي القيمة مباشرةً عن طريق قناة خاصة من عملية تانية. القارئ بشيل نهاية السطر الأخيرة وبقبل لحد 4096 بايت. الإنشاء العادي بفشل لو المسار موجود من قبل.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

جوة مجلد كل مشروع، استخدم `init` مرة واحدة لكل بيئة. تحت، البلوك الأول بنطبّق على مجلد المحرّر والتاني على مجلد المفهرس.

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

التطبيقات بقدروا يستخدموا أسماء مختلفة لنفس المعلَمة. `bind` بدمج المراجع. عشان تغيّر مسار رابط موجود، راجع المصدر واستخدم `bind --replace NOME=/caminho`. عشان تشيل الرابط المحلي بس، استخدم `unbind NOME`. تغيير المجلد أو الروابط بلغي أذونات التشغيل في البيئة دي.

عشان تفحص مكرّرات محفوظة من قبل في مسارات مختلفة، استخدم `vaultcenter -w equipe compare --confirm`. التأكيد بسمح بقراءة مفكوكة التشفير للحد 60 معلَمة مربوطة في الحساب دا. المقارنة بتتم في الذاكرة وبترجّع مجموعات المسارات المتطابقة بس. ما في مرجع بتبدّل تلقائي.

## الاستيراد والتصدير {#importar-e-exportar}

في جذر المشروع، استخدم `scan` عشان تعرض أسماء الملفات المحلية، و`import` من غير `--apply` عشان تقرا المعاينة. راجع الأسماء ومؤشرات البيانات الحساسة والمكرّر. التصنيف حسب الاسم مساعدة للمراجعة.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- القارئ بقبل ملفات عادية UTF-8 لحد 1 MiB، فيها لحد 512 متغيّر، بالصيغ `.env` و`.env.sufixo` و`nome.env`. الاستيراد بشترط ملف جوة المشروع. ما في تشغيل shell ولا توسيع متغيّرات.
- كرّر `--map` عشان تختار متغيّرات كتيرة. مع `--apply`، واجهة الأوامر بتقرا الملف تاني، وبتتأكد من اتساق القراءة دي وقت الكتابة، وبتستخدم القيم الموجودة في التشغيل دا. المعاينة القديمة ما بتحجز إصدار الملف.
- القيمة المطابقة في الوجهة ممكن تتستخدم تاني. القيمة المختلفة بتمنع الاستيراد. فشل الشبكة في نص عدّة عمليات إنشاء ممكن يخلّي جزء من المعلَمات في SSM. راجع `list` و`audit` قبل ما تعيد. الملف الأصلي بفضل سليم.
- صدّر لو البرنامج بحتاج بيانات في القرص بس. `vaultcenter -w equipe -p editor export .env.local --confirm` بعمل ملف نص صريح جديد في مجلد المشروع، بوضع `0600` في Unix. الملفات الموجودة ما بتتستبدل. راجع أذونات المجلد وقواعد الاستبعاد في Git.

## اسمح وشغّل {#autorizar-e-executar}

راجع الملف التنفيذي والمجلد والسكربتات والاعتماديات. استخدم مسار مطلق لو ممكن. الموافقة على مدير حزم بتدي كمان وصول للكود البشغّلو. المُعامِلات جزء من التسجيل المحلي وما لازم تحتوي أسرار أبدًا.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

الموافقة بتطلب كلمة السر وتأكيد في الطرفية. بتسري لمدة 60 دقيقة افتراضيًا، من 1 لـ 1440 دقيقة. النداء لازم يكرّر الأمر والمُعامِلات بالضبط بعد `--`. النواة بتتحقق من المراجعة والمجلد والروابط وSHA-256 للملف التنفيذي. السكربتات البيحمّلها مفسّر والاعتماديات بتفضل مسؤوليتك.

لما تكون المجاري التلاتة متصلة بطرفية تفاعلية، البرنامج بستلم الطرفية دي. لو أي مجرى اتحوّل، بسري الوضع المقيّد بتاع [الوكلاء](agents.md)، من غير إدخال أو إخراج وبحدّ خمس دقايق. الأمر `run` برجّع رمز خروج البرنامج لو كان بين 0 و255.

## بدّل المفتاح ودوّر على المستهلكين {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

استخدم الأرقام الحقيقية من السجل. الاسترجاع بعمل إصدار تاني في SSM. الخدمة ما بتوفّر تبديل شرطي ذرّي بين الفحص والكتابة. لو في اختلاف أو فشل، راجع السجل قبل ما تعيد. تحديث المعلَمة ما بنشئ ولا بلغي بيانات الاعتماد في المزوّد الخارجي.

الفحص بقارن المعلَمات المتوفّرة بآخر تشغيل سجّلو VaultCenter. المفتاح الجديد بوصل للبرنامج في البدء الجاي بس. `doctor` بطلع بـ 0 لما يكون كل حاجة تمام، و2 لو في أسماء مفقودة أو إصدارات قديمة، و1 لو الاستعلام فشل.

## انقل المراجع بس {#transportar-apenas-referencias}

عشان تعمل `vault.toml` جديد في المجلد الحالي، شغّل `vaultcenter -w equipe -p editor manifest write`. البيان بشمل بيئات المشروع المسجّلة. لمشروع ببيئة واحدة، الملف ممكن يكون كدا.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

راجع حساسية الأسماء والمسارات قبل ما تشارك الملف. ما بشمل قيم أو مسارات تشغيل محلية أو أذونات. في جهاز تاني، سجّل المساحة، وادخل مجلد المشروع واعمل الفحص.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

السطر التاني بستبدل الروابط المحلية **لتلك البيئة** بالموجودة في الملف في اللحظة دي. ما في أمر بقرا البيان تلقائي. راجع المهمة تاني قبل ما تسمح بالتشغيل.

## مرجع الأوامر {#referencia-de-comandos}

خيارات بتسري على كل الأوامر:

| الخيار | الأثر |
| --- | --- |
| `-w`, `--workspace` | بختار الخزنة. من غيرو، بسري الخزنة المحلية. لـ AWS والعرض التجريبي، الاختيار دايمًا صريح. |
| `-p`, `--project` | مشروع مسجّل في VaultCenter. |
| `-e`, `--env` | بيئة المشروع. الافتراضي `dev`. |
| `--json` | سطر JSON واحد لكل نتيجة، للسكربتات. |

| الأمر | شنو بعمل |
| --- | --- |
| `demo` | بجهّز العرض التجريبي المعزول، من غير وصول لـ AWS. |
| `profiles` | بعرض بروفايلات AWS CLI المحلية. |
| `login --profile P --region R [--sso]` | بفتح مصادقة البروفايل في المتصفح. |
| `identify --profile P --region R` | بتأكد من حساب البروفايل عن طريق STS. |
| `workspaces` | بعرض الخزن المسجّلة. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | بربط خزنة `-w` بحساب ومنطقة وبادئة، بعد التحقق من الجلسة. |
| `list` | بعرض البيانات الوصفية للمفاتيح بس. |
| `compare --confirm` | بقارن في الذاكرة لحد 60 مفتاح مربوط وبعرض المسارات المكرّرة بس. |
| `save CAMINHO [--expected-version N] [--stdin]` | بعمل مفتاح أو بحفظ إصدار جديد. بقرا القيمة من غير ما تظهر. |
| `history CAMINHO` | بعرض الإصدارات، من غير القيم. |
| `restore CAMINHO --version N --expected-version M --confirm` | بنسخ إصدار قديم كإصدار جديد. |
| `projects` | بعرض المشاريع والروابط. |
| `init` | بسجّل المجلد الحالي لـ `-w` و`-p` و`-e`. |
| `bind NOME=/caminho... [--replace]` | بضيف روابط. التغييرات بتلغي أذونات البيئة. |
| `unbind NOME...` | بشيل الرابط المحلي من غير ما يمسح المفتاح. |
| `manifest write` / `manifest apply [--confirm]` | بكتب أو بطبّق `vault.toml` في المجلد الحالي. |
| `scan` | بعرض ملفات `.env` في المجلد الحالي، من غير ما يفتحها. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | بعرض معاينة الاستيراد. ما بكتب إلا مع `--map` و`--apply`. |
| `doctor` | بحدد الأسماء المفقودة والإصدارات القديمة. بطلع بـ 2 لو في حاجات معلّقة. |
| `export ARQUIVO --confirm` | بكتب القيم كنص صريح في ملف جديد، بإذن مقيّد. |
| `backup ARQUIVO` | بعمل نسخة مشفّرة من كل إصدارات الخزنة المحلية. |
| `recover ARQUIVO` | بسترجع نسخة في خزنة محلية فاضية. |
| `approve [--ttl-minutes N] -- COMANDO...` | بسمح لأمر محدّد بالضبط، من 1 لـ 1440 دقيقة (60 افتراضيًا). |
| `revoke -- COMANDO...` | بلغي إذن أمر محدّد بالضبط. |
| `run -- COMANDO...` | بشغّل مهمة مسموح بيها. |
| `audit` | بعرض الأحداث المحلية، من غير قيم. |
| `request NOME` | بسجّل طلب في النشاط المحلي، من غير ما يدي وصول. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | بشغّل خادم MCP عبر stdio. شوف [الوكلاء وMCP](agents.md). |

كل أمر بقبل `--help` مع الوصف الكامل للخيارات.
