---
title: ተርሚናል
---

# VaultCenter በተርሚናል

`vaultcenter` ሁለትዮሽ ፋይል ከዴስክቶፑ ጋር ተመሳሳይ ካታሎግ፣ የይለፍ ቃልና ማገናኛዎች ይጠቀማል። `-w` ከሌለ መድረሻው አካባቢያዊው ማከማቻ ነው። ለተጠበቁ ሥራዎች የይለፍ ቃሉ በተርሚናል ያለ ማሚቶ ይነበባል። የመጀመሪያው የተጠበቀ አጠቃቀም የይለፍ ቃሉን እንዲያቀናብሩ ያስችላል። መስኮቱ ቢቆለፍም ሜታዳታ እና ተፈጻሚ ፈቃድ ያላቸው ተግባራት መሥራት ይቀጥላሉ።

ሙሉው ጥቅል ሁለት አማራጭ ፕሮግራሞችን ያካትታል። ቀድመው የጸደቁ ፖሊሲዎችን ለማስኬድና የOpenAI የአገልግሎት መለያ ለማስተዳደር [`vaultcenter-rotate`](rotation.md) ን ይጠቀሙ። አንድን ተግባር በጊዜያዊ የAWS የመግቢያ ማረጋገጫዎች ለመፍቀድ [`vaultcenter-session`](temporary-sessions.md) ን ይጠቀሙ። በRPM እና DEB ጥቅሎች ውስጥ እነዚህ ፕሮግራሞች በ`/usr/lib/vaultcenter/bin` ውስጥ ናቸው።

## አካባቢያዊ ማከማቻ {#cofre-local}

በፕሮጀክቱ አቃፊ ውስጥ ያስኬዱ። ቅጂው የአካባቢያዊ ቁልፎችን ሁሉንም ስሪቶች ያካትታል። ከፕሮጀክቱ ውጭ አዲስ ፋይል ይምረጡ።

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

ባዶ ማከማቻ ባለው ጭነት ውስጥ `vaultcenter recover "$HOME/VaultCenter.vcbackup"` ን ይጠቀሙ። ኮምፒውተር ከመቀየርዎ በፊት [የመልሶ ማግኛ መመሪያውን](local-vault.md) ያማክሩ።

## ያለ AWS መለያ መሞከር {#teste-sem-conta-aws}

በማከማቻው ሥር የተረጋጋውን Rust በመጠቀም CLI ን ይጫኑ።

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

የ`demo` መገለጫ ምናባዊ ስሪቶችንና ውሂብን ብቻ ያስቀምጣል። `simular` ትዕዛዝ ሂደት ሳያስጀምር የተጠቀመውን ስሪት ያዘምናል። ማሳያው የ`save` ግቤትን ችላ ይላል፤ የሚስጥር ፋይሎችን ማንበብና ወደ ውጭ መላክንም እምቢ ይላል።

እያንዳንዱ ትዕዛዝ `--help` ይቀበላል። ለአንድ ውጤት አንድ የJSON መስመር ለማግኘት `--json` ን ይጠቀሙ። ነባሪው አካባቢ `dev` ነው። የAWS መለያዎችንና ማሳያውን በ`-w` እና ፕሮጀክቱን በ`-p` በግልጽ ይምረጡ። የአሁኑ ማውጫ መለያን በራሱ በጭራሽ አይወስንም።

## መለያ ማገናኘት {#conectar-uma-conta}

የሚከተሉት ምሳሌዎች ምናባዊ ስሞችን ይጠቀማሉ። በAWS CLI v2 ውስጥ ለቅድመ ቅጥያዎ አነስተኛ ፈቃዶች ያለው መገለጫ ያዋቅሩ። ከIAM Identity Center ጋር `--sso` ን ይጠቀሙ። መገለጫው `aws login` የሚጠቀም ከሆነ ይህን አማራጭ ያስወግዱ። `ACCOUNT_ID` ን በሚጠበቀው መለያ 12 አሃዞች ያቀናብሩና ከማገናኘትዎ በፊት ከ`identify` ውጤት ጋር ያወዳድሩ።

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter ማንነቱን በSTS ያረጋግጣል፤ ማጣቀሻዎቹንም በተመረጠው ቅድመ ቅጥያ ይገድባል። የAWS መገለጫውና የIAM ፖሊሲው ይህንን መለያየት መከተል አለባቸው። ለግል መለያዎች፣ ለድርጅቶች እና የተለያየ የመዳረሻ ደረጃ ለሚፈልጉ አካባቢዎች የተለያዩ ቦታዎችን ይጠቀሙ።

## ቁልፍ መፍጠር እና ማጋራት {#criar-e-compartilhar-uma-chave}

