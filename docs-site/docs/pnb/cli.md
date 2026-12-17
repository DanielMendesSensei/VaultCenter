---
title: ٹرمینل
---

# ٹرمینل وچ VaultCenter

`vaultcenter` بائنری ڈیسکٹاپ والا ای کیٹالاگ، پاس ورڈ تے جوڑ ورتدی اے۔ `-w` توں بغیر منزل مقامی تجوری ہوندی اے۔ محفوظ کماں لئی پاس ورڈ ٹرمینل توں بغیر گونج دے پڑھیا جاندا اے۔ پہلی محفوظ ورتوں پاس ورڈ سیٹ کرݨ دیندی اے۔ میٹا ڈیٹا تے چالو اجازت والے ٹاسکاں دی چلت ونڈو بند ہووݨ اُتے وی دستیاب رہندی اے۔

پورے پیکیج وچ دو اختیاری پروگرام نیں۔ پہلاں توں منظور شدہ پالیسیاں چلاؤݨ تے OpenAI سروس اکاؤنٹ نوں سانبھݨ لئی [`vaultcenter-rotate`](rotation.md) ورتو۔ AWS دیاں عارضی سندں والے ٹاسک نوں اجازت دین لئی [`vaultcenter-session`](temporary-sessions.md) ورتو۔ RPM تے DEB پیکیجاں وچ ایہ پروگرام `/usr/lib/vaultcenter/bin` وچ رہندے نیں۔

## مقامی تجوری {#cofre-local}

پروجیکٹ دے فولڈر وچ چلاؤ۔ کاپی وچ مقامی کنجیاں دے سارے ورجن ہوندے نیں۔ پروجیکٹ توں باہر نویں فائل چنو۔

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

خالی تجوری والی انسٹالیشن وچ `vaultcenter recover "$HOME/VaultCenter.vcbackup"` ورتو۔ کمپیوٹر بدلݨ توں پہلاں [بحالی دی گائیڈ](local-vault.md) ویکھو۔

## AWS اکاؤنٹ توں بغیر پرکھ {#teste-sem-conta-aws}

ریپوزیٹری دی جڑ وچ مستحکم Rust نال CLI انسٹال کرو۔

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

`demo` پروفائل صرف بناوٹی ورجن تے ڈیٹا سانبھدا اے۔ `simular` کمانڈ پراسیس شروع کیتے بغیر ورتیا ورجن تازہ کردی اے۔ ڈیمو `save` دی ان پٹ نوں نظر انداز کردا اے تے رازاں دیاں فائلاں پڑھݨ تے برآمد کرݨ توں انکار کردا اے۔

ہر کمانڈ `--help` قبول کردی اے۔ ہر نتیجے لئی JSON دی اک لین لئی `--json` ورتو۔ ڈیفالٹ ماحول `dev` اے۔ AWS اکاؤنٹ تے ڈیمو نوں `-w` نال تے پروجیکٹ نوں `-p` نال صاف چنو۔ موجودہ ڈائریکٹری کدی آپے اکاؤنٹ مقرر نہیں کردی۔

## اکاؤنٹ جوڑو {#conectar-uma-conta}

اگلیاں مثالاں بناوٹی ناں ورتدیاں نیں۔ AWS CLI v2 وچ پروفائل اپنے سابقے لئی گھٹ توں گھٹ لوڑیاں اجازتاں نال ترتیب دیو۔ IAM Identity Center نال `--sso` ورتو۔ جے پروفائل `aws login` ورتدا اے تاں ایہ اختیار ہٹا دیو۔ `ACCOUNT_ID` نوں منگے اکاؤنٹ دے 12 ہندسیاں نال سیٹ کرو تے جوڑݨ توں پہلاں `identify` دے نتیجے نال ملاؤ۔

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter STS وچ شناخت پرکھدا اے تے حوالیاں نوں چݨے سابقے تک محدود کردا اے۔ AWS پروفائل تے IAM پالیسی نوں وی ایس وکھریویں نوں مندی کرݨی چاہیدی اے۔ ذاتی اکاؤنٹاں، کمپنیاں تے رسائی دے وکھرے درجیاں والے ماحولاں لئی وکھرے ورکسپیس ورتو۔

## کنجی بݨاؤ تے ونڈو {#criar-e-compartilhar-uma-chave}

