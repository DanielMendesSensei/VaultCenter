---
title: ٹرمینل
---

# ٹرمینل وچ VaultCenter

`vaultcenter` بائنری ڈیسکٹاپ والا ای کیٹالاگ، پاسورڈ تے لنک ورتدی اے۔ `-w` توں بغیر منزل مقامی تجوری ہوندی اے۔ محفوظ کماں لئی پاسورڈ ٹرمینل توں بغیر گونج دے پڑھیا جاندا اے۔ پہلی محفوظ ورتوں پاسورڈ سیٹ کرݨ دیندی اے۔ میٹا ڈیٹا تے چالو ادھکار والے ٹاسکاں دی چلت ونڈو بند ہووݨ اُتے وی اپلبدھ رہندی اے۔

پورے پیکیج وچ دو اختیاری پروگرام نیں۔ پہلاں توں منظور شدہ پالیسیاں چلاؤݨ تے OpenAI سروس کھاتے نوں سانبھݨ لئی [`vaultcenter-rotate`](rotation.md) ورتو۔ AWS دیاں عارضی سندں والے ٹاسک نوں ادھکارت کرݨ لئی [`vaultcenter-session`](temporary-sessions.md) ورتو۔ RPM تے DEB پیکیجاں وچ ایہ پروگرام `/usr/lib/vaultcenter/bin` وچ رہندے نیں۔

## مقامی تجوری {#cofre-local}

پروجیکٹ دے پھولڈر وچ چلاؤ۔ کاپی وچ مقامی کنجیاں دے سارے ورجن ہوندے نیں۔ پروجیکٹ توں باہر نویں پھائیل چنو۔

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

خالی تجوری والی انسٹالیشن وچ `vaultcenter recover "$HOME/VaultCenter.vcbackup"` ورتو۔ کمپیوٹر بدلݨ توں پہلاں [بحالی دی گائیڈ](local-vault.md) ویکھو۔

## AWS کھاتے توں بغیر پرکھ {#teste-sem-conta-aws}

ریپوزیٹری دی جڑ وچ مستحکم Rust نال CLI انسٹال کرو۔

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

`demo` پروفائل صرف بناوٹی ورجن تے ڈیٹا سانبھدا اے۔ `simular` کمانڈ پراسیس شروع کیتے بغیر ورتیا ورجن تازہ کردی اے۔ ڈیمو `save` دی ان پٹ نوں نظر انداز کردا اے تے رازاں دیاں پھائیلاں پڑھݨ تے برآمد کرݨ توں انکار کردا اے۔

ہر کمانڈ `--help` قبول کردی اے۔ ہر نتیجے لئی JSON دی اک لین لئی `--json` ورتو۔ ڈیفالٹ واتاورن `dev` اے۔ AWS کھاتے تے ڈیمو نوں `-w` نال تے پروجیکٹ نوں `-p` نال صاف چنو۔ موجودہ ڈائریکٹری کدی آپے کھاتا مقرر نہیں کردی۔

## کھاتا جوڑو {#conectar-uma-conta}

اگلیاں مثالاں بناوٹی ناں ورتدیاں نیں۔ AWS CLI v2 وچ پروفائل اپنے سابقے لئی گھٹ توں گھٹ لوڑیاں اجازتاں نال ترتیب دیو۔ IAM Identity Center نال `--sso` ورتو۔ جے پروفائل `aws login` ورتدا اے تاں ایہ اختیار ہٹا دیو۔ `ACCOUNT_ID` نوں منگے کھاتے دے 12 ہندسیاں نال سیٹ کرو تے جوڑݨ توں پہلاں `identify` دے نتیجے نال ملاؤ۔

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter STS وچ شناخت پرکھدا اے تے حوالیاں نوں چݨے سابقے تک محدود کردا اے۔ AWS پروفائل تے IAM پالیسی نوں وی ایس وکھریویں نوں مندی کرݨی چاہیدی اے۔ ذاتی کھاتیاں، کمپنیاں تے رسائی دے وکھرے درجیاں والے واتاورناں لئی وکھرے ورکسپیس ورتو۔

## کنجی بݨاؤ تے ونڈو {#criar-e-compartilhar-uma-chave}