`save` ትዕዛዝ እሴቱን ያለ ማሚቶ ይጠይቃል። ሚስጥሩን በነጋሪ እሴቶች ውስጥ አያስቀምጡ። በ`--stdin` እሴቱን ከሌላ ሂደት በግል ቱቦ በቀጥታ ያቅርቡ። አንባቢው የመጨረሻውን የመስመር መቁረጫ ያስወግዳል፤ እስከ 4096 ባይት ይቀበላል። መንገዱ አስቀድሞ ካለ መደበኛ ፍጥረት ይከሽፋል።

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

በእያንዳንዱ ፕሮጀክት አቃፊ ውስጥ ለአንድ አካባቢ አንድ ጊዜ `init` ን ይጠቀሙ። ከታች የመጀመሪያው ብሎክ ለአርታዒው አቃፊ ሲሆን ሁለተኛው ለጠቋሚው ነው።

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

መተግበሪያዎቹ ለአንድ መለኪያ የተለያዩ ስሞችን ሊጠቀሙ ይችላሉ። `bind` ማጣቀሻዎችን ያዋህዳል። ያለን ማገናኛ መንገድ ለመቀየር ምንጩን ይገምግሙና `bind --replace NOME=/caminho` ን ይጠቀሙ። አካባቢያዊውን ማገናኛ ብቻ ለማስወገድ `unbind NOME` ን ይጠቀሙ። የአቃፊ ወይም የማገናኛዎች ለውጥ የዚያን አካባቢ የማስኬድ ፈቃዶች ያሳጣል።

በተለያዩ መንገዶች ላይ አስቀድመው የተቀመጡ ድግግሞሾችን ለመመርመር `vaultcenter -w equipe compare --confirm` ን ይጠቀሙ። ማረጋገጫው በዚያ መለያ የተገናኙ እስከ 60 መለኪያዎችን በተፈታ መልኩ ማንበብን ይፈቅዳል። ንጽጽሩ በማስታወሻ ውስጥ ይከናወናል፤ የእኩል መንገዶችን ቡድኖች ብቻ ይመልሳል። ምንም ማጣቀሻ በራስ-ሰር አይለወጥም።

## ማስመጣት እና ወደ ውጭ መላክ {#importar-e-exportar}

በፕሮጀክቱ ሥር የአካባቢያዊ ፋይሎችን ስሞች ለመዘርዘር `scan` ን፣ ቅድመ እይታውን ለማንበብ ደግሞ ያለ `--apply` `import` ን ይጠቀሙ። ስሞቹን፣ የስሱ ውሂብ ምልክቶችን እና ድግግሞሾችን ይገምግሙ። በስም የሚደረግ ምደባ ለግምገማ እገዛ ብቻ ነው።

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- አንባቢው እስከ 1 MiB የሆኑ፣ እስከ 512 ተለዋዋጮች ያሏቸው፣ በ`.env`፣ `.env.sufixo` እና `nome.env` ቅርጸቶች ያሉ መደበኛ UTF-8 ፋይሎችን ይቀበላል። ማስመጣቱ በፕሮጀክቱ ውስጥ ያለ ፋይል ይጠይቃል። የሼል አፈጻጸም ወይም የተለዋዋጮች መስፋፋት የለም።
- ብዙ ተለዋዋጮችን ለመምረጥ `--map` ን ይድገሙ። በ`--apply` CLI ፋይሉን እንደገና ያነባል፣ በሚጻፍበት ጊዜ የዚያን ንባብ ወጥነት ያመሳክራል፣ በዚያ አፈጻጸም ውስጥ ያሉትን እሴቶች ይጠቀማል። ቀዳሚ ቅድመ እይታ የፋይሉን ስሪት አያስይዝም።
- በመድረሻው ውስጥ ያለ ተመሳሳይ እሴት እንደገና ሊያገለግል ይችላል። የተለየ እሴት ማስመጣቱን ይከለክላል። በበርካታ ፍጥረቶች መካከል የአውታረ መረብ ውድቀት የተወሰኑ መለኪያዎችን በSSM ውስጥ ሊተው ይችላል። ከመድገምዎ በፊት `list` እና `audit` ን ያመሳክሩ። ዋናው ፋይል አይነካም።
- ፕሮግራሙ በዲስክ ላይ ውሂብ ከጠየቀ ብቻ ወደ ውጭ ይላኩ። `vaultcenter -w equipe -p editor export .env.local --confirm` በፕሮጀክቱ አቃፊ ውስጥ በUnix ላይ `0600` ሁነታ ያለው አዲስ ቀላል የጽሑፍ ፋይል ይፈጥራል። ነባር ፋይሎች አይተኩም። የማውጫውን ፈቃዶችና የGit ማግለያ ደንቦችን ያመሳክሩ።

## መፍቀድ እና ማስኬድ {#autorizar-e-executar}

