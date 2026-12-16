---
title: ٹرمینل
---

# ٹرمینل میں VaultCenter

بائنری `vaultcenter` ڈیسک ٹاپ والا ہی کیٹلاگ، پاس ورڈ اور روابط استعمال کرتی ہے۔ `-w` کے بغیر منزل مقامی تجوری ہے۔ محفوظ کارروائیوں کے لیے پاس ورڈ ٹرمینل سے بغیر echo کے پڑھا جاتا ہے۔ پہلا محفوظ استعمال پاس ورڈ ترتیب دینے دیتا ہے۔ میٹا ڈیٹا اور جاری اجازت والے کاموں کا عمل ونڈو بند ہونے پر بھی دستیاب رہتا ہے۔

مکمل پیکیج میں دو اختیاری پروگرام ہیں۔ پہلے سے منظور شدہ پالیسیاں چلانے اور OpenAI کے سروس اکاؤنٹ کو سنبھالنے کے لیے [`vaultcenter-rotate`](rotation.md) استعمال کریں۔ AWS کی عارضی اسناد کے ساتھ کام کی اجازت دینے کے لیے [`vaultcenter-session`](temporary-sessions.md) استعمال کریں۔ RPM اور DEB پیکیجز میں یہ پروگرام `/usr/lib/vaultcenter/bin` میں ہیں۔

## مقامی تجوری {#cofre-local}

پروجیکٹ کے فولڈر میں چلائیں۔ کاپی میں مقامی کلیدوں کے تمام ورژنز شامل ہیں۔ پروجیکٹ سے باہر نئی فائل چنیں۔

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

خالی تجوری والی انسٹالیشن میں `vaultcenter recover "$HOME/VaultCenter.vcbackup"` استعمال کریں۔ کمپیوٹر بدلنے سے پہلے [بحالی کی گائیڈ](local-vault.md) دیکھیں۔

## AWS اکاؤنٹ کے بغیر ٹیسٹ {#teste-sem-conta-aws}

ریپوزٹری کی جڑ میں مستحکم Rust کے ساتھ CLI انسٹال کریں۔

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

پروفائل `demo` صرف فرضی ورژنز اور ڈیٹا رکھتا ہے۔ کمانڈ `simular` پروسیس شروع کیے بغیر استعمال شدہ ورژن اپ ڈیٹ کرتی ہے۔ ڈیمو `save` کا ان پٹ نظر انداز کرتا ہے اور رازوں کی فائلیں پڑھنے اور برآمد کرنے سے انکار کرتا ہے۔

ہر کمانڈ `--help` قبول کرتی ہے۔ ہر نتیجے کے لیے JSON کی ایک سطر کے لیے `--json` استعمال کریں۔ ڈیفالٹ ماحول `dev` ہے۔ AWS اکاؤنٹس اور ڈیمو کو `-w` سے اور پروجیکٹ کو `-p` سے واضح طور پر چنیں۔ موجودہ ڈائریکٹری خود کبھی اکاؤنٹ طے نہیں کرتی۔

## اکاؤنٹ جوڑیں {#conectar-uma-conta}

اگلی مثالیں فرضی نام استعمال کرتی ہیں۔ AWS CLI v2 میں اپنے پریفکس کے لیے کم از کم اجازتوں والا پروفائل ترتیب دیں۔ IAM Identity Center کے ساتھ `--sso` استعمال کریں۔ اگر پروفائل `aws login` استعمال کرتا ہے تو یہ اختیار ہٹا دیں۔ `ACCOUNT_ID` کو متوقع اکاؤنٹ کے 12 ہندسوں پر سیٹ کریں اور جوڑنے سے پہلے `identify` کے نتیجے سے ملائیں۔

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter STS میں شناخت کی توثیق کرتا ہے اور حوالوں کو چنے ہوئے پریفکس تک محدود کرتا ہے۔ AWS پروفائل اور IAM پالیسی کو بھی اسی علیحدگی پر عمل کرنا چاہیے۔ ذاتی اکاؤنٹس، کمپنیوں اور مختلف سطح کی رسائی والے ماحول کے لیے الگ اسپیس استعمال کریں۔

## کلید بنائیں اور شیئر کریں {#criar-e-compartilhar-uma-chave}

