---
title: Sprachen
---

# Sprachen von VaultCenter

Die Desktop-Oberfläche wählt die Sprache anhand der Systemeinstellungen. Zum Wechseln verwenden Sie die Auswahl vor dem Entsperren oder unter **Einstellungen**. Die Option **Systemsprache** stellt die automatische Wahl wieder her. Die Anwendung speichert nur den Code der Spracheinstellung im lokalen Speicher der Oberfläche.

Die Auswahl folgt der Ausgabe 2025 des [Ethnologue 200](https://www.ethnologue.com/insights/ethnologue200/), nach der Gesamtzahl der Sprecher der ersten und zweiten Sprache, laut [der öffentlichen Liste mit den Platzierungen](https://www.jetpunk.com/user-quizzes/1349201/200-most-spoken-languages-on-a-map?device=phone). Die Ausgabe ist festgelegt, damit eine jährliche Neuordnung keine bereits verfügbaren Sprachen entfernt. Die Liste unterscheidet Varietäten des Arabischen und des Chinesischen. Portugiesisch verwendet die brasilianische Variante. Gibt es keine Entsprechung, verwendet die Oberfläche Englisch.

## Abdeckung und Prüfung {#cobertura-e-revisao}

Die Kataloge liegen in der Anwendung. Der Sprachwechsel funktioniert ohne Netzwerk. Es werden keine Inhalte des Tresors zur Übersetzung gesendet. Variablennamen, Projektdaten, Dateipfade und Referenzen werden nach der Übersetzung eingefügt. Das Terminal, die Beschreibungen der MCP-Werkzeuge und die externe Zenity-Auswahl behalten ihre Ausgangssprachen. Die Karte der MCP App folgt der Sprache des KI-Clients, mit denselben Sprachen wie die Anwendung, und verwendet Englisch, wenn die Sprache des Clients nicht in der Liste steht. Diese Dokumentation ist auf brasilianischem Portugiesisch geschrieben und wird per KI in die Sprachen der Oberfläche übersetzt. Jede übersetzte Seite weist darauf hin, dass sie noch nicht von Muttersprachlern geprüft wurde.

Die Übersetzungen sind KI-gestützt und müssen noch von Muttersprachlern geprüft werden. Für die Arbeit wurde nur statischer Text verwendet, und es kamen die Modelle [NLLB-200](https://huggingface.co/facebook/nllb-200-distilled-600M) und [MADLAD-400](https://huggingface.co/google/madlad400-3b-mt) in einer lokalen Umgebung zum Einsatz. Die Modelle werden nicht mit VaultCenter ausgeliefert. Die Shahmukhi-Schrift des Westlichen Punjabi wurde durch Transliteration angepasst. Die chinesischen Optionen verwenden gemeinsames geschriebenes Fachvokabular mit regionalen Anpassungen. Wu, Jin und Xiang gehen vom vereinfachten Chinesisch aus. Min Nan und Hakka gehen vom traditionellen aus. Die sudanesischen und algerischen Kataloge teilen außerdem Begriffe mit dem Hocharabischen.

Bei als automatisch gekennzeichneten Übersetzungen erlaubt die Schaltfläche **English**, den Text eines Dialogs zu prüfen, bevor Sie entscheiden. Auch native Bestätigungen zeigen den englischen Referenztext. Prüfen Sie den Ordner, die Umgebung, die Aktion und das Ziel, bevor Sie autorisieren. Brechen Sie die Anfrage im Zweifel ab.

| Platz | Sprache | Name in der Auswahl | Code |
| ---: | --- | --- | --- |
| 1 | Englisch | English | `en` |
| 2 | Mandarin | 简体中文 | `zh-Hans` |
| 3 | Hindi | हिन्दी | `hi` |
| 4 | Spanisch | Español | `es` |
| 5 | Modernes Standardarabisch | العربية | `ar` |
| 6 | Französisch | Français | `fr` |
| 7 | Bengalisch | বাংলা | `bn` |
| 8 | Brasilianisches Portugiesisch | Português (Brasil) | `pt-BR` |
| 9 | Russisch | Русский | `ru` |
| 10 | Indonesisch | Bahasa Indonesia | `id` |
| 11 | Urdu | اردو | `ur` |
| 12 | Deutsch | Deutsch | `de` |
| 13 | Japanisch | 日本語 | `ja` |
| 14 | Nigerianisches Pidgin | Naijá | `pcm` |
| 15 | Ägyptisch-Arabisch | مصرى | `arz` |
| 16 | Marathi | मराठी | `mr` |
| 17 | Vietnamesisch | Tiếng Việt | `vi` |
| 18 | Telugu | తెలుగు | `te` |
| 19 | Hausa | Hausa | `ha` |
| 20 | Türkisch | Türkçe | `tr` |
| 21 | Westliches Punjabi | پنجابی (شاہ مکھی) | `pnb` |
| 22 | Swahili | Kiswahili | `sw` |
| 23 | Tagalog | Tagalog | `tl` |
| 24 | Tamil | தமிழ் | `ta` |
| 25 | Kantonesisch | 粵語 | `yue` |
| 26 | Wu | 吴语 | `wuu` |
| 27 | Persisch | فارسی | `fa` |
| 28 | Koreanisch | 한국어 | `ko` |
| 29 | Thailändisch | ไทย | `th` |
| 30 | Javanisch | Basa Jawa | `jv` |
| 31 | Italienisch | Italiano | `it` |
| 32 | Gujarati | ગુજરાતી | `gu` |
| 33 | Levantinisch-Arabisch | العربية الشامية | `apc` |
| 34 | Amharisch | አማርኛ | `am` |
| 35 | Kannada | ಕನ್ನಡ | `kn` |
| 36 | Bhojpuri | भोजपुरी | `bho` |
| 37 | Sudanesisch-Arabisch | العربية السودانية | `apd` |
| 38 | Yoruba | Yorùbá | `yo` |
| 39 | Jin | 晋语 | `cjy` |
| 40 | Min Nan | 閩南語 | `nan` |
| 41 | Polnisch | Polski | `pl` |
| 42 | Birmanisch | မြန်မာဘာသာ | `my` |
| 43 | Algerisch-Arabisch | الدارجة الجزائرية | `arq` |
| 44 | Hakka | 客家話 | `hak` |
| 45 | Lingála | Lingála | `ln` |
| 46 | Marokkanisch-Arabisch | الدارجة المغربية | `ary` |
| 47 | Odia | ଓଡ଼ିଆ | `or` |
| 48 | Ukrainisch | Українська | `uk` |
| 49 | Xiang | 湘语 | `hsn` |
| 50 | Malayalam | മലയാളം | `ml` |

## So können Sie mitwirken {#como-contribuir}

1. Die Ausgangstexte der Oberfläche sind Literale in brasilianischem Portugiesisch, die an `t()` übergeben werden. Verwenden Sie `node scripts/collect-i18n.mjs`, um die aus dem Syntaxbaum extrahierten Schlüssel aufzulisten.
2. Pflegen Sie eine Übersetzung pro Text in `src/locales/<código>.json` und in `src/native-locales/<código>.json`. Übersetzen Sie nie den Inhalt eines Platzhalters wie `{project}`. Fügen Sie keine manuellen Richtungssteuerzeichen ein. Die Oberfläche wendet die bidirektionale Isolierung zum Zeitpunkt der Anzeige an.
3. Führen Sie `npm run check:i18n`, `npm run build`, `npm run test:ui` und `cargo test --workspace --locked` aus. Prüfen Sie die Bestätigungs- und Ablehnungssteuerelemente in der bearbeiteten Sprache. Verwenden Sie erfundene Daten, um die Abläufe zu prüfen.
4. Nennen Sie beim Öffnen eines Pull Requests für eine Übersetzung die Sprache und den Bildschirm. Verwenden Sie fiktive Beispiele und fügen Sie keine Geheimnisse, persönlichen Dateien oder Screenshots mit echten Werten bei.
