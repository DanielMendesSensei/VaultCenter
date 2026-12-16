---
title: الترمنال
---

# VaultCenter في الترمنال

الملف التنفيذي `vaultcenter` بيستخدم نفس الكتالوج والباسورد والربط بتوع سطح المكتب. من غير `-w`، الوجهة هي الخزنة المحلية. في العمليات المحمية، الباسورد بيتقرا من الترمنال من غير ما يظهر على الشاشة. أول استخدام محمي بيسمحلك تظبط الباسورد. والبيانات الوصفية وتنفيذ المهام اللي ليها تصريح ساري بيفضلوا متاحين والنافذة مقفولة.

الحزمة الكاملة فيها برنامجين اختياريين. استخدم [`vaultcenter-rotate`](rotation.md) لمعالجة سياسات اتوافق عليها بالفعل وإدارة حساب خدمة OpenAI. واستخدم [`vaultcenter-session`](temporary-sessions.md) عشان تصرّح بمهمة ببيانات اعتماد AWS مؤقتة. في حزم RPM وDEB، البرنامجين دول موجودين في `/usr/lib/vaultcenter/bin`.

## الخزنة المحلية {#cofre-local}

شغّل الأوامر في مجلد المشروع. النسخة بتشمل كل نسخ المفاتيح المحلية. اختار ملف جديد بره المشروع.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

في تثبيت خزنته فاضية، استخدم `vaultcenter recover "$HOME/VaultCenter.vcbackup"`. راجع [دليل الاسترجاع](local-vault.md) قبل ما تغيّر الجهاز.

## جرّب من غير حساب AWS {#teste-sem-conta-aws}

في جذر المستودع، ثبّت أداة سطر الأوامر بـ Rust المستقر.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

بروفايل `demo` بيحفظ نسخ وبيانات وهمية بس. الأمر `simular` بيحدّث النسخة المستهلكة من غير ما يشغّل عملية. الديمو بيتجاهل مدخل `save` وبيرفض قراءة وتصدير ملفات الأسرار.

كل أمر بيقبل `--help`. استخدم `--json` عشان تاخد سطر JSON واحد لكل نتيجة. البيئة الافتراضية `dev`. اختار حسابات AWS والديمو صراحةً بـ `-w` والمشروع بـ `-p`. المجلد الحالي عمره ما بيحدد حساب لوحده.

## وصّل حساب {#conectar-uma-conta}

الأمثلة اللي جاية بتستخدم أسماء وهمية. ظبط بروفايل في AWS CLI v2 بأقل صلاحيات لبادئتك. استخدم `--sso` مع IAM Identity Center. شيل الخيار ده لو البروفايل بيستخدم `aws login`. عرّف `ACCOUNT_ID` بالـ 12 رقم بتوع الحساب المتوقع وقارنه بنتيجة `identify` قبل ما توصّل.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter بيتحقق من الهوية في STS وبيقيّد المراجع بالبادئة المختارة. بروفايل AWS وسياسة IAM لازم يلتزموا بالفصل ده كمان. استخدم مساحات مختلفة للحسابات الشخصية والشركات والبيئات اللي بتتطلب مستويات وصول مختلفة.

## اعمل مفتاح وشاركه {#criar-e-compartilhar-uma-chave}

الأمر `save` بيطلب القيمة من غير ما تظهر. متحطش السر في المعاملات. مع `--stdin`، ادّي القيمة مباشرةً من قناة خاصة من عملية تانية. القارئ بيشيل فاصل السطر الأخير وبيقبل لحد 4096 بايت. الإنشاء العادي بيفشل لو المسار موجود.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

جوه مجلد كل مشروع، استخدم `init` مرة واحدة لكل بيئة. تحت، الكتلة الأولى بتخص مجلد المحرّر والتانية بتخص مجلد المفهرس.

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

التطبيقات ممكن تستخدم أسماء مختلفة لنفس المعامل. `bind` بيدمج المراجع. عشان تغيّر مسار ربط موجود، راجع المصدر واستخدم `bind --replace NOME=/caminho`. وعشان تشيل الربط المحلي بس، استخدم `unbind NOME`. تغيير في المجلد أو الربط بيبطّل تصاريح التنفيذ لتلك البيئة.

