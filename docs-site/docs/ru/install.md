# Установка

VaultCenter распространяется для Linux x86-64. Пакеты выкладываются на [странице релизов на GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), всегда вместе с файлом `SHA256SUMS` для проверки загрузок.

!!! tip "Хотите, чтобы установил ИИ?"
    Если вы пользуетесь агентом, который запускает команды, например Claude Code или Codex, скопируйте [запрос на установку](ai-setup.md) и вставьте его в разговор. Агент выполнит шаги с этой страницы и остановится там, где действовать можете только вы.

## Требования {#requisitos}

| Что нужно | Для чего |
| --- | --- |
| Linux x86-64 с glibc 2.39 или новее | Опубликованные сборки требуют эту версию. Подходят Fedora 40+, Ubuntu 24.04+ и Debian 13+. |
| Графическая сессия с разблокированным Secret Service, например GNOME Keyring | Хранит ключ шифрования локального хранилища. Без связки ключей приложение отказывается сохранять значения. |
| Zenity | Системные окна подтверждения и выбор проекта для MCP. Пакеты RPM и DEB устанавливают его как зависимость. |
| AWS CLI v2 (необязательно) | Только чтобы подключать учётные записи AWS, перечислять профили и открывать вход. |
| Python 3 и пользовательский systemd (необязательно) | Только для [автоматического резервного копирования в S3](s3-backup.md) и для [запуска локальных программ](local-apps.md). |

## Выбор пакета {#escolher-o-pacote}

| Файл | Содержимое |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Десктопное приложение для Fedora и производных. Содержит также CLI и необязательные программы в `/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | То же содержимое для Debian и Ubuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | Полный пакет без установщика: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, скрипты S3 и юниты systemd. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | MCP App как локальный плагин для Codex и ChatGPT Desktop. В Claude та же карточка приходит с сервера `vaultcenter mcp`, дополнительный пакет не нужен. См. [Агенты и MCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | Контрольные суммы всех перечисленных файлов. |

## Проверка загрузок {#conferir-os-downloads}

Скачайте `SHA256SUMS` в ту же папку, что и пакеты, и выполните:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

Каждый скачанный файл должен получить `OK`. Сумма подтверждает, что копия не повреждена, но не говорит, кто её собрал. Пакеты компилируются автором локально и не имеют цифровой подписи. В разделе [Распространение](security.md#distribuicao) объясняется, как проверить аттестацию, когда она появится.

## Установка {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.3-1.x86_64.rpm
    ```

=== "Debian и Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.3_amd64.deb
    ```

=== "Полный пакет (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.3-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.3-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    Убедитесь, что `~/.local/bin` входит в `PATH`. Десктопное приложение запускается командой `vaultcenter-desktop`.

Замените `0.7.3` на версию, которую вы скачали. После установки откройте VaultCenter из меню приложений и следуйте [первым шагам](quickstart.md).

!!! note "CLI в пакетах RPM и DEB"
    Системные пакеты помещают CLI в `/usr/lib/vaultcenter/bin`, вне `PATH`. Чтобы пользоваться `vaultcenter` в терминале, создайте ссылку в своей домашней папке:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## Обновление {#atualizar}

Установите новый пакет поверх прежнего. Каталог, пароль, проекты и привязки останутся на месте. Перед крупным обновлением создайте [шифрованную резервную копию](local-vault.md#criar-uma-copia). Заметки о каждой версии есть в разделе [Версии](releases.md).

## Где лежат файлы {#onde-ficam-os-arquivos}

В Linux каталог находится в `~/.local/share/vaultcenter` или в `$XDG_DATA_HOME/vaultcenter`, если эта переменная задана. Чтобы две установки не пересекались, задайте `VAULTCENTER_HOME` с абсолютным путём до запуска приложения или CLI. Пример есть в [руководстве по локальному хранилищу](local-vault.md#recuperar-em-outro-computador).

## Сборка из исходного кода {#compilar}

Установите стабильный Rust, Node.js 22.12 или новее из серии 22 и [предварительные требования Tauri 2](https://v2.tauri.app/start/prerequisites/). В Linux установите также файлы для разработки D-Bus, WebKitGTK 4.1 и GTK 3.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Чтобы собрать пакеты для Linux x86-64, выполните в корне проекта следующее. Переменные сопоставления путей не дают пути вашей домашней папки попасть в бинарные файлы.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

Исполняемые файлы окажутся в `target/release`. В папку `$out` попадут четыре пакета и `SHA256SUMS`. Если нужна только CLI, без десктопного приложения:

```sh
cargo install --locked --path cli
```

## Удаление {#desinstalar}

Системное имя пакета: `vault-center`. Удалите его командой `sudo dnf remove vault-center` или `sudo apt remove vault-center`. Каталог в `~/.local/share/vaultcenter` и запись в связке ключей останутся на компьютере. Прежде чем удалять эту папку, убедитесь, что у вас есть восстановимая резервная копия: без неё значения не вернуть.