ተፈጻሚውን ፋይል፣ ማውጫውን፣ ስክሪፕቶቹንና ጥገኞቹን ይገምግሙ። ከተቻለ ሙሉ መንገድ ይጠቀሙ። የጥቅል አስተዳዳሪን ማጽደቅ እሱ የሚያስጀምረውንም ኮድ መዳረሻ ይሰጣል። ነጋሪ እሴቶቹ የአካባቢያዊው ምዝገባ አካል ናቸው፤ ሚስጥር በጭራሽ መያዝ የለባቸውም።

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

ማጽደቁ የይለፍ ቃልና በተርሚናል ውስጥ ማረጋገጫ ይጠይቃል። በነባሪ ለ60 ደቂቃ ያገለግላል፤ ከ1 እስከ 1440 ደቂቃ። ጥሪው ከ`--` በኋላ ትዕዛዙንና ትክክለኛ ነጋሪ እሴቶቹን መድገም አለበት። ኮሩ ክለሳውን፣ አቃፊውን፣ ማገናኛዎቹን እና የተፈጻሚውን ፋይል SHA-256 ያመሳክራል። በአስተርጓሚ የሚጫኑ ስክሪፕቶች እና ጥገኞች በኃላፊነትዎ ይቆያሉ።

ሦስቱ ፍሰቶች ከመስተጋብራዊ ተርሚናል ጋር ሲገናኙ ፕሮግራሙ ያንን ተርሚናል ይቀበላል። ማንኛውም ፍሰት ከተዘዋወረ የ[ረዳቶች](agents.md) የተገደበ ሁነታ ይሠራል፤ ያለ ግቤትና ያለ ውጤት፣ በአምስት ደቂቃ ገደብ። `run` ትዕዛዝ የፕሮግራሙን የመውጫ ኮድ ከ0 እስከ 255 ሲሆን ይመልሳል።

## ቁልፉን መቀየር እና ተጠቃሚዎቹን ማግኘት {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

ከታሪኩ እውነተኛ ቁጥሮችን ይጠቀሙ። መልሶ ማግኘት በSSM ውስጥ ሌላ ስሪት ይፈጥራል። አገልግሎቱ በማመሳከሪያውና በጽሑፉ መካከል አቶሚክ ሁኔታዊ ልውውጥ አይሰጥም። ልዩነት ወይም ውድቀት ሲያጋጥም ከመድገምዎ በፊት ታሪኩን ያማክሩ። መለኪያውን ማዘመን በውጫዊው አቅራቢ ላይ የመግቢያ ማረጋገጫውን አይፈጥርም ወይም አይሰርዝም።

ምርመራው የሚገኙትን መለኪያዎች በVaultCenter ከተመዘገበው የመጨረሻ አፈጻጸም ጋር ያወዳድራል። አዲስ ቁልፍ ፕሮግራሙን የሚደርሰው በሚቀጥለው ሲጀምር ብቻ ነው። `doctor` ሁሉም ወቅታዊ ሲሆን በ0፣ የጎደሉ ስሞች ወይም የቆዩ ስሪቶች ካሉ በ2፣ ጥያቄው ከከሸፈ በ1 ይወጣል።

## ማጣቀሻዎችን ብቻ ማጓጓዝ {#transportar-apenas-referencias}

በአሁኑ አቃፊ ውስጥ አዲስ `vault.toml` ለመፍጠር `vaultcenter -w equipe -p editor manifest write` ን ያስኬዱ። ማኒፌስቱ የፕሮጀክቱን የተመዘገቡ አካባቢዎች ያካትታል። አንድ አካባቢ ላለው ፕሮጀክት ፋይሉ እንዲህ ሊሆን ይችላል።

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

ፋይሉን ከማጋራትዎ በፊት የስሞችንና የመንገዶችን ሚስጥራዊነት ይገምግሙ። እሴቶችን፣ አካባቢያዊ የማስኬጃ መንገዶችን ወይም ፈቃዶችን አያካትትም። በሌላ ማሽን ላይ ቦታውን ያስመዝግቡ፣ ወደ ፕሮጀክቱ አቃፊ ይግቡ እና ያመሳክሩ።

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

ሁለተኛው መስመር **የዚያን አካባቢ** አካባቢያዊ ማገናኛዎች በዚያን ጊዜ በፋይሉ ውስጥ ባሉት ይተካል። ማኒፌስቱን በራስ-ሰር የሚያነብ ትዕዛዝ የለም። ማስኬዱን ከመፍቀድዎ በፊት ተግባሩን እንደገና ይገምግሙ።

## የትዕዛዞች ማጣቀሻ {#referencia-de-comandos}

ለሁሉም ትዕዛዞች የሚሠሩ አማራጮች፦

