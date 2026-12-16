# ఇన్‌స్టాలేషన్

VaultCenter Linux x86-64 కోసం పంపిణీ చేయబడుతుంది. ప్యాకేజీలు [GitHub విడుదలల పేజీ](https://github.com/DanielMendesSensei/VaultCenter/releases) నుంచి వస్తాయి, డౌన్‌లోడ్‌లను తనిఖీ చేయడానికి ఎల్లప్పుడూ `SHA256SUMS` ఫైల్‌తో ఉంటాయి.

!!! tip "AI ఇన్‌స్టాల్ చేయాలని కోరుకుంటున్నారా?"
    కమాండ్లు నడిపే Claude Code లేదా Codex వంటి ఏజెంట్‌ను మీరు వాడితే, [ఇన్‌స్టాలేషన్ అభ్యర్థన](ai-setup.md) ను కాపీ చేసి సంభాషణలో పేస్ట్ చేయండి. ఇది ఈ పేజీలోని దశలను చేసి, మీరు మాత్రమే చేయగల చోట ఆగుతుంది.

## అవసరాలు {#requisitos}

| అంశం | దేనికి |
| --- | --- |
| glibc 2.39 లేదా కొత్తది ఉన్న Linux x86-64 | ప్రచురించిన బిల్డ్‌లకు ఈ వెర్షన్ అవసరం. Fedora 40+, Ubuntu 24.04+, Debian 13+ సరిపోతాయి. |
| GNOME Keyring వంటి, అన్‌లాక్ చేసిన Secret Service ఉన్న గ్రాఫికల్ సెషన్ | స్థానిక భద్రాగారం గుప్తీకరణ కీని భద్రపరుస్తుంది. కీరింగ్ లేకపోతే యాప్ విలువలను సేవ్ చేయడానికి నిరాకరిస్తుంది. |
| Zenity | సిస్టమ్ నిర్ధారణ విండోలు, MCP ప్రాజెక్ట్ సెలెక్టర్. RPM, DEB ప్యాకేజీలు దీన్ని డిపెండెన్సీగా ఇప్పటికే ఇన్‌స్టాల్ చేస్తాయి. |
| AWS CLI v2 (ఐచ్ఛికం) | AWS ఖాతాలను కనెక్ట్ చేయడానికి, ప్రొఫైళ్లను జాబితా చేయడానికి, లాగిన్ తెరవడానికి మాత్రమే. |
| Python 3, యూజర్ systemd (ఐచ్ఛికం) | [S3 కు ఆటోమేటిక్ బ్యాకప్](s3-backup.md), [స్థానిక ప్రోగ్రామ్ లాంచర్](local-apps.md) కోసం మాత్రమే. |

## ప్యాకేజీని ఎంచుకోండి {#escolher-o-pacote}

| ఫైల్ | విషయం |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Fedora, దాని ఉత్పన్నాల కోసం డెస్క్‌టాప్. `/usr/lib/vaultcenter/bin` లో CLI, ఐచ్ఛిక ప్రోగ్రామ్‌లను కూడా తెస్తుంది. |
| `VaultCenter_<versão>_amd64.deb` | Debian, Ubuntu కోసం అదే విషయం. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | ఇన్‌స్టాలర్ లేని పూర్తి ప్యాకేజీ: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, S3 స్క్రిప్ట్‌లు, systemd యూనిట్లు. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | Codex, ChatGPT Desktop కోసం స్థానిక ప్లగిన్‌గా MCP App. Claude లో అదే కార్డ్ `vaultcenter mcp` సర్వర్ నుంచి వస్తుంది, అదనపు ప్యాకేజీ అవసరం లేదు. [ఏజెంట్లు, MCP](agents.md#widget-e-revisao-em-lote) చూడండి. |
| `SHA256SUMS` | పై అన్ని ఫైళ్ల చెక్‌సమ్‌లు. |

## డౌన్‌లోడ్‌లను తనిఖీ చేయండి {#conferir-os-downloads}

`SHA256SUMS` ను ప్యాకేజీలు ఉన్న ఫోల్డర్‌లోనే డౌన్‌లోడ్ చేసి, నడపండి:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

డౌన్‌లోడ్ చేసిన ప్రతి ఫైల్ `OK` తో కనిపించాలి. మొత్తం కాపీ చెక్కుచెదరకుండా ఉందని నిర్ధారిస్తుంది, కానీ దాన్ని ఎవరు తయారుచేశారో చెప్పదు. ప్యాకేజీలను రచయిత స్థానికంగా కంపైల్ చేస్తారు, వాటికి డిజిటల్ సంతకం లేదు. అటెస్టేషన్ ఉన్నప్పుడు దాన్ని ఎలా తనిఖీ చేయాలో [పంపిణీ](security.md#distribuicao) విభాగం వివరిస్తుంది.

## ఇన్‌స్టాల్ చేయండి {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.1-1.x86_64.rpm
    ```

=== "Debian, Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.1_amd64.deb
    ```

=== "పూర్తి ప్యాకేజీ (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.1-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.1-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    `~/.local/bin` `PATH` లో ఉందో తనిఖీ చేయండి. డెస్క్‌టాప్ `vaultcenter-desktop` తో తెరుచుకుంటుంది.

`0.7.1` ను మీరు డౌన్‌లోడ్ చేసిన వెర్షన్‌తో మార్చండి. ఇన్‌స్టాల్ చేసిన తర్వాత, అప్లికేషన్ మెనూ నుంచి VaultCenter ను తెరిచి [ప్రారంభ దశలు](quickstart.md) అనుసరించండి.

!!! note "RPM, DEB ప్యాకేజీల్లో CLI"
    సిస్టమ్ ప్యాకేజీలు CLI ని `PATH` బయట `/usr/lib/vaultcenter/bin` లో ఉంచుతాయి. టెర్మినల్‌లో `vaultcenter` వాడటానికి, మీ వ్యక్తిగత ఫోల్డర్‌లో లింక్ సృష్టించండి:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## నవీకరించండి {#atualizar}

కొత్త ప్యాకేజీని పాతదానిపైనే ఇన్‌స్టాల్ చేయండి. కేటలాగ్, పాస్‌వర్డ్, ప్రాజెక్టులు, లింక్‌లు ఉన్న చోటే ఉంటాయి. పెద్ద నవీకరణకు ముందు [గుప్తీకరించిన బ్యాకప్](local-vault.md#criar-uma-copia) సృష్టించండి. ప్రతి వెర్షన్ నోట్స్ [వెర్షన్లు](releases.md) లో ఉన్నాయి.

## ఫైళ్లు ఎక్కడ ఉంటాయి {#onde-ficam-os-arquivos}

Linux లో కేటలాగ్ `~/.local/share/vaultcenter` లో ఉంటుంది, ఆ వేరియబుల్ సెట్ చేసి ఉంటే `$XDG_DATA_HOME/vaultcenter` లో ఉంటుంది. రెండు ఇన్‌స్టాలేషన్లను వేరుగా ఉంచడానికి, యాప్‌ను లేదా CLI ని తెరిచే ముందు `VAULTCENTER_HOME` ను పూర్తి మార్గంతో సెట్ చేయండి. [స్థానిక భద్రాగారం గైడ్](local-vault.md#recuperar-em-outro-computador) ఒక ఉదాహరణ చూపుతుంది.

## సోర్స్ నుంచి కంపైల్ చేయండి {#compilar}

స్టేబుల్ Rust, Node.js 22.12 లేదా 22 సిరీస్‌లో దాని కంటే కొత్తది, [Tauri 2 ముందస్తు అవసరాలు](https://v2.tauri.app/start/prerequisites/) ఇన్‌స్టాల్ చేయండి. Linux లో D-Bus, WebKitGTK 4.1, GTK 3 డెవలప్‌మెంట్ ఫైళ్లను కూడా ఇన్‌స్టాల్ చేయండి.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Linux x86-64 ప్యాకేజీలను సృష్టించడానికి ప్రాజెక్ట్ రూట్‌లో నడపండి. మ్యాపింగ్ వేరియబుల్స్ మీ వ్యక్తిగత ఫోల్డర్ మార్గం బైనరీలలో నమోదు కాకుండా చూస్తాయి.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

ఎగ్జిక్యూటబుల్స్ `target/release` లో ఉంటాయి. `$out` ఫోల్డర్‌కు నాలుగు ప్యాకేజీలు, `SHA256SUMS` వస్తాయి. డెస్క్‌టాప్ లేకుండా, CLI మాత్రమే:

```sh
cargo install --locked --path cli
```

## అన్‌ఇన్‌స్టాల్ చేయండి {#desinstalar}

సిస్టమ్‌లో ప్యాకేజీ పేరు `vault-center`. `sudo dnf remove vault-center` లేదా `sudo apt remove vault-center` తో తొలగించండి. `~/.local/share/vaultcenter` లోని కేటలాగ్, కీరింగ్‌లోని ఎంట్రీ కంప్యూటర్‌లో అలాగే ఉంటాయి. ఆ ఫోల్డర్‌ను తొలగించే ముందు, పునరుద్ధరించగల బ్యాకప్ మీ దగ్గర ఉందో తనిఖీ చేయండి: అది లేకపోతే విలువలు తిరిగి రావు.