`save` کمانڈ ویلیو گونج توں بغیر منگدی اے۔ راز نوں آرگیومنٹاں وچ نہ پاؤ۔ `--stdin` نال ویلیو سدھی کسے ہور پراسیس دے نجی چینل راہیں دیو۔ پڑھݨ والا آخری نویں لین ہٹا دیندا اے تے 4096 بائٹ تک قبول کردا اے۔ جے رستہ پہلاں ای موجود ہووے تاں عام بݨاوٹ ناکام ہوندی اے۔

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

ہر پروجیکٹ دے فولڈر دے اندر ہر ماحول لئی اک وار `init` ورتو۔ تھلے پہلا بلاک ایڈیٹر دے فولڈر لئی اے تے دوجا انڈیکسر دے لئی۔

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

ایپاں اک ای پیرامیٹر لئی وکھرے ناں ورت سکدیاں نیں۔ `bind` حوالے رلاندا اے۔ موجودہ جوڑ دا رستہ بدلݨ لئی سرچشمہ پرکھو تے `bind --replace NOME=/caminho` ورتو۔ صرف مقامی جوڑ ہٹاؤݨ لئی `unbind NOME` ورتو۔ فولڈر جاں جوڑاں وچ تبدیلی اوس ماحول دے چلت دیاں اجازتاں منسوخ کر دیندی اے۔

وکھرے رستیاں اُتے پہلاں توں سانبھیاں دوہرائیاں لبھݨ لئی `vaultcenter -w equipe compare --confirm` ورتو۔ تصدیق اوس اکاؤنٹ وچ 60 جُڑے پیرامیٹراں تک دی ڈی کرپٹڈ پڑھائی دی اجازت دیندی اے۔ مقابلہ میموری وچ ہوندا اے تے صرف برابر رستیاں دے گروپ واپس کردا اے۔ کوئی حوالہ آپے نہیں بدلدا۔

## امپورٹ تے برآمد {#importar-e-exportar}

پروجیکٹ دی جڑ وچ مقامی فائلاں دے ناں لسٹ کرݨ لئی `scan` ورتو تے پیشگی ویکھ پڑھݨ لئی `--apply` توں بغیر `import`۔ ناں، حساس ڈیٹا دے اشارے تے دوہرائیاں پرکھو۔ ناں دے حساب نال درجہ بندی جائزے وچ مدد اے۔

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- پڑھݨ والا 1 MiB تک دیاں عام UTF-8 فائلاں قبول کردا اے، 512 ویری ایبل تک، `.env`، `.env.sufixo` تے `nome.env` فارمیٹاں وچ۔ امپورٹ نوں پروجیکٹ دے اندر فائل چاہیدی اے۔ شیل دی چلت یا ویری ایبلاں دا پھیلاؤ نہیں ہوندا۔
- کئی ویری ایبل چݨݨ لئی `--map` دوہراؤ۔ `--apply` نال CLI فائل مڑ پڑھدی اے، لکھݨ دوران اوس پڑھائی دی اکو جیہی ہووݨ نوں پرکھدی اے تے اوس چلت وچ موجود ویلیوز ورتدی اے۔ پہلاں دا پیشگی ویکھ فائل دے ورجن نوں نہیں روکدا۔
- منزل وچ برابر ویلیو دوبارہ ورتی جا سکدی اے۔ وکھری ویلیو امپورٹ روک دیندی اے۔ کئی بݨاوتاں دے وچکار نیٹ دی ناکامی SSM وچ کجھ پیرامیٹر چھڈ سکدی اے۔ دوہرائݨ توں پہلاں `list` تے `audit` پرکھو۔ اصل فائل جیوں دی تیوں رہندی اے۔
- صرف تدوں برآمد کرو جدوں پروگرام نوں ڈسک اُتے ڈیٹا چاہیدا ہووے۔ `vaultcenter -w equipe -p editor export .env.local --confirm` پروجیکٹ دے فولڈر وچ سادہ ٹیکسٹ دی نویں فائل بݨاندا اے، Unix اُتے `0600` موڈ نال۔ موجودہ فائلاں اُتے لکھیا نہیں جاندا۔ ڈائریکٹری دیاں اجازتاں تے Git دے اخراج دے اصول پرکھو۔

## اجازت دیو تے چلاؤ {#autorizar-e-executar}