کمانڈ `save` قدر بغیر echo کے مانگتی ہے۔ راز کو آرگومنٹس میں نہ رکھیں۔ `--stdin` کے ساتھ قدر دوسرے پروسیس کے نجی چینل سے براہ راست دیں۔ ریڈر آخری نئی سطر ہٹاتا ہے اور 4096 بائٹ تک قبول کرتا ہے۔ اگر راستہ پہلے سے موجود ہو تو عام تخلیق ناکام ہوتی ہے۔

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

ہر پروجیکٹ کے فولڈر میں ہر ماحول کے لیے ایک بار `init` استعمال کریں۔ نیچے پہلا بلاک ایڈیٹر کے فولڈر پر اور دوسرا انڈیکسر کے فولڈر پر لاگو ہوتا ہے۔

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

ایپلیکیشنز ایک ہی پیرامیٹر کے لیے مختلف نام استعمال کر سکتی ہیں۔ `bind` حوالے ملاتا ہے۔ موجودہ رابطے کا راستہ بدلنے کے لیے ماخذ دیکھیں اور `bind --replace NOME=/caminho` استعمال کریں۔ صرف مقامی رابطہ ہٹانے کے لیے `unbind NOME` استعمال کریں۔ فولڈر یا روابط میں تبدیلی اس ماحول کی عمل درآمد کی اجازتیں کالعدم کر دیتی ہے۔

مختلف راستوں پر پہلے سے محفوظ نقول کی تحقیق کے لیے `vaultcenter -w equipe compare --confirm` استعمال کریں۔ تصدیق اس اکاؤنٹ میں جڑے 60 پیرامیٹرز تک کی خفیہ کشائی شدہ قرأت کی اجازت دیتی ہے۔ موازنہ میموری میں ہوتا ہے اور صرف برابر راستوں کے گروپس لوٹاتا ہے۔ کوئی حوالہ خود بخود نہیں بدلتا۔

## درآمد اور برآمد {#importar-e-exportar}

پروجیکٹ کی جڑ میں مقامی فائلوں کے نام گننے کے لیے `scan` اور پیش منظر پڑھنے کے لیے `--apply` کے بغیر `import` استعمال کریں۔ ناموں، حساس ڈیٹا کے اشاروں اور نقول کا جائزہ لیں۔ نام کے لحاظ سے درجہ بندی جائزے میں مدد ہے۔

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- ریڈر `.env`، `.env.sufixo` اور `nome.env` فارمیٹس میں 1 MiB تک کی عام UTF-8 فائلیں، زیادہ سے زیادہ 512 متغیرات کے ساتھ، قبول کرتا ہے۔ درآمد کے لیے پروجیکٹ کے اندر فائل چاہیے۔ شیل کا عمل یا متغیرات کی توسیع نہیں ہوتی۔
- کئی متغیرات چننے کے لیے `--map` دہرائیں۔ `--apply` کے ساتھ CLI فائل دوبارہ پڑھتی ہے، تحریر کے دوران اس قرأت کی ہم آہنگی جانچتی ہے اور اسی عمل میں موجود قدریں استعمال کرتی ہے۔ پچھلا پیش منظر فائل کا ورژن محفوظ نہیں رکھتا۔
- منزل میں وہی قدر دوبارہ استعمال ہو سکتی ہے۔ مختلف قدر درآمد روک دیتی ہے۔ کئی تخلیقات کے بیچ میں نیٹ ورک کی ناکامی SSM میں کچھ پیرامیٹرز چھوڑ سکتی ہے۔ دہرانے سے پہلے `list` اور `audit` دیکھیں۔ اصل فائل جوں کی توں رہتی ہے۔
- صرف تب برآمد کریں جب پروگرام کو ڈسک پر ڈیٹا چاہیے۔ `vaultcenter -w equipe -p editor export .env.local --confirm` پروجیکٹ کے فولڈر میں نئی سادہ متن کی فائل بناتا ہے، Unix پر `0600` موڈ کے ساتھ۔ موجود فائلیں نہیں بدلی جاتیں۔ ڈائریکٹری کی اجازتیں اور Git کے اخراج کے اصول دیکھیں۔

## اجازت دیں اور چلائیں {#autorizar-e-executar}

