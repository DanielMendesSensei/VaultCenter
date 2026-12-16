---
title: നിങ്ങളുടെ AI ഉപയോഗിച്ച് ഇൻസ്റ്റാൾ ചെയ്യുക
---

# നിങ്ങളുടെ AI ഉപയോഗിച്ച് ഇൻസ്റ്റാൾ ചെയ്യുക

Claude Code അല്ലെങ്കിൽ Codex പോലെ നിങ്ങളുടെ കമ്പ്യൂട്ടറിൽ കമാൻഡുകൾ പ്രവർത്തിപ്പിക്കുന്ന ഒരു AI ഏജന്റ് നിങ്ങൾ ഇതിനകം ഉപയോഗിക്കുന്നുവെങ്കിൽ, ഇൻസ്റ്റലേഷൻ മുഴുവൻ അതിന് ചെയ്യാനാകും. താഴെയുള്ള അഭ്യർത്ഥന പകർത്തി ഏജന്റുമായുള്ള പുതിയ സംഭാഷണത്തിൽ ഒട്ടിച്ച് അയയ്ക്കുക.

ഏജന്റ് സിസ്റ്റം പരിശോധിക്കുന്നു, GitHub-ൽ നിന്ന് ഏറ്റവും പുതിയ പതിപ്പ് ഡൗൺലോഡ് ചെയ്യുന്നു, SHA-256 ചെക്ക്സമ്മുകൾ പരിശോധിക്കുന്നു, ഇൻസ്റ്റാൾ ചെയ്യുന്നു, സാമ്പിൾ ഡാറ്റ ഉപയോഗിച്ച് പരീക്ഷിക്കുന്നു, MCP വഴി VaultCenter-ലേക്ക് ബന്ധിപ്പിക്കുന്നു. Claude ഡെസ്ക്ടോപ്പോ Codex-ഓ കമ്പ്യൂട്ടറിൽ ഉണ്ടെങ്കിൽ, സംഭാഷണത്തിൽ കാണുന്ന റിവ്യൂ കാർഡായ [MCP App](agents.md#widget-e-revisao-em-lote)-ഉം അത് ബന്ധിപ്പിക്കുന്നു. നിങ്ങൾക്ക് മാത്രം ചെയ്യാവുന്ന ഇടങ്ങളിൽ അത് നിൽക്കുന്നു: `sudo` ഉപയോഗിച്ച് കമാൻഡ് പ്രവർത്തിപ്പിക്കുക, ആപ്പിൽ പാസ്‌വേഡ് ഉണ്ടാക്കുക, ആദ്യ അഭ്യർത്ഥന അംഗീകരിക്കുക.

!!! tip "അഭ്യർത്ഥന ഇംഗ്ലീഷിൽ ആയതെന്തുകൊണ്ട്"
    അഭ്യർത്ഥന ASD-STE100 പിന്തുടരുന്നു, വിമാനങ്ങളുടെ അറ്റകുറ്റപ്പണി മാനുവലുകളിൽ നിന്ന് ഉണ്ടായ ലളിതമായ സാങ്കേതിക ഇംഗ്ലീഷ്. ചെറിയ വാക്യങ്ങൾ, ഓരോ വാക്യത്തിലും ഒരു നിർദ്ദേശം, കർത്തരി പ്രയോഗം, നിയന്ത്രിത പദസഞ്ചയം എന്നിവ ഈ മാനദണ്ഡം ആവശ്യപ്പെടുന്നു, അതിനാൽ ഏജന്റിന് മറ്റൊന്ന് മനസ്സിലാക്കാൻ ഇടം കുറവാണ്. നിങ്ങളുടെ ഭാഷയിൽ നിങ്ങളോട് സംസാരിക്കാൻ അഭ്യർത്ഥന തന്നെ ഏജന്റിനോട് പറയുന്നുണ്ട്.

## അഭ്യർത്ഥന {#o-pedido}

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

## എന്ത് പ്രതീക്ഷിക്കാം {#o-que-esperar}

| സമയം | ആര് ചെയ്യുന്നു | എന്ത് സംഭവിക്കുന്നു |
| --- | --- | --- |
| പരിശോധനയും ഡൗൺലോഡും | ഏജന്റ് | കണ്ടെത്തിയ സിസ്റ്റം, തിരഞ്ഞെടുത്ത പതിപ്പ്, `sha256sum`-ന്റെ ഫലം എന്നിവ കാണിക്കുന്നു. |
| RPM അല്ലെങ്കിൽ DEB ഇൻസ്റ്റലേഷൻ | നിങ്ങൾ | ഏജന്റ് `sudo` ഉള്ള കമാൻഡ് കാണിക്കുകയും നിങ്ങൾ പ്രവർത്തിപ്പിക്കാൻ കാത്തിരിക്കുകയും ചെയ്യുന്നു. `tar.gz` പാക്കേജിന് ഈ ഘട്ടം വേണ്ട. |
| ആദ്യമായി തുറക്കൽ | നിങ്ങൾ | ആപ്പിൽ നിങ്ങൾ ലോക്കൽ പാസ്‌വേഡ് ഉണ്ടാക്കുന്നു. ഏജന്റ് ഈ പാസ്‌വേഡ് ചോദിക്കുകയോ കാണുകയോ ചെയ്യുന്നില്ല. |
| പ്രോജക്റ്റുകളുടെ മാപ്പ് | ഏജന്റ് | ഏതൊക്കെ ഫോൾഡറുകൾ ഉൾപ്പെടുമെന്ന് ചോദിക്കുകയും `~/.config/vaultcenter/projects.json` എഴുതുകയും ചെയ്യുന്നു. |
| MCP കണക്ഷൻ | ഏജന്റ് | ക്ലയന്റിന്റെ സ്വന്തം കോൺഫിഗറേഷനിൽ `vaultcenter` സെർവർ രജിസ്റ്റർ ചെയ്യുന്നു, അല്ലെങ്കിൽ നിങ്ങൾക്ക് ഒട്ടിക്കാനുള്ള ടെക്സ്റ്റ് കാണിക്കുന്നു. |
| MCP App | ഏജന്റും നിങ്ങളും | Codex-ൽ റിവ്യൂ കാർഡുള്ള പ്ലഗിൻ ഇൻസ്റ്റാൾ ചെയ്യുന്നു. Claude ഡെസ്ക്ടോപ്പിൽ കോൺഫിഗറേഷൻ ഫയലിൽ മറ്റ് സെർവറുകളുടെ സീക്രട്ടുകൾ ഉണ്ടാകാമെന്നതിനാൽ, ഒട്ടിക്കാനുള്ള ഭാഗം കാണിക്കുന്നു. |
| ആദ്യ അഭ്യർത്ഥന | നിങ്ങൾ അംഗീകരിക്കുന്നു | അഭ്യർത്ഥന **AI അഭ്യർത്ഥനകൾ**-ൽ കാണുന്നു. പാസ്‌വേഡും സിസ്റ്റം സ്ഥിരീകരണവും ഉപയോഗിച്ച് നിങ്ങൾ അംഗീകരിക്കുന്നു. |

മിക്ക ഏജന്റുകളും പുതിയ MCP സെർവർ പുതിയ സംഭാഷണത്തിൽ മാത്രമേ ലോഡ് ചെയ്യൂ. ആ സാഹചര്യത്തിൽ, ഏജന്റ് ആദ്യ അഭ്യർത്ഥനയ്ക്ക് മുൻപ് നിർത്തി, ഒരു പ്രോജക്റ്റ് ഫോൾഡറിൽ മറ്റൊരു സംഭാഷണം തുറന്ന് `Start at STEP 12` എന്ന വാക്കുകളോടെ അഭ്യർത്ഥന വീണ്ടും ഒട്ടിക്കാൻ ആവശ്യപ്പെടുന്നു.

!!! warning "അംഗീകരിക്കുന്നതിന് മുൻപ് പരിശോധിക്കുക"
    ഏജന്റ് നിങ്ങളുടെ ഉപയോക്താവിന്റെ അനുമതികളോടെ കമാൻഡുകൾ പ്രവർത്തിപ്പിക്കുന്നു. അത് നിർദ്ദേശിക്കുന്ന ഓരോ കമാൻഡും, പ്രത്യേകിച്ച് `sudo` ഉപയോഗിക്കുന്നവ, വായിക്കുക. അഭ്യർത്ഥന GitHub-ലെ VaultCenter റിലീസ് പേജിൽ നിന്ന് മാത്രമേ ഫയലുകൾ ഡൗൺലോഡ് ചെയ്യൂ, ഇൻസ്റ്റാൾ ചെയ്യുന്നതിന് മുൻപ് ചെക്ക്സമ്മുകൾ പരിശോധിക്കുകയും ചെയ്യും.

## ഇൻസ്റ്റലേഷന് ശേഷം {#depois-da-instalacao}

- [ആദ്യത്തെ ബാക്കപ്പ്](quickstart.md#criar-o-primeiro-backup) ഉണ്ടാക്കി വീണ്ടെടുക്കൽ വാചകം ഫയലിൽ നിന്ന് അകലെ സൂക്ഷിക്കുക.
- ഏജന്റിന് എന്ത് അഭ്യർത്ഥിക്കാമെന്നും ഓരോ അഭ്യർത്ഥനയും എങ്ങനെ അംഗീകരിക്കുന്നുവെന്നും [ഏജന്റുകളും MCP-യും](agents.md)-ൽ കാണുക.
- ഏജന്റിന് VaultCenter-ന്റെ ടൂളുകൾ കാണാൻ കഴിയുന്നില്ലെങ്കിൽ, [പ്രശ്നപരിഹാരം](troubleshooting.md#o-agente-nao-ve-as-ferramentas) കാണുക.