عشان تفحص مكرّرات محفوظة بالفعل في مسارات مختلفة، استخدم `vaultcenter -w equipe compare --confirm`. التأكيد بيصرّح بقراءة مفكوكة التشفير لحد 60 معامل مربوط في الحساب ده. المقارنة بتحصل في الذاكرة وبترجّع مجموعات المسارات المتطابقة بس. مفيش مرجع بيتبدّل أوتوماتيك.

## الاستيراد والتصدير {#importar-e-exportar}

في جذر المشروع، استخدم `scan` عشان تعرض أسماء الملفات المحلية و`import` من غير `--apply` عشان تقرا المعاينة. راجع الأسماء ومؤشرات البيانات الحساسة والمكرّرات. التصنيف بالاسم مجرد مساعدة للمراجعة.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- القارئ بيقبل ملفات عادية UTF-8 لحد 1 ميبي بايت، بحد أقصى 512 متغيّر، بالصيغ `.env` و`.env.sufixo` و`nome.env`. الاستيراد بيتطلب ملف جوه المشروع. مفيش تنفيذ shell ولا توسيع متغيّرات.
- كرّر `--map` عشان تختار متغيّرات كتير. مع `--apply`، أداة سطر الأوامر بتقرا الملف تاني، وبتتأكد من اتساق القراءة دي أثناء الكتابة، وبتستخدم القيم الموجودة في التنفيذ ده. معاينة سابقة مبتحجزش نسخة الملف.
- القيمة المتطابقة في الوجهة ممكن يتعاد استخدامها. القيمة المختلفة بتمنع الاستيراد. فشل شبكة في نص عدة عمليات إنشاء ممكن يسيب جزء من المعاملات في SSM. اتأكد من `list` و`audit` قبل ما تعيد. الملف الأصلي بيفضل سليم.
- صدّر بس لو البرنامج بيتطلب بيانات على القرص. `vaultcenter -w equipe -p editor export .env.local --confirm` بيعمل ملف جديد بنص عادي في مجلد المشروع، بصلاحية `0600` على Unix. الملفات الموجودة مبتتبدّلش. اتأكد من صلاحيات المجلد وقواعد استبعاد Git.

## صرّح وشغّل {#autorizar-e-executar}

راجع الملف التنفيذي والمجلد والسكريبتات والاعتماديات. استخدم مسار مطلق لو أمكن. الموافقة على مدير حزم بتدّي كمان وصول للكود اللي هيشغّله. المعاملات جزء من التسجيل المحلي ولازم متحتويش على أسرار أبدًا.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

الموافقة بتطلب الباسورد وتأكيد في الترمنال. بتسري 60 دقيقة افتراضيًا، من 1 لـ 1440 دقيقة. النداء لازم يكرّر الأمر والمعاملات بالظبط بعد `--`. النواة بتتحقق من المراجعة والمجلد والربط وSHA-256 للملف التنفيذي. السكريبتات اللي بيحمّلها مفسّر والاعتماديات بتفضل مسؤوليتك.

لما التدفقات التلاتة تكون متوصّلة بترمنال تفاعلي، البرنامج بيستلم الترمنال ده. لو أي تدفق متحوّل، بيسري النمط المقيّد بتاع [الوكلاء](agents.md)، من غير دخل أو خرج وبحد خمس دقايق. الأمر `run` بيرجّع كود خروج البرنامج لما يكون بين 0 و255.

## غيّر المفتاح وادوّر على المستهلكين {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

استخدم الأرقام الحقيقية من السجل. الاسترجاع بيعمل نسخة تانية في SSM. الخدمة مبتوفّرش تبديل مشروط ذرّي بين الفحص والكتابة. لو حصل اختلاف أو فشل، راجع السجل قبل ما تعيد. تحديث المعامل مبيعملش ولا بيلغي بيانات الاعتماد عند المزوّد الخارجي.

التشخيص بيقارن المعاملات المتاحة بآخر تشغيل سجّله VaultCenter. المفتاح الجديد مبيوصلش للبرنامج غير في التشغيل الجاي. `doctor` بيخرج بـ 0 لما كله محدّث، و2 لو فيه أسماء ناقصة أو نسخ قديمة، و1 لو الاستعلام فشل.

## انقل المراجع بس {#transportar-apenas-referencias}

عشان تعمل `vault.toml` جديد في المجلد الحالي، شغّل `vaultcenter -w equipe -p editor manifest write`. البيان بيشمل البيئات المسجّلة للمشروع. ولمشروع ببيئة واحدة، الملف ممكن يبقى كده.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

