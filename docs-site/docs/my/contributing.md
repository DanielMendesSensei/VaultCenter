# ပါဝင်ကူညီရန်

VaultCenter သည် [MIT လိုင်စင်](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE) အောက်ရှိ open source ဖြစ်သည်။ စမ်းသပ်ရန် စိတ်ကူးယဉ်ဒေတာနှင့် ယာယီဖိုလ်ဒါကို သုံးပါ။ `.env` ဖိုင်များ၊ အမှန်တကယ် အကောင့်များ၏ screenshot များ သို့မဟုတ် SQLite catalog များကို မတွဲပါနှင့်။ လုံခြုံရေးချို့ယွင်းချက်များအတွက် [ကိုယ်ပိုင်လမ်းကြောင်း](security.md#comunicar-problemas) ကို သုံးပါ။

## ကုဒ်၏ ဖွဲ့စည်းပုံ {#estrutura-do-codigo}

| ဖိုလ်ဒါ | အကြောင်းအရာ |
| --- | --- |
| `core/` | Rust core: စက်တွင်း လုံခြုံသေတ္တာ၊ ကုဒ်သွင်းခြင်း၊ AWS၊ ခွင့်ပြုချက်များ၊ တောင်းဆိုမှုများ၊ သော့လဲလှယ်မှုနှင့် backup။ |
| `cli/` | `vaultcenter` CLI၊ MCP server နှင့် `vaultcenter-app`၊ `vaultcenter-backup`၊ `vaultcenter-rotate` နှင့် `vaultcenter-session` binary များ။ |
| `src-tauri/` | Tauri 2 ဖြင့် ရေးထားသော ဒက်စ်တော့ပ်။ |
| `src/` | React ဖြင့် ရေးထားသော အင်တာဖေ့စ်၊ ဘာသာစကား catalog များနှင့် style များ။ |
| `scripts/` | Linux ပက်ကေ့ဂျ်ထုတ်ခြင်း၊ S3 ဝန်ဆောင်မှု၊ systemd units နှင့် keyring စမ်းသပ်မှုများ။ |
| `plugins/` | MCP client များအတွက် စစ်ဆေးမှုကတ်ပါသော စက်တွင်း plugin။ |
| `tests/` | Playwright ဖြင့် အင်တာဖေ့စ် စမ်းသပ်မှုများ။ |
| `docs-site/` | MkDocs ဖြင့် ရေးထားသော ဤစာတမ်းများ။ |

## စက်တွင်း စစ်ဆေးမှု {#verificacao-local}

[compile လုပ်ရန် လိုအပ်ချက်များ](install.md#compilar) ကို ထည့်သွင်းပြီးနောက် root တွင် run ပါ။

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

keyring စမ်းသပ်မှုများသည် စွန့်ပစ်နိုင်သော session တစ်ခုကို သုံးသည်။ သင့်စစ်မှန်သော လုံခြုံသေတ္တာကို ဆန့်ကျင်၍ စမ်းသပ်မှု ဘယ်တော့မှ မလုပ်ပါနှင့်။

## စာတမ်းများ {#documentacao}

ဘရာဇီးပေါ်တူဂီသည် မူရင်းဘာသာစကားဖြစ်သည်။ စာမျက်နှာများသည် `docs-site/docs/pt-BR/` ထဲတွင်ရှိပြီး ဘာသာပြန်တစ်ခုစီသည် ဘာသာစကားကုဒ်ပါသော ဖိုလ်ဒါတစ်ခုထဲတွင် ဖိုင်အမည်တူများဖြင့် ရှိသည်။ ဘာသာစကားတစ်ခုစီ၏ navigation အညွှန်းများနှင့် theme စာသားများသည် `docs-site/i18n/<código>.json` ထဲတွင်ရှိသည်။

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` သည် `mkdocs.yml` ကို ထုတ်ပေးပြီး စာမျက်နှာအားလုံး ဘာသာပြန်ပြီးသော ဘာသာစကားများကိုသာ ထည့်သည်။ ပေါ်တူဂီစာမျက်နှာတစ်ခု ပြောင်းလျှင် ဘာသာပြန်များကို အပ်ဒိတ်လုပ်ပါ၊ သို့မဟုတ် မည်သည့်ဘာသာပြန်များ ကျန်ရစ်သည်ကို pull request ထဲတွင် ပြောပါ။ ခေါင်းစဉ် identifier များ (`{#...}`)၊ ကုဒ်ပိတ်ဘလောက်များနှင့် လမ်းကြောင်းများကို မပြန်ဘဲ ထားပါ။

## အက်ပ်၏ ဘာသာပြန်များ {#traducoes-do-app}

အင်တာဖေ့စ်၏ ဘာသာစကားတစ်ခုကို ပြင်ရန် သို့မဟုတ် ထပ်ထည့်ရန် လုပ်ငန်းစဉ်ကို [ဘာသာစကားများ](languages.md#como-contribuir) တွင် ဖော်ပြထားသည်။

## အမှတ်တံဆိပ် {#marca}

V သည် အစိမ်းရောင်နှင့် မင့်ရောင်ဖြင့် ခေါက်ထားသော အစင်းနှစ်ခုကို ပေါင်းစပ်ထားသည်။ အလယ်ရှိ ဟက်ဆာဂွန် ခွက်သည် လုံခြုံသေတ္တာ၏ လုပ်ဆောင်ပုံကို သတိရစေသည်။ မူရင်းဖိုင်မှာ `public/vaultcenter.png` ဖြစ်ပြီး ပွင့်လင်းမြင်သာမှုပါသော 1024 × 1024 PNG ဖြစ်သည်။ ဖြန့်ချိရေး အိုင်ကွန်များကို `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` မှ ထုတ်သည်။ ဒီဇိုင်းနှင့် ကုဒ်သည် MIT လိုင်စင်တူကို သုံးသည်။

ဤစာတမ်းများရှိ အိုင်ကွန်များသည် အက်ပ်ထဲတွင် သုံးသော အစုတူ [Lucide](https://lucide.dev/) မှ ဖြစ်ပြီး ISC လိုင်စင်အောက်တွင် ရှိသည်။