`save` کمانڈ مل گونج توں بغیر منگدی اے۔ راز نوں آرگیومنٹاں وچ نہ پاؤ۔ `--stdin` نال مل سدھا کسے ہور پراسیس دے نجی چینل راہیں دیو۔ پڑھݨ والا آخری نویں لین ہٹا دیندا اے تے 4096 بائٹ تک قبول کردا اے۔ جے رستہ پہلاں ای موجود ہووے تاں عام بݨاوٹ ناکام ہوندی اے۔

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

ہر پروجیکٹ دے پھولڈر دے اندر ہر واتاورن لئی اک وار `init` ورتو۔ تھلے پہلا بلاک ایڈیٹر دے پھولڈر لئی اے تے دوجا انڈیکسر دے لئی۔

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

ایپاں اک ای پیرامیٹر لئی وکھرے ناں ورت سکدیاں نیں۔ `bind` حوالے رلاندا اے۔ موجودہ لنک دا رستہ بدلݨ لئی سرچشمہ پرکھو تے `bind --replace NOME=/caminho` ورتو۔ صرف مقامی لنک ہٹاؤݨ لئی `unbind NOME` ورتو۔ پھولڈر جاں لنکاں وچ تبدیلی اوس واتاورن دے چلت دے ادھکار منسوخ کر دیندی اے۔

وکھرے رستیاں اُتے پہلاں توں سانبھیاں دوہرائیاں لبھݨ لئی `vaultcenter -w equipe compare --confirm` ورتو۔ تصدیق اوس کھاتے وچ 60 لنک کیتے پیرامیٹراں تک دی ڈی کرپٹڈ پڑھائی دی اجازت دیندی اے۔ مقابلہ میموری وچ ہوندا اے تے صرف برابر رستیاں دے گروپ واپس کردا اے۔ کوئی حوالہ آپے نہیں بدلدا۔

## آیات تے برآمد {#importar-e-exportar}

پروجیکٹ دی جڑ وچ مقامی پھائیلاں دے ناں لسٹ کرݨ لئی `scan` ورتو تے پیشگی ویکھ پڑھݨ لئی `--apply` توں بغیر `import`۔ ناں، حساس ڈیٹا دے اشارے تے دوہرائیاں پرکھو۔ ناں دے حساب نال درجہ بندی جائزے وچ مدد اے۔

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- پڑھݨ والا 1 MiB تک دیاں عام UTF-8 پھائیلاں قبول کردا اے، 512 ویریئیبل تک، `.env`، `.env.sufixo` تے `nome.env` فارمیٹاں وچ۔ آیات نوں پروجیکٹ دے اندر پھائیل چاہیدی اے۔ شیل دی چلت یا ویریئیبلاں دا پھیلاؤ نہیں ہوندا۔
- کئی ویریئیبل چݨݨ لئی `--map` دوہراؤ۔ `--apply` نال CLI پھائیل مڑ پڑھدی اے، لکھݨ دوران اوس پڑھائی دی اکو جیہی ہووݨ نوں پرکھدی اے تے اوس چلت وچ موجود مل ورتدی اے۔ پہلاں دا پیشگی ویکھ پھائیل دے ورجن نوں نہیں روکدا۔
- منزل وچ برابر مل دوبارہ ورتیا جا سکدا اے۔ وکھرا مل آیات روک دیندا اے۔ کئی بݨاوتاں دے وچکار نیٹ دی ناکامی SSM وچ کجھ پیرامیٹر چھڈ سکدی اے۔ دوہرائݨ توں پہلاں `list` تے `audit` پرکھو۔ اصل پھائیل جیوں دی تیوں رہندی اے۔
- صرف تدوں برآمد کرو جدوں پروگرام نوں ڈسک اُتے ڈیٹا چاہیدا ہووے۔ `vaultcenter -w equipe -p editor export .env.local --confirm` پروجیکٹ دے پھولڈر وچ سادہ ٹیکسٹ دی نویں پھائیل بݨاندا اے، Unix اُتے `0600` موڈ نال۔ موجودہ پھائیلاں اُتے لکھیا نہیں جاندا۔ ڈائریکٹری دیاں اجازتاں تے Git دے اخراج دے اصول پرکھو۔

