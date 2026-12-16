---
title: टर्मिनल
---

# टर्मिनल में VaultCenter

`vaultcenter` बाइनरी डेस्कटॉप वाला ओही कैटलॉग, पासवर्ड आ लिंक इस्तेमाल करेला। `-w` बिना ठिकाना स्थानीय तिजोरी होखेला। सुरक्षित काम खातिर पासवर्ड टर्मिनल से बिना इको के पढ़ल जाला। पहिला सुरक्षित इस्तेमाल पर पासवर्ड सेट कइल जा सकेला। विंडो लॉक रहला पर भी मेटाडेटा आ चालू अनुमति वाला काम चलावल उपलब्ध रहेला।

पूरा पैकेज में दू गो वैकल्पिक प्रोग्राम बा। पहिले से मंजूर नीति के निपटावे आ OpenAI के सर्विस खाता सँभारे खातिर [`vaultcenter-rotate`](rotation.md) इस्तेमाल करीं। AWS के अस्थायी क्रेडेंशियल से कौनो काम के अनुमति देवे खातिर [`vaultcenter-session`](temporary-sessions.md) इस्तेमाल करीं। RPM आ DEB पैकेज में ए प्रोग्राम सभ `/usr/lib/vaultcenter/bin` में रहेलें।

## स्थानीय तिजोरी {#cofre-local}

प्रोजेक्ट के फोल्डर में चलाईं। कॉपी में स्थानीय चाभी के सगरो संस्करण रहेला। प्रोजेक्ट से बाहर नया फाइल चुनीं।

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

खाली तिजोरी वाला इंस्टॉलेशन में `vaultcenter recover "$HOME/VaultCenter.vcbackup"` इस्तेमाल करीं। कंप्यूटर बदले से पहिले [रिकवरी के गाइड](local-vault.md) देखीं।

## AWS खाता बिना जाँच {#teste-sem-conta-aws}

रिपॉजिटरी के जड़ में Rust के स्थिर संस्करण से CLI इंस्टॉल करीं।

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

`demo` प्रोफाइल खाली संस्करण आ नकली डेटा रखेला। `simular` कमांड प्रोसेस चालू कइले बिना इस्तेमाल कइल संस्करण के अपडेट करेला। डेमो `save` के इनपुट के अनदेखा करेला आ गुप्त मान वाला फाइल पढ़े आ एक्सपोर्ट करे से मना करेला।

हर कमांड `--help` मानेला। हर नतीजा खातिर JSON के एगो लाइन पावे खातिर `--json` इस्तेमाल करीं। डिफ़ॉल्ट पर्यावरण `dev` बा। AWS खाता आ डेमो के `-w` से आ प्रोजेक्ट के `-p` से साफ-साफ चुनीं। मौजूदा डायरेक्टरी अपने से कबो खाता तय ना करे।

## खाता जोड़ीं {#conectar-uma-conta}

आगे के उदाहरण नकली नाँव इस्तेमाल करेलें। AWS CLI v2 में रउआ प्रीफिक्स खातिर सभसे कम अनुमति वाला प्रोफाइल सेट करीं। IAM Identity Center संगे `--sso` इस्तेमाल करीं। अगर प्रोफाइल `aws login` इस्तेमाल करेला, त ई विकल्प हटा दीं। `ACCOUNT_ID` में अपेक्षित खाता के 12 अंक रखीं आ जोड़े से पहिले `identify` के नतीजा से मिलाईं।

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter STS में पहचान जाँचेला आ संदर्भ के चुनल प्रीफिक्स तक सीमित करेला। AWS प्रोफाइल आ IAM नीति के भी ई अलगाव माने के चाहीं। निजी खाता, कंपनी आ अलग-अलग स्तर के पहुँच वाला पर्यावरण खातिर अलग स्पेस इस्तेमाल करीं।

## चाभी बनाईं आ बाँटीं {#criar-e-compartilhar-uma-chave}

