---
title: Basa
---

# Basa VaultCenter

Antarmuka desktop milih basa miturut preferensi sistem. Kanggo ngganti, gunakna pamilih sadurunge mbukak kunci utawa ing **Setelan**. Opsi **Basa sistem** mulihake pilihan otomatis. Aplikasi mung nyimpen kode preferensi basa ing panyimpenan lokal antarmuka.

Pilihan ngetutake edisi 2025 saka [Ethnologue 200](https://www.ethnologue.com/insights/ethnologue200/), miturut cacahe total penutur basa pertama lan kaloro, miturut [dhaptar umum nganggo urutane](https://www.jetpunk.com/user-quizzes/1349201/200-most-spoken-languages-on-a-map?device=phone). Edisine ditetepake supaya urutan ulang taunan ora mbusak basa sing wis kasedhiya. Dhaptar mbedakake ragam basa Arab lan Cina. Basa Portugis nggunakake varian Brasil. Yen ora ana sing cocog, antarmuka nggunakake basa Inggris.

## Jangkoan lan pamriksan {#cobertura-e-revisao}

Katalog ana ing aplikasi. Ngganti basa bisa tanpa internet. Ora ana isi brankas sing dikirim kanggo diterjemahake. Jeneng variabel, data proyek, jalur file, lan referensi dilebokake sawise terjemahan. Terminal, katrangan piranti MCP, lan pamilih njaba Zenity tetep nganggo basa asline. Kertu MCP App ngetutake basa klien AI, nganggo basa sing padha karo app, lan nganggo basa Inggris yen basa klien ora ana ing dhaptar. Dokumentasi iki ditulis nganggo basa Portugis Brasil lan diterjemahake dening AI menyang basa-basa antarmuka. Saben kaca terjemahan ngandhani manawa durung dipriksa penutur asli.

Terjemahan dibantu AI lan isih mbutuhake pamriksan penutur asli. Pagaweane mung nggunakake teks statis lan nyakup model [NLLB-200](https://huggingface.co/facebook/nllb-200-distilled-600M) lan [MADLAD-400](https://huggingface.co/google/madlad400-3b-mt) ing lingkungan lokal. Model-model iku ora disebarake bareng VaultCenter. Aksara Shahmukhi kanggo Punjabi Kulon diadaptasi liwat transliterasi. Pilihan basa Cina nggunakake kosakata teknis tulis sing dienggo bareng, nganggo adaptasi regional. Wu, Jin, lan Xiang diwiwiti saka Cina Sederhana. Min Nan lan Hakka diwiwiti saka Tradisional. Katalog Sudan lan Aljazair uga nuduhake istilah karo basa Arab standar.

Ing terjemahan sing ditandhani otomatis, tombol **English** ngidini mriksa teks dialog sadurunge mutusake. Konfirmasi native uga nampilake teks referensi ing basa Inggris. Priksa folder, lingkungan, tindakan, lan tujuan sadurunge ngidini. Yen ragu, batalna panjaluk.

| Urutan | Basa | Jeneng ing pamilih | Kode |
| ---: | --- | --- | --- |
| 1 | Inggris | English | `en` |
| 2 | Mandarin | 简体中文 | `zh-Hans` |
| 3 | Hindi | हिन्दी | `hi` |
| 4 | Spanyol | Español | `es` |
| 5 | Arab standar modern | العربية | `ar` |
| 6 | Prancis | Français | `fr` |
| 7 | Bengali | বাংলা | `bn` |
| 8 | Portugis Brasil | Português (Brasil) | `pt-BR` |
| 9 | Rusia | Русский | `ru` |
| 10 | Indonesia | Bahasa Indonesia | `id` |
| 11 | Urdu | اردو | `ur` |
| 12 | Jerman | Deutsch | `de` |
| 13 | Jepang | 日本語 | `ja` |
| 14 | Pidgin Nigeria | Naijá | `pcm` |
| 15 | Arab Mesir | مصرى | `arz` |
| 16 | Marathi | मराठी | `mr` |
| 17 | Vietnam | Tiếng Việt | `vi` |
| 18 | Telugu | తెలుగు | `te` |
| 19 | Hausa | Hausa | `ha` |
| 20 | Turki | Türkçe | `tr` |
| 21 | Punjabi Kulon | پنجابی (شاہ مکھی) | `pnb` |
| 22 | Swahili | Kiswahili | `sw` |
| 23 | Tagalog | Tagalog | `tl` |
| 24 | Tamil | தமிழ் | `ta` |
| 25 | Kanton | 粵語 | `yue` |
| 26 | Wu | 吴语 | `wuu` |
| 27 | Persia | فارسی | `fa` |
| 28 | Korea | 한국어 | `ko` |
| 29 | Thai | ไทย | `th` |
| 30 | Jawa | Basa Jawa | `jv` |
| 31 | Italia | Italiano | `it` |
| 32 | Gujarati | ગુજરાતી | `gu` |
| 33 | Arab Levant | العربية الشامية | `apc` |
| 34 | Amharik | አማርኛ | `am` |
| 35 | Kannada | ಕನ್ನಡ | `kn` |
| 36 | Bhojpuri | भोजपुरी | `bho` |
| 37 | Arab Sudan | العربية السودانية | `apd` |
| 38 | Yoruba | Yorùbá | `yo` |
| 39 | Jin | 晋语 | `cjy` |
| 40 | Min Nan | 閩南語 | `nan` |
| 41 | Polandia | Polski | `pl` |
| 42 | Burma | မြန်မာဘာသာ | `my` |
| 43 | Arab Aljazair | الدارجة الجزائرية | `arq` |
| 44 | Hakka | 客家話 | `hak` |
| 45 | Lingala | Lingála | `ln` |
| 46 | Arab Maroko | الدارجة المغربية | `ary` |
| 47 | Odia | ଓଡ଼ିଆ | `or` |
| 48 | Ukraina | Українська | `uk` |
| 49 | Xiang | 湘语 | `hsn` |
| 50 | Malayalam | മലയാളം | `ml` |

## Carane nyumbang {#como-contribuir}

1. Teks sumber antarmuka yaiku literal ing basa Portugis Brasil sing diwenehake marang `t()`. Gunakna `node scripts/collect-i18n.mjs` kanggo nampilake kunci sing dijupuk saka wit sintaksis.
2. Jaga siji terjemahan saben teks ing `src/locales/<código>.json` lan ing `src/native-locales/<código>.json`. Aja nerjemahake isi kolom kayata `{project}`. Aja nglebokake kontrol arah manual. Antarmuka nerapake isolasi bidireksional nalika ditampilake.
3. Jalanna `npm run check:i18n`, `npm run build`, `npm run test:ui`, lan `cargo test --workspace --locked`. Priksa kontrol konfirmasi lan panolakan ing basa sing disunting. Gunakna data rekaan kanggo mriksa alur-alure.
4. Nalika mbukak pull request terjemahan, sebutna basa lan layare. Gunakna conto fiktif lan aja nglebokake rahasia, file pribadi, utawa tangkapan layar nganggo nilai nyata.