ایگزیکیوٹیبل، ڈائریکٹری، اسکرپٹس اور انحصار کا جائزہ لیں۔ ممکن ہو تو مطلق راستہ استعمال کریں۔ پیکیج مینیجر کو منظور کرنا اس کے شروع کیے گئے کوڈ تک رسائی بھی دیتا ہے۔ آرگومنٹس مقامی رجسٹریشن کا حصہ ہیں اور ان میں کبھی راز نہیں ہونے چاہییں۔

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

منظوری ٹرمینل میں پاس ورڈ اور تصدیق مانگتی ہے۔ ڈیفالٹ 60 منٹ، یا 1 سے 1440 منٹ۔ کال کو `--` کے بعد وہی کمانڈ اور آرگومنٹس دہرانے ہوں گے۔ کور ریویژن، فولڈر، روابط اور ایگزیکیوٹیبل کا SHA-256 جانچتا ہے۔ انٹرپریٹر کے لوڈ کیے اسکرپٹس اور انحصار آپ کی ذمہ داری رہتے ہیں۔

جب تینوں اسٹریمز انٹرایکٹو ٹرمینل سے جڑی ہوں تو پروگرام کو وہ ٹرمینل ملتا ہے۔ اگر کوئی اسٹریم ری ڈائریکٹ ہو تو [ایجنٹس](agents.md) کا محدود موڈ لاگو ہوتا ہے، بغیر ان پٹ یا آؤٹ پٹ کے اور پانچ منٹ کی حد کے ساتھ۔ کمانڈ `run` پروگرام کا ایگزٹ کوڈ لوٹاتی ہے جب وہ 0 سے 255 کے درمیان ہو۔

## کلید بدلیں اور استعمال کنندگان تلاش کریں {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

تاریخ کے حقیقی نمبر استعمال کریں۔ بحالی SSM میں ایک اور ورژن بناتی ہے۔ سروس جانچ اور تحریر کے درمیان ایٹمی مشروط تبدیلی نہیں دیتی۔ فرق یا ناکامی ہو تو دہرانے سے پہلے تاریخ دیکھیں۔ پیرامیٹر اپ ڈیٹ کرنے سے بیرونی فراہم کنندہ میں سند نہ بنتی ہے نہ منسوخ ہوتی ہے۔

تشخیص دستیاب پیرامیٹرز کا VaultCenter کے درج کیے آخری عمل سے موازنہ کرتی ہے۔ نئی کلید پروگرام تک صرف اگلی شروعات پر پہنچتی ہے۔ سب کچھ تازہ ہو تو `doctor` 0 پر ختم ہوتا ہے، نام غائب یا ورژن پرانے ہوں تو 2 پر، اور تلاش ناکام ہو تو 1 پر۔

## صرف حوالے منتقل کریں {#transportar-apenas-referencias}

موجودہ فولڈر میں نیا `vault.toml` بنانے کے لیے `vaultcenter -w equipe -p editor manifest write` چلائیں۔ مینی فیسٹ میں پروجیکٹ کے رجسٹرڈ ماحول شامل ہوتے ہیں۔ ایک ماحول والے پروجیکٹ کے لیے فائل یوں ہو سکتی ہے۔

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

فائل شیئر کرنے سے پہلے ناموں اور راستوں کی حساسیت دیکھیں۔ اس میں قدریں، عمل درآمد کے مقامی راستے یا اجازتیں شامل نہیں۔ دوسری مشین پر اسپیس درج کریں، پروجیکٹ کے فولڈر میں جائیں اور جانچ کریں۔

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

دوسری سطر **اسی ماحول** کے مقامی روابط کو اس وقت فائل میں موجود روابط سے بدل دیتی ہے۔ کوئی کمانڈ مینی فیسٹ خود بخود نہیں پڑھتی۔ عمل درآمد کی اجازت دینے سے پہلے کام کا دوبارہ جائزہ لیں۔

## کمانڈز کا حوالہ {#referencia-de-comandos}

وہ اختیارات جو تمام کمانڈز پر لاگو ہوتے ہیں:

| اختیار | اثر |
| --- | --- |
| `-w`, `--workspace` | تجوری چنتا ہے۔ اس کے بغیر مقامی تجوری لاگو ہوتی ہے۔ AWS اور ڈیمو کے لیے انتخاب ہمیشہ واضح ہوتا ہے۔ |
| `-p`, `--project` | VaultCenter میں رجسٹرڈ پروجیکٹ۔ |
| `-e`, `--env` | پروجیکٹ کا ماحول۔ ڈیفالٹ `dev` ہے۔ |
| `--json` | اسکرپٹس کے لیے ہر نتیجے کی JSON کی ایک سطر۔ |