## ادھکارت کرو تے چلاؤ {#autorizar-e-executar}

چلاؤݨیوگ، ڈائریکٹری، سکرپٹاں تے انحصاریاں دا جائزہ لوو۔ جتھے ہو سکے پورا رستہ ورتو۔ پیکیج منیجر منظور کرݨ نال اوہ کوڈ وی کھل جاندا اے جیہڑا اوہ شروع کرے۔ آرگیومنٹ مقامی رجسٹریشن دا حصہ نیں تے اوہناں وچ کدی راز نہیں ہووݨے چاہیدے۔

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

منظوری پاسورڈ تے ٹرمینل وچ تصدیق منگدی اے۔ ڈیفالٹ 60 منٹ چلدی اے، 1 توں 1440 منٹ تک۔ کال نوں `--` پچھوں ٹھیک اوہو کمانڈ تے آرگیومنٹ دوہراݨے ہون گے۔ نیوکلئس ایڈیشن، پھولڈر، لنک تے چلاؤݨیوگ دا SHA-256 پرکھدا اے۔ ترجمان راہیں لوڈ ہوئیاں سکرپٹاں تے انحصاریاں تہاڈی ذمہ واری رہندیاں نیں۔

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

اتہاس دے اصل نمبر ورتو۔ بحالی SSM وچ اک ہور ورجن بݨاندی اے۔ سروس پڑتال تے لکھݨ وچکار شرط والی اٹوٹ تبدیلی نہیں دیندی۔ فرق جاں ناکامی ہووے تاں دوہرائݨ توں پہلاں اتہاس ویکھو۔ پیرامیٹر نوں اپڈیٹ کرݨ بیرونی سروس دین والے دی سند نہ بݨاندا اے نہ منسوخ کردا اے۔

تشخیص موجود پیرامیٹراں دا مقابلہ VaultCenter دی درج کیتی آخری چلت نال کردی اے۔ نویں کنجی پروگرام تک اگلی شروعات وچ ای پہنچدی اے۔ `doctor` سب کجھ ٹھیک ہووے تاں 0 نال نکلدا اے، ناں گواچے جاں ورجن پرانے ہون تاں 2 نال، تے پڑتال ناکام ہووے تاں 1 نال۔

## صرف حوالے لے جاؤ {#transportar-apenas-referencias}

موجودہ پھولڈر وچ نواں `vault.toml` بݨاؤݨ لئی `vaultcenter -w equipe -p editor manifest write` چلاؤ۔ مینی فیسٹ وچ پروجیکٹ دے رجسٹر کیتے واتاورن ہوندے نیں۔ اک واتاورن والے پروجیکٹ لئی پھائیل ایسراں ہو سکدی اے۔

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

پھائیل ونڈݨ توں پہلاں ناواں تے رستیاں دی حساسیت پرکھو۔ ایہدے وچ مل، چلت دے مقامی رستے جاں ادھکار نہیں ہوندے۔ کسے ہور مشین اُتے ورکسپیس رجسٹر کرو، پروجیکٹ دے پھولڈر وچ جاؤ تے پرکھ کرو۔

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

دوجی لین **اوس واتاورن** دے مقامی لنک نوں اوس ویلے پھائیل وچ موجود لنکاں نال بدل دیندی اے۔ کوئی کمانڈ مینی فیسٹ آپے نہیں پڑھدی۔ چلت نوں ادھکارت کرݨ توں پہلاں ٹاسک دا دوبارہ جائزہ لوو۔

## کمانڈاں دا حوالہ {#referencia-de-comandos}

اوہ اختیار جیہڑے سبھ کمانڈاں لئی نیں:

| اختیار | اثر |
| --- | --- |
| `-w`, `--workspace` | تجوری چݨدا اے۔ اوہدے توں بغیر مقامی تجوری چلدی اے۔ AWS تے ڈیمو لئی چوݨ ہمیشہ کھلھی ہوندی اے۔ |
| `-p`, `--project` | VaultCenter وچ رجسٹر کیتا پروجیکٹ۔ |
| `-e`, `--env` | پروجیکٹ دا واتاورن۔ ڈیفالٹ `dev` اے۔ |
| `--json` | ہر نتیجے لئی JSON دی اک لین، سکرپٹاں لئی۔ |

