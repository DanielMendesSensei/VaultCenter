---
title: الطرفية
---

# VaultCenter في الطرفية

يستخدم الملف التنفيذي `vaultcenter` الفهرس وكلمة المرور والروابط نفسها التي يستخدمها سطح المكتب. وبلا `-w` تكون الوجهة هي الخزنة المحلية. وفي العمليات المحمية تُقرأ كلمة المرور من الطرفية من دون صدى. ويتيح أول استخدام محمي ضبط كلمة المرور. وتبقى البيانات الوصفية وتنفيذ المهام ذات الإذن الساري متاحة والنافذة مقفلة.

تتضمن الحزمة الكاملة برنامجين اختياريين. استخدم [`vaultcenter-rotate`](rotation.md) لمعالجة السياسات المعتمدة أصلًا ولإدارة حساب خدمة في OpenAI. واستخدم [`vaultcenter-session`](temporary-sessions.md) للإذن بمهمة ببيانات اعتماد AWS مؤقتة. وفي حزمتي RPM وDEB يقع هذان البرنامجان في `/usr/lib/vaultcenter/bin`.

## الخزنة المحلية {#cofre-local}

نفّذ في مجلد المشروع. تتضمن النسخة جميع إصدارات المفاتيح المحلية. اختر ملفًا جديدًا خارج المشروع.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

في تثبيت خزنته فارغة، استخدم `vaultcenter recover "$HOME/VaultCenter.vcbackup"`. راجع [دليل الاستعادة](local-vault.md) قبل تغيير الحاسوب.

## اختبار بلا حساب AWS {#teste-sem-conta-aws}

في جذر المستودع، ثبّت واجهة سطر الأوامر بـ Rust المستقر.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

يحفظ ملف التعريف `demo` إصدارات وبيانات وهمية فقط. ويحدّث الأمر `simular` الإصدار المستهلَك من دون بدء عملية. ويتجاهل العرض التجريبي مدخل `save` ويرفض قراءة ملفات الأسرار وتصديرها.

يقبل كل أمر `--help`. استخدم `--json` للحصول على سطر JSON واحد لكل نتيجة. والبيئة الافتراضية هي `dev`. حدّد حسابات AWS والعرض التجريبي صراحةً بـ `-w`، وحدّد المشروع بـ `-p`. والمجلد الحالي لا يحدد حسابًا من تلقاء نفسه أبدًا.

## وصل حساب {#conectar-uma-conta}

تستخدم الأمثلة التالية أسماء وهمية. اضبط ملف تعريف في AWS CLI v2 بأقل الأذونات اللازمة لبادئتك. استخدم `--sso` مع IAM Identity Center. واحذف هذا الخيار إذا كان ملف التعريف يستخدم `aws login`. عرّف `ACCOUNT_ID` بالأرقام الاثني عشر للحساب المتوقع وقارنها بنتيجة `identify` قبل الوصل.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

يتحقق VaultCenter من الهوية في STS ويحصر المراجع في البادئة المختارة. ويجب أن يلتزم ملف تعريف AWS وسياسة IAM بهذا الفصل أيضًا. استخدم مساحات مختلفة للحسابات الشخصية والشركات والبيئات التي تتطلب مستويات وصول مختلفة.

## إنشاء مفتاح ومشاركته {#criar-e-compartilhar-uma-chave}

يطلب الأمر `save` القيمة من دون صدى. لا تضع السر في الوسائط. ومع `--stdin` قدّم القيمة مباشرةً عبر قناة خاصة من عملية أخرى. يزيل القارئ فاصل السطر الأخير ويقبل ما يصل إلى 4096 بايت. والإنشاء العادي يفشل إذا كان المسار موجودًا.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

داخل مجلد كل مشروع، استخدم `init` مرة واحدة لكل بيئة. وفيما يلي تنطبق الكتلة الأولى على مجلد المحرّر والثانية على مجلد المفهرس.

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

يمكن للتطبيقات أن تستخدم أسماء مختلفة للمعامل نفسه. ويدمج `bind` المراجع. ولتغيير مسار رابط موجود، راجع المصدر واستخدم `bind --replace NOME=/caminho`. ولإزالة الرابط المحلي فقط، استخدم `unbind NOME`. وأي تغيير في المجلد أو الروابط يبطل أذونات التشغيل لتلك البيئة.

