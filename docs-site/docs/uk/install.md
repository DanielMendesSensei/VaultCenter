# Встановлення

VaultCenter розповсюджується для Linux x86-64. Пакети беруться зі [сторінки випусків на GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), завжди разом із файлом `SHA256SUMS` для перевірки завантажень.

!!! tip "Хочете, щоб встановив ШІ?"
    Якщо ви користуєтеся агентом, що виконує команди, як-от Claude Code або Codex, скопіюйте [запит на встановлення](ai-setup.md) і вставте його в розмову. Він виконає кроки з цієї сторінки й зупиниться там, де діяти можете лише ви.

## Вимоги {#requisitos}

| Елемент | Для чого |
| --- | --- |
| Linux x86-64 з glibc 2.39 або новішою | Опубліковані збірки вимагають цієї версії. Fedora 40+, Ubuntu 24.04+ і Debian 13+ підходять. |
| Графічний сеанс із розблокованим Secret Service, наприклад GNOME Keyring | Зберігає ключ шифрування локального сховища. Без в’язки ключів застосунок відмовляється зберігати значення. |
| Zenity | Системні вікна підтвердження та вибір проєкту для MCP. Пакети RPM і DEB уже встановлюють його як залежність. |
| AWS CLI v2 (необов’язково) | Лише для підключення облікових записів AWS, перегляду профілів і відкриття входу. |
| Python 3 і користувацький systemd (необов’язково) | Лише для [автоматичного резервного копіювання в S3](s3-backup.md) і для [запускача локальних програм](local-apps.md). |

## Вибір пакета {#escolher-o-pacote}

| Файл | Вміст |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Настільний застосунок для Fedora та похідних. Містить також CLI і необов’язкові програми в `/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | Той самий вміст для Debian і Ubuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | Повний пакет без інсталятора: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, скрипти S3 і юніти systemd. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | MCP App як локальний плагін для Codex і ChatGPT Desktop. У Claude ця сама картка надходить із сервера `vaultcenter mcp`, без додаткового пакета. Див. [Агенти та MCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | Контрольні суми всіх перелічених вище файлів. |

## Перевірка завантажень {#conferir-os-downloads}

Завантажте `SHA256SUMS` у ту саму теку, що й пакети, і виконайте:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

Кожен завантажений файл має з’явитися з позначкою `OK`. Сума підтверджує, що копія ціла, але не каже, хто її створив. Пакети компілює локально автор, і цифрового підпису вони не мають. Розділ [Розповсюдження](security.md#distribuicao) пояснює, як перевірити атестацію, коли вона буде.

## Встановлення {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.2-1.x86_64.rpm
    ```

=== "Debian та Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.2_amd64.deb
    ```

=== "Повний пакет (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.2-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.2-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    Переконайтеся, що `~/.local/bin` є в `PATH`. Настільний застосунок відкривається командою `vaultcenter-desktop`.

Замініть `0.7.2` на версію, яку ви завантажили. Після встановлення відкрийте VaultCenter через меню застосунків і виконайте [перші кроки](quickstart.md).

!!! note "CLI у пакетах RPM і DEB"
    Системні пакети кладуть CLI в `/usr/lib/vaultcenter/bin`, поза `PATH`. Щоб користуватися `vaultcenter` у терміналі, створіть посилання у своїй домашній теці:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## Оновлення {#atualizar}

Встановіть новий пакет поверх попереднього. Каталог, пароль, проєкти та прив’язки залишаються на місці. Перед великим оновленням створіть [зашифровану резервну копію](local-vault.md#criar-uma-copia). Примітки до кожної версії є в розділі [Версії](releases.md).

## Де лежать файли {#onde-ficam-os-arquivos}

У Linux каталог лежить у `~/.local/share/vaultcenter` або в `$XDG_DATA_HOME/vaultcenter`, якщо цю змінну задано. Щоб тримати дві інсталяції окремо, задайте `VAULTCENTER_HOME` абсолютним шляхом, перш ніж відкривати застосунок або CLI. [Посібник із локального сховища](local-vault.md#recuperar-em-outro-computador) показує приклад.

## Збирання з вихідного коду {#compilar}

Встановіть стабільний Rust, Node.js 22.12 або новіший із серії 22 та [передумови Tauri 2](https://v2.tauri.app/start/prerequisites/). У Linux встановіть також файли розробки D-Bus, WebKitGTK 4.1 і GTK 3.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Щоб зібрати пакети Linux x86-64, виконайте в корені проєкту. Змінні зіставлення шляхів не дають шляху до вашої домашньої теки потрапити у двійкові файли.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

Виконувані файли потрапляють у `target/release`. Тека `$out` отримує чотири пакети та `SHA256SUMS`. Лише CLI, без настільного застосунку:

```sh
cargo install --locked --path cli
```

## Видалення {#desinstalar}

Системна назва пакета: `vault-center`. Видаліть його командою `sudo dnf remove vault-center` або `sudo apt remove vault-center`. Каталог у `~/.local/share/vaultcenter` і запис у в’язці ключів залишаються на комп’ютері. Перш ніж стирати цю теку, переконайтеся, що у вас є резервна копія, з якої можна відновитися: без неї значення не повернуться.
