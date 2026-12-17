# ጭነት

VaultCenter ለLinux x86-64 ይሰራጫል። ጥቅሎቹ ከ[GitHub የስሪቶች ገጽ](https://github.com/DanielMendesSensei/VaultCenter/releases) ይወጣሉ፤ ማውረዶችን ለማመሳከር ሁልጊዜ ከ`SHA256SUMS` ፋይል ጋር ይቀርባሉ።

!!! tip "AI እንዲጭንልዎ ይፈልጋሉ?"
    እንደ Claude Code ወይም Codex ያለ ትዕዛዝ የሚያስኬድ ረዳት ከተጠቀሙ [የጭነት ጥያቄውን](ai-setup.md) ቀድተው በውይይቱ ውስጥ ይለጥፉት። በዚህ ገጽ ያሉትን እርምጃዎች ያከናውናል፤ እርስዎ ብቻ መሥራት በሚችሉበት ቦታ ደግሞ ይቆማል።

## መስፈርቶች {#requisitos}

| አካል | ለምን |
| --- | --- |
| glibc 2.39 ወይም ከዚያ በላይ ያለው Linux x86-64 | የታተሙት ግንባታዎች ይህንን ስሪት ይጠይቃሉ። Fedora 40+፣ Ubuntu 24.04+ እና Debian 13+ ያሟላሉ። |
| እንደ GNOME Keyring ያለ የተከፈተ Secret Service ያለው ግራፊክ ክፍለ ጊዜ | የአካባቢያዊ ማከማቻውን የምስጠራ ቁልፍ ያስቀምጣል። ቁልፍ ማስቀመጫ ከሌለ መተግበሪያው እሴቶችን ማስቀመጥ እምቢ ይላል። |
| Zenity | የስርዓት ማረጋገጫ መስኮቶች እና የMCP የፕሮጀክት መራጭ። የRPM እና DEB ጥቅሎች እንደ ጥገኝነት አስቀድመው ይጭኑታል። |
| AWS CLI v2 (አማራጭ) | የAWS መለያዎችን ለማገናኘት፣ መገለጫዎችን ለመዘርዘርና መግቢያውን ለመክፈት ብቻ። |
| Python 3 እና የተጠቃሚ systemd (አማራጭ) | ለ[ራስ-ሰር የS3 ምትኬ](s3-backup.md) እና ለ[አካባቢያዊ ፕሮግራሞች አስጀማሪ](local-apps.md) ብቻ። |

## ጥቅሉን መምረጥ {#escolher-o-pacote}

| ፋይል | ይዘት |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | ለFedora እና ተዛማጅ ስርጭቶች ዴስክቶፕ። በ`/usr/lib/vaultcenter/bin` ውስጥ CLI እና አማራጭ ፕሮግራሞችንም ያመጣል። |
| `VaultCenter_<versão>_amd64.deb` | ለDebian እና Ubuntu ተመሳሳይ ይዘት። |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | ያለ ጫኚ ሙሉ ጥቅል፦ `vaultcenter-desktop`፣ `vaultcenter`፣ `vaultcenter-app`፣ `vaultcenter-backup`፣ `vaultcenter-rotate`፣ `vaultcenter-session`፣ የS3 ስክሪፕቶች እና የsystemd ክፍሎች። |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | MCP App ለCodex እና ለChatGPT Desktop እንደ አካባቢያዊ ተሰኪ። በClaude ውስጥ ያው ካርድ ከ`vaultcenter mcp` አገልጋይ ይመጣል፤ ተጨማሪ ጥቅል አያስፈልግም። [ረዳቶች እና MCP](agents.md#widget-e-revisao-em-lote) ን ይመልከቱ። |
| `SHA256SUMS` | ከላይ ላሉ ፋይሎች ሁሉ የማረጋገጫ ድምሮች። |

## ማውረዶችን ማረጋገጥ {#conferir-os-downloads}

`SHA256SUMS` ን ከጥቅሎቹ ጋር በአንድ አቃፊ ውስጥ ያውርዱና ያስኬዱ፦

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

እያንዳንዱ የወረደ ፋይል `OK` ተብሎ መታየት አለበት። ድምሩ ቅጂው ሙሉ መሆኑን ያረጋግጣል፤ ማን እንዳዘጋጀው ግን አይናገርም። ጥቅሎቹ በጸሐፊው በአካባቢው የተሰበሰቡ ሲሆኑ ዲጂታል ፊርማ የላቸውም። [ስርጭት](security.md#distribuicao) ክፍል ማረጋገጫ ሲኖር እንዴት እንደሚመረመር ያብራራል።

## መጫን {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.2-1.x86_64.rpm
    ```

=== "Debian እና Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.2_amd64.deb
    ```

=== "ሙሉ ጥቅል (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.2-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.2-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    `~/.local/bin` በ`PATH` ውስጥ መሆኑን ያረጋግጡ። ዴስክቶፑ በ`vaultcenter-desktop` ይከፈታል።

`0.7.2` ን ባወረዱት ስሪት ይተኩ። ከጫኑ በኋላ VaultCenter ን ከመተግበሪያዎች ምናሌ ይክፈቱና [የመጀመሪያ እርምጃዎችን](quickstart.md) ይከተሉ።

!!! note "በRPM እና DEB ጥቅሎች ውስጥ CLI"
    የስርዓቱ ጥቅሎች CLI ን ከ`PATH` ውጭ በ`/usr/lib/vaultcenter/bin` ውስጥ ያስቀምጣሉ። በተርሚናል ውስጥ `vaultcenter` ን ለመጠቀም በግል አቃፊዎ ውስጥ አገናኝ ይፍጠሩ፦

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## ማዘመን {#atualizar}

አዲሱን ጥቅል በቀዳሚው ላይ ይጫኑ። ካታሎጉ፣ የይለፍ ቃሉ፣ ፕሮጀክቶቹና ማገናኛዎቹ በነበሩበት ይቆያሉ። ከትልቅ ዝማኔ በፊት [የተመሰጠረ ምትኬ](local-vault.md#criar-uma-copia) ይፍጠሩ። የእያንዳንዱ ስሪት ማስታወሻዎች በ[ስሪቶች](releases.md) ውስጥ ናቸው።

## ፋይሎቹ የት ይቀመጣሉ {#onde-ficam-os-arquivos}

በLinux ላይ ካታሎጉ በ`~/.local/share/vaultcenter` ውስጥ ይቀመጣል፤ ወይም ያ ተለዋዋጭ ከተገለጸ በ`$XDG_DATA_HOME/vaultcenter` ውስጥ። ሁለት ጭነቶችን ለይቶ ለማቆየት መተግበሪያውን ወይም CLI ን ከመክፈትዎ በፊት `VAULTCENTER_HOME` ን በሙሉ መንገድ ያቀናብሩ። [የአካባቢያዊ ማከማቻ መመሪያው](local-vault.md#recuperar-em-outro-computador) ምሳሌ ያሳያል።

## ከምንጭ ኮድ መገንባት {#compilar}

የተረጋጋውን Rust፣ Node.js 22.12 ወይም ከ22 ተከታታይ አዲሱን፣ እና የ[Tauri 2 ቅድመ ሁኔታዎችን](https://v2.tauri.app/start/prerequisites/) ይጫኑ። በLinux ላይ የD-Bus፣ የWebKitGTK 4.1 እና የGTK 3 የልማት ፋይሎችንም ይጫኑ።

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

የLinux x86-64 ጥቅሎችን ለመፍጠር በፕሮጀክቱ ሥር ያስኬዱ። የካርታ ተለዋዋጮቹ የግል አቃፊዎ መንገድ በሁለትዮሽ ፋይሎች ውስጥ እንዳይቀመጥ ይከለክላሉ።

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

ተፈጻሚ ፋይሎቹ በ`target/release` ውስጥ ይቀመጣሉ። የ`$out` አቃፊ አራቱን ጥቅሎችና `SHA256SUMS` ን ይቀበላል። ዴስክቶፕ ሳይኖር CLI ብቻ፦

```sh
cargo install --locked --path cli
```

## ማራገፍ {#desinstalar}

በስርዓቱ ውስጥ የጥቅሉ ስም `vault-center` ነው። በ`sudo dnf remove vault-center` ወይም በ`sudo apt remove vault-center` ያስወግዱ። በ`~/.local/share/vaultcenter` ውስጥ ያለው ካታሎግ እና በቁልፍ ማስቀመጫው ውስጥ ያለው መዝገብ በኮምፒውተሩ ላይ ይቀራሉ። ያን አቃፊ ከመሰረዝዎ በፊት መልሶ ማግኘት የሚቻል ምትኬ እንዳለዎት ያረጋግጡ፦ ያለ እሱ እሴቶቹ አይመለሱም።
