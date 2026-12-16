# ଅବଦାନ ଦିଅନ୍ତୁ

VaultCenter [MIT ଲାଇସେନ୍ସ](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE) ଅଧୀନରେ ଓପନ୍ ସୋର୍ସ। ପରୀକ୍ଷା ପାଇଁ କାଳ୍ପନିକ ତଥ୍ୟ ଓ ଏକ ଅସ୍ଥାୟୀ ଫୋଲ୍ଡର୍ ବ୍ୟବହାର କରନ୍ତୁ। `.env` ଫାଇଲ୍, ପ୍ରକୃତ ଆକାଉଣ୍ଟର ସ୍କ୍ରିନ୍‌ସଟ୍ କିମ୍ବା SQLite କ୍ୟାଟାଲଗ୍ ଯୋଡ଼ନ୍ତୁ ନାହିଁ। ସୁରକ୍ଷା ତ୍ରୁଟି ପାଇଁ, [ବ୍ୟକ୍ତିଗତ ଚ୍ୟାନେଲ୍](security.md#comunicar-problemas) ବ୍ୟବହାର କରନ୍ତୁ।

## କୋଡ୍‌ର ଗଠନ {#estrutura-do-codigo}

| ଫୋଲ୍ଡର୍ | ବିଷୟବସ୍ତୁ |
| --- | --- |
| `core/` | Rust ରେ କୋର୍: ସ୍ଥାନୀୟ ଭଣ୍ଡାର, କ୍ରିପ୍ଟୋଗ୍ରାଫି, AWS, ଅନୁମୋଦନ, ଅନୁରୋଧ, କୀ ବଦଳ ଓ ବ୍ୟାକଅପ୍। |
| `cli/` | `vaultcenter` CLI, MCP ସର୍ଭର୍ ଏବଂ `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` ଓ `vaultcenter-session` ବାଇନାରୀ। |
| `src-tauri/` | Tauri 2 ରେ ଡେସ୍କଟପ୍। |
| `src/` | React ରେ ଇଣ୍ଟରଫେସ୍, ଭାଷା କ୍ୟାଟାଲଗ୍ ଓ ଷ୍ଟାଇଲ୍। |
| `scripts/` | Linux ପ୍ୟାକେଜିଂ, S3 ସେବା, systemd ୟୁନିଟ୍ ଓ କୀରିଂ ପରୀକ୍ଷା। |
| `plugins/` | MCP କ୍ଲାଏଣ୍ଟ୍ ପାଇଁ ସମୀକ୍ଷା କାର୍ଡ୍ ସହ ସ୍ଥାନୀୟ ପ୍ଲଗଇନ୍। |
| `tests/` | Playwright ସହ ଇଣ୍ଟରଫେସ୍ ପରୀକ୍ଷା। |
| `docs-site/` | MkDocs ରେ ଏହି ଡକ୍ୟୁମେଣ୍ଟେସନ୍। |

## ସ୍ଥାନୀୟ ଯାଞ୍ଚ {#verificacao-local}

[କମ୍ପାଇଲ୍‌ର ପୂର୍ବ ଆବଶ୍ୟକତା](install.md#compilar) ଇନଷ୍ଟଲ୍ ହେବା ପରେ, ମୂଳରେ ଚଲାନ୍ତୁ:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

କୀରିଂ ପରୀକ୍ଷା ଏକ ଫିଙ୍ଗି ଦିଆଯାଉଥିବା ସେସନ୍ ବ୍ୟବହାର କରେ। ଆପଣଙ୍କ ପ୍ରକୃତ ଭଣ୍ଡାର ବିରୁଦ୍ଧରେ କେବେ ପରୀକ୍ଷା ଚଲାନ୍ତୁ ନାହିଁ।

## ଡକ୍ୟୁମେଣ୍ଟେସନ୍ {#documentacao}

ବ୍ରାଜିଲର ପର୍ତ୍ତୁଗୀଜ୍ ମୂଳ ଭାଷା। ପୃଷ୍ଠାଗୁଡ଼ିକ `docs-site/docs/pt-BR/` ରେ ଅଛି ଏବଂ ପ୍ରତ୍ୟେକ ଅନୁବାଦ ଭାଷାର କୋଡ୍ ଥିବା ଏକ ଫୋଲ୍ଡରରେ, ସମାନ ଫାଇଲ୍ ନାମ ସହ। ପ୍ରତ୍ୟେକ ଭାଷାର ନେଭିଗେସନ୍ ଲେବଲ୍ ଓ ଥିମ୍‌ର ଟେକ୍ସଟ୍ `docs-site/i18n/<código>.json` ରେ ଅଛି।

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` `mkdocs.yml` ତିଆରି କରେ ଏବଂ କେବଳ ସମସ୍ତ ପୃଷ୍ଠା ଅନୁବାଦିତ ଥିବା ଭାଷା ଅନ୍ତର୍ଭୁକ୍ତ କରେ। ପର୍ତ୍ତୁଗୀଜ୍ ପୃଷ୍ଠା ବଦଳାଇଲେ, ଅନୁବାଦ ଅଦ୍ୟତନ କରନ୍ତୁ କିମ୍ବା କେଉଁଗୁଡ଼ିକ ପଛରେ ରହିଲା ତାହା ପୁଲ୍ ରିକ୍ୱେଷ୍ଟରେ ଜଣାନ୍ତୁ। ଶୀର୍ଷକ ଚିହ୍ନଟକାରୀ (`{#...}`), କୋଡ୍ ବ୍ଲକ୍ ଓ ପଥକୁ ଅନୁବାଦ ବିନା ରଖନ୍ତୁ।

## ଆପ୍‌ର ଅନୁବାଦ {#traducoes-do-app}

ଇଣ୍ଟରଫେସ୍‌ର ଏକ ଭାଷା ସୁଧାରିବା କିମ୍ବା ଯୋଡ଼ିବାର ପ୍ରକ୍ରିୟା [ଭାଷା](languages.md#como-contribuir) ରେ ଅଛି।

## ବ୍ରାଣ୍ଡ {#marca}

V ସବୁଜ ଓ ପୁଦିନା ରଙ୍ଗର ଦୁଇଟି ଭାଙ୍ଗିଥିବା ପଟି ମିଶାଏ। ମଝିରେ, ଷଡ଼ଭୁଜ କଟ୍ ଏକ ଭଣ୍ଡାରର ଯନ୍ତ୍ରର ଜୋଡ଼କୁ ମନେ ପକାଏ। ମୂଳ ଫାଇଲ୍ `public/vaultcenter.png`, ସ୍ୱଚ୍ଛତା ସହ 1024 × 1024 ର ଏକ PNG, ଏବଂ ବିତରଣର ଆଇକନ୍ `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` ରୁ ତିଆରି ହୁଏ। ଡିଜାଇନ୍ ଓ କୋଡ୍ ସମାନ MIT ଲାଇସେନ୍ସ ବ୍ୟବହାର କରେ।

ଏହି ଡକ୍ୟୁମେଣ୍ଟେସନ୍‌ର ଆଇକନ୍ [Lucide](https://lucide.dev/) ରୁ ଆସେ, ଯାହା ଆପ୍‌ରେ ବ୍ୟବହୃତ ସମାନ ସେଟ୍, ISC ଲାଇସେନ୍ସ ଅଧୀନରେ।