| کمانڈ | کی کردی اے |
| --- | --- |
| `demo` | AWS تک پہنچے بغیر وکھری ڈیمو تیار کردی اے۔ |
| `profiles` | AWS CLI دے مقامی پروفائل لسٹ کردی اے۔ |
| `login --profile P --region R [--sso]` | براؤزر وچ پروفائل دی تصدیق کھولدی اے۔ |
| `identify --profile P --region R` | STS راہیں پروفائل دا کھاتا پرکھدی اے۔ |
| `workspaces` | رجسٹر کیتیاں تجوریاں لسٹ کردی اے۔ |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | سیشن پرکھݨ پچھوں `-w` والی تجوری نوں کھاتے، علاقے تے سابقے نال جوڑدی اے۔ |
| `list` | صرف کنجیاں دا میٹا ڈیٹا لسٹ کردی اے۔ |
| `compare --confirm` | میموری وچ 60 لنک کیتیاں کنجیاں تک دا مقابلہ کردی اے تے صرف دوہرائے رستے دکھاندی اے۔ |
| `save CAMINHO [--expected-version N] [--stdin]` | کنجی بݨاندی اے جاں نواں ورجن لکھدی اے۔ مل گونج توں بغیر پڑھدی اے۔ |
| `history CAMINHO` | ورجن لسٹ کردی اے، مل توں بغیر۔ |
| `restore CAMINHO --version N --expected-version M --confirm` | پرانے ورجن نوں نویں ورجن دے طور اُتے کاپی کردی اے۔ |
| `projects` | پروجیکٹ تے لنک لسٹ کردی اے۔ |
| `init` | `-w`، `-p` تے `-e` لئی موجودہ پھولڈر رجسٹر کردی اے۔ |
| `bind NOME=/caminho... [--replace]` | لنک جوڑدی اے۔ تبدیلیاں واتاورن دے ادھکار منسوخ کر دیندیاں نیں۔ |
| `unbind NOME...` | کنجی مٹائے بغیر مقامی لنک ہٹاندی اے۔ |
| `manifest write` / `manifest apply [--confirm]` | موجودہ پھولڈر دی `vault.toml` لکھدی جاں لاگو کردی اے۔ |
| `scan` | موجودہ پھولڈر دیاں `.env` پھائیلاں کھولے بغیر لسٹ کردی اے۔ |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | آیات دا پیشگی ویکھ دکھاندی اے۔ صرف `--map` تے `--apply` نال لکھدی اے۔ |
| `doctor` | غیر حاضر ناں تے پرانے ورجن دسدی اے۔ بقایا ہووݨ اُتے 2 نال نکلدی اے۔ |
| `export ARQUIVO --confirm` | مل نوں نویں پھائیل وچ سادہ ٹیکسٹ وچ لکھدی اے، محدود اجازت نال۔ |
| `backup ARQUIVO` | مقامی تجوری دے سارے ورجناں دی اینکرپٹڈ کاپی بݨاندی اے۔ |
| `recover ARQUIVO` | کاپی نوں خالی مقامی تجوری وچ بحال کردی اے۔ |
| `approve [--ttl-minutes N] -- COMANDO...` | اک ٹھیک کمانڈ نوں 1 توں 1440 منٹ (ڈیفالٹ 60) لئی ادھکارت کردی اے۔ |
| `revoke -- COMANDO...` | اک ٹھیک کمانڈ دا ادھکار منسوخ کردی اے۔ |
| `run -- COMANDO...` | ادھکارت ٹاسک چلاندی اے۔ |
| `audit` | مل توں بغیر مقامی واقعات دکھاندی اے۔ |
| `request NOME` | رسائی دتے بغیر مقامی سرگرمی وچ درخواست درج کردی اے۔ |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | stdio اُتے MCP سرور شروع کردی اے۔ [ایجنٹ تے MCP](agents.md) ویکھو۔ |

ہر کمانڈ `--help` قبول کردی اے جس وچ اختیاراں دا پورا بیان ہوندا اے۔
