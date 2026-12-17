# इंस्टॉलेशन

VaultCenter Linux x86-64 साठी उपलब्ध आहे. पॅकेजेस [GitHub वरील आवृत्त्यांच्या पृष्ठावरून](https://github.com/DanielMendesSensei/VaultCenter/releases) मिळतात, डाउनलोड तपासण्यासाठी नेहमी `SHA256SUMS` फाइलसह.

!!! tip "AI ने इंस्टॉल करावे असे वाटते?"
    तुम्ही Claude Code किंवा Codex सारखा कमांड चालवणारा एजंट वापरत असाल, तर [इंस्टॉलेशन विनंती](ai-setup.md) कॉपी करून संभाषणात पेस्ट करा. तो या पृष्ठावरील पायऱ्या करतो आणि जिथे फक्त तुम्हीच कृती करू शकता तिथे थांबतो.

## आवश्यकता {#requisitos}

| घटक | कशासाठी |
| --- | --- |
| glibc 2.39 किंवा नवीन असलेला Linux x86-64 | प्रकाशित बिल्ड्सना ही आवृत्ती लागते. Fedora 40+, Ubuntu 24.04+ आणि Debian 13+ पुरेसे आहेत. |
| अनलॉक केलेल्या Secret Service सह ग्राफिकल सत्र, जसे GNOME Keyring | स्थानिक तिजोरीची एन्क्रिप्शन कळ ठेवते. कीरिंग नसेल तर अॅप मूल्ये जतन करण्यास नकार देते. |
| Zenity | सिस्टमच्या पुष्टीच्या विंडो आणि MCP चा प्रकल्प निवडक. RPM आणि DEB पॅकेजेस ते अवलंबित्व म्हणून आधीच इंस्टॉल करतात. |
| AWS CLI v2 (पर्यायी) | फक्त AWS खाती जोडण्यासाठी, प्रोफाइल्सची यादी करण्यासाठी आणि लॉगिन उघडण्यासाठी. |
| Python 3 आणि वापरकर्त्याचे systemd (पर्यायी) | फक्त [S3 मधील स्वयंचलित बॅकअप](s3-backup.md) आणि [स्थानिक प्रोग्राम लाँचर](local-apps.md) साठी. |

## पॅकेज निवडा {#escolher-o-pacote}

| फाइल | आशय |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Fedora आणि त्यावर आधारित वितरणांसाठी डेस्कटॉप. `/usr/lib/vaultcenter/bin` मध्ये CLI आणि पर्यायी प्रोग्रामही येतात. |
| `VaultCenter_<versão>_amd64.deb` | Debian आणि Ubuntu साठी तोच आशय. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | इंस्टॉलरशिवाय संपूर्ण पॅकेज: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, S3 स्क्रिप्ट्स आणि systemd युनिट्स. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | Codex आणि ChatGPT Desktop साठी स्थानिक प्लगइन म्हणून MCP App. Claude मध्ये तेच कार्ड `vaultcenter mcp` सर्व्हरकडून येते, अतिरिक्त पॅकेजशिवाय. [एजंट आणि MCP](agents.md#widget-e-revisao-em-lote) पाहा. |
| `SHA256SUMS` | वरील सर्व फाइल्सचे पडताळणी योग. |

## डाउनलोड तपासा {#conferir-os-downloads}

`SHA256SUMS` पॅकेजेसच्या त्याच फोल्डरमध्ये डाउनलोड करा आणि चालवा:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

डाउनलोड केलेली प्रत्येक फाइल `OK` सह दिसली पाहिजे. हा योग प्रत अखंड असल्याची खात्री देतो, पण ती कोणी तयार केली ते सांगत नाही. पॅकेजेस लेखक स्थानिक पातळीवर कंपाइल करतो आणि त्यांना डिजिटल स्वाक्षरी नसते. अटेस्टेशन उपलब्ध झाल्यावर ते कसे तपासायचे ते [वितरण](security.md#distribuicao) विभागात सांगितले आहे.

## इंस्टॉल करा {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.3-1.x86_64.rpm
    ```

=== "Debian आणि Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.3_amd64.deb
    ```

=== "संपूर्ण पॅकेज (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.3-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.3-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    `~/.local/bin` `PATH` मध्ये आहे का ते तपासा. डेस्कटॉप `vaultcenter-desktop` ने उघडतो.

`0.7.3` च्या जागी तुम्ही डाउनलोड केलेली आवृत्ती लिहा. इंस्टॉल केल्यानंतर VaultCenter अॅप्लिकेशन मेनूमधून उघडा आणि [सुरुवात करा](quickstart.md) मधील पायऱ्या पाळा.

!!! note "RPM आणि DEB पॅकेजमधील CLI"
    सिस्टम पॅकेजेस CLI `/usr/lib/vaultcenter/bin` मध्ये ठेवतात, जे `PATH` च्या बाहेर आहे. टर्मिनलमध्ये `vaultcenter` वापरण्यासाठी तुमच्या वैयक्तिक फोल्डरमध्ये लिंक तयार करा:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## अद्ययावत करा {#atualizar}

नवीन पॅकेज आधीच्या पॅकेजवर इंस्टॉल करा. कॅटलॉग, पासवर्ड, प्रकल्प आणि दुवे जिथे होते तिथेच राहतात. मोठ्या अपडेटपूर्वी [एन्क्रिप्टेड बॅकअप](local-vault.md#criar-uma-copia) तयार करा. प्रत्येक आवृत्तीच्या नोंदी [आवृत्त्या](releases.md) मध्ये आहेत.

## फाइल्स कुठे राहतात {#onde-ficam-os-arquivos}

Linux वर कॅटलॉग `~/.local/share/vaultcenter` मध्ये असतो, किंवा `$XDG_DATA_HOME` परिभाषित असल्यास `$XDG_DATA_HOME/vaultcenter` मध्ये. दोन इंस्टॉलेशन्स वेगळी ठेवण्यासाठी अॅप किंवा CLI उघडण्यापूर्वी `VAULTCENTER_HOME` ला निरपेक्ष मार्ग द्या. [स्थानिक तिजोरी मार्गदर्शक](local-vault.md#recuperar-em-outro-computador) मध्ये उदाहरण आहे.

## कोडमधून कंपाइल करा {#compilar}

Rust stable, Node.js 22.12 किंवा 22 मालिकेतील नवीन आवृत्ती आणि [Tauri 2 च्या पूर्वअटी](https://v2.tauri.app/start/prerequisites/) इंस्टॉल करा. Linux वर D-Bus, WebKitGTK 4.1 आणि GTK 3 च्या डेव्हलपमेंट फाइल्सही इंस्टॉल करा.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Linux x86-64 पॅकेजेस तयार करण्यासाठी प्रकल्पाच्या रूटमध्ये चालवा. मॅपिंग व्हेरिएबल्समुळे तुमच्या वैयक्तिक फोल्डरचा मार्ग बायनरींमध्ये नोंदवला जात नाही.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

एक्झिक्युटेबल्स `target/release` मध्ये राहतात. `$out` फोल्डरमध्ये चार पॅकेजेस आणि `SHA256SUMS` येतात. डेस्कटॉपशिवाय फक्त CLI:

```sh
cargo install --locked --path cli
```

## अनइंस्टॉल करा {#desinstalar}

सिस्टममधील पॅकेजचे नाव `vault-center` आहे. `sudo dnf remove vault-center` किंवा `sudo apt remove vault-center` ने काढा. `~/.local/share/vaultcenter` मधील कॅटलॉग आणि कीरिंगमधील नोंद संगणकावर राहतात. ते फोल्डर मिटवण्यापूर्वी तुमच्याकडे पुनर्प्राप्त करता येणारा बॅकअप आहे का ते तपासा: त्याशिवाय मूल्ये परत येत नाहीत.
