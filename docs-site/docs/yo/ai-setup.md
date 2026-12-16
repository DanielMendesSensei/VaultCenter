---
title: Fi sórí ẹ̀rọ pẹ̀lú AI rẹ
---

# Fi sórí ẹ̀rọ pẹ̀lú AI rẹ

Tí o bá ti ń lo aṣojú AI tí ó ń ṣe àwọn àṣẹ lórí kọ̀ǹpútà rẹ, bíi Claude Code tàbí Codex, ó lè ṣe gbogbo fífi sórí ẹ̀rọ fún ọ. Ṣẹ̀dà ìbéèrè tí ó wà nísàlẹ̀, lẹ̀ ẹ́ mọ́ ìfọ̀rọ̀wérọ̀ tuntun pẹ̀lú aṣojú náà kí o sì fi ránṣẹ́.

Aṣojú náà ń ṣàyẹ̀wò ẹ̀rọ, ó ń gba ẹ̀yà tuntun láti GitHub, ó ń ṣàyẹ̀wò àwọn àkópọ̀ SHA-256, ó ń fi sórí ẹ̀rọ, ó ń dán an wò pẹ̀lú dátà àpẹẹrẹ, ó sì ń sopọ̀ mọ́ VaultCenter nípasẹ̀ MCP. Tí Claude desktop tàbí Codex bá wà lórí kọ̀ǹpútà, ó tún ń mú [MCP App](agents.md#widget-e-revisao-em-lote) ṣiṣẹ́, káàdì àyẹ̀wò tí ó ń farahàn nínú ìfọ̀rọ̀wérọ̀. Ó dúró níbi tí ìwọ nìkan lè ṣe nǹkan: ṣíṣe àṣẹ pẹ̀lú `sudo`, ṣíṣẹ̀dá ọ̀rọ̀ aṣínà nínú ohun èlò àti fífọwọ́ sí ìbéèrè àkọ́kọ́.

!!! tip "Kí ni ìdí tí ìbéèrè náà fi wà ní èdè Gẹ̀ẹ́sì"
    Ìbéèrè náà tẹ̀lé ASD-STE100, èdè Gẹ̀ẹ́sì ìmọ̀ ẹ̀rọ tí a ṣe fúnnilé tí ó bẹ̀rẹ̀ nínú àwọn ìwé ìtọ́jú ọkọ̀ òfurufú. Ìlànà náà ń béèrè fún ọ̀rọ̀ kúkúrú, ìtọ́ni kan fún gbólóhùn kọ̀ọ̀kan, ohùn oníṣe àti ìwé-ọ̀rọ̀ tí a ṣàkóso, èyí tí ó fi àyè díẹ̀ sílẹ̀ fún aṣojú láti lóye nǹkan mìíràn. Ìbéèrè náà fúnra rẹ̀ ń sọ fún aṣojú láti bá ọ sọ̀rọ̀ ní èdè rẹ.

## Ìbéèrè náà {#o-pedido}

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

## Ohun tí a lè retí {#o-que-esperar}

| Àkókò | Ẹni tí ó ń ṣe é | Ohun tí ó ń ṣẹlẹ̀ |
| --- | --- | --- |
| Ìṣàyẹ̀wò àti gbígbà sílẹ̀ | Aṣojú | Ó fi ẹ̀rọ tí ó rí, ẹ̀yà tí ó yàn àti èsì `sha256sum` hàn. |
| Fífi RPM tàbí DEB sórí ẹ̀rọ | Ìwọ | Aṣojú fi àṣẹ pẹ̀lú `sudo` hàn, ó sì dúró kí o ṣe é. Àpò `tar.gz` kò nílò ìgbésẹ̀ yìí. |
| Ṣíṣí àkọ́kọ́ | Ìwọ | O ṣẹ̀dá ọ̀rọ̀ aṣínà ẹ̀rọ nínú ohun èlò náà. Aṣojú kì í béèrè tàbí rí ọ̀rọ̀ aṣínà yìí. |
| Àwòrán ilẹ̀ àwọn iṣẹ́ àkànṣe | Aṣojú | Ó béèrè àwọn àpò tí ó wọlé, ó sì kọ `~/.config/vaultcenter/projects.json`. |
| Ìsopọ̀ MCP | Aṣojú | Ó forúkọ olùpèsè `vaultcenter` sílẹ̀ nínú ètò oníbàárà fúnra rẹ̀, tàbí ó fi ọ̀rọ̀ hàn kí o lẹ̀ ẹ́ mọ́. |
| MCP App | Aṣojú àti ìwọ | Nínú Codex, ó fi plugin pẹ̀lú káàdì àyẹ̀wò sórí ẹ̀rọ. Nínú Claude desktop, ó fi àyọkà hàn kí o lẹ̀ ẹ́ mọ́, nítorí fáìlì ètò lè ní àṣírí àwọn olùpèsè mìíràn. |
| Ìbéèrè àkọ́kọ́ | Ìwọ ni o fọwọ́ sí i | Ìbéèrè náà farahàn nínú **Àwọn ìbéèrè AI**. O fọwọ́ sí i pẹ̀lú ọ̀rọ̀ aṣínà àti ìjẹ́rìí ẹ̀rọ. |

Ọ̀pọ̀ àwọn aṣojú kì í gbé olùpèsè MCP tuntun wọlé ju nínú ìfọ̀rọ̀wérọ̀ tuntun lọ. Ní ọ̀ràn yẹn, aṣojú náà dúró ṣáájú ìbéèrè àkọ́kọ́, ó sì ń béèrè pé kí o ṣí ìfọ̀rọ̀wérọ̀ mìíràn nínú àpò iṣẹ́ àkànṣe kí o sì lẹ ìbéèrè náà mọ́ lẹ́ẹ̀kan sí i, pẹ̀lú àwọn ọ̀rọ̀ `Start at STEP 12`.

!!! warning "Ṣàyẹ̀wò kí o tó fọwọ́ sí i"
    Aṣojú náà ń ṣe àwọn àṣẹ pẹ̀lú àwọn àṣẹ ìwọlé olùlò rẹ. Ka àṣẹ kọ̀ọ̀kan tí ó dábàá, pàápàá àwọn tí ó ń lo `sudo`. Ìbéèrè náà ń gba àwọn fáìlì láti ojú ìwé àwọn ẹ̀yà VaultCenter lórí GitHub nìkan, ó sì ń ṣàyẹ̀wò àwọn àkópọ̀ kí ó tó fi sórí ẹ̀rọ.

## Lẹ́yìn fífi sórí ẹ̀rọ {#depois-da-instalacao}

- Ṣẹ̀dá [afẹyinti àkọ́kọ́](quickstart.md#criar-o-primeiro-backup) kí o sì pa gbólóhùn ìgbàpadà mọ́ sí ibi tí ó jìnnà sí fáìlì náà.
- Wo ohun tí aṣojú lè béèrè àti bí a ṣe ń fọwọ́ sí ìbéèrè kọ̀ọ̀kan nínú [Àwọn aṣojú àti MCP](agents.md).
- Tí aṣojú kò bá rí àwọn irinṣẹ́ VaultCenter, wo [Ìṣòro àti ojútùú](troubleshooting.md#o-agente-nao-ve-as-ferramentas).
