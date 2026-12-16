# ማበርከት

VaultCenter በ[MIT ፈቃድ](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE) ክፍት ምንጭ ነው። ለመሞከር ምናባዊ ውሂብና ጊዜያዊ አቃፊ ይጠቀሙ። `.env` ፋይሎችን፣ የእውነተኛ መለያዎች ቅጽበታዊ ምስሎችን ወይም የSQLite ካታሎጎችን አያያይዙ። ለደህንነት ጉድለቶች [የግል መስመሩን](security.md#comunicar-problemas) ይጠቀሙ።

## የኮዱ አወቃቀር {#estrutura-do-codigo}

| አቃፊ | ይዘት |
| --- | --- |
| `core/` | በRust የተጻፈ ኮር፦ አካባቢያዊ ማከማቻ፣ ምስጠራ፣ AWS፣ ፈቃዶች፣ ጥያቄዎች፣ የቁልፍ ለውጥ እና ምትኬ። |
| `cli/` | የ`vaultcenter` CLI፣ የMCP አገልጋዩ እና የ`vaultcenter-app`፣ `vaultcenter-backup`፣ `vaultcenter-rotate` እና `vaultcenter-session` ሁለትዮሽ ፋይሎች። |
| `src-tauri/` | በTauri 2 የተሠራው ዴስክቶፕ። |
| `src/` | በReact የተሠራው በይነገጽ፣ የቋንቋ ካታሎጎች እና ቅጦች። |
| `scripts/` | የLinux ማሸግ፣ የS3 አገልግሎት፣ የsystemd ክፍሎች እና የቁልፍ ማስቀመጫ ሙከራዎች። |
| `plugins/` | ለMCP ደንበኞች የግምገማ ካርድ ያለው አካባቢያዊ ተሰኪ። |
| `tests/` | በPlaywright የተሠሩ የበይነገጽ ሙከራዎች። |
| `docs-site/` | ይህ በMkDocs የተሠራ ሰነድ። |

## አካባቢያዊ ማረጋገጫ {#verificacao-local}

[የግንባታ ቅድመ ሁኔታዎች](install.md#compilar) ከተጫኑ በኋላ በሥሩ ያስኬዱ፦

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

የቁልፍ ማስቀመጫ ሙከራዎች የሚጣል ክፍለ ጊዜ ይጠቀማሉ። ሙከራዎችን በእውነተኛ ማከማቻዎ ላይ በጭራሽ አያስኬዱ።

## ሰነድ {#documentacao}

የብራዚል ፖርቱጋልኛ የመነሻ ቋንቋ ነው። ገጾቹ በ`docs-site/docs/pt-BR/` ውስጥ ሲሆኑ እያንዳንዱ ትርጉም በቋንቋው ኮድ በተሰየመ አቃፊ ውስጥ በተመሳሳይ የፋይል ስሞች ይቀመጣል። የእያንዳንዱ ቋንቋ የአሰሳ ስያሜዎችና የገጽታ ጽሑፎች በ`docs-site/i18n/<código>.json` ውስጥ ናቸው።

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` የ`mkdocs.yml` ን ይፈጥራል፤ ገጾቹ ሁሉ የተተረጎሙባቸውን ቋንቋዎች ብቻ ያካትታል። በፖርቱጋልኛ አንድ ገጽ ሲቀይሩ ትርጉሞቹን ያዘምኑ፤ ወይም የትኞቹ ወደኋላ እንደቀሩ በpull request ውስጥ ያሳውቁ። የርዕስ መለያዎችን (`{#...}`)፣ የኮድ ብሎኮችንና መንገዶችን ሳይተረጎሙ ያቆዩ።

## የመተግበሪያ ትርጉሞች {#traducoes-do-app}

የበይነገጽ ቋንቋን ለማስተካከል ወይም ለመጨመር የሚደረገው ሂደት በ[ቋንቋዎች](languages.md#como-contribuir) ውስጥ ነው።

## ምልክት {#marca}

V የሚለው ፊደል በአረንጓዴና በአዝሙድ ቀለም የታጠፉ ሁለት ሰንበር ያጣምራል። በመሃሉ ያለው ባለስድስት ማዕዘን ቅርጽ የማከማቻ ሳጥን አሠራር መጋጠሚያን ያስታውሳል። ዋናው ፋይል `public/vaultcenter.png` ነው፤ ግልጽነት ያለው 1024 × 1024 PNG ሲሆን የስርጭት አዶዎች በ`npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` ይወጣሉ። ንድፉና ኮዱ ተመሳሳይ የMIT ፈቃድ ይጠቀማሉ።

የዚህ ሰነድ አዶዎች በመተግበሪያው ውስጥ ከሚጠቀመው ተመሳሳይ ስብስብ ከ[Lucide](https://lucide.dev/) የመጡ ሲሆን በISC ፈቃድ ስር ናቸው።
