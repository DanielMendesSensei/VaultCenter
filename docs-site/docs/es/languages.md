---
title: Idiomas
---

# Idiomas de VaultCenter

La interfaz de escritorio elige el idioma según las preferencias del sistema. Para cambiarlo, usa el selector antes de desbloquear o en **Configuración**. La opción **Idioma del sistema** restablece la elección automática. La aplicación guarda únicamente el código de la preferencia de idioma en el almacenamiento local de la interfaz.

La selección sigue la edición de 2025 de [Ethnologue 200](https://www.ethnologue.com/insights/ethnologue200/), por número total de hablantes de primera y segunda lengua, según [la lista pública con las posiciones](https://www.jetpunk.com/user-quizzes/1349201/200-most-spoken-languages-on-a-map?device=phone). La edición es fija para que una reordenación anual no elimine idiomas que ya están disponibles. La lista distingue variedades de árabe y de chino. El portugués usa la variante de Brasil. Si no hay coincidencia, la interfaz usa inglés.

## Cobertura y revisión {#cobertura-e-revisao}

Los catálogos están dentro de la aplicación. El cambio de idioma funciona sin red. Ningún contenido de la bóveda se envía a traducir. Los nombres de variables, los datos de proyectos, las rutas de archivos y las referencias se insertan después de la traducción. La terminal, las descripciones de las herramientas de MCP y el selector externo de Zenity mantienen sus idiomas de origen. La tarjeta de la MCP App sigue el idioma del cliente de IA, con los mismos idiomas de la aplicación, y usa el inglés cuando el idioma del cliente no está en la lista. Esta documentación está escrita en portugués de Brasil y traducida con IA a los idiomas de la interfaz. Cada página traducida avisa de que aún no la han revisado hablantes nativos.

Las traducciones se han hecho con ayuda de IA y todavía necesitan la revisión de hablantes nativos. El trabajo usó solo texto estático e incluyó los modelos [NLLB-200](https://huggingface.co/facebook/nllb-200-distilled-600M) y [MADLAD-400](https://huggingface.co/google/madlad400-3b-mt) en un entorno local. Los modelos no se distribuyen con VaultCenter. La escritura shahmukhi del panyabí occidental se adaptó mediante transliteración. Las opciones de chino usan vocabulario técnico escrito compartido, con adaptaciones regionales. El wu, el jin y el xiang parten del chino simplificado. El min nan y el hakka parten del tradicional. Los catálogos de árabe sudanés y argelino también comparten términos con el árabe estándar.

En las traducciones marcadas como automáticas, el botón **English** permite comprobar el texto de un diálogo antes de tomar una decisión. Las confirmaciones nativas también muestran el texto de referencia en inglés. Comprueba la carpeta, el entorno, la acción y el destino antes de autorizar. Si tienes dudas, cancela la solicitud.

| Posición | Idioma | Nombre en el selector | Código |
| ---: | --- | --- | --- |
| 1 | Inglés | English | `en` |
| 2 | Mandarín | 简体中文 | `zh-Hans` |
| 3 | Hindi | हिन्दी | `hi` |
| 4 | Español | Español | `es` |
| 5 | Árabe estándar moderno | العربية | `ar` |
| 6 | Francés | Français | `fr` |
| 7 | Bengalí | বাংলা | `bn` |
| 8 | Portugués de Brasil | Português (Brasil) | `pt-BR` |
| 9 | Ruso | Русский | `ru` |
| 10 | Indonesio | Bahasa Indonesia | `id` |
| 11 | Urdu | اردو | `ur` |
| 12 | Alemán | Deutsch | `de` |
| 13 | Japonés | 日本語 | `ja` |
| 14 | Pidgin nigeriano | Naijá | `pcm` |
| 15 | Árabe egipcio | مصرى | `arz` |
| 16 | Maratí | मराठी | `mr` |
| 17 | Vietnamita | Tiếng Việt | `vi` |
| 18 | Telugu | తెలుగు | `te` |
| 19 | Hausa | Hausa | `ha` |
| 20 | Turco | Türkçe | `tr` |
| 21 | Panyabí occidental | پنجابی (شاہ مکھی) | `pnb` |
| 22 | Suajili | Kiswahili | `sw` |
| 23 | Tagalo | Tagalog | `tl` |
| 24 | Tamil | தமிழ் | `ta` |
| 25 | Cantonés | 粵語 | `yue` |
| 26 | Wu | 吴语 | `wuu` |
| 27 | Persa | فارسی | `fa` |
| 28 | Coreano | 한국어 | `ko` |
| 29 | Tailandés | ไทย | `th` |
| 30 | Javanés | Basa Jawa | `jv` |
| 31 | Italiano | Italiano | `it` |
| 32 | Guyaratí | ગુજરાતી | `gu` |
| 33 | Árabe levantino | العربية الشامية | `apc` |
| 34 | Amárico | አማርኛ | `am` |
| 35 | Canarés | ಕನ್ನಡ | `kn` |
| 36 | Bhoyapurí | भोजपुरी | `bho` |
| 37 | Árabe sudanés | العربية السودانية | `apd` |
| 38 | Yoruba | Yorùbá | `yo` |
| 39 | Jin | 晋语 | `cjy` |
| 40 | Min nan | 閩南語 | `nan` |
| 41 | Polaco | Polski | `pl` |
| 42 | Birmano | မြန်မာဘာသာ | `my` |
| 43 | Árabe argelino | الدارجة الجزائرية | `arq` |
| 44 | Hakka | 客家話 | `hak` |
| 45 | Lingala | Lingála | `ln` |
| 46 | Árabe marroquí | الدارجة المغربية | `ary` |
| 47 | Odia | ଓଡ଼ିଆ | `or` |
| 48 | Ucraniano | Українська | `uk` |
| 49 | Xiang | 湘语 | `hsn` |
| 50 | Malayalam | മലയാളം | `ml` |

## Cómo contribuir {#como-contribuir}

1. Los textos de origen de la interfaz son literales en portugués de Brasil que se pasan a `t()`. Usa `node scripts/collect-i18n.mjs` para listar las claves extraídas del árbol sintáctico.
2. Mantén una traducción por texto en `src/locales/<código>.json` y en `src/native-locales/<código>.json`. No traduzcas nunca el contenido de un campo como `{project}`. No incluyas controles manuales de dirección. La interfaz aplica el aislamiento bidireccional en el momento de mostrar el texto.
3. Ejecuta `npm run check:i18n`, `npm run build`, `npm run test:ui` y `cargo test --workspace --locked`. Comprueba los controles de confirmación y rechazo en el idioma que has editado. Usa datos inventados para verificar los flujos.
4. Al abrir un pull request de traducción, indica el idioma y la pantalla. Usa ejemplos ficticios y no incluyas secretos, archivos personales ni capturas con valores reales.