`save` कमांड मान बिना इको के पूछेला। गुप्त मान आर्गुमेंट में मत डालीं। `--stdin` संगे मान सीधे दोसर प्रोसेस के निजी चैनल से दीं। पढ़े वाला आखिर के नयाँ लाइन हटा देला आ 4096 बाइट तक मानेला। सामान्य बनावल असफल होखेला अगर पथ पहिले से बा।

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

हर प्रोजेक्ट के फोल्डर में हर पर्यावरण खातिर एक बेर `init` इस्तेमाल करीं। नीचे पहिला ब्लॉक एडिटर के फोल्डर खातिर बा आ दोसर इंडेक्सर के।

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

ऐप एके पैरामीटर खातिर अलग-अलग नाँव रख सकेलें। `bind` संदर्भ के मिलावेला। कौनो मौजूदा लिंक के पथ बदले खातिर स्रोत जाँचीं आ `bind --replace NOME=/caminho` इस्तेमाल करीं। खाली स्थानीय लिंक हटावे खातिर `unbind NOME` इस्तेमाल करीं। फोल्डर भा लिंक में बदलाव ओह पर्यावरण के चलावे के अनुमति रद्द कर देला।

अलग-अलग पथ पर पहिले से सहेजल दोहरावल खोजे खातिर `vaultcenter -w equipe compare --confirm` इस्तेमाल करीं। ई पुष्टि ओह खाता में जुड़ल 60 पैरामीटर तक के डिक्रिप्ट करके पढ़े के अनुमति देला। तुलना मेमोरी में होखेला आ खाली एक जइसन पथ के समूह लौटावेला। कौनो संदर्भ अपने आप ना बदलाला।

## आयात आ निर्यात {#importar-e-exportar}

प्रोजेक्ट के जड़ में स्थानीय फाइल के नाँव गिनावे खातिर `scan` आ प्रीव्यू पढ़े खातिर `--apply` बिना `import` इस्तेमाल करीं। नाँव, संवेदनशील डेटा के संकेत आ दोहरावल जाँचीं। नाँव से छँटाई समीक्षा के मदद बा।

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- पढ़े वाला 1 MiB तक के UTF-8 सामान्य फाइल मानेला, 512 वेरिएबल तक, `.env`, `.env.sufixo` आ `nome.env` फॉर्मेट में। आयात में प्रोजेक्ट के भीतर के फाइल चाहीं। शेल चलावल भा वेरिएबल फैलावल नइखे।
- कई वेरिएबल चुने खातिर `--map` दोहराईं। `--apply` संगे CLI फाइल फेर से पढ़ेला, लिखत घरी ओह पढ़ाई के संगति जाँचेला आ ओही चलावल में मौजूद मान इस्तेमाल करेला। पहिले के प्रीव्यू फाइल के संस्करण ना सुरक्षित रखे।
- ठिकाना पर एके मान फेर से इस्तेमाल हो सकेला। अलग मान आयात रोक देला। कई बनावल के बीच में नेटवर्क के गड़बड़ी से कुछ पैरामीटर SSM में रह सकेलें। दोहरावे से पहिले `list` आ `audit` जाँचीं। मूल फाइल जस के तस रहेला।
- खाली तब निर्यात करीं जब प्रोग्राम के डिस्क पर डेटा चाहीं। `vaultcenter -w equipe -p editor export .env.local --confirm` प्रोजेक्ट के फोल्डर में सादा टेक्स्ट के नया फाइल बनावेला, Unix पर `0600` मोड संगे। मौजूदा फाइल नइखे बदलाला। डायरेक्टरी के अनुमति आ Git के बहिष्कार नियम जाँचीं।

## अनुमति दीं आ चलाईं {#autorizar-e-executar}

