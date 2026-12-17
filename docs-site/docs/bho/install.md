# इंस्टॉलेशन

VaultCenter Linux x86-64 खातिर बँटाला। पैकेज [GitHub के रिलीज पन्ना](https://github.com/DanielMendesSensei/VaultCenter/releases) से मिलेला, आ डाउनलोड जाँचे खातिर हमेशा एगो `SHA256SUMS` फाइल साथ में रहेला।

!!! tip "AI से इंस्टॉल करवावल चाहत बानी?"
    अगर रउआ कमांड चलावे वाला एजेंट इस्तेमाल करत बानी, जइसे Claude Code भा Codex, त [इंस्टॉल के निहोरा](ai-setup.md) कॉपी करीं आ बातचीत में चिपका दीं। ऊ ई पन्ना के सभ कदम उठाई आ ओजा रुक जाई जहाँ खाली रउआ कुछ कर सकीं।

## जरूरत {#requisitos}

| चीज | का खातिर |
| --- | --- |
| glibc 2.39 भा नया वाला Linux x86-64 | छपल बिल्ड के ई संस्करण चाहीं। Fedora 40+, Ubuntu 24.04+ आ Debian 13+ में चलेला। |
| अनलॉक Secret Service वाला ग्राफिकल सेशन, जइसे GNOME Keyring | स्थानीय तिजोरी के एन्क्रिप्शन चाभी रखेला। कीरिंग बिना ऐप मान सहेजे से मना कर देला। |
| Zenity | सिस्टम के पुष्टि वाली विंडो आ MCP के प्रोजेक्ट चुनेवाला। RPM आ DEB पैकेज एकरा के निर्भरता के रूप में अपने इंस्टॉल कर लेलें। |
| AWS CLI v2 (मन होखे त) | खाली AWS खाता जोड़े, प्रोफाइल देखे आ लॉगिन खोले खातिर। |
| Python 3 आ यूजर systemd (मन होखे त) | खाली [S3 में अपने आप बैकअप](s3-backup.md) आ [स्थानीय प्रोग्राम चलावे वाला](local-apps.md) खातिर। |

## पैकेज चुनीं {#escolher-o-pacote}

| फाइल | का बा |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Fedora आ ओकरा जइसन डिस्ट्रो खातिर डेस्कटॉप। CLI आ मन वाला प्रोग्राम सभ भी `/usr/lib/vaultcenter/bin` में लेले आवेला। |
| `VaultCenter_<versão>_amd64.deb` | Debian आ Ubuntu खातिर ओही सामग्री। |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | बिना इंस्टॉलर के पूरा पैकेज: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, S3 के स्क्रिप्ट आ systemd के यूनिट। |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | Codex आ ChatGPT Desktop खातिर स्थानीय प्लगइन के रूप में MCP App। Claude में ओही कार्ड `vaultcenter mcp` सर्वर से आवेला, अलगा पैकेज ना चाहीं। [एजेंट आ MCP](agents.md#widget-e-revisao-em-lote) देखीं। |
| `SHA256SUMS` | ऊपर के सभ फाइल के जाँच के जोड़। |

## डाउनलोड जाँचीं {#conferir-os-downloads}

`SHA256SUMS` के पैकेज वाला ओही फोल्डर में उतारीं आ चलाईं:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

उतारल हर फाइल के आगे `OK` आवे के चाहीं। जोड़ से पता चलेला कि कॉपी पूरा बा, बाकिर ई ना पता चले कि के बनइले बा। पैकेज लेखक अपना मशीन पर बनावेला आ एकरा पर डिजिटल दस्तखत नइखे। जब प्रमाण होखे, त ओकरा के कइसे जाँचल जाला ऊ [वितरण](security.md#distribuicao) खंड में बा।

## इंस्टॉल करीं {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.2-1.x86_64.rpm
    ```

=== "Debian आ Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.2_amd64.deb
    ```

=== "पूरा पैकेज (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.2-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.2-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    देख लीं कि `~/.local/bin` `PATH` में बा। डेस्कटॉप `vaultcenter-desktop` से खुलेला।

`0.7.2` के ऊ संस्करण से बदल लीं जे रउआ उतारले बानी। इंस्टॉल भइला के बाद ऐप के मेनू से VaultCenter खोलीं आ [शुरुआत](quickstart.md) के कदम पर चलीं।

!!! note "RPM आ DEB पैकेज में CLI"
    सिस्टम के पैकेज CLI के `/usr/lib/vaultcenter/bin` में रखेलें, जे `PATH` से बाहर बा। टर्मिनल में `vaultcenter` चलावे खातिर आपन होम फोल्डर में एगो लिंक बना लीं:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## अपडेट करीं {#atualizar}

नया पैकेज पुरान के ऊपर से इंस्टॉल करीं। कैटलॉग, पासवर्ड, प्रोजेक्ट आ लिंक जहाँ रहलें ओहिजे रहिहें। बड़ा अपडेट से पहिले [एन्क्रिप्टेड बैकअप](local-vault.md#criar-uma-copia) बना लीं। हर संस्करण के नोट [रिलीज](releases.md) में बा।

## फाइल कहाँ रहेला {#onde-ficam-os-arquivos}

Linux पर कैटलॉग `~/.local/share/vaultcenter` में रहेला, भा `$XDG_DATA_HOME/vaultcenter` में जब ऊ वेरिएबल तय होखे। दू गो इंस्टॉलेशन अलग रखे खातिर, ऐप भा CLI खोले से पहिले `VAULTCENTER_HOME` में पूरा पथ लगा दीं। [स्थानीय तिजोरी के गाइड](local-vault.md#recuperar-em-outro-computador) में एगो उदाहरण बा।

## सोर्स कोड से बनाईं {#compilar}

Rust के स्थिर संस्करण, Node.js 22.12 भा 22 सीरीज के नया संस्करण, आ [Tauri 2 के पूर्व-शर्त](https://v2.tauri.app/start/prerequisites/) इंस्टॉल करीं। Linux पर D-Bus, WebKitGTK 4.1 आ GTK 3 के डेवलपमेंट फाइल भी इंस्टॉल करीं।

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Linux x86-64 के पैकेज बनावे खातिर प्रोजेक्ट के जड़ में चलाईं। मैपिंग वाला वेरिएबल एह बात से रोकेलें कि रउआ होम फोल्डर के पथ बाइनरी में लिखा जाय।

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

एक्जीक्यूटेबल `target/release` में रहेलें। `$out` फोल्डर में चारो पैकेज आ `SHA256SUMS` आवेला। खाली CLI, डेस्कटॉप बिना:

```sh
cargo install --locked --path cli
```

## अनइंस्टॉल करीं {#desinstalar}

सिस्टम में पैकेज के नाँव `vault-center` बा। `sudo dnf remove vault-center` भा `sudo apt remove vault-center` से हटाईं। `~/.local/share/vaultcenter` के कैटलॉग आ कीरिंग के प्रविष्टि कंप्यूटर पर बाँचल रहेले। ऊ फोल्डर मेटावे से पहिले देख लीं कि रउआ लगे लौटावे जोग बैकअप बा: ओकरा बिना मान ना लौटी।