ایگزیکیوٹیبل، ڈائریکٹری، سکرپٹاں تے انحصاریاں دا جائزہ لوو۔ جتھے ہو سکے پورا رستہ ورتو۔ پیکیج منیجر منظور کرݨ نال اوہ کوڈ وی کھل جاندا اے جیہڑا اوہ شروع کرے۔ آرگیومنٹ مقامی رجسٹریشن دا حصہ نیں تے اوہناں وچ کدی راز نہیں ہووݨے چاہیدے۔

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

منظوری پاس ورڈ تے ٹرمینل وچ تصدیق منگدی اے۔ ڈیفالٹ 60 منٹ چلدی اے، 1 توں 1440 منٹ تک۔ کال نوں `--` پچھوں ٹھیک اوہو کمانڈ تے آرگیومنٹ دوہراݨے ہون گے۔ نیوکلئس ایڈیشن، فولڈر، جوڑ تے ایگزیکیوٹیبل دا SHA-256 پرکھدا اے۔ ترجمان راہیں لوڈ ہوئیاں سکرپٹاں تے انحصاریاں تہاڈی ذمہ واری رہندیاں نیں۔

جدوں تنے دھاراں اک انٹرایکٹو ٹرمینل نال جڑیاں ہون تاں پروگرام نوں اوہ ٹرمینل ملدا اے۔ جے کوئی دھارا ریڈائریکٹ ہووے تاں [ایجنٹاں](agents.md) دا محدود موڈ لاگو ہوندا اے، بغیر ان پٹ تے آؤٹ پٹ دے تے پنج منٹ دی حد نال۔ `run` کمانڈ پروگرام دا ایگزٹ کوڈ دیندی اے جدوں اوہ 0 توں 255 وچکار ہووے۔

## کنجی بدلو تے ورتݨ والے لبھو {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

ریکارڈ دے اصل نمبر ورتو۔ بحالی SSM وچ اک ہور ورجن بݨاندی اے۔ سروس پڑتال تے لکھݨ وچکار شرط والی اٹوٹ تبدیلی نہیں دیندی۔ فرق جاں ناکامی ہووے تاں دوہرائݨ توں پہلاں ریکارڈ ویکھو۔ پیرامیٹر نوں اپڈیٹ کرݨ بیرونی سروس دین والے دی سند نہ بݨاندا اے نہ منسوخ کردا اے۔

تشخیص موجود پیرامیٹراں دا مقابلہ VaultCenter دی درج کیتی آخری چلت نال کردی اے۔ نویں کنجی پروگرام تک اگلی شروعات وچ ای پہنچدی اے۔ `doctor` سب کجھ ٹھیک ہووے تاں 0 نال نکلدا اے، ناں گواچے جاں ورجن پرانے ہون تاں 2 نال، تے پڑتال ناکام ہووے تاں 1 نال۔

## صرف حوالے لے جاؤ {#transportar-apenas-referencias}

موجودہ فولڈر وچ نواں `vault.toml` بݨاؤݨ لئی `vaultcenter -w equipe -p editor manifest write` چلاؤ۔ مینی فیسٹ وچ پروجیکٹ دے رجسٹر کیتے ماحول ہوندے نیں۔ اک ماحول والے پروجیکٹ لئی فائل ایسراں ہو سکدی اے۔

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

فائل ونڈݨ توں پہلاں ناواں تے رستیاں دی حساسیت پرکھو۔ ایہدے وچ ویلیوز، چلت دے مقامی رستے جاں اجازتاں نہیں ہوندیاں۔ کسے ہور مشین اُتے ورکسپیس رجسٹر کرو، پروجیکٹ دے فولڈر وچ جاؤ تے پرکھ کرو۔

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

دوجی لین **اوس ماحول** دے مقامی جوڑ نوں اوس ویلے فائل وچ موجود جوڑاں نال بدل دیندی اے۔ کوئی کمانڈ مینی فیسٹ آپے نہیں پڑھدی۔ چلت نوں اجازت دین توں پہلاں ٹاسک دا دوبارہ جائزہ لوو۔

## کمانڈاں دا حوالہ {#referencia-de-comandos}

اوہ اختیار جیہڑے سبھ کمانڈاں لئی نیں:

