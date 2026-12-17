---
title: Languages
---

# VaultCenter languages

The desktop interface picks its language from the system preferences. To change it, use the selector before unlocking or in **Settings**. The **System language** option restores the automatic choice. The app saves only the code of the language preference, in the interface's local storage.

The selection follows the 2025 edition of the [Ethnologue 200](https://www.ethnologue.com/insights/ethnologue200/), ranked by total number of first- and second-language speakers, according to [the public list with the rankings](https://www.jetpunk.com/user-quizzes/1349201/200-most-spoken-languages-on-a-map?device=phone). The edition is fixed so that a yearly reordering does not remove languages that are already available. The list distinguishes varieties of Arabic and Chinese. Portuguese uses the Brazilian variant. When there is no match, the interface uses English.

## Coverage and review {#cobertura-e-revisao}

The catalogs ship inside the app. Switching languages works without a network connection. No vault content is sent for translation. Variable names, project data, file paths and references are inserted after translation. The terminal, the MCP tool descriptions and the external Zenity picker keep their source languages. The MCP App card follows the language of the AI client, with the same languages as the app, and uses English when the client's language is not on the list. This documentation is written in Brazilian Portuguese and translated by AI into the interface languages. Each translated page notes that it has not yet been reviewed by native speakers.

The translations are AI-assisted and still need review by native speakers. The work used only static text and included the [NLLB-200](https://huggingface.co/facebook/nllb-200-distilled-600M) and [MADLAD-400](https://huggingface.co/google/madlad400-3b-mt) models, run locally. The models are not distributed with VaultCenter. The Shahmukhi script for Western Punjabi was adapted through transliteration. The Chinese options use shared written technical vocabulary, with regional adaptations. Wu, Jin and Xiang start from Simplified Chinese. Min Nan and Hakka start from Traditional Chinese. The Sudanese and Algerian catalogs also share terms with Standard Arabic.

In translations marked as machine translations, the **English** button lets you check a dialog's text before you make a decision. Native confirmations also show the English reference text. Check the folder, the environment, the action and the destination before authorizing. If in doubt, cancel the request.

| Rank | Language | Name in the selector | Code |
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

1. The interface's source strings are Brazilian Portuguese literals passed to `t()`. Use `node scripts/collect-i18n.mjs` to list the keys extracted from the syntax tree.
2. Keep one translation per string in `src/locales/<código>.json` and in `src/native-locales/<código>.json`. Never translate the contents of a placeholder such as `{project}`. Do not add manual direction controls. The interface applies bidirectional isolation when it displays the text.
3. Run `npm run check:i18n`, `npm run build`, `npm run test:ui` and `cargo test --workspace --locked`. Check the confirm and reject controls in the language you edited. Use made-up data to test the flows.
4. When you open a translation pull request, state the language and the screen. Use fictitious examples and do not include secrets, personal files or screenshots with real values.
