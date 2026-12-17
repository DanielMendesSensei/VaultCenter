---
title: Languages
---

# Languages of VaultCenter

Di desktop interface dey choose di language from di preferences of di system. To change am, use di selector before you unlock or inside **Settings**. Di option **Language wey di system dey use** dey bring back di automatic choice. Di app dey save only di code of di language preference inside di local storage of di interface.

Di selection dey follow di 2025 edition of [Ethnologue 200](https://www.ethnologue.com/insights/ethnologue200/), by total number of first-language and second-language speakers, based on [di public list wey show di positions](https://www.jetpunk.com/user-quizzes/1349201/200-most-spoken-languages-on-a-map?device=phone). Dem fix di edition so say yearly reordering no go remove languages wey already dey available. Di list dey separate varieties of Arabic and Chinese. Portuguese dey use di Brazil variant. If nothing match, di interface dey use English.

## Coverage and review {#cobertura-e-revisao}

Di catalogues dey inside di application. Di change of language dey work without internet. No content of di vault dey go for translation. Variable names, project data, file paths and references dey enter after di translation. Di terminal, di descriptions of MCP tools and di external Zenity picker dey keep dia original languages. Di MCP App card dey follow di language of di AI client, with di same languages as di app, and e dey use English if di client language no dey for di list. Dem write dis documentation for Brazilian Portuguese and AI translate am to di languages of di interface. Each translated page dey tell you say native speakers never review am.

AI dey help with di translations and dem still need review from native speakers. Di work use only static text and e include di models [NLLB-200](https://huggingface.co/facebook/nllb-200-distilled-600M) and [MADLAD-400](https://huggingface.co/google/madlad400-3b-mt) for local environment. Dem no dey distribute di models with VaultCenter. Dem adapt di Shahmukhi script of Western Punjabi through transliteration. Di Chinese options dey use shared written technical vocabulary, with regional adaptations. Wu, Jin and Xiang start from Simplified Chinese. Min Nan and Hakka start from Traditional. Di Sudanese and Algerian catalogues also share terms with Standard Arabic.

For translations wey dem mark as automatic, di **English** button dey allow you check di text of dialog before you make decision. Native confirmations dey show di English reference text too. Check di folder, di environment, di action and di destination before you approve. If you dey doubt, cancel di request.

| Number | Language | Name for di picker | Code |
| ---: | --- | --- | --- |
| 1 | English | English | `en` |
| 2 | Mandarin | 简体中文 | `zh-Hans` |
| 3 | Hindi | हिन्दी | `hi` |
| 4 | Spanish | Español | `es` |
| 5 | Modern Standard Arabic | العربية | `ar` |
| 6 | French | Français | `fr` |
| 7 | Bengali | বাংলা | `bn` |
| 8 | Brazilian Portuguese | Português (Brasil) | `pt-BR` |
| 9 | Russian | Русский | `ru` |
| 10 | Indonesian | Bahasa Indonesia | `id` |
| 11 | Urdu | اردو | `ur` |
| 12 | German | Deutsch | `de` |
| 13 | Japanese | 日本語 | `ja` |
| 14 | Nigerian Pidgin | Naijá | `pcm` |
| 15 | Egyptian Arabic | مصرى | `arz` |
| 16 | Marathi | मराठी | `mr` |
| 17 | Vietnamese | Tiếng Việt | `vi` |
| 18 | Telugu | తెలుగు | `te` |
| 19 | Hausa | Hausa | `ha` |
| 20 | Turkish | Türkçe | `tr` |
| 21 | Western Punjabi | پنجابی (شاہ مکھی) | `pnb` |
| 22 | Swahili | Kiswahili | `sw` |
| 23 | Tagalog | Tagalog | `tl` |
| 24 | Tamil | தமிழ் | `ta` |
| 25 | Cantonese | 粵語 | `yue` |
| 26 | Wu | 吴语 | `wuu` |
| 27 | Persian | فارسی | `fa` |
| 28 | Korean | 한국어 | `ko` |
| 29 | Thai | ไทย | `th` |
| 30 | Javanese | Basa Jawa | `jv` |
| 31 | Italian | Italiano | `it` |
| 32 | Gujarati | ગુજરાતી | `gu` |
| 33 | Levantine Arabic | العربية الشامية | `apc` |
| 34 | Amharic | አማርኛ | `am` |
| 35 | Kannada | ಕನ್ನಡ | `kn` |
| 36 | Bhojpuri | भोजपुरी | `bho` |
| 37 | Sudanese Arabic | العربية السودانية | `apd` |
| 38 | Yoruba | Yorùbá | `yo` |
| 39 | Jin | 晋语 | `cjy` |
| 40 | Min Nan | 閩南語 | `nan` |
| 41 | Polish | Polski | `pl` |
| 42 | Burmese | မြန်မာဘာသာ | `my` |
| 43 | Algerian Arabic | الدارجة الجزائرية | `arq` |
| 44 | Hakka | 客家話 | `hak` |
| 45 | Lingala | Lingála | `ln` |
| 46 | Moroccan Arabic | الدارجة المغربية | `ary` |
| 47 | Odia | ଓଡ଼ିଆ | `or` |
| 48 | Ukrainian | Українська | `uk` |
| 49 | Xiang | 湘语 | `hsn` |
| 50 | Malayalam | മലയാളം | `ml` |

## How to contribute {#como-contribuir}

1. Di source texts of di interface na literal Brazilian Portuguese strings wey dem pass to `t()`. Use `node scripts/collect-i18n.mjs` to list di keys wey dem extract from di syntax tree.
2. Keep one translation for each text inside `src/locales/<código>.json` and `src/native-locales/<código>.json`. No ever translate di content of field like `{project}`. No include manual direction controls. Di interface dey apply bidirectional isolation wen e dey show di text.
3. Run `npm run check:i18n`, `npm run build`, `npm run test:ui` and `cargo test --workspace --locked`. Check di confirm and reject controls for di language wey you edit. Use invented data to check di flows.
4. When you open translation pull request, tell us di language and di screen. Use sample examples and no include secrets, personal files or screenshots wey get real values.
