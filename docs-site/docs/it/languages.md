---
title: Lingue
---

# Lingue di VaultCenter

L'interfaccia desktop sceglie la lingua in base alle preferenze del sistema. Per cambiarla, usa il selettore prima dello sblocco oppure in **Impostazioni**. L'opzione **Lingua di sistema** ripristina la scelta automatica. L'applicazione salva solo il codice della preferenza di lingua nella memoria locale dell'interfaccia.

La selezione segue l'edizione 2025 di [Ethnologue 200](https://www.ethnologue.com/insights/ethnologue200/), per numero totale di parlanti di prima e seconda lingua, secondo [l'elenco pubblico con le posizioni](https://www.jetpunk.com/user-quizzes/1349201/200-most-spoken-languages-on-a-map?device=phone). L'edizione è fissa perché un riordino annuale non faccia sparire lingue già disponibili. L'elenco distingue le varietà di arabo e di cinese. Per il portoghese si usa la variante del Brasile. In mancanza di una corrispondenza, l'interfaccia usa l'inglese.

## Copertura e revisione {#cobertura-e-revisao}

I cataloghi sono nell'applicazione. Il cambio di lingua funziona senza rete. Nessun contenuto del vault viene inviato per la traduzione. Nomi di variabili, dati dei progetti, percorsi dei file e riferimenti vengono inseriti dopo la traduzione. Il terminale, le descrizioni degli strumenti MCP e il selettore esterno di Zenity mantengono le loro lingue di origine. La scheda dell'MCP App segue la lingua del client IA, con le stesse lingue dell'applicazione, e usa l'inglese quando la lingua del client non è nell'elenco. Questa documentazione è scritta in portoghese del Brasile e tradotta con l'IA nelle lingue dell'interfaccia. Ogni pagina tradotta avvisa che non è ancora stata rivista da madrelingua.

Le traduzioni sono assistite dall'IA e hanno ancora bisogno di una revisione da parte di madrelingua. Il lavoro ha usato solo testo statico e ha incluso i modelli [NLLB-200](https://huggingface.co/facebook/nllb-200-distilled-600M) e [MADLAD-400](https://huggingface.co/google/madlad400-3b-mt) in ambiente locale. I modelli non sono distribuiti con VaultCenter. La scrittura shahmukhi del punjabi occidentale è stata adattata per traslitterazione. Le opzioni di cinese usano un vocabolario tecnico scritto condiviso, con adattamenti regionali. Wu, jin e xiang partono dal cinese semplificato. Min Nan e hakka partono dal tradizionale. Anche i cataloghi di arabo sudanese e algerino condividono termini con l'arabo standard.

Nelle traduzioni contrassegnate come automatiche, il pulsante **English** permette di controllare il testo di una finestra di dialogo prima di prendere una decisione. Anche le conferme native presentano il testo di riferimento in inglese. Controlla la cartella, l'ambiente, l'azione e la destinazione prima di autorizzare. Nel dubbio, annulla la richiesta.

| Posizione | Lingua | Nome nel selettore | Codice |
| ---: | --- | --- | --- |
| 1 | Inglese | English | `en` |
| 2 | Mandarino | 简体中文 | `zh-Hans` |
| 3 | Hindi | हिन्दी | `hi` |
| 4 | Spagnolo | Español | `es` |
| 5 | Arabo standard moderno | العربية | `ar` |
| 6 | Francese | Français | `fr` |
| 7 | Bengalese | বাংলা | `bn` |
| 8 | Portoghese del Brasile | Português (Brasil) | `pt-BR` |
| 9 | Russo | Русский | `ru` |
| 10 | Indonesiano | Bahasa Indonesia | `id` |
| 11 | Urdu | اردو | `ur` |
| 12 | Tedesco | Deutsch | `de` |
| 13 | Giapponese | 日本語 | `ja` |
| 14 | Pidgin nigeriano | Naijá | `pcm` |
| 15 | Arabo egiziano | مصرى | `arz` |
| 16 | Marathi | मराठी | `mr` |
| 17 | Vietnamita | Tiếng Việt | `vi` |
| 18 | Telugu | తెలుగు | `te` |
| 19 | Hausa | Hausa | `ha` |
| 20 | Turco | Türkçe | `tr` |
| 21 | Punjabi occidentale | پنجابی (شاہ مکھی) | `pnb` |
| 22 | Swahili | Kiswahili | `sw` |
| 23 | Tagalog | Tagalog | `tl` |
| 24 | Tamil | தமிழ் | `ta` |
| 25 | Cantonese | 粵語 | `yue` |
| 26 | Wu | 吴语 | `wuu` |
| 27 | Persiano | فارسی | `fa` |
| 28 | Coreano | 한국어 | `ko` |
| 29 | Thailandese | ไทย | `th` |
| 30 | Giavanese | Basa Jawa | `jv` |
| 31 | Italiano | Italiano | `it` |
| 32 | Gujarati | ગુજરાતી | `gu` |
| 33 | Arabo levantino | العربية الشامية | `apc` |
| 34 | Amarico | አማርኛ | `am` |
| 35 | Kannada | ಕನ್ನಡ | `kn` |
| 36 | Bhojpuri | भोजपुरी | `bho` |
| 37 | Arabo sudanese | العربية السودانية | `apd` |
| 38 | Yoruba | Yorùbá | `yo` |
| 39 | Jin | 晋语 | `cjy` |
| 40 | Min Nan | 閩南語 | `nan` |
| 41 | Polacco | Polski | `pl` |
| 42 | Birmano | မြန်မာဘာသာ | `my` |
| 43 | Arabo algerino | الدارجة الجزائرية | `arq` |
| 44 | Hakka | 客家話 | `hak` |
| 45 | Lingala | Lingála | `ln` |
| 46 | Arabo marocchino | الدارجة المغربية | `ary` |
| 47 | Odia | ଓଡ଼ିଆ | `or` |
| 48 | Ucraino | Українська | `uk` |
| 49 | Xiang | 湘语 | `hsn` |
| 50 | Malayalam | മലയാളം | `ml` |

## Come contribuire {#como-contribuir}

1. I testi di origine dell'interfaccia sono letterali in portoghese brasiliano passati a `t()`. Usa `node scripts/collect-i18n.mjs` per elencare le chiavi estratte dall'albero sintattico.
2. Mantieni una traduzione per testo in `src/locales/<código>.json` e in `src/native-locales/<código>.json`. Non tradurre mai il contenuto di un campo come `{project}`. Non includere controlli manuali di direzione. L'interfaccia applica l'isolamento bidirezionale al momento della visualizzazione.
3. Esegui `npm run check:i18n`, `npm run build`, `npm run test:ui` e `cargo test --workspace --locked`. Controlla i pulsanti di conferma e di rifiuto nella lingua modificata. Usa dati inventati per verificare i flussi.
4. Quando apri una pull request di traduzione, indica la lingua e la schermata. Usa esempi fittizi e non includere segreti, file personali né schermate con valori reali.