| کمانڈ | کیا کرتی ہے |
| --- | --- |
| `demo` | AWS تک رسائی کے بغیر الگ تھلگ ڈیمو تیار کرتی ہے۔ |
| `profiles` | AWS CLI کے مقامی پروفائلز کی فہرست دیتی ہے۔ |
| `login --profile P --region R [--sso]` | براؤزر میں پروفائل کی تصدیق کھولتی ہے۔ |
| `identify --profile P --region R` | STS سے پروفائل کا اکاؤنٹ جانچتی ہے۔ |
| `workspaces` | رجسٹرڈ تجوریوں کی فہرست دیتی ہے۔ |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | سیشن کی توثیق کے بعد `-w` کی تجوری کو اکاؤنٹ، ریجن اور پریفکس سے جوڑتی ہے۔ |
| `list` | صرف کلیدوں کا میٹا ڈیٹا دکھاتی ہے۔ |
| `compare --confirm` | میموری میں 60 جڑی کلیدوں تک کا موازنہ کرتی ہے اور صرف مکرر راستے دکھاتی ہے۔ |
| `save CAMINHO [--expected-version N] [--stdin]` | کلید بناتی ہے یا نیا ورژن لکھتی ہے۔ قدر بغیر echo کے پڑھتی ہے۔ |
| `history CAMINHO` | قدروں کے بغیر ورژنز کی فہرست دیتی ہے۔ |
| `restore CAMINHO --version N --expected-version M --confirm` | پرانے ورژن کو نئے ورژن کے طور پر کاپی کرتی ہے۔ |
| `projects` | پروجیکٹس اور روابط کی فہرست دیتی ہے۔ |
| `init` | `-w`، `-p` اور `-e` کے لیے موجودہ فولڈر درج کرتی ہے۔ |
| `bind NOME=/caminho... [--replace]` | روابط شامل کرتی ہے۔ تبدیلیاں ماحول کی اجازتیں منسوخ کرتی ہیں۔ |
| `unbind NOME...` | کلید مٹائے بغیر مقامی رابطہ ہٹاتی ہے۔ |
| `manifest write` / `manifest apply [--confirm]` | موجودہ فولڈر کا `vault.toml` لکھتی یا لاگو کرتی ہے۔ |
| `scan` | موجودہ فولڈر کی `.env` فائلیں کھولے بغیر گنتی ہے۔ |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | درآمد کا پیش منظر دکھاتی ہے۔ صرف `--map` اور `--apply` کے ساتھ لکھتی ہے۔ |
| `doctor` | غائب نام اور پرانے ورژن بتاتی ہے۔ باقی کام ہو تو 2 پر ختم ہوتی ہے۔ |
| `export ARQUIVO --confirm` | محدود اجازت کے ساتھ نئی فائل میں قدریں سادہ متن میں لکھتی ہے۔ |
| `backup ARQUIVO` | مقامی تجوری کے تمام ورژنز کی خفیہ شدہ کاپی بناتی ہے۔ |
| `recover ARQUIVO` | کاپی کو خالی مقامی تجوری میں بحال کرتی ہے۔ |
| `approve [--ttl-minutes N] -- COMANDO...` | ایک عین کمانڈ کی اجازت دیتی ہے، 1 سے 1440 منٹ (ڈیفالٹ 60)۔ |
| `revoke -- COMANDO...` | ایک عین کمانڈ کی اجازت منسوخ کرتی ہے۔ |
| `run -- COMANDO...` | اجازت یافتہ کام چلاتی ہے۔ |
| `audit` | قدروں کے بغیر مقامی واقعات دکھاتی ہے۔ |
| `request NOME` | رسائی دیے بغیر مقامی سرگرمی میں درخواست درج کرتی ہے۔ |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | stdio پر MCP سرور شروع کرتی ہے۔ [ایجنٹس اور MCP](agents.md) دیکھیں۔ |

ہر کمانڈ اختیارات کی مکمل تفصیل کے ساتھ `--help` قبول کرتی ہے۔
