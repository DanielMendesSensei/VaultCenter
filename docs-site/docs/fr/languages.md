---
title: Langues
---

# Langues de VaultCenter

L’interface du bureau choisit la langue d’après les préférences du système. Pour la changer, utilisez le sélecteur avant le déverrouillage ou dans **Paramètres**. L’option **Langue du système** rétablit le choix automatique. L’application n’enregistre que le code de la préférence de langue dans le stockage local de l’interface.

La sélection suit l’édition 2025 d’[Ethnologue 200](https://www.ethnologue.com/insights/ethnologue200/), selon le nombre total de locuteurs de première et de seconde langue, d’après [la liste publique avec les classements](https://www.jetpunk.com/user-quizzes/1349201/200-most-spoken-languages-on-a-map?device=phone). L’édition est figée pour qu’un reclassement annuel ne retire pas des langues déjà disponibles. La liste distingue les variétés d’arabe et de chinois. Le portugais utilise la variante du Brésil. En l’absence de correspondance, l’interface utilise l’anglais.

## Couverture et relecture {#cobertura-e-revisao}

Les catalogues se trouvent dans l’application. Le changement de langue fonctionne sans réseau. Aucun contenu du coffre n’est envoyé pour traduction. Les noms de variables, les données des projets, les chemins de fichiers et les références sont insérés après la traduction. Le terminal, les descriptions des outils MCP et le sélecteur externe de Zenity gardent leur langue d’origine. La carte de la MCP App suit la langue du client d’IA, avec les mêmes langues que l’application, et utilise l’anglais quand la langue du client n’est pas dans la liste. Cette documentation est rédigée en portugais du Brésil et traduite par IA dans les langues de l’interface. Chaque page traduite signale qu’elle n’a pas encore été relue par des locuteurs natifs.

Les traductions sont assistées par IA et doivent encore être relues par des locuteurs natifs. Le travail a utilisé uniquement du texte statique et a inclus les modèles [NLLB-200](https://huggingface.co/facebook/nllb-200-distilled-600M) et [MADLAD-400](https://huggingface.co/google/madlad400-3b-mt) dans un environnement local. Les modèles ne sont pas distribués avec VaultCenter. L’écriture shahmukhi du pendjabi occidental a été adaptée par translittération. Les options de chinois utilisent un vocabulaire technique écrit commun, avec des adaptations régionales. Le wu, le jin et le xiang partent du chinois simplifié. Le min nan et le hakka partent du chinois traditionnel. Les catalogues soudanais et algérien partagent aussi des termes avec l’arabe standard.

Pour les traductions marquées comme automatiques, le bouton **English** permet de vérifier le texte d’une boîte de dialogue avant de prendre une décision. Les confirmations natives présentent aussi le texte de référence en anglais. Vérifiez le dossier, l’environnement, l’action et la destination avant d’autoriser. En cas de doute, annulez la demande.

| Rang | Langue | Nom dans le sélecteur | Code |
| ---: | --- | --- | --- |
| 1 | Anglais | English | `en` |
| 2 | Mandarin | 简体中文 | `zh-Hans` |
| 3 | Hindi | हिन्दी | `hi` |
| 4 | Espagnol | Español | `es` |
| 5 | Arabe standard moderne | العربية | `ar` |
| 6 | Français | Français | `fr` |
| 7 | Bengali | বাংলা | `bn` |
| 8 | Portugais du Brésil | Português (Brasil) | `pt-BR` |
| 9 | Russe | Русский | `ru` |
| 10 | Indonésien | Bahasa Indonesia | `id` |
| 11 | Ourdou | اردو | `ur` |
| 12 | Allemand | Deutsch | `de` |
| 13 | Japonais | 日本語 | `ja` |
| 14 | Pidgin nigérian | Naijá | `pcm` |
| 15 | Arabe égyptien | مصرى | `arz` |
| 16 | Marathi | मराठी | `mr` |
| 17 | Vietnamien | Tiếng Việt | `vi` |
| 18 | Télougou | తెలుగు | `te` |
| 19 | Haoussa | Hausa | `ha` |
| 20 | Turc | Türkçe | `tr` |
| 21 | Pendjabi occidental | پنجابی (شاہ مکھی) | `pnb` |
| 22 | Swahili | Kiswahili | `sw` |
| 23 | Tagalog | Tagalog | `tl` |
| 24 | Tamoul | தமிழ் | `ta` |
| 25 | Cantonais | 粵語 | `yue` |
| 26 | Wu | 吴语 | `wuu` |
| 27 | Persan | فارسی | `fa` |
| 28 | Coréen | 한국어 | `ko` |
| 29 | Thaï | ไทย | `th` |
| 30 | Javanais | Basa Jawa | `jv` |
| 31 | Italien | Italiano | `it` |
| 32 | Gujarati | ગુજરાતી | `gu` |
| 33 | Arabe levantin | العربية الشامية | `apc` |
| 34 | Amharique | አማርኛ | `am` |
| 35 | Kannada | ಕನ್ನಡ | `kn` |
| 36 | Bhojpuri | भोजपुरी | `bho` |
| 37 | Arabe soudanais | العربية السودانية | `apd` |
| 38 | Yoruba | Yorùbá | `yo` |
| 39 | Jin | 晋语 | `cjy` |
| 40 | Min Nan | 閩南語 | `nan` |
| 41 | Polonais | Polski | `pl` |
| 42 | Birman | မြန်မာဘာသာ | `my` |
| 43 | Arabe algérien | الدارجة الجزائرية | `arq` |
| 44 | Hakka | 客家話 | `hak` |
| 45 | Lingala | Lingála | `ln` |
| 46 | Arabe marocain | الدارجة المغربية | `ary` |
| 47 | Odia | ଓଡ଼ିଆ | `or` |
| 48 | Ukrainien | Українська | `uk` |
| 49 | Xiang | 湘语 | `hsn` |
| 50 | Malayalam | മലയാളം | `ml` |

## Comment contribuer {#como-contribuir}

1. Les textes sources de l’interface sont des littéraux en portugais brésilien passés à `t()`. Utilisez `node scripts/collect-i18n.mjs` pour lister les clés extraites de l’arbre syntaxique.
2. Conservez une traduction par texte dans `src/locales/<código>.json` et dans `src/native-locales/<código>.json`. Ne traduisez jamais le contenu d’un champ comme `{project}`. N’incluez pas de contrôles manuels de direction. L’interface applique l’isolation bidirectionnelle au moment de l’affichage.
3. Exécutez `npm run check:i18n`, `npm run build`, `npm run test:ui` et `cargo test --workspace --locked`. Vérifiez les boutons de confirmation et de refus dans la langue modifiée. Utilisez des données inventées pour vérifier les flux.
4. Quand vous ouvrez une pull request de traduction, indiquez la langue et l’écran. Utilisez des exemples fictifs et n’incluez ni secrets, ni fichiers personnels, ni captures avec des valeurs réelles.
