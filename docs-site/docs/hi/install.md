# इंस्टॉलेशन

VaultCenter Linux x86-64 के लिए वितरित होता है। पैकेज [GitHub की रिलीज़ पेज](https://github.com/DanielMendesSensei/VaultCenter/releases) से मिलते हैं, हमेशा एक `SHA256SUMS` फ़ाइल के साथ, ताकि आप डाउनलोड जाँच सकें।

!!! tip "चाहते हैं कि AI इंस्टॉल करे?"
    अगर आप कमांड चलाने वाला एजेंट इस्तेमाल करते हैं, जैसे Claude Code या Codex, तो [इंस्टॉलेशन अनुरोध](ai-setup.md) कॉपी करके बातचीत में चिपका दें। वह इस पेज के चरण पूरे करता है और वहाँ रुक जाता है जहाँ सिर्फ़ आप कुछ कर सकते हैं।

## आवश्यकताएँ {#requisitos}

| आइटम | किसलिए |
| --- | --- |
| glibc 2.39 या नए वाला Linux x86-64 | प्रकाशित बिल्ड को यही संस्करण चाहिए। Fedora 40+, Ubuntu 24.04+ और Debian 13+ इसे पूरा करते हैं। |
| अनलॉक किए Secret Service वाला ग्राफ़िकल सेशन, जैसे GNOME Keyring | स्थानीय तिजोरी की एनक्रिप्शन कुंजी रखता है। कीरिंग के बिना ऐप मान सहेजने से मना कर देता है। |
| Zenity | सिस्टम की पुष्टि वाली विंडो और MCP का प्रोजेक्ट चयनकर्ता। RPM और DEB पैकेज इसे निर्भरता के रूप में पहले से इंस्टॉल करते हैं। |
| AWS CLI v2 (वैकल्पिक) | सिर्फ़ AWS खाते जोड़ने, प्रोफ़ाइल सूचीबद्ध करने और लॉगिन खोलने के लिए। |
| Python 3 और उपयोगकर्ता systemd (वैकल्पिक) | सिर्फ़ [S3 में स्वचालित बैकअप](s3-backup.md) और [स्थानीय प्रोग्राम लॉन्चर](local-apps.md) के लिए। |

## पैकेज चुनें {#escolher-o-pacote}

| फ़ाइल | सामग्री |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Fedora और उसके डेरिवेटिव के लिए डेस्कटॉप। इसमें CLI और वैकल्पिक प्रोग्राम भी `/usr/lib/vaultcenter/bin` में आते हैं। |
| `VaultCenter_<versão>_amd64.deb` | Debian और Ubuntu के लिए वही सामग्री। |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | बिना इंस्टॉलर का पूरा पैकेज: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, S3 की स्क्रिप्ट और systemd की यूनिट। |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | Codex और ChatGPT Desktop के लिए स्थानीय प्लगइन के रूप में MCP App। Claude में यही कार्ड `vaultcenter mcp` सर्वर से आता है, किसी अतिरिक्त पैकेज के बिना। देखें [एजेंट और MCP](agents.md#widget-e-revisao-em-lote)। |
| `SHA256SUMS` | ऊपर की सभी फ़ाइलों के चेकसम। |

## डाउनलोड जाँचें {#conferir-os-downloads}

`SHA256SUMS` को पैकेजों वाले उसी फ़ोल्डर में डाउनलोड करें और चलाएँ:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

डाउनलोड की हर फ़ाइल के आगे `OK` दिखना चाहिए। चेकसम पुष्टि करता है कि प्रति सही-सलामत है, पर यह नहीं बताता कि उसे किसने बनाया। पैकेज लेखक द्वारा स्थानीय रूप से कंपाइल किए जाते हैं और उन पर डिजिटल हस्ताक्षर नहीं है। जब एटेस्टेशन उपलब्ध होगा, तब उसे कैसे जाँचें, यह [वितरण](security.md#distribuicao) अनुभाग में समझाया गया है।

## इंस्टॉल करें {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.3-1.x86_64.rpm
    ```

=== "Debian और Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.3_amd64.deb
    ```

=== "पूरा पैकेज (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.3-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.3-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    जाँच लें कि `~/.local/bin` आपके `PATH` में है। डेस्कटॉप `vaultcenter-desktop` से खुलता है।

`0.7.3` की जगह वह संस्करण लिखें जो आपने डाउनलोड किया है। इंस्टॉल करने के बाद एप्लिकेशन मेन्यू से VaultCenter खोलें और [शुरुआती चरण](quickstart.md) अपनाएँ।

!!! note "RPM और DEB पैकेजों में CLI"
    सिस्टम पैकेज CLI को `/usr/lib/vaultcenter/bin` में रखते हैं, जो `PATH` से बाहर है। टर्मिनल में `vaultcenter` इस्तेमाल करने के लिए अपने होम फ़ोल्डर में एक लिंक बनाएँ:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## अपडेट करें {#atualizar}

नया पैकेज पुराने के ऊपर इंस्टॉल करें। कैटलॉग, पासवर्ड, प्रोजेक्ट और लिंक जहाँ थे वहीं रहते हैं। बड़े अपडेट से पहले [एनक्रिप्टेड बैकअप](local-vault.md#criar-uma-copia) बना लें। हर संस्करण के नोट [संस्करण](releases.md) में हैं।

## फ़ाइलें कहाँ रहती हैं {#onde-ficam-os-arquivos}

Linux पर कैटलॉग `~/.local/share/vaultcenter` में रहता है, या `$XDG_DATA_HOME/vaultcenter` में जब वह वेरिएबल सेट हो। दो इंस्टॉलेशन अलग रखने के लिए ऐप या CLI खोलने से पहले `VAULTCENTER_HOME` को किसी पूर्ण पथ पर सेट करें। उदाहरण [स्थानीय तिजोरी की गाइड](local-vault.md#recuperar-em-outro-computador) में है।

## सोर्स कोड से कंपाइल करें {#compilar}

स्थिर Rust, Node.js 22.12 या 22 श्रृंखला का कोई नया संस्करण, और [Tauri 2 की पूर्वापेक्षाएँ](https://v2.tauri.app/start/prerequisites/) इंस्टॉल करें। Linux पर D-Bus, WebKitGTK 4.1 और GTK 3 की डेवलपमेंट फ़ाइलें भी इंस्टॉल करें।

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Linux x86-64 पैकेज बनाने के लिए इसे प्रोजेक्ट की रूट में चलाएँ। मैपिंग वेरिएबल आपके होम फ़ोल्डर का पथ बाइनरी में दर्ज होने से रोकते हैं।

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

executable `target/release` में रहते हैं। `$out` फ़ोल्डर में चारों पैकेज और `SHA256SUMS` आते हैं। सिर्फ़ CLI, डेस्कटॉप के बिना:

```sh
cargo install --locked --path cli
```

## अनइंस्टॉल करें {#desinstalar}

सिस्टम में पैकेज का नाम `vault-center` है। `sudo dnf remove vault-center` या `sudo apt remove vault-center` से हटाएँ। `~/.local/share/vaultcenter` का कैटलॉग और कीरिंग की प्रविष्टि कंप्यूटर पर रह जाती है। उस फ़ोल्डर को मिटाने से पहले जाँच लें कि आपके पास बहाल करने योग्य बैकअप है: उसके बिना मान वापस नहीं आते।
