---
title: Bahasa
---

# Bahasa VaultCenter

Antarmuka desktop memilih bahasa dari preferensi sistem. Untuk mengubahnya, gunakan pemilih sebelum membuka kunci atau di **Pengaturan**. Opsi **Bahasa sistem** mengembalikan pilihan otomatis. Aplikasi hanya menyimpan kode preferensi bahasa di penyimpanan lokal antarmuka.

Pilihan bahasa mengikuti edisi 2025 [Ethnologue 200](https://www.ethnologue.com/insights/ethnologue200/), berdasarkan jumlah total penutur bahasa pertama dan kedua, sesuai [daftar publik dengan peringkatnya](https://www.jetpunk.com/user-quizzes/1349201/200-most-spoken-languages-on-a-map?device=phone). Edisinya dikunci agar pengurutan ulang tahunan tidak menghapus bahasa yang sudah tersedia. Daftar ini membedakan ragam bahasa Arab dan Tionghoa. Bahasa Portugis memakai varian Brasil. Jika tidak ada yang cocok, antarmuka memakai bahasa Inggris.

## Cakupan dan peninjauan {#cobertura-e-revisao}

Katalog berada di dalam aplikasi. Pergantian bahasa berfungsi tanpa jaringan. Tidak ada isi brankas yang dikirim untuk diterjemahkan. Nama variabel, data proyek, path berkas, dan referensi disisipkan setelah terjemahan. Terminal, deskripsi alat MCP, dan pemilih eksternal Zenity mempertahankan bahasa aslinya. Kartu MCP App mengikuti bahasa klien AI, dengan bahasa yang sama seperti aplikasi, dan memakai bahasa Inggris bila bahasa klien tidak ada dalam daftar. Dokumentasi ini ditulis dalam bahasa Portugis Brasil dan diterjemahkan oleh AI ke bahasa-bahasa antarmuka. Setiap halaman terjemahan memberi tahu bahwa belum ditinjau penutur asli.

Terjemahan dibantu AI dan masih memerlukan peninjauan penutur asli. Pekerjaan ini hanya memakai teks statis dan menyertakan model [NLLB-200](https://huggingface.co/facebook/nllb-200-distilled-600M) dan [MADLAD-400](https://huggingface.co/google/madlad400-3b-mt) di lingkungan lokal. Model-model itu tidak didistribusikan bersama VaultCenter. Aksara Shahmukhi untuk Punjabi Barat diadaptasi lewat transliterasi. Pilihan bahasa Tionghoa memakai kosakata teknis tertulis yang sama, dengan penyesuaian regional. Wu, Jin, dan Xiang berangkat dari aksara Tionghoa sederhana. Min Nan dan Hakka berangkat dari aksara tradisional. Katalog bahasa Arab Sudan dan Aljazair juga berbagi istilah dengan bahasa Arab standar.

Pada terjemahan yang ditandai otomatis, tombol **English** memungkinkan Anda memeriksa teks dialog sebelum mengambil keputusan. Konfirmasi native juga menampilkan teks acuan dalam bahasa Inggris. Periksa folder, lingkungan, aksi, dan tujuan sebelum mengotorisasi. Jika ragu, batalkan permintaan.

| Peringkat | Bahasa | Nama di pemilih | Kode |
| ---: | --- | --- | --- |
| 1 | Inggris | English | `en` |
| 2 | Mandarin | 简体中文 | `zh-Hans` |
| 3 | Hindi | हिन्दी | `hi` |
| 4 | Spanyol | Español | `es` |
| 5 | Arab Standar Modern | العربية | `ar` |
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
| 21 | Punjabi Barat | پنجابی (شاہ مکھی) | `pnb` |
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
| 33 | Arab Levantin | العربية الشامية | `apc` |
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

## Cara berkontribusi {#como-contribuir}

1. Teks sumber antarmuka berupa literal bahasa Portugis Brasil yang diteruskan ke `t()`. Gunakan `node scripts/collect-i18n.mjs` untuk mendaftar kunci yang diekstrak dari pohon sintaksis.
2. Pertahankan satu terjemahan per teks di `src/locales/<código>.json` dan di `src/native-locales/<código>.json`. Jangan pernah menerjemahkan isi bidang seperti `{project}`. Jangan menyertakan kontrol arah manual. Antarmuka menerapkan isolasi dua arah saat menampilkan.
3. Jalankan `npm run check:i18n`, `npm run build`, `npm run test:ui`, dan `cargo test --workspace --locked`. Periksa kontrol konfirmasi dan penolakan di bahasa yang diedit. Gunakan data rekaan untuk memverifikasi alurnya.
4. Saat membuka pull request terjemahan, sebutkan bahasa dan layarnya. Gunakan contoh fiktif dan jangan menyertakan rahasia, berkas pribadi, atau tangkapan layar dengan nilai nyata.
