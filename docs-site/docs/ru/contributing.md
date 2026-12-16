# Как внести вклад

VaultCenter имеет открытый исходный код по [лицензии MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). Для тестов используйте вымышленные данные и временную папку. Не прикладывайте файлы `.env`, снимки экрана с реальными учётными записями и каталоги SQLite. О проблемах безопасности сообщайте по [закрытому каналу](security.md#comunicar-problemas).

## Структура кода {#estrutura-do-codigo}

| Папка | Содержимое |
| --- | --- |
| `core/` | Ядро на Rust: локальное хранилище, шифрование, AWS, авторизации, запросы, ротация и резервное копирование. |
| `cli/` | CLI `vaultcenter`, сервер MCP и бинарные файлы `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` и `vaultcenter-session`. |
| `src-tauri/` | Десктопное приложение на Tauri 2. |
| `src/` | Интерфейс на React, языковые каталоги и стили. |
| `scripts/` | Упаковка для Linux, служба S3, юниты systemd и тесты связки ключей. |
| `plugins/` | Локальный плагин с карточкой проверки для клиентов MCP. |
| `tests/` | Тесты интерфейса на Playwright. |
| `docs-site/` | Эта документация на MkDocs. |

## Локальная проверка {#verificacao-local}

Установив [требования для сборки](install.md#compilar), выполните в корне:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

Тесты связки ключей используют одноразовый сеанс. Никогда не запускайте тесты на своём реальном хранилище.

## Документация {#documentacao}

Исходный язык: бразильский португальский. Страницы лежат в `docs-site/docs/pt-BR/`, а каждый перевод находится в папке с кодом языка и теми же именами файлов. Названия разделов навигации и тексты темы для каждого языка хранятся в `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` создаёт `mkdocs.yml` и включает только те языки, у которых переведены все страницы. Меняя страницу на португальском, обновите переводы или укажите в pull request, какие остались позади. Не переводите идентификаторы заголовков (`{#...}`), блоки кода и пути.

## Переводы приложения {#traducoes-do-app}

Как исправить или добавить язык интерфейса, описано в разделе [Языки](languages.md#como-contribuir).

## Фирменный знак {#marca}

Буква V образована двумя сложенными лентами зелёного и мятного цвета. В центре шестиугольный вырез напоминает механизм замка сейфа. Исходный файл: `public/vaultcenter.png`, PNG размером 1024 × 1024 с прозрачностью, а значки для распространения создаются командой `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. Рисунок и код распространяются по одной и той же лицензии MIT.

Значки в этой документации взяты из [Lucide](https://lucide.dev/), того же набора, что используется в приложении, по лицензии ISC.