للتحقيق في المكرَّرات المحفوظة أصلًا في مسارات مختلفة، استخدم `vaultcenter -w equipe compare --confirm`. ويأذن التأكيد بقراءة غير مشفّرة لما يصل إلى 60 معاملًا مربوطًا في ذلك الحساب. وتتم المقارنة في الذاكرة وتعيد فقط مجموعات المسارات المتطابقة. ولا يُستبدل أي مرجع تلقائيًا.

## الاستيراد والتصدير {#importar-e-exportar}

في جذر المشروع، استخدم `scan` لسرد أسماء الملفات المحلية، واستخدم `import` بلا `--apply` لقراءة المعاينة. راجع الأسماء ومؤشرات البيانات الحساسة والمكرَّرات. والتصنيف بحسب الاسم مجرد عون للمراجعة.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- يقبل القارئ ملفات عادية بترميز UTF-8 حتى 1 MiB وبما يصل إلى 512 متغيرًا، بالصيغ `.env` و`.env.sufixo` و`nome.env`. ويتطلب الاستيراد ملفًا داخل المشروع. ولا يوجد تنفيذ لـ shell ولا توسيع للمتغيرات.
- كرّر `--map` لاختيار عدة متغيرات. ومع `--apply` تعيد واجهة سطر الأوامر قراءة الملف، وتتحقق من اتساق هذه القراءة أثناء الكتابة، وتستخدم القيم الموجودة في هذا التنفيذ. والمعاينة السابقة لا تحجز إصدار الملف.
- يمكن إعادة استخدام قيمة مطابقة في الوجهة. أما القيمة المختلفة فتمنع الاستيراد. وقد يترك انقطاع الشبكة في منتصف عدة عمليات إنشاء بعض المعاملات في SSM. تحقق من `list` و`audit` قبل التكرار. ويبقى الملف الأصلي سليمًا.
- لا تصدّر إلا إذا كان البرنامج يتطلب بيانات على القرص. الأمر `vaultcenter -w equipe -p editor export .env.local --confirm` ينشئ ملفًا جديدًا بنص عادي في مجلد المشروع، بالوضع `0600` في Unix. ولا تُستبدل الملفات الموجودة. تحقق من أذونات المجلد وقواعد الاستبعاد في Git.

## الإذن والتشغيل {#autorizar-e-executar}

راجع الملف التنفيذي والمجلد والسكربتات والتبعيات. واستخدم مسارًا مطلقًا حيثما أمكن. والموافقة على مدير حزم تعطي أيضًا وصولًا إلى الشيفرة التي يبدؤها. وتشكّل الوسائط جزءًا من التسجيل المحلي، ويجب ألا تحوي أسرارًا أبدًا.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

تطلب الموافقة كلمة المرور وتأكيدًا في الطرفية. وهي سارية 60 دقيقة افتراضيًا، من 1 إلى 1440 دقيقة. ويجب أن يكرر الاستدعاء الأمر والوسائط نفسها بدقة بعد `--`. ويتحقق النواة من المراجعة والمجلد والروابط وSHA-256 للملف التنفيذي. أما السكربتات التي يحمّلها المفسّر والتبعيات فتبقى مسؤوليتك.

عندما تكون المجاري الثلاثة متصلة بطرفية تفاعلية يتلقى البرنامج هذه الطرفية. وإذا أُعيد توجيه أي مجرى، فيسري الوضع المقيَّد الخاص بـ[الوكلاء](agents.md)، بلا إدخال ولا إخراج وبحد خمس دقائق. ويعيد الأمر `run` رمز خروج البرنامج عندما يكون بين 0 و255.

## تغيير المفتاح وإيجاد المستهلكين {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

استخدم الأرقام الحقيقية من السجل. تنشئ الاستعادة إصدارًا آخر في SSM. والخدمة لا توفر تبديلًا ذريًا مشروطًا بين التحقق والكتابة. وعند التباين أو الفشل، راجع السجل قبل التكرار. وتحديث المعامل لا ينشئ بيانات الاعتماد لدى المزوّد الخارجي ولا يلغيها.

يقارن التشخيص المعاملات المتاحة بآخر تشغيل سجّله VaultCenter. ولا يصل المفتاح الجديد إلى البرنامج إلا عند التشغيل التالي. ويخرج `doctor` بالرمز 0 عندما يكون كل شيء محدَّثًا، وبالرمز 2 إذا كانت هناك أسماء غائبة أو إصدارات قديمة، وبالرمز 1 إذا فشل الاستعلام.

## نقل المراجع فقط {#transportar-apenas-referencias}

