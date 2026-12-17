---
title: ನಿಮ್ಮ AI ಮೂಲಕ ಸ್ಥಾಪಿಸಿ
---

# ನಿಮ್ಮ AI ಮೂಲಕ ಸ್ಥಾಪಿಸಿ

ನಿಮ್ಮ ಕಂಪ್ಯೂಟರ್‌ನಲ್ಲಿ ಆದೇಶಗಳನ್ನು ಚಲಾಯಿಸುವ AI ಏಜೆಂಟ್ ಅನ್ನು, ಉದಾಹರಣೆಗೆ Claude Code ಅಥವಾ Codex, ನೀವು ಈಗಾಗಲೇ ಬಳಸುತ್ತಿದ್ದರೆ, ಅದು ಇಡೀ ಸ್ಥಾಪನೆಯನ್ನು ನಿಮಗಾಗಿ ಮಾಡಬಲ್ಲದು. ಕೆಳಗಿನ ವಿನಂತಿಯನ್ನು ನಕಲಿಸಿ, ಏಜೆಂಟ್‌ನೊಂದಿಗೆ ಹೊಸ ಸಂಭಾಷಣೆಯಲ್ಲಿ ಅಂಟಿಸಿ ಮತ್ತು ಕಳುಹಿಸಿ.

ಏಜೆಂಟ್ ಸಿಸ್ಟಮ್ ಅನ್ನು ಪರಿಶೀಲಿಸುತ್ತದೆ, GitHub ನಿಂದ ಇತ್ತೀಚಿನ ಆವೃತ್ತಿಯನ್ನು ಡೌನ್‌ಲೋಡ್ ಮಾಡುತ್ತದೆ, SHA-256 ಮೊತ್ತಗಳನ್ನು ಪರಿಶೀಲಿಸುತ್ತದೆ, ಸ್ಥಾಪಿಸುತ್ತದೆ, ಮಾದರಿ ಡೇಟಾದೊಂದಿಗೆ ಪರೀಕ್ಷಿಸುತ್ತದೆ ಮತ್ತು MCP ಮೂಲಕ VaultCenter ಗೆ ಸಂಪರ್ಕಿಸುತ್ತದೆ. Claude desktop ಅಥವಾ Codex ಕಂಪ್ಯೂಟರ್‌ನಲ್ಲಿ ಇದ್ದರೆ, ಅದು ಸಂಭಾಷಣೆಯಲ್ಲಿ ಕಾಣಿಸುವ ಪರಿಶೀಲನೆ ಕಾರ್ಡ್ ಆದ [MCP App](agents.md#widget-e-revisao-em-lote) ಅನ್ನೂ ಜೋಡಿಸುತ್ತದೆ. ನೀವು ಮಾತ್ರ ಮಾಡಬಲ್ಲ ಹಂತಗಳಲ್ಲಿ ಅದು ನಿಲ್ಲುತ್ತದೆ: `sudo` ನೊಂದಿಗೆ ಆದೇಶವನ್ನು ಚಲಾಯಿಸುವುದು, ಆ್ಯಪ್‌ನಲ್ಲಿ ಪಾಸ್‌ವರ್ಡ್ ರಚಿಸುವುದು ಮತ್ತು ಮೊದಲ ವಿನಂತಿಯನ್ನು ಅನುಮೋದಿಸುವುದು.

!!! tip "ವಿನಂತಿ ಇಂಗ್ಲಿಷ್‌ನಲ್ಲಿ ಏಕಿದೆ"
    ವಿನಂತಿ ASD-STE100 ಅನ್ನು ಅನುಸರಿಸುತ್ತದೆ; ಇದು ವಿಮಾನ ನಿರ್ವಹಣಾ ಕೈಪಿಡಿಗಳಲ್ಲಿ ಹುಟ್ಟಿದ ಸರಳೀಕೃತ ತಾಂತ್ರಿಕ ಇಂಗ್ಲಿಷ್. ಈ ಮಾನದಂಡ ಚಿಕ್ಕ ವಾಕ್ಯಗಳು, ಪ್ರತಿ ವಾಕ್ಯಕ್ಕೆ ಒಂದು ಸೂಚನೆ, ಕರ್ತರಿ ಪ್ರಯೋಗ ಮತ್ತು ನಿಯಂತ್ರಿತ ಪದಕೋಶವನ್ನು ಕೇಳುತ್ತದೆ; ಇದರಿಂದ ಏಜೆಂಟ್ ಬೇರೇನನ್ನೋ ಅರ್ಥಮಾಡಿಕೊಳ್ಳಲು ಕಡಿಮೆ ಅವಕಾಶ ಉಳಿಯುತ್ತದೆ. ವಿನಂತಿ ಸ್ವತಃ ಏಜೆಂಟ್‌ಗೆ ನಿಮ್ಮ ಭಾಷೆಯಲ್ಲಿ ನಿಮ್ಮೊಂದಿಗೆ ಮಾತನಾಡಲು ಹೇಳುತ್ತದೆ.

## ವಿನಂತಿ {#o-pedido}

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

## ಏನು ನಿರೀಕ್ಷಿಸಬೇಕು {#o-que-esperar}

| ಕ್ಷಣ | ಯಾರು ಮಾಡುತ್ತಾರೆ | ಏನಾಗುತ್ತದೆ |
| --- | --- | --- |
| ಪರಿಶೀಲನೆ ಮತ್ತು ಡೌನ್‌ಲೋಡ್ | ಏಜೆಂಟ್ | ಕಂಡುಬಂದ ಸಿಸ್ಟಮ್, ಆರಿಸಿದ ಆವೃತ್ತಿ ಮತ್ತು `sha256sum` ಫಲಿತಾಂಶವನ್ನು ತೋರಿಸುತ್ತದೆ. |
| RPM ಅಥವಾ DEB ಸ್ಥಾಪನೆ | ನೀವು | ಏಜೆಂಟ್ `sudo` ಇರುವ ಆದೇಶವನ್ನು ತೋರಿಸಿ ನೀವು ಚಲಾಯಿಸುವವರೆಗೆ ಕಾಯುತ್ತದೆ. `tar.gz` ಪ್ಯಾಕೇಜ್‌ಗೆ ಈ ಹಂತ ಬೇಕಿಲ್ಲ. |
| ಮೊದಲ ಬಾರಿ ತೆರೆಯುವುದು | ನೀವು | ನೀವು ಆ್ಯಪ್‌ನಲ್ಲಿ ಸ್ಥಳೀಯ ಪಾಸ್‌ವರ್ಡ್ ರಚಿಸುತ್ತೀರಿ. ಏಜೆಂಟ್ ಈ ಪಾಸ್‌ವರ್ಡ್ ಕೇಳುವುದಿಲ್ಲ ಅಥವಾ ನೋಡುವುದಿಲ್ಲ. |
| ಯೋಜನೆಗಳ ನಕ್ಷೆ | ಏಜೆಂಟ್ | ಯಾವ ಫೋಲ್ಡರ್‌ಗಳು ಸೇರುತ್ತವೆ ಎಂದು ಕೇಳಿ `~/.config/vaultcenter/projects.json` ಅನ್ನು ಬರೆಯುತ್ತದೆ. |
| MCP ಸಂಪರ್ಕ | ಏಜೆಂಟ್ | `vaultcenter` ಸರ್ವರ್ ಅನ್ನು ಕ್ಲೈಂಟ್‌ನ ಸ್ವಂತ ಕಾನ್ಫಿಗರೇಶನ್‌ನಲ್ಲಿ ನೋಂದಾಯಿಸುತ್ತದೆ, ಅಥವಾ ನೀವು ಅಂಟಿಸಲು ಪಠ್ಯವನ್ನು ತೋರಿಸುತ್ತದೆ. |
| MCP App | ಏಜೆಂಟ್ ಮತ್ತು ನೀವು | Codex ನಲ್ಲಿ ಪರಿಶೀಲನೆ ಕಾರ್ಡ್ ಇರುವ ಪ್ಲಗಿನ್ ಅನ್ನು ಸ್ಥಾಪಿಸುತ್ತದೆ. Claude desktop ನಲ್ಲಿ ಕಾನ್ಫಿಗರೇಶನ್ ಫೈಲ್‌ನಲ್ಲಿ ಇತರ ಸರ್ವರ್‌ಗಳ ರಹಸ್ಯ ಮೌಲ್ಯಗಳು ಇರಬಹುದಾದ್ದರಿಂದ, ನೀವು ಅಂಟಿಸಲು ಭಾಗವನ್ನು ತೋರಿಸುತ್ತದೆ. |
| ಮೊದಲ ವಿನಂತಿ | ನೀವು ಅನುಮೋದಿಸುತ್ತೀರಿ | ವಿನಂತಿ **AI ವಿನಂತಿಗಳು** ನಲ್ಲಿ ಕಾಣಿಸುತ್ತದೆ. ನೀವು ಪಾಸ್‌ವರ್ಡ್ ಮತ್ತು ಸಿಸ್ಟಮ್ ದೃಢೀಕರಣದೊಂದಿಗೆ ಅನುಮೋದಿಸುತ್ತೀರಿ. |

ಹೆಚ್ಚಿನ ಏಜೆಂಟ್‌ಗಳು ಹೊಸ MCP ಸರ್ವರ್ ಅನ್ನು ಹೊಸ ಸಂಭಾಷಣೆಯಲ್ಲಿ ಮಾತ್ರ ಲೋಡ್ ಮಾಡುತ್ತವೆ. ಆಗ ಏಜೆಂಟ್ ಮೊದಲ ವಿನಂತಿಯ ಮೊದಲು ನಿಲ್ಲುತ್ತದೆ ಮತ್ತು ಯೋಜನೆಯ ಫೋಲ್ಡರ್‌ನಲ್ಲಿ ಇನ್ನೊಂದು ಸಂಭಾಷಣೆಯನ್ನು ತೆರೆದು ವಿನಂತಿಯನ್ನು `Start at STEP 12` ಪದಗಳೊಂದಿಗೆ ಮತ್ತೆ ಅಂಟಿಸಲು ಹೇಳುತ್ತದೆ.

!!! warning "ಅನುಮೋದಿಸುವ ಮೊದಲು ಪರಿಶೀಲಿಸಿ"
    ಏಜೆಂಟ್ ನಿಮ್ಮ ಬಳಕೆದಾರರ ಅನುಮತಿಗಳೊಂದಿಗೆ ಆದೇಶಗಳನ್ನು ಚಲಾಯಿಸುತ್ತದೆ. ಅದು ಸೂಚಿಸುವ ಪ್ರತಿ ಆದೇಶವನ್ನು, ವಿಶೇಷವಾಗಿ `sudo` ಬಳಸುವವನ್ನು, ಓದಿ. ವಿನಂತಿ GitHub ನಲ್ಲಿರುವ VaultCenter ನ ಆವೃತ್ತಿಗಳ ಪುಟದಿಂದ ಮಾತ್ರ ಫೈಲ್‌ಗಳನ್ನು ಡೌನ್‌ಲೋಡ್ ಮಾಡುತ್ತದೆ ಮತ್ತು ಸ್ಥಾಪಿಸುವ ಮೊದಲು ಮೊತ್ತಗಳನ್ನು ಪರಿಶೀಲಿಸುತ್ತದೆ.

## ಸ್ಥಾಪನೆಯ ನಂತರ {#depois-da-instalacao}

- [ಮೊದಲ ಬ್ಯಾಕ್ಅಪ್](quickstart.md#criar-o-primeiro-backup) ರಚಿಸಿ ಮತ್ತು ಮರುಪಡೆಯುವಿಕೆ ಪದಗುಚ್ಛವನ್ನು ಫೈಲ್‌ನಿಂದ ದೂರ ಇಡಿ.
- ಏಜೆಂಟ್ ಏನನ್ನು ಕೇಳಬಹುದು ಮತ್ತು ಪ್ರತಿ ವಿನಂತಿಯನ್ನು ಹೇಗೆ ಅನುಮೋದಿಸಲಾಗುತ್ತದೆ ಎಂದು [ಏಜೆಂಟ್‌ಗಳು ಮತ್ತು MCP](agents.md) ನಲ್ಲಿ ನೋಡಿ.
- ಏಜೆಂಟ್‌ಗೆ VaultCenter ಸಾಧನಗಳು ಕಾಣಿಸದಿದ್ದರೆ [ಸಮಸ್ಯೆ ನಿವಾರಣೆ](troubleshooting.md#o-agente-nao-ve-as-ferramentas) ನೋಡಿ.
