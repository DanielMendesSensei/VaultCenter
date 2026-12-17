---
title: Diller
---

# VaultCenter dilleri

Masaüstü arayüzü dili sistemin tercihlerinden seçer. Değiştirmek için kilidi açmadan önce seçiciyi ya da **Ayarlar** bölümünü kullanın. **Sistem dili** seçeneği otomatik seçimi geri getirir. Uygulama, arayüzün yerel depolamasında yalnızca dil tercihinin kodunu saklar.

Seçim, birinci ve ikinci dil konuşurlarının toplam sayısına göre [Ethnologue 200](https://www.ethnologue.com/insights/ethnologue200/)'ün 2025 baskısını izler; sıralar için [herkese açık listeye](https://www.jetpunk.com/user-quizzes/1349201/200-most-spoken-languages-on-a-map?device=phone) bakın. Yıllık bir yeniden sıralamanın hâlihazırda sunulan dilleri kaldırmaması için baskı sabittir. Liste, Arapça ve Çince çeşitlerini ayırır. Portekizce için Brezilya çeşidi kullanılır. Eşleşme yoksa arayüz İngilizceyi kullanır.

## Kapsam ve inceleme {#cobertura-e-revisao}

Kataloglar uygulamanın içindedir. Dil değiştirme ağ olmadan çalışır. Kasanın hiçbir içeriği çeviriye gönderilmez. Değişken adları, proje verileri, dosya yolları ve referanslar çeviriden sonra eklenir. Terminal, MCP araç açıklamaları ve Zenity'nin harici seçicisi kendi kaynak dillerinde kalır. MCP App kartı, yapay zekâ istemcisinin dilini izler, uygulamayla aynı dilleri destekler ve istemcinin dili listede yoksa İngilizceye geçer. Bu belgeler Brezilya Portekizcesiyle yazılır ve arayüz dillerine yapay zekâyla çevrilir. Çevrilmiş her sayfa, henüz anadili konuşanlarca incelenmediğini bildirir.

Çeviriler yapay zekâ destekli yapılmıştır ve hâlâ anadili konuşanlarca incelenmelidir. Çalışmada yalnızca statik metin kullanıldı ve yerel ortamda [NLLB-200](https://huggingface.co/facebook/nllb-200-distilled-600M) ve [MADLAD-400](https://huggingface.co/google/madlad400-3b-mt) modelleri kullanıldı. Modeller VaultCenter ile dağıtılmaz. Batı Pencapçasının Şahmuki yazısı, harf çevirisiyle uyarlandı. Çince seçenekleri, bölgesel uyarlamalarla ortak yazılı teknik sözcük dağarcığını kullanır. Wu, Jin ve Xiang, Basitleştirilmiş Çinceden yola çıkar. Min Nan ve Hakka, Geleneksel Çinceden yola çıkar. Sudan ve Cezayir katalogları da standart Arapçayla terimleri paylaşır.

Otomatik olarak işaretlenen çevirilerde **English** düğmesi, bir karar vermeden önce bir iletişim kutusunun metnini kontrol etmenizi sağlar. Yerel onaylar da İngilizce başvuru metnini sunar. Yetki vermeden önce klasörü, ortamı, eylemi ve hedefi kontrol edin. Şüphe durumunda isteği iptal edin.

| Sıra | Dil | Seçicideki ad | Kod |
| ---: | --- | --- | --- |
| 1 | İngilizce | English | `en` |
| 2 | Mandarin Çincesi | 简体中文 | `zh-Hans` |
| 3 | Hintçe | हिन्दी | `hi` |
| 4 | İspanyolca | Español | `es` |
| 5 | Standart Modern Arapça | العربية | `ar` |
| 6 | Fransızca | Français | `fr` |
| 7 | Bengalce | বাংলা | `bn` |
| 8 | Brezilya Portekizcesi | Português (Brasil) | `pt-BR` |
| 9 | Rusça | Русский | `ru` |
| 10 | Endonezce | Bahasa Indonesia | `id` |
| 11 | Urduca | اردو | `ur` |
| 12 | Almanca | Deutsch | `de` |
| 13 | Japonca | 日本語 | `ja` |
| 14 | Nijerya Pidgin'i | Naijá | `pcm` |
| 15 | Mısır Arapçası | مصرى | `arz` |
| 16 | Marathi | मराठी | `mr` |
| 17 | Vietnamca | Tiếng Việt | `vi` |
| 18 | Telugu | తెలుగు | `te` |
| 19 | Hausa | Hausa | `ha` |
| 20 | Türkçe | Türkçe | `tr` |
| 21 | Batı Pencapçası | پنجابی (شاہ مکھی) | `pnb` |
| 22 | Svahili | Kiswahili | `sw` |
| 23 | Tagalogca | Tagalog | `tl` |
| 24 | Tamilce | தமிழ் | `ta` |
| 25 | Kantonca | 粵語 | `yue` |
| 26 | Wu | 吴语 | `wuu` |
| 27 | Farsça | فارسی | `fa` |
| 28 | Korece | 한국어 | `ko` |
| 29 | Tayca | ไทย | `th` |
| 30 | Cava dili | Basa Jawa | `jv` |
| 31 | İtalyanca | Italiano | `it` |
| 32 | Gujarati | ગુજરાતી | `gu` |
| 33 | Levanten Arapçası | العربية الشامية | `apc` |
| 34 | Amharca | አማርኛ | `am` |
| 35 | Kannada | ಕನ್ನಡ | `kn` |
| 36 | Bhojpuri | भोजपुरी | `bho` |
| 37 | Sudan Arapçası | العربية السودانية | `apd` |
| 38 | Yoruba | Yorùbá | `yo` |
| 39 | Jin | 晋语 | `cjy` |
| 40 | Min Nan | 閩南語 | `nan` |
| 41 | Lehçe | Polski | `pl` |
| 42 | Birmanca | မြန်မာဘာသာ | `my` |
| 43 | Cezayir Arapçası | الدارجة الجزائرية | `arq` |
| 44 | Hakka | 客家話 | `hak` |
| 45 | Lingala | Lingála | `ln` |
| 46 | Fas Arapçası | الدارجة المغربية | `ary` |
| 47 | Odia | ଓଡ଼ିଆ | `or` |
| 48 | Ukraynaca | Українська | `uk` |
| 49 | Xiang | 湘语 | `hsn` |
| 50 | Malayalam | മലയാളം | `ml` |

## Nasıl katkıda bulunulur {#como-contribuir}

1. Arayüzün kaynak metinleri, `t()` işlevine verilen, Brezilya Portekizcesindeki düz metinlerdir. Sözdizimi ağacından çıkarılan anahtarları listelemek için `node scripts/collect-i18n.mjs` kullanın.
2. `src/locales/<código>.json` ve `src/native-locales/<código>.json` içinde metin başına bir çeviri tutun. `{project}` gibi bir alanın içeriğini asla çevirmeyin. Elle yön kontrolleri eklemeyin. Arayüz, çift yönlü yalıtımı görüntüleme anında uygular.
3. `npm run check:i18n`, `npm run build`, `npm run test:ui` ve `cargo test --workspace --locked` komutlarını çalıştırın. Düzenlenen dilde onay ve ret denetimlerini kontrol edin. Akışları doğrulamak için uydurma veriler kullanın.
4. Bir çeviri pull request'i açarken dili ve ekranı belirtin. Kurgusal örnekler kullanın; gizli değerleri, kişisel dosyaları ve gerçek değerler içeren ekran görüntülerini eklemeyin.