لإنشاء `vault.toml` جديد في المجلد الحالي، نفّذ `vaultcenter -w equipe -p editor manifest write`. ويتضمن البيان بيئات المشروع المسجلة. وفي مشروع ببيئة واحدة، قد يبدو الملف هكذا.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

راجع حساسية الأسماء والمسارات قبل مشاركة الملف. فهو لا يتضمن قيمًا ولا مسارات تشغيل محلية ولا أذونات. وعلى جهاز آخر، سجّل المساحة، وادخل مجلد المشروع، وأجرِ التحقق.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

يستبدل السطر الثاني الروابط المحلية **لتلك البيئة** بما في الملف في تلك اللحظة. ولا يقرأ أي أمر البيان تلقائيًا. وأعد مراجعة المهمة قبل أن تأذن بالتشغيل.

## مرجع الأوامر {#referencia-de-comandos}

الخيارات التي تسري على جميع الأوامر:

| الخيار | الأثر |
| --- | --- |
| `-w`, `--workspace` | يختار الخزنة. وبدونه تسري الخزنة المحلية. وفي AWS والعرض التجريبي يكون الاختيار صريحًا دائمًا. |
| `-p`, `--project` | مشروع مسجَّل في VaultCenter. |
| `-e`, `--env` | بيئة المشروع. والافتراضية `dev`. |
| `--json` | سطر JSON واحد لكل نتيجة، للسكربتات. |

| الأمر | ما يفعله |
| --- | --- |
| `demo` | يجهّز العرض التجريبي المعزول، من دون الوصول إلى AWS. |
| `profiles` | يسرد ملفات التعريف المحلية في AWS CLI. |
| `login --profile P --region R [--sso]` | يفتح مصادقة ملف التعريف في المتصفح. |
| `identify --profile P --region R` | يتحقق عبر STS من حساب ملف التعريف. |
| `workspaces` | يسرد الخزن المسجَّلة. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | يربط خزنة `-w` بحساب ومنطقة وبادئة، بعد التحقق من الجلسة. |
| `list` | يسرد البيانات الوصفية للمفاتيح فقط. |
| `compare --confirm` | يقارن في الذاكرة ما يصل إلى 60 مفتاحًا مربوطًا ويعرض المسارات المكرَّرة فقط. |
| `save CAMINHO [--expected-version N] [--stdin]` | ينشئ مفتاحًا أو يكتب إصدارًا جديدًا. يقرأ القيمة من دون صدى. |
| `history CAMINHO` | يسرد الإصدارات، من دون القيم. |
| `restore CAMINHO --version N --expected-version M --confirm` | ينسخ إصدارًا قديمًا بوصفه إصدارًا جديدًا. |
| `projects` | يسرد المشاريع والروابط. |
| `init` | يسجّل المجلد الحالي لـ `-w` و`-p` و`-e`. |
| `bind NOME=/caminho... [--replace]` | يضيف روابط. والتغييرات تلغي أذونات البيئة. |
| `unbind NOME...` | يزيل الرابط المحلي من دون حذف المفتاح. |
| `manifest write` / `manifest apply [--confirm]` | يكتب `vault.toml` الخاص بالمجلد الحالي أو يطبّقه. |
| `scan` | يسرد ملفات `.env` في المجلد الحالي من دون فتحها. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | يعرض معاينة الاستيراد. ولا يكتب إلا مع `--map` و`--apply`. |
| `doctor` | يبيّن الأسماء الغائبة والإصدارات القديمة. ويخرج بالرمز 2 إذا كانت هناك معلّقات. |
| `export ARQUIVO --confirm` | يكتب القيم بنص عادي في ملف جديد بإذن مقيَّد. |
| `backup ARQUIVO` | ينشئ نسخة مشفّرة من جميع إصدارات الخزنة المحلية. |
| `recover ARQUIVO` | يستعيد نسخة في خزنة محلية فارغة. |
| `approve [--ttl-minutes N] -- COMANDO...` | يأذن بأمر محدد بدقة، من 1 إلى 1440 دقيقة (60 افتراضيًا). |
| `revoke -- COMANDO...` | يلغي الإذن بأمر محدد بدقة. |
| `run -- COMANDO...` | ينفّذ مهمة مأذونًا بها. |
| `audit` | يعرض الأحداث المحلية، من دون قيم. |
| `request NOME` | يسجّل طلبًا في النشاط المحلي من دون منح وصول. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | يشغّل خادم MCP عبر stdio. راجع [الوكلاء وMCP](agents.md). |

يقبل كل أمر `--help` مع الوصف الكامل للخيارات.