| اختیار | اثر |
| --- | --- |
| `-w`, `--workspace` | تجوری چݨدا اے۔ اوہدے توں بغیر مقامی تجوری چلدی اے۔ AWS تے ڈیمو لئی چوݨ ہمیشہ کھلھی ہوندی اے۔ |
| `-p`, `--project` | VaultCenter وچ رجسٹر کیتا پروجیکٹ۔ |
| `-e`, `--env` | پروجیکٹ دا ماحول۔ ڈیفالٹ `dev` اے۔ |
| `--json` | ہر نتیجے لئی JSON دی اک لین، سکرپٹاں لئی۔ |

| کمانڈ | کی کردی اے |
| --- | --- |
| `demo` | AWS تک پہنچے بغیر وکھری ڈیمو تیار کردی اے۔ |
| `profiles` | AWS CLI دے مقامی پروفائل لسٹ کردی اے۔ |
| `login --profile P --region R [--sso]` | براؤزر وچ پروفائل دی تصدیق کھولدی اے۔ |
| `identify --profile P --region R` | STS راہیں پروفائل دا اکاؤنٹ پرکھدی اے۔ |
| `workspaces` | رجسٹر کیتیاں تجوریاں لسٹ کردی اے۔ |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | سیشن پرکھݨ پچھوں `-w` والی تجوری نوں اکاؤنٹ، علاقے تے سابقے نال جوڑدی اے۔ |
| `list` | صرف کنجیاں دا میٹا ڈیٹا لسٹ کردی اے۔ |
| `compare --confirm` | میموری وچ 60 جُڑیاں کنجیاں تک دا مقابلہ کردی اے تے صرف دوہرائے رستے دکھاندی اے۔ |
| `save CAMINHO [--expected-version N] [--stdin]` | کنجی بݨاندی اے جاں نواں ورجن لکھدی اے۔ ویلیو گونج توں بغیر پڑھدی اے۔ |
| `history CAMINHO` | ورجن لسٹ کردی اے، ویلیوز توں بغیر۔ |
| `restore CAMINHO --version N --expected-version M --confirm` | پرانے ورجن نوں نویں ورجن دے طور اُتے کاپی کردی اے۔ |
| `projects` | پروجیکٹ تے جوڑ لسٹ کردی اے۔ |
| `init` | `-w`، `-p` تے `-e` لئی موجودہ فولڈر رجسٹر کردی اے۔ |
| `bind NOME=/caminho... [--replace]` | جوڑ بناندی اے۔ تبدیلیاں ماحول دیاں اجازتاں منسوخ کر دیندیاں نیں۔ |
| `unbind NOME...` | کنجی مٹائے بغیر مقامی جوڑ ہٹاندی اے۔ |
| `manifest write` / `manifest apply [--confirm]` | موجودہ فولڈر دی `vault.toml` لکھدی جاں لاگو کردی اے۔ |
| `scan` | موجودہ فولڈر دیاں `.env` فائلاں کھولے بغیر لسٹ کردی اے۔ |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | امپورٹ دا پیشگی ویکھ دکھاندی اے۔ صرف `--map` تے `--apply` نال لکھدی اے۔ |
| `doctor` | غیر حاضر ناں تے پرانے ورجن دسدی اے۔ بقایا ہووݨ اُتے 2 نال نکلدی اے۔ |
| `export ARQUIVO --confirm` | ویلیوز نوں نویں فائل وچ سادہ ٹیکسٹ وچ لکھدی اے، محدود اجازت نال۔ |
| `backup ARQUIVO` | مقامی تجوری دے سارے ورجناں دی اینکرپٹڈ کاپی بݨاندی اے۔ |
| `recover ARQUIVO` | کاپی نوں خالی مقامی تجوری وچ بحال کردی اے۔ |
| `approve [--ttl-minutes N] -- COMANDO...` | اک ٹھیک کمانڈ نوں 1 توں 1440 منٹ (ڈیفالٹ 60) لئی اجازت دیندی اے۔ |
| `revoke -- COMANDO...` | اک ٹھیک کمانڈ دی اجازت منسوخ کردی اے۔ |
| `run -- COMANDO...` | اجازت والا ٹاسک چلاندی اے۔ |
| `audit` | ویلیوز توں بغیر مقامی واقعات دکھاندی اے۔ |
| `request NOME` | رسائی دتے بغیر مقامی سرگرمی وچ درخواست درج کردی اے۔ |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | stdio اُتے MCP سرور شروع کردی اے۔ [ایجنٹ تے MCP](agents.md) ویکھو۔ |

ہر کمانڈ `--help` قبول کردی اے جس وچ اختیاراں دا پورا بیان ہوندا اے۔
