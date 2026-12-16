---
title: तुमच्या AI सोबत इंस्टॉल करा
---

# तुमच्या AI सोबत इंस्टॉल करा

तुम्ही आधीच तुमच्या संगणकावर कमांड चालवणारा AI एजंट वापरत असाल, जसे Claude Code किंवा Codex, तर तो संपूर्ण इंस्टॉलेशन तुमच्यासाठी करू शकतो. खालील विनंती कॉपी करा, एजंटसोबतच्या नवीन संभाषणात पेस्ट करा आणि पाठवा.

एजंट सिस्टम तपासतो, GitHub वरून नवीनतम आवृत्ती डाउनलोड करतो, SHA-256 योग तपासतो, इंस्टॉल करतो, नमुना डेटासह चाचणी करतो आणि MCP द्वारे VaultCenter शी जोडला जातो. संगणकावर Claude desktop किंवा Codex असतील, तर तो [MCP App](agents.md#widget-e-revisao-em-lote) देखील जोडतो, म्हणजे संभाषणात दिसणारे पुनरावलोकन कार्ड. जिथे फक्त तुम्हीच करू शकता तिथे तो थांबतो: `sudo` ने कमांड चालवणे, अॅपमध्ये पासवर्ड तयार करणे आणि पहिली विनंती मंजूर करणे.

!!! tip "विनंती इंग्रजीत का आहे"
    विनंती ASD-STE100 चे पालन करते, म्हणजे विमानांच्या देखभाल मॅन्युअल्समधून जन्मलेले सरलीकृत तांत्रिक इंग्रजी. हे मानक लहान वाक्ये, प्रत्येक वाक्यात एकच सूचना, कर्तरी प्रयोग आणि नियंत्रित शब्दसंग्रह मागते, त्यामुळे एजंटला काहीतरी वेगळे समजण्यास फारशी जागा राहत नाही. विनंती स्वतःच एजंटला तुमच्या भाषेत तुमच्याशी बोलण्यास सांगते.

## विनंती {#o-pedido}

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

## काय अपेक्षित आहे {#o-que-esperar}

| टप्पा | कोण करते | काय घडते |
| --- | --- | --- |
| तपासणी आणि डाउनलोड | एजंट | सापडलेली सिस्टम, निवडलेली आवृत्ती आणि `sha256sum` चा निकाल दाखवतो. |
| RPM किंवा DEB चे इंस्टॉलेशन | तुम्ही | एजंट `sudo` असलेली कमांड दाखवतो आणि तुम्ही चालवण्याची वाट पाहतो. `tar.gz` पॅकेजला हा टप्पा लागत नाही. |
| पहिल्यांदा उघडणे | तुम्ही | तुम्ही अॅपमध्ये स्थानिक पासवर्ड तयार करता. एजंट तो पासवर्ड मागत नाही आणि पाहत नाही. |
| प्रकल्पांचा नकाशा | एजंट | कोणते फोल्डर्स घ्यायचे ते विचारतो आणि `~/.config/vaultcenter/projects.json` लिहितो. |
| MCP कनेक्शन | एजंट | `vaultcenter` सर्व्हर क्लायंटच्या स्वतःच्या कॉन्फिगरेशनमध्ये नोंदवतो, किंवा तुम्ही पेस्ट करण्यासाठी मजकूर दाखवतो. |
| MCP App | एजंट आणि तुम्ही | Codex मध्ये पुनरावलोकन कार्डसह प्लगइन इंस्टॉल करतो. Claude desktop मध्ये तुम्ही पेस्ट करण्यासाठी तुकडा दाखवतो, कारण कॉन्फिगरेशन फाइलमध्ये इतर सर्व्हरचे सीक्रेट्स असू शकतात. |
| पहिली विनंती | तुम्ही मंजूर करता | विनंती **AI च्या विनंत्या** मध्ये दिसते. तुम्ही पासवर्ड आणि सिस्टमच्या पुष्टीने मंजूर करता. |

बहुतेक एजंट नवीन MCP सर्व्हर फक्त नवीन संभाषणातच लोड करतात. अशा वेळी एजंट पहिल्या विनंतीपूर्वी थांबतो आणि तुम्हाला प्रकल्पाच्या फोल्डरमध्ये दुसरे संभाषण उघडून `Start at STEP 12` या शब्दांसह विनंती पुन्हा पेस्ट करण्यास सांगतो.

!!! warning "मंजूर करण्यापूर्वी तपासा"
    एजंट तुमच्या वापरकर्त्याच्या परवानग्यांनी कमांड्स चालवतो. त्याने सुचवलेली प्रत्येक कमांड वाचा, विशेषतः `sudo` वापरणाऱ्या. विनंती फक्त GitHub वरील VaultCenter च्या आवृत्त्यांच्या पृष्ठावरून फाइल्स डाउनलोड करते आणि इंस्टॉल करण्यापूर्वी योग तपासते.

## इंस्टॉलेशननंतर {#depois-da-instalacao}

- [पहिला बॅकअप](quickstart.md#criar-o-primeiro-backup) तयार करा आणि पुनर्प्राप्ती वाक्यांश फाइलपासून दूर ठेवा.
- एजंट काय मागू शकतो आणि प्रत्येक विनंती कशी मंजूर होते ते [एजंट आणि MCP](agents.md) मध्ये पाहा.
- एजंटला VaultCenter ची टूल्स दिसत नसतील, तर [समस्या निवारण](troubleshooting.md#o-agente-nao-ve-as-ferramentas) पाहा.
