---
title: AI로 설치하기
---

# AI로 설치하기

내 컴퓨터에서 명령을 실행하는 Claude Code나 Codex 같은 AI 에이전트를 이미 쓰고 있다면, 에이전트가 설치 전체를 대신 해 줄 수 있습니다. 아래 요청문을 복사해 에이전트와의 새 대화에 붙여 넣고 보내세요.

에이전트는 시스템을 확인하고, GitHub에서 최신 버전을 받고, SHA-256 체크섬을 확인하고, 설치하고, 샘플 데이터로 테스트하고, MCP로 VaultCenter에 연결합니다. Claude 데스크톱이나 Codex가 컴퓨터에 있으면 대화에 나타나는 검토 카드인 [MCP App](agents.md#widget-e-revisao-em-lote)도 연결합니다. 사용자만 할 수 있는 지점에서는 멈춥니다. `sudo` 명령 실행, 앱에서 비밀번호 만들기, 첫 요청 승인입니다.

!!! tip "요청문이 영어인 이유"
    요청문은 항공기 정비 매뉴얼에서 시작된 단순화 기술 영어인 ASD-STE100을 따릅니다. 이 규격은 짧은 문장, 문장당 하나의 지시, 능동태, 통제된 어휘를 요구하므로 에이전트가 다른 뜻으로 이해할 여지가 거의 없습니다. 요청문 자체가 에이전트에게 사용자의 언어로 대화하라고 지시합니다.

## 요청문 {#o-pedido}

```text
TASK: Install VaultCenter on this computer. Then connect VaultCenter to you as an MCP server. With this connection, you can ask for secrets for my projects. You cannot see the values of these secrets.
Do STEP 1 to STEP 13 in sequence. Stop only where a step says "WAIT FOR ME". If I give you a different start step, start at that step.

TEXT RULES:
- Use ASD-STE100 Simplified Technical English for all text that you write.
- Exception: talk to me in the language that I use with you.
- In all languages, use short sentences and common words. Put one idea in each sentence.
- The VaultCenter app can show its labels in my language. When you tell me a label, also write the English label in quotes.

SECRET RULES. These rules apply to all steps:
- Do not ask me for a password, a recovery phrase, a key or a token.
- Do not read, show, copy or send the content of a .env file. This rule also applies to all other files that contain secrets.
- Do not put a secret value in a command, a file, a log or this conversation.
- I type secret values only in the VaultCenter app. I also approve them only in the app.

STEP 1. EXAMINE THE COMPUTER.
Run `uname -m` and `ldd --version`. VaultCenter operates only on Linux x86-64 with glibc 2.39 or newer.
Find the package manager: `dnf` or `apt`.
See if `zenity` is installed. The RPM and DEB packages install it. With the tar.gz package, tell me to install it.
Run `busctl --user status org.freedesktop.secrets`. This command shows if a Secret Service keyring, for example GNOME Keyring, operates in my graphical session.
If the keyring does not operate, tell me. Without a keyring, VaultCenter cannot save secret values.
If the computer is not Linux x86-64, or if glibc is older than 2.39, do these steps:
- Tell me the result.
- Give me this page: https://github.com/DanielMendesSensei/VaultCenter#compilar
- Stop the installation.

STEP 2. FIND AN EARLIER INSTALLATION.
Run `command -v vaultcenter vaultcenter-desktop`. Then see if the file `/usr/lib/vaultcenter/bin/vaultcenter` exists.
If you do not find VaultCenter, go to STEP 3.
If you find VaultCenter, run it with `--version`. Tell me the version.
If I asked for an update, do STEP 3 to STEP 5. If not, go to STEP 6.

STEP 3. DOWNLOAD THE LATEST RELEASE.
Run `curl -fsSL https://api.github.com/repos/DanielMendesSensei/VaultCenter/releases/latest`. The result shows the version and the download addresses.
Make a new empty folder with `mktemp -d`.
Download the file `SHA256SUMS` into this folder.
Download one package into this folder. Select the package for the package manager:
- `dnf`: `VaultCenter-<version>-1.x86_64.rpm`
- `apt`: `VaultCenter_<version>_amd64.deb`
- other: `vaultcenter-<version>-linux-x86_64.tar.gz`
Download only from addresses that start with https://github.com/DanielMendesSensei/VaultCenter/releases/download/

STEP 4. MAKE SURE THAT THE DOWNLOAD IS CORRECT.
Go to the download folder. Run `sha256sum --check --ignore-missing SHA256SUMS`.
The line of the package must show `OK`. If it does not show `OK`, do these steps:
- Delete the download folder.
- Tell me the result.
- Stop the installation.

STEP 5. INSTALL. WAIT FOR ME.
Administrator rights are necessary to install the RPM or DEB package. Show me the exact command:
- RPM: `sudo dnf install ./VaultCenter-<version>-1.x86_64.rpm`
- DEB: `sudo apt install ./VaultCenter_<version>_amd64.deb`
Do not type my sudo password. Wait until I tell you that I ran the command.
The tar.gz package does not use administrator rights. For this package, do not wait for me. Do these steps:
- Make the folder `~/.local/bin` with mode 700 if it does not exist.
- Extract the package.
- Copy the files from its `bin/` folder to `~/.local/bin` with mode 755.

STEP 6. FIND THE COMMAND LINE TOOL.
The RPM and DEB packages put the command line tool in `/usr/lib/vaultcenter/bin`. This folder is not in the `PATH`.
Make the folder `~/.local/bin` with mode 700 if it does not exist.
If `~/.local/bin/vaultcenter` does not exist, make it a symbolic link to `/usr/lib/vaultcenter/bin/vaultcenter`.
If `~/.local/bin` is not in the `PATH`, tell me. Until I add it, use the absolute path of `vaultcenter`.
Run `vaultcenter --version`.
Run `readlink -f "$(command -v vaultcenter)"`. Record this absolute path. You use it in STEP 10.
If you made a download folder in STEP 3, delete it now.

STEP 7. TEST WITH SAMPLE DATA.
Run these commands in sequence:
- `vaultcenter demo`
- `vaultcenter -w demo -p transcritor -e dev doctor`
- `vaultcenter -w demo -p transcritor -e dev run -- simular`
The demo uses only sample values. It does not connect to AWS.
If a command shows an error, tell me the error.

STEP 8. FIRST START. WAIT FOR ME.
Tell me to open VaultCenter. With the RPM or DEB package, I use the applications menu. With the tar.gz package, I run `vaultcenter-desktop`.
In the app, I make the local password. The password has 12 characters or more. If I have a password, I type it.
Do not ask me for this password.
Wait until I tell you that the app is open and unlocked.

STEP 9. MAKE THE PROJECT MAP.
Ask me which project folders can use VaultCenter. Use only the folders that I give you.
Make the folder `~/.config/vaultcenter` with mode 700.
Write the file `~/.config/vaultcenter/projects.json` with mode 600. If the file exists, add the new folders to it. Do not remove items.
The file is a JSON list. Each item has these fields:
- `dir`: the absolute canonical path of the folder, from `pwd -P`;
- `project`: a short name. Each item has a different name;
- `"exact": true`: add this field to a folder that contains other, separate projects. Then its subfolders cannot use VaultCenter.
Example: [{"dir": "/home/me/code/editor", "project": "editor"}]
The map does not contain secrets. Do not put it in a repository.

STEP 10. CONNECT YOURSELF.
Add a stdio MCP server with the name `vaultcenter` to the configuration of your client:
- command: the absolute path from STEP 6;
- arguments: `mcp`, `--project-map` and the absolute path of `projects.json`.
Your client must start the server in the project folder.
Some clients always start in one fixed folder, for example a desktop chat app. For these clients, add the argument `--choose-project` at the end. Then VaultCenter shows me a window at each request. In this window, I select the folder.
Use the procedure that your client gives for MCP servers. If you cannot change your configuration, show me the exact text. Also tell me the file for this text.

STEP 11. ADD THE MCP APP.
The MCP App is the VaultCenter review card. It shows the status of a request in the conversation. Its button opens the review in VaultCenter.
Clients that support MCP Apps show this card. A terminal client shows only text.
If the folder `~/.config/Claude` exists, the Claude desktop app is on this computer. Then do these steps:
- Do not open the file `~/.config/Claude/claude_desktop_config.json`. It can contain secrets of other servers.
- Show me the text for a `vaultcenter` item in `mcpServers`. Use the command and the arguments from STEP 10.
- Add the argument `--choose-project` at the end.
- Tell me to put this text in the file. Then tell me to close and open the Claude desktop app again.
If `command -v codex` finds Codex, do these steps:
- Make a new empty folder with `mktemp -d`.
- From the release of the installed version, download `SHA256SUMS` and `vaultcenter-widget-<version>-linux-x86_64.tar.gz` into this folder.
- Do STEP 4 for this package.
- Extract the package into `~/.local/share`. The result is the folder `~/.local/share/vaultcenter-plugins-<version>`.
- Run `codex plugin marketplace add ~/.local/share/vaultcenter-plugins-<version>`.
- Run `codex plugin add vaultcenter@vaultcenter-local`.
- Delete the download folder.
- Tell me to close and open Codex again.
The Codex plugin has its own `vaultcenter-review` server. If Codex also has the server from STEP 10, tell me to use only one of them for each request.

STEP 12. MAKE A FIRST REQUEST. WAIT FOR ME.
The `vaultcenter` tools are available only in a new session. This session must start after STEP 10, in one of the project folders.
If you do not have these tools now, do these steps:
- Tell me to start a new session in a project folder.
- Tell me to paste this text in the new session again, with the words "Start at STEP 12".
- Stop.
Ask me for the first change. I can select one of these changes:
- make a new random secret: `vaultcenter_generate`;
- save a key that I have. I type the value in the app: `vaultcenter_save`;
- import a .env file: `vaultcenter_import`;
- link a key from the vault to a project: `vaultcenter_bind`.
Use the tool for my change. Use variable names such as `MODEL_KEY`. Do not send values.
Tell me to open "AI requests" in VaultCenter. Then tell me to approve the request with my password. The request is not valid after 15 minutes.
If your client shows the review card, tell me that I can also use its button.
Then use `vaultcenter_request_status`. Show me the receipt. It contains only names and paths.

STEP 13. FINISH AND REPORT.
Show me these items:
- the installed version and, if you did STEP 4, the result of the checksum;
- the path of the project map and the projects in it;
- the MCP configuration that you changed;
- the clients that have the MCP App.
Then tell me to do these two tasks:
- Make an encrypted backup in "Settings > Create backup".
- Keep the recovery phrase in a different place from the backup file.
```

## 예상되는 진행 {#o-que-esperar}

| 단계 | 담당 | 일어나는 일 |
| --- | --- | --- |
| 확인과 다운로드 | 에이전트 | 찾은 시스템, 선택한 버전, `sha256sum` 결과를 보여 줍니다. |
| RPM 또는 DEB 설치 | 사용자 | 에이전트가 `sudo` 명령을 보여 주고 사용자가 실행하기를 기다립니다. `tar.gz` 패키지는 이 단계가 필요 없습니다. |
| 첫 실행 | 사용자 | 앱에서 로컬 비밀번호를 만듭니다. 에이전트는 이 비밀번호를 묻지도 보지도 않습니다. |
| 프로젝트 맵 | 에이전트 | 어떤 폴더를 포함할지 묻고 `~/.config/vaultcenter/projects.json`에 저장합니다. |
| MCP 연결 | 에이전트 | 클라이언트 자체 설정에 `vaultcenter` 서버를 등록하거나, 붙여 넣을 텍스트를 보여 줍니다. |
| MCP App | 에이전트와 사용자 | Codex에서는 검토 카드가 있는 플러그인을 설치합니다. Claude 데스크톱에서는 설정 파일에 다른 서버의 시크릿이 있을 수 있으므로 붙여 넣을 부분을 보여 줍니다. |
| 첫 요청 | 사용자가 승인 | 요청이 **AI 요청**에 나타납니다. 비밀번호와 시스템 확인으로 승인합니다. |

대부분의 에이전트는 새 MCP 서버를 새 대화에서만 불러옵니다. 그 경우 에이전트는 첫 요청 전에 멈추고, 프로젝트 폴더에서 다른 대화를 열어 `Start at STEP 12`라는 말과 함께 요청문을 다시 붙여 넣으라고 안내합니다.

!!! warning "승인하기 전에 검토하세요"
    에이전트는 사용자 권한으로 명령을 실행합니다. 제안하는 명령, 특히 `sudo`를 쓰는 명령은 하나씩 읽어 보세요. 요청문은 GitHub의 VaultCenter 릴리스 페이지에서만 파일을 받고, 설치 전에 체크섬을 확인합니다.

## 설치 후 {#depois-da-instalacao}

- [첫 백업](quickstart.md#criar-o-primeiro-backup)을 만들고 복구 문구는 파일과 떨어진 곳에 보관하세요.
- 에이전트가 무엇을 요청할 수 있고 요청이 어떻게 승인되는지는 [에이전트와 MCP](agents.md)에서 확인하세요.
- 에이전트가 VaultCenter 도구를 보지 못하면 [문제 해결](troubleshooting.md#o-agente-nao-ve-as-ferramentas)을 보세요.
