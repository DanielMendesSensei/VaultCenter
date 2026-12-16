# Внесок

VaultCenter є відкритим кодом за [ліцензією MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). Для тестів використовуйте вигадані дані й тимчасову теку. Не додавайте файлів `.env`, знімків реальних облікових записів чи каталогів SQLite. Про вразливості повідомляйте через [приватний канал](security.md#comunicar-problemas).

## Структура коду {#estrutura-do-codigo}

| Тека | Вміст |
| --- | --- |
| `core/` | Ядро на Rust: локальне сховище, шифрування, AWS, дозволи, запити, ротація та резервне копіювання. |
| `cli/` | CLI `vaultcenter`, сервер MCP і двійкові файли `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` та `vaultcenter-session`. |
| `src-tauri/` | Настільний застосунок на Tauri 2. |
| `src/` | Інтерфейс на React, каталоги мов і стилі. |
| `scripts/` | Пакування для Linux, служба S3, юніти systemd і тести в’язки ключів. |
| `plugins/` | Локальний плагін із карткою перевірки для клієнтів MCP. |
| `tests/` | Тести інтерфейсу на Playwright. |
| `docs-site/` | Ця документація на MkDocs. |

## Локальна перевірка {#verificacao-local}

Установивши [передумови збирання](install.md#compilar), виконайте в корені:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

Тести в’язки ключів використовують одноразовий сеанс. Ніколи не запускайте тестів проти свого реального сховища.

## Документація {#documentacao}

Бразильська португальська є мовою оригіналу. Сторінки лежать у `docs-site/docs/pt-BR/`, а кожен переклад у теці з кодом мови, з тими самими назвами файлів. Мітки навігації та тексти теми кожної мови лежать у `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` генерує `mkdocs.yml` і включає лише мови з перекладеними всіма сторінками. Змінюючи сторінку португальською, оновіть переклади або вкажіть у pull request, які відстали. Зберігайте ідентифікатори заголовків (`{#...}`), блоки коду та шляхи без перекладу.

## Переклади застосунку {#traducoes-do-app}

Процес виправлення чи додавання мови інтерфейсу описано в розділі [Мови](languages.md#como-contribuir).

## Бренд {#marca}

V поєднує дві складені смуги зеленого та м’ятного кольорів. У центрі шестикутний виріз нагадує зачеп механізму сейфа. Оригінальний файл: `public/vaultcenter.png`, PNG розміром 1024 × 1024 із прозорістю, а піктограми для розповсюдження створюються командою `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. Малюнок і код мають ту саму ліцензію MIT.

Піктограми цієї документації походять із [Lucide](https://lucide.dev/), того самого набору, що й у застосунку, за ліцензією ISC.
