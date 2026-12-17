---
title: Języki
---

# Języki VaultCenter

Interfejs desktopowy wybiera język na podstawie preferencji systemu. Aby go zmienić, użyj selektora przed odblokowaniem albo w sekcji **Ustawienia**. Opcja **Język systemu** przywraca wybór automatyczny. Aplikacja zapisuje w lokalnej pamięci interfejsu wyłącznie kod preferencji językowej.

Wybór opiera się na edycji z 2025 roku [Ethnologue 200](https://www.ethnologue.com/insights/ethnologue200/), według łącznej liczby osób mówiących w pierwszym i drugim języku, zgodnie z [publiczną listą z pozycjami](https://www.jetpunk.com/user-quizzes/1349201/200-most-spoken-languages-on-a-map?device=phone). Edycja jest ustalona na stałe, aby coroczna zmiana kolejności nie usuwała dostępnych już języków. Lista rozróżnia odmiany arabskiego i chińskiego. Portugalski występuje w wariancie brazylijskim. Gdy nie ma dopasowania, interfejs używa angielskiego.

## Zakres i weryfikacja {#cobertura-e-revisao}

Katalogi znajdują się w aplikacji. Zmiana języka działa bez sieci. Żadna zawartość sejfu nie jest wysyłana do tłumaczenia. Nazwy zmiennych, dane projektów, ścieżki plików i odniesienia są wstawiane po przetłumaczeniu. Terminal, opisy narzędzi MCP i zewnętrzny selektor Zenity zachowują swoje języki źródłowe. Karta MCP App podąża za językiem klienta AI, obsługuje te same języki co aplikacja i używa angielskiego, gdy języka klienta nie ma na liście. Ta dokumentacja jest pisana po portugalsku brazylijskim i tłumaczona przez AI na języki interfejsu. Każda przetłumaczona strona informuje, że nie została jeszcze sprawdzona przez native speakerów.

Tłumaczenia są wspomagane przez AI i nadal wymagają weryfikacji przez native speakerów. W pracy użyto wyłącznie tekstu statycznego i uwzględniono modele [NLLB-200](https://huggingface.co/facebook/nllb-200-distilled-600M) oraz [MADLAD-400](https://huggingface.co/google/madlad400-3b-mt) w środowisku lokalnym. Modele nie są dystrybuowane z VaultCenter. Pismo shahmukhi zachodniego pendżabskiego zostało dostosowane przez transliterację. Warianty chińskiego używają wspólnego pisanego słownictwa technicznego, z adaptacjami regionalnymi. Wu, jin i xiang wychodzą od chińskiego uproszczonego. Min Nan i hakka wychodzą od tradycyjnego. Katalogi sudański i algierski dzielą także terminy ze standardowym arabskim.

W tłumaczeniach oznaczonych jako automatyczne przycisk **English** pozwala sprawdzić tekst okna dialogowego przed podjęciem decyzji. Potwierdzenia natywne pokazują również tekst referencyjny po angielsku. Sprawdź folder, środowisko, akcję i miejsce docelowe, zanim autoryzujesz. W razie wątpliwości anuluj prośbę.

| Pozycja | Język | Nazwa w selektorze | Kod |
| ---: | --- | --- | --- |
| 1 | Angielski | English | `en` |
| 2 | Mandaryński | 简体中文 | `zh-Hans` |
| 3 | Hindi | हिन्दी | `hi` |
| 4 | Hiszpański | Español | `es` |
| 5 | Nowoczesny arabski standardowy | العربية | `ar` |
| 6 | Francuski | Français | `fr` |
| 7 | Bengalski | বাংলা | `bn` |
| 8 | Portugalski brazylijski | Português (Brasil) | `pt-BR` |
| 9 | Rosyjski | Русский | `ru` |
| 10 | Indonezyjski | Bahasa Indonesia | `id` |
| 11 | Urdu | اردو | `ur` |
| 12 | Niemiecki | Deutsch | `de` |
| 13 | Japoński | 日本語 | `ja` |
| 14 | Pidżyn nigeryjski | Naijá | `pcm` |
| 15 | Arabski egipski | مصرى | `arz` |
| 16 | Marathi | मराठी | `mr` |
| 17 | Wietnamski | Tiếng Việt | `vi` |
| 18 | Telugu | తెలుగు | `te` |
| 19 | Hausa | Hausa | `ha` |
| 20 | Turecki | Türkçe | `tr` |
| 21 | Pendżabski zachodni | پنجابی (شاہ مکھی) | `pnb` |
| 22 | Suahili | Kiswahili | `sw` |
| 23 | Tagalski | Tagalog | `tl` |
| 24 | Tamilski | தமிழ் | `ta` |
| 25 | Kantoński | 粵語 | `yue` |
| 26 | Wu | 吴语 | `wuu` |
| 27 | Perski | فارسی | `fa` |
| 28 | Koreański | 한국어 | `ko` |
| 29 | Tajski | ไทย | `th` |
| 30 | Jawajski | Basa Jawa | `jv` |
| 31 | Włoski | Italiano | `it` |
| 32 | Gudżarati | ગુજરાતી | `gu` |
| 33 | Arabski lewantyński | العربية الشامية | `apc` |
| 34 | Amharski | አማርኛ | `am` |
| 35 | Kannada | ಕನ್ನಡ | `kn` |
| 36 | Bhodżpuri | भोजपुरी | `bho` |
| 37 | Arabski sudański | العربية السودانية | `apd` |
| 38 | Joruba | Yorùbá | `yo` |
| 39 | Jin | 晋语 | `cjy` |
| 40 | Min Nan | 閩南語 | `nan` |
| 41 | Polski | Polski | `pl` |
| 42 | Birmański | မြန်မာဘာသာ | `my` |
| 43 | Arabski algierski | الدارجة الجزائرية | `arq` |
| 44 | Hakka | 客家話 | `hak` |
| 45 | Lingala | Lingála | `ln` |
| 46 | Arabski marokański | الدارجة المغربية | `ary` |
| 47 | Orija | ଓଡ଼ିଆ | `or` |
| 48 | Ukraiński | Українська | `uk` |
| 49 | Xiang | 湘语 | `hsn` |
| 50 | Malajalam | മലയാളം | `ml` |

## Jak współtworzyć {#como-contribuir}

1. Teksty źródłowe interfejsu to literały w brazylijskim portugalskim przekazywane do `t()`. Użyj `node scripts/collect-i18n.mjs`, aby wyświetlić klucze wyodrębnione z drzewa składniowego.
2. Utrzymuj jedno tłumaczenie na tekst w `src/locales/<código>.json` i w `src/native-locales/<código>.json`. Nigdy nie tłumacz zawartości pola takiego jak `{project}`. Nie dodawaj ręcznych znaków kontrolnych kierunku. Interfejs stosuje izolację dwukierunkową w momencie wyświetlania.
3. Uruchom `npm run check:i18n`, `npm run build`, `npm run test:ui` i `cargo test --workspace --locked`. Sprawdź kontrolki potwierdzenia i odmowy w edytowanym języku. Do weryfikacji przepływów używaj wymyślonych danych.
4. Otwierając pull request z tłumaczeniem, podaj język i ekran. Używaj fikcyjnych przykładów i nie dołączaj sekretów, plików osobistych ani zrzutów z prawdziwymi wartościami.
