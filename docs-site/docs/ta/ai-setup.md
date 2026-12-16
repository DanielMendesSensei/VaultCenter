---
title: உங்கள் AI மூலம் நிறுவு
---

# உங்கள் AI மூலம் நிறுவு

உங்கள் கணினியில் கட்டளைகளை இயக்கும் AI முகவரை, எடுத்துக்காட்டாக Claude Code அல்லது Codex, நீங்கள் ஏற்கனவே பயன்படுத்தினால், முழு நிறுவலையும் அது உங்களுக்காகச் செய்யும். கீழே உள்ள கோரிக்கையை நகலெடுத்து, முகவருடன் ஒரு புதிய உரையாடலில் ஒட்டி அனுப்புங்கள்.

முகவர் கணினியைச் சரிபார்க்கிறது, GitHub-இலிருந்து சமீபத்திய பதிப்பைப் பதிவிறக்குகிறது, SHA-256 தொகைகளைச் சரிபார்க்கிறது, நிறுவுகிறது, மாதிரித் தரவுடன் சோதிக்கிறது, MCP மூலம் VaultCenter-உடன் இணைகிறது. Claude desktop அல்லது Codex கணினியில் இருந்தால், உரையாடலில் தோன்றும் மதிப்பாய்வு அட்டையான [MCP App](agents.md#widget-e-revisao-em-lote)-ஐயும் அது இணைக்கிறது. நீங்கள் மட்டுமே செய்யக்கூடிய இடங்களில் அது நின்றுவிடுகிறது: `sudo` கட்டளையை இயக்குவது, செயலியில் கடவுச்சொல்லை உருவாக்குவது, முதல் கோரிக்கையை அங்கீகரிப்பது.

!!! tip "கோரிக்கை ஏன் ஆங்கிலத்தில் உள்ளது"
    விமானப் பராமரிப்புக் கையேடுகளில் பிறந்த எளிமையாக்கப்பட்ட தொழில்நுட்ப ஆங்கிலமான ASD-STE100-ஐக் கோரிக்கை பின்பற்றுகிறது. அந்தத் தரநிலை குறுகிய வாக்கியங்கள், ஒரு வாக்கியத்தில் ஒரு அறிவுறுத்தல், செயல் வாக்கிய வடிவம், கட்டுப்படுத்தப்பட்ட சொற்களஞ்சியம் ஆகியவற்றைக் கோருகிறது. இதனால் முகவர் வேறொன்றாகப் புரிந்துகொள்ள இடம் குறைவு. உங்கள் மொழியில் உங்களுடன் பேசும்படி கோரிக்கையே முகவருக்குச் சொல்கிறது.

## கோரிக்கை {#o-pedido}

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

## என்ன எதிர்பார்க்கலாம் {#o-que-esperar}

| தருணம் | யார் செய்கிறார்கள் | என்ன நடக்கிறது |
| --- | --- | --- |
| சரிபார்ப்பும் பதிவிறக்கமும் | முகவர் | கண்டறிந்த கணினி, தேர்ந்தெடுத்த பதிப்பு, `sha256sum`-இன் முடிவு ஆகியவற்றைக் காட்டுகிறது. |
| RPM அல்லது DEB நிறுவல் | நீங்கள் | முகவர் `sudo` கட்டளையைக் காட்டி, நீங்கள் இயக்கும் வரை காத்திருக்கிறது. `tar.gz` தொகுப்புக்கு இந்தப் படி தேவையில்லை. |
| முதல் திறப்பு | நீங்கள் | செயலியில் உள்ளூர் கடவுச்சொல்லை உருவாக்குகிறீர்கள். முகவர் இந்தக் கடவுச்சொல்லைக் கேட்பதில்லை, பார்ப்பதும் இல்லை. |
| திட்ட வரைபடம் | முகவர் | எந்தக் கோப்புறைகள் சேர வேண்டும் என்று கேட்டு `~/.config/vaultcenter/projects.json`-ஐ எழுதுகிறது. |
| MCP இணைப்பு | முகவர் | `vaultcenter` சேவையகத்தைக் கிளையன்ட்டின் சொந்த அமைப்பில் பதிவு செய்கிறது, அல்லது நீங்கள் ஒட்டுவதற்கான உரையைக் காட்டுகிறது. |
| MCP App | முகவரும் நீங்களும் | Codex-இல் மதிப்பாய்வு அட்டையுடன் செருகுநிரலை நிறுவுகிறது. Claude desktop-இல் அமைப்புக் கோப்பில் மற்ற சேவையகங்களின் ரகசியங்கள் இருக்கக்கூடும் என்பதால், நீங்கள் ஒட்டுவதற்கான பகுதியைக் காட்டுகிறது. |
| முதல் கோரிக்கை | நீங்கள் அங்கீகரிக்கிறீர்கள் | கோரிக்கை **AI கோரிக்கைகள்** பகுதியில் தோன்றும். கடவுச்சொல்லுடனும் கணினி உறுதிப்படுத்தலுடனும் அங்கீகரிக்கிறீர்கள். |

பெரும்பாலான முகவர்கள் புதிய MCP சேவையகத்தை ஒரு புதிய உரையாடலில் மட்டுமே ஏற்றுகின்றன. அப்படியானால், முதல் கோரிக்கைக்கு முன் முகவர் நின்று, ஒரு திட்டக் கோப்புறையில் மற்றோர் உரையாடலைத் திறந்து, `Start at STEP 12` என்ற சொற்களுடன் கோரிக்கையை மீண்டும் ஒட்டும்படி கேட்கிறது.

!!! warning "அங்கீகரிக்கும் முன் மதிப்பாய்வு செய்யுங்கள்"
    முகவர் உங்கள் பயனரின் அனுமதிகளுடன் கட்டளைகளை இயக்குகிறது. அது முன்மொழியும் ஒவ்வொரு கட்டளையையும், குறிப்பாக `sudo` பயன்படுத்துபவற்றைப் படியுங்கள். கோரிக்கை GitHub-இல் உள்ள VaultCenter வெளியீட்டுப் பக்கத்திலிருந்து மட்டுமே கோப்புகளைப் பதிவிறக்குகிறது, நிறுவும் முன் தொகைகளைச் சரிபார்க்கிறது.

## நிறுவலுக்குப் பிறகு {#depois-da-instalacao}

- [முதல் காப்புப்பிரதியை](quickstart.md#criar-o-primeiro-backup) உருவாக்கி, மீட்பு சொற்றொடரைக் கோப்பிலிருந்து தொலைவில் வையுங்கள்.
- முகவர் எதைக் கேட்கலாம், ஒவ்வொரு கோரிக்கையும் எப்படி அங்கீகரிக்கப்படுகிறது என்பதை [முகவர்களும் MCP-யும்](agents.md) பக்கத்தில் பாருங்கள்.
- முகவருக்கு VaultCenter கருவிகள் தெரியாவிட்டால், [சிக்கல் தீர்வு](troubleshooting.md#o-agente-nao-ve-as-ferramentas) பகுதியைப் பாருங்கள்.
