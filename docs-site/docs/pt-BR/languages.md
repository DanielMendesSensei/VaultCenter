---
title: Idiomas
---

# Idiomas do VaultCenter

A interface desktop escolhe o idioma pelas preferências do sistema. Para mudar, use o seletor antes de desbloquear ou em **Configurações**. A opção **Idioma do sistema** restaura a escolha automática. O aplicativo salva somente o código da preferência de idioma no armazenamento local da interface.

A seleção segue a edição de 2025 do [Ethnologue 200](https://www.ethnologue.com/insights/ethnologue200/), por número total de falantes de primeira e segunda língua, conforme [a lista pública com as posições](https://www.jetpunk.com/user-quizzes/1349201/200-most-spoken-languages-on-a-map?device=phone). A edição é fixa para que uma reordenação anual não remova idiomas já disponíveis. A lista distingue variedades de árabe e chinês. Português usa a variante do Brasil. Na falta de correspondência a interface usa inglês.

## Cobertura e revisão {#cobertura-e-revisao}

Os catálogos ficam no aplicativo. A troca de idioma funciona sem rede. Nenhum conteúdo do cofre é enviado para tradução. Nomes de variáveis, dados de projetos, caminhos de arquivos e referências são inseridos depois da tradução. O terminal, as descrições de ferramentas do MCP e o seletor externo do Zenity mantêm seus idiomas de origem. O cartão do MCP App segue o idioma do cliente de IA, com os mesmos idiomas do app, e usa o inglês quando o idioma do cliente não está na lista. Esta documentação é escrita em português do Brasil e traduzida por IA para os idiomas da interface. Cada página traduzida avisa que ainda não teve revisão de falantes nativos.

As traduções são assistidas por IA e ainda precisam de revisão de falantes nativos. O trabalho usou apenas texto estático e incluiu os modelos [NLLB-200](https://huggingface.co/facebook/nllb-200-distilled-600M) e [MADLAD-400](https://huggingface.co/google/madlad400-3b-mt) em ambiente local. Os modelos não são distribuídos com o VaultCenter. A escrita shahmukhi do panjábi ocidental foi adaptada por transliteração. As opções de chinês usam vocabulário técnico escrito compartilhado, com adaptações regionais. Wu, jin e xiang partem do chinês simplificado. Min Nan e hakka partem do tradicional. Os catálogos sudanês e argelino também compartilham termos com o árabe padrão.

Em traduções marcadas como automáticas, o botão **English** permite conferir o texto de um diálogo antes de tomar uma decisão. Confirmações nativas também apresentam o texto de referência em inglês. Confira a pasta, o ambiente, a ação e o destino antes de autorizar. Em caso de dúvida, cancele o pedido.

| Posição | Idioma | Nome no seletor | Código |
| ---: | --- | --- | --- |
| 1 | Inglês | English | `en` |
| 2 | Mandarim | 简体中文 | `zh-Hans` |
| 3 | Hindi | हिन्दी | `hi` |
| 4 | Espanhol | Español | `es` |
| 5 | Árabe padrão moderno | العربية | `ar` |
| 6 | Francês | Français | `fr` |
| 7 | Bengali | বাংলা | `bn` |
| 8 | Português do Brasil | Português (Brasil) | `pt-BR` |
| 9 | Russo | Русский | `ru` |
| 10 | Indonésio | Bahasa Indonesia | `id` |
| 11 | Urdu | اردو | `ur` |
| 12 | Alemão | Deutsch | `de` |
| 13 | Japonês | 日本語 | `ja` |
| 14 | Pidgin nigeriano | Naijá | `pcm` |
| 15 | Árabe egípcio | مصرى | `arz` |
| 16 | Marata | मराठी | `mr` |
| 17 | Vietnamita | Tiếng Việt | `vi` |
| 18 | Telugo | తెలుగు | `te` |
| 19 | Hausa | Hausa | `ha` |
| 20 | Turco | Türkçe | `tr` |
| 21 | Panjábi ocidental | پنجابی (شاہ مکھی) | `pnb` |
| 22 | Suaíli | Kiswahili | `sw` |
| 23 | Tagalo | Tagalog | `tl` |
| 24 | Tâmil | தமிழ் | `ta` |
| 25 | Cantonês | 粵語 | `yue` |
| 26 | Wu | 吴语 | `wuu` |
| 27 | Persa | فارسی | `fa` |
| 28 | Coreano | 한국어 | `ko` |
| 29 | Tailandês | ไทย | `th` |
| 30 | Javanês | Basa Jawa | `jv` |
| 31 | Italiano | Italiano | `it` |
| 32 | Gujarati | ગુજરાતી | `gu` |
| 33 | Árabe levantino | العربية الشامية | `apc` |
| 34 | Amárico | አማርኛ | `am` |
| 35 | Canarês | ಕನ್ನಡ | `kn` |
| 36 | Bhojpuri | भोजपुरी | `bho` |
| 37 | Árabe sudanês | العربية السودانية | `apd` |
| 38 | Iorubá | Yorùbá | `yo` |
| 39 | Jin | 晋语 | `cjy` |
| 40 | Min Nan | 閩南語 | `nan` |
| 41 | Polonês | Polski | `pl` |
| 42 | Birmanês | မြန်မာဘာသာ | `my` |
| 43 | Árabe argelino | الدارجة الجزائرية | `arq` |
| 44 | Hakka | 客家話 | `hak` |
| 45 | Lingala | Lingála | `ln` |
| 46 | Árabe marroquino | الدارجة المغربية | `ary` |
| 47 | Odia | ଓଡ଼ିଆ | `or` |
| 48 | Ucraniano | Українська | `uk` |
| 49 | Xiang | 湘语 | `hsn` |
| 50 | Malaiala | മലയാളം | `ml` |

## Como contribuir {#como-contribuir}

1. Os textos de origem da interface são literais em português brasileiro passados a `t()`. Use `node scripts/collect-i18n.mjs` para listar as chaves extraídas da árvore sintática.
2. Mantenha uma tradução por texto em `src/locales/<código>.json` e em `src/native-locales/<código>.json`. Nunca traduza o conteúdo de um campo como `{project}`. Não inclua controles manuais de direção. A interface aplica o isolamento bidirecional no momento da exibição.
3. Rode `npm run check:i18n`, `npm run build`, `npm run test:ui` e `cargo test --workspace --locked`. Confira os controles de confirmação e recusa no idioma editado. Use dados inventados para verificar os fluxos.
4. Ao abrir um pull request de tradução, informe o idioma e a tela. Use exemplos fictícios e não inclua segredos, arquivos pessoais nem capturas com valores reais.