एक्जीक्यूटेबल, डायरेक्टरी, स्क्रिप्ट आ निर्भरता जाँचीं। जब हो सके, पूरा पथ इस्तेमाल करीं। पैकेज मैनेजर के मंजूर कइल ओह कोड तक पहुँच भी देला जे ऊ चालू करेला। आर्गुमेंट स्थानीय दर्ज के हिस्सा होखेलें आ ओहमें गुप्त मान कबो ना होखे के चाहीं।

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

मंजूरी में पासवर्ड आ टर्मिनल में पुष्टि माँगल जाला। डिफ़ॉल्ट रूप से 60 मिनट चलेला, 1 से 1440 मिनट तक। बोलावे वाला के `--` के बाद ठीक ओही कमांड आ आर्गुमेंट फेर से देवे के पड़ी। कोर संशोधन, फोल्डर, लिंक आ एक्जीक्यूटेबल के SHA-256 जाँचेला। इंटरप्रेटर से लोड भइल स्क्रिप्ट आ निर्भरता के जिम्मेदारी रउआ पर बा।

जब तीनो स्ट्रीम इंटरैक्टिव टर्मिनल से जुड़ल होखें, त प्रोग्राम के ऊ टर्मिनल मिलेला। अगर कौनो स्ट्रीम रीडायरेक्ट बा, त [एजेंट](agents.md) वाला सीमित मोड लागू होखेला, बिना इनपुट आ आउटपुट के आ पाँच मिनट के सीमा संगे। `run` कमांड प्रोग्राम के निकासी कोड लौटावेला जब ऊ 0 आ 255 के बीच होखे।

## चाभी बदलीं आ इस्तेमाल करे वाला खोजीं {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

इतिहास के असली संख्या इस्तेमाल करीं। बहाली SSM में दोसर संस्करण बनावेला। सेवा जाँच आ लिखाई के बीच परमाणु शर्तिया बदलाव ना देवे। मेल ना खाए भा विफलता पर दोहरावे से पहिले इतिहास देखीं। पैरामीटर अपडेट कइला से बाहरी सेवा प्रदाता लगे क्रेडेंशियल ना बनेला ना रद्द होखेला।

डायग्नोस्टिक उपलब्ध पैरामीटर के VaultCenter से दर्ज आखिरी चलावल से मिलावेला। नया चाभी प्रोग्राम तक अगिला बेर चालू भइला पर पहुँचेला। `doctor` सभ ठीक रहला पर 0 से निकलेला, गायब नाँव भा पुरान संस्करण होखे त 2 से, आ पूछताछ विफल होखे त 1 से।

## खाली संदर्भ ले जाईं {#transportar-apenas-referencias}

मौजूदा फोल्डर में नया `vault.toml` बनावे खातिर `vaultcenter -w equipe -p editor manifest write` चलाईं। मैनिफेस्ट में प्रोजेक्ट के दर्ज पर्यावरण रहेलें। एके पर्यावरण वाला प्रोजेक्ट खातिर फाइल अइसन हो सकेला।

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

फाइल बाँटे से पहिले नाँव आ पथ के संवेदनशीलता जाँचीं। ओहमें मान, चलावे के स्थानीय पथ भा अनुमति ना रहेले। दोसर मशीन पर स्पेस दर्ज करीं, प्रोजेक्ट के फोल्डर में जाईं आ जाँच करीं।

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

दोसर लाइन **ओह पर्यावरण** के स्थानीय लिंक के ओह लिंक से बदल देला जे ओह घड़ी फाइल में बा। कौनो कमांड मैनिफेस्ट के अपने आप ना पढ़े। चलावे के अनुमति देवे से पहिले काम के फेर से जाँचीं।

## कमांड के संदर्भ {#referencia-de-comandos}

सभ कमांड पर लागे वाला विकल्प:

| विकल्प | असर |
| --- | --- |
| `-w`, `--workspace` | तिजोरी चुनेला। बिना एकरा के स्थानीय तिजोरी लागेला। AWS आ डेमो खातिर चुनाव हमेशा साफ होखेला। |
| `-p`, `--project` | VaultCenter में दर्ज प्रोजेक्ट। |
| `-e`, `--env` | प्रोजेक्ट के पर्यावरण। डिफ़ॉल्ट `dev` बा। |
| `--json` | हर नतीजा पर JSON के एगो लाइन, स्क्रिप्ट खातिर। |

| कमांड | का करेला |
| --- | --- |
| `demo` | AWS छुए बिना अलग डेमो तइयार करेला। |
| `profiles` | AWS CLI के स्थानीय प्रोफाइल गिनावेला। |
| `login --profile P --region R [--sso]` | ब्राउजर में प्रोफाइल के प्रमाणीकरण खोलेला। |
| `identify --profile P --region R` | STS से प्रोफाइल के खाता जाँचेला। |
| `workspaces` | दर्ज तिजोरी गिनावेला। |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | सेशन जाँचला के बाद `-w` के तिजोरी के खाता, इलाका आ प्रीफिक्स से जोड़ेला। |
| `list` | चाभी के खाली मेटाडेटा गिनावेला। |
| `compare --confirm` | मेमोरी में 60 जुड़ल चाभी तक के तुलना करेला आ खाली दोहरावल पथ देखावेला। |
| `save CAMINHO [--expected-version N] [--stdin]` | चाभी बनावेला भा नया संस्करण लिखेला। मान बिना इको के पढ़ेला। |
| `history CAMINHO` | संस्करण गिनावेला, मान बिना। |
| `restore CAMINHO --version N --expected-version M --confirm` | पुरान संस्करण के नया संस्करण के रूप में कॉपी करेला। |
| `projects` | प्रोजेक्ट आ लिंक गिनावेला। |
| `init` | `-w`, `-p` आ `-e` खातिर मौजूदा फोल्डर दर्ज करेला। |
| `bind NOME=/caminho... [--replace]` | लिंक जोड़ेला। बदलाव ओह पर्यावरण के अनुमति रद्द करेला। |
| `unbind NOME...` | चाभी मेटवले बिना स्थानीय लिंक हटावेला। |
| `manifest write` / `manifest apply [--confirm]` | मौजूदा फोल्डर के `vault.toml` लिखेला भा लागू करेला। |
| `scan` | मौजूदा फोल्डर के `.env` फाइल गिनावेला, उनके खोलले बिना। |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | आयात के प्रीव्यू देखावेला। खाली `--map` आ `--apply` संगे लिखेला। |
| `doctor` | गायब नाँव आ पुरान संस्करण बतावेला। बाकी रहे पर 2 से निकलेला। |
| `export ARQUIVO --confirm` | मान सादा टेक्स्ट में नया फाइल में लिखेला, सीमित अनुमति संगे। |
| `backup ARQUIVO` | स्थानीय तिजोरी के सगरो संस्करण के एन्क्रिप्टेड कॉपी बनावेला। |
| `recover ARQUIVO` | कॉपी के खाली स्थानीय तिजोरी में बहाल करेला। |
| `approve [--ttl-minutes N] -- COMANDO...` | ठीक-ठीक एगो कमांड के 1 से 1440 मिनट खातिर अनुमति देला (डिफ़ॉल्ट 60)। |
| `revoke -- COMANDO...` | ठीक-ठीक एगो कमांड के अनुमति रद्द करेला। |
| `run -- COMANDO...` | अनुमति पावल काम चलावेला। |
| `audit` | स्थानीय घटना देखावेला, मान बिना। |
| `request NOME` | पहुँच देले बिना स्थानीय गतिविधि में निहोरा दर्ज करेला। |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | stdio पर MCP सर्वर चालू करेला। [एजेंट आ MCP](agents.md) देखीं। |

हर कमांड `--help` मानेला जेमें विकल्प के पूरा विवरण बा।