راجع حساسية الأسماء والمسارات قبل ما تشارك الملف. هو مبيشملش قيم ولا مسارات تنفيذ محلية ولا تصاريح. على جهاز تاني، سجّل المساحة، وادخل مجلد المشروع، وافحص.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

السطر التاني بيستبدل الربط المحلي **لتلك البيئة** بالموجود في الملف في اللحظة دي. ولا أمر بيقرا البيان أوتوماتيك. راجع المهمة تاني قبل ما تصرّح بالتنفيذ.

## مرجع الأوامر {#referencia-de-comandos}

خيارات بتسري على كل الأوامر:

| الخيار | الأثر |
| --- | --- |
| `-w`, `--workspace` | بيختار الخزنة. من غيره، بتسري الخزنة المحلية. لـ AWS والديمو، الاختيار صريح دايمًا. |
| `-p`, `--project` | مشروع متسجّل في VaultCenter. |
| `-e`, `--env` | بيئة المشروع. الافتراضي `dev`. |
| `--json` | سطر JSON واحد لكل نتيجة، للسكريبتات. |

| الأمر | بيعمل إيه |
| --- | --- |
| `demo` | بيجهّز الديمو المعزول، من غير ما يوصل لـ AWS. |
| `profiles` | بيعرض بروفايلات AWS CLI المحلية. |
| `login --profile P --region R [--sso]` | بيفتح مصادقة البروفايل في المتصفح. |
| `identify --profile P --region R` | بيتأكد من حساب البروفايل عن طريق STS. |
| `workspaces` | بيعرض الخزن المسجّلة. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | بيربط خزنة `-w` بحساب وريجن وبادئة، بعد ما يتحقق من الجلسة. |
| `list` | بيعرض البيانات الوصفية للمفاتيح بس. |
| `compare --confirm` | بيقارن في الذاكرة لحد 60 مفتاح مربوط وبيعرض المسارات المكرّرة بس. |
| `save CAMINHO [--expected-version N] [--stdin]` | بيعمل مفتاح أو بيكتب نسخة جديدة. بيقرا القيمة من غير ما تظهر. |
| `history CAMINHO` | بيعرض النسخ، من غير القيم. |
| `restore CAMINHO --version N --expected-version M --confirm` | بينسخ نسخة قديمة كنسخة جديدة. |
| `projects` | بيعرض المشاريع والربط. |
| `init` | بيسجّل المجلد الحالي لـ `-w` و`-p` و`-e`. |
| `bind NOME=/caminho... [--replace]` | بيضيف ربط. التغييرات بتلغي تصاريح البيئة. |
| `unbind NOME...` | بيشيل الربط المحلي من غير ما يمسح المفتاح. |
| `manifest write` / `manifest apply [--confirm]` | بيكتب أو بيطبّق `vault.toml` بتاع المجلد الحالي. |
| `scan` | بيعرض ملفات `.env` في المجلد الحالي، من غير ما يفتحها. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | بيعرض معاينة الاستيراد. مبيكتبش غير مع `--map` و`--apply`. |
| `doctor` | بيشاور على الأسماء الناقصة والنسخ القديمة. بيخرج بـ 2 لو فيه معلّقات. |
| `export ARQUIVO --confirm` | بيكتب القيم بنص عادي في ملف جديد، بصلاحية مقيّدة. |
| `backup ARQUIVO` | بيعمل نسخة مشفّرة من كل نسخ الخزنة المحلية. |
| `recover ARQUIVO` | بيسترجع نسخة في خزنة محلية فاضية. |
| `approve [--ttl-minutes N] -- COMANDO...` | بيصرّح بأمر بالظبط، من 1 لـ 1440 دقيقة (60 افتراضيًا). |
| `revoke -- COMANDO...` | بيلغي تصريح أمر بالظبط. |
| `run -- COMANDO...` | بينفّذ مهمة مصرّح بيها. |
| `audit` | بيعرض الأحداث المحلية، من غير قيم. |
| `request NOME` | بيسجّل طلب في النشاط المحلي، من غير ما يدّي وصول. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | بيشغّل سيرفر MCP عن طريق stdio. شوف [الوكلاء وMCP](agents.md). |

كل أمر بيقبل `--help` بالوصف الكامل للخيارات.