| አማራጭ | ውጤት |
| --- | --- |
| `-w`, `--workspace` | ማከማቻውን ይመርጣል። ያለ እሱ አካባቢያዊው ማከማቻ ይሠራል። ለAWS እና ለማሳያ ምርጫው ሁልጊዜ ግልጽ ነው። |
| `-p`, `--project` | በVaultCenter የተመዘገበ ፕሮጀክት። |
| `-e`, `--env` | የፕሮጀክቱ አካባቢ። ነባሪው `dev` ነው። |
| `--json` | ለስክሪፕቶች፣ ለአንድ ውጤት አንድ የJSON መስመር። |

| ትዕዛዝ | ምን ያደርጋል |
| --- | --- |
| `demo` | ወደ AWS ሳይደርስ የተገለለውን ማሳያ ያዘጋጃል። |
| `profiles` | አካባቢያዊ የAWS CLI መገለጫዎችን ይዘረዝራል። |
| `login --profile P --region R [--sso]` | የመገለጫውን ማረጋገጫ በአሳሹ ውስጥ ይከፍታል። |
| `identify --profile P --region R` | የመገለጫውን መለያ በSTS ያመሳክራል። |
| `workspaces` | የተመዘገቡ ማከማቻዎችን ይዘረዝራል። |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | ክፍለ ጊዜውን ካረጋገጠ በኋላ የ`-w` ማከማቻን ከመለያ፣ ክልል እና ቅድመ ቅጥያ ጋር ያገናኛል። |
| `list` | የቁልፎቹን ሜታዳታ ብቻ ይዘረዝራል። |
| `compare --confirm` | እስከ 60 የተገናኙ ቁልፎችን በማስታወሻ ውስጥ ያወዳድራል፤ የተደጋገሙ መንገዶችን ብቻ ያሳያል። |
| `save CAMINHO [--expected-version N] [--stdin]` | ቁልፍ ይፈጥራል ወይም አዲስ ስሪት ይጽፋል። እሴቱን ያለ ማሚቶ ያነባል። |
| `history CAMINHO` | ስሪቶቹን ያለ እሴቶች ይዘረዝራል። |
| `restore CAMINHO --version N --expected-version M --confirm` | የድሮ ስሪትን እንደ አዲስ ስሪት ይቀዳል። |
| `projects` | ፕሮጀክቶችንና ማገናኛዎችን ይዘረዝራል። |
| `init` | የአሁኑን አቃፊ ለ`-w`፣ ለ`-p` እና ለ`-e` ያስመዘግባል። |
| `bind NOME=/caminho... [--replace]` | ማገናኛዎችን ይጨምራል። ለውጦች የአካባቢውን ፈቃዶች ይሽራሉ። |
| `unbind NOME...` | ቁልፉን ሳይሰርዝ አካባቢያዊውን ማገናኛ ያስወግዳል። |
| `manifest write` / `manifest apply [--confirm]` | የአሁኑ አቃፊ `vault.toml` ን ይጽፋል ወይም ይተገብራል። |
| `scan` | የአሁኑን አቃፊ `.env` ፋይሎች ሳይከፍታቸው ይዘረዝራል። |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | የማስመጣቱን ቅድመ እይታ ያሳያል። የሚጽፈው በ`--map` እና በ`--apply` ብቻ ነው። |
| `doctor` | የጎደሉ ስሞችንና የቆዩ ስሪቶችን ይጠቁማል። በመጠባበቅ ላይ ያሉ ነገሮች ካሉ በ2 ይወጣል። |
| `export ARQUIVO --confirm` | እሴቶቹን በተገደበ ፈቃድ በአዲስ ፋይል ውስጥ በቀላል ጽሑፍ ይጽፋል። |
| `backup ARQUIVO` | የአካባቢያዊ ማከማቻውን ሁሉንም ስሪቶች የተመሰጠረ ቅጂ ይፈጥራል። |
| `recover ARQUIVO` | ቅጂን ባዶ በሆነ አካባቢያዊ ማከማቻ ውስጥ ይመልሳል። |
| `approve [--ttl-minutes N] -- COMANDO...` | አንድን ትክክለኛ ትዕዛዝ ከ1 እስከ 1440 ደቂቃ (በነባሪ 60) ይፈቅዳል። |
| `revoke -- COMANDO...` | የአንድን ትክክለኛ ትዕዛዝ ፈቃድ ይሽራል። |
| `run -- COMANDO...` | የተፈቀደ ተግባር ያስኬዳል። |
| `audit` | አካባቢያዊ ክስተቶችን ያለ እሴቶች ያሳያል። |
| `request NOME` | መዳረሻ ሳይሰጥ በአካባቢያዊ እንቅስቃሴ ውስጥ ጥያቄ ይመዘግባል። |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | የMCP አገልጋዩን በstdio ያስጀምራል። [ረዳቶች እና MCP](agents.md) ን ይመልከቱ። |

እያንዳንዱ ትዕዛዝ ሙሉ የአማራጮች መግለጫ ያለው `--help` ይቀበላል።
