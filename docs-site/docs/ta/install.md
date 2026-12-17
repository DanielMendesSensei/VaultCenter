# நிறுவல்

VaultCenter Linux x86-64-க்காக வெளியிடப்படுகிறது. தொகுப்புகள் [GitHub-இன் வெளியீட்டுப் பக்கத்தில்](https://github.com/DanielMendesSensei/VaultCenter/releases) கிடைக்கின்றன, பதிவிறக்கங்களைச் சரிபார்க்க எப்போதும் ஒரு `SHA256SUMS` கோப்புடன்.

!!! tip "AI நிறுவ வேண்டுமா?"
    கட்டளைகளை இயக்கும் முகவரை, எடுத்துக்காட்டாக Claude Code அல்லது Codex, நீங்கள் பயன்படுத்தினால், [நிறுவல் கோரிக்கையை](ai-setup.md) நகலெடுத்து உரையாடலில் ஒட்டுங்கள். இந்தப் பக்கத்தின் படிகளை அது செய்யும், நீங்கள் மட்டுமே செய்யக்கூடிய இடங்களில் நின்றுவிடும்.

## தேவைகள் {#requisitos}

| உருப்படி | எதற்காக |
| --- | --- |
| glibc 2.39 அல்லது புதிய பதிப்புடன் Linux x86-64 | வெளியிடப்பட்ட பில்டுகளுக்கு இந்தப் பதிப்பு தேவை. Fedora 40+, Ubuntu 24.04+, Debian 13+ பொருந்தும். |
| Secret Service திறக்கப்பட்ட வரைகலை அமர்வு, எடுத்துக்காட்டாக GNOME Keyring | உள்ளகப் பாதுகாப்பகத்தின் குறியாக்க விசையைச் சேமிக்கிறது. கீரிங் இல்லாவிட்டால் செயலி மதிப்புகளைச் சேமிக்க மறுக்கும். |
| Zenity | கணினி உறுதிப்படுத்தல் சாளரங்களும் MCP-இன் திட்டத் தேர்வியும். RPM, DEB தொகுப்புகள் இதைச் சார்பாக ஏற்கனவே நிறுவுகின்றன. |
| AWS CLI v2 (விருப்பத்தேர்வு) | AWS கணக்குகளை இணைக்க, சுயவிவரங்களைப் பட்டியலிட, உள்நுழைவைத் திறக்க மட்டும். |
| Python 3 மற்றும் பயனர் systemd (விருப்பத்தேர்வு) | [S3-இல் தானியங்கி காப்புப்பிரதி](s3-backup.md), [உள்ளூர் நிரல் தொடக்கி](local-apps.md) ஆகியவற்றுக்கு மட்டும். |

## தொகுப்பைத் தேர்ந்தெடுங்கள் {#escolher-o-pacote}

| கோப்பு | உள்ளடக்கம் |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Fedora மற்றும் அதன் வழிவந்தவற்றுக்கான டெஸ்க்டாப். `/usr/lib/vaultcenter/bin`-இல் CLI-யும் விருப்பத்தேர்வு நிரல்களும் உள்ளன. |
| `VaultCenter_<versão>_amd64.deb` | Debian, Ubuntu-க்கான அதே உள்ளடக்கம். |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | நிறுவி இல்லாத முழுத் தொகுப்பு: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, S3 ஸ்கிரிப்ட்கள், systemd அலகுகள். |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | Codex, ChatGPT Desktop-க்கான உள்ளூர் செருகுநிரலாக MCP App. Claude-இல் அதே அட்டை கூடுதல் தொகுப்பு இல்லாமல் `vaultcenter mcp` சேவையகத்திலிருந்து வருகிறது. [முகவர்களும் MCP-யும்](agents.md#widget-e-revisao-em-lote) பக்கத்தைப் பாருங்கள். |
| `SHA256SUMS` | மேலுள்ள அனைத்து கோப்புகளுக்கான சரிபார்ப்புத் தொகைகள். |

## பதிவிறக்கங்களைச் சரிபார்க்கவும் {#conferir-os-downloads}

`SHA256SUMS` கோப்பைத் தொகுப்புகள் இருக்கும் அதே கோப்புறையில் பதிவிறக்கி இதை இயக்குங்கள்:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

பதிவிறக்கிய ஒவ்வொரு கோப்பும் `OK` என்று தோன்ற வேண்டும். நகல் சிதையாமல் உள்ளது என்பதை இந்தத் தொகை உறுதிசெய்கிறது, ஆனால் அதை உருவாக்கியவர் யார் என்று சொல்லாது. தொகுப்புகள் ஆசிரியரால் உள்ளூரிலேயே தொகுக்கப்படுகின்றன, டிஜிட்டல் கையொப்பம் இல்லை. சான்றளிப்பு இருக்கும்போது அதைச் சரிபார்ப்பது எப்படி என்பதை [விநியோகம்](security.md#distribuicao) பகுதி விளக்குகிறது.

## நிறுவுதல் {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.2-1.x86_64.rpm
    ```

=== "Debian மற்றும் Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.2_amd64.deb
    ```

=== "முழுத் தொகுப்பு (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.2-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.2-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    `~/.local/bin` `PATH`-இல் உள்ளதா என்று சரிபாருங்கள். டெஸ்க்டாப் `vaultcenter-desktop` மூலம் திறக்கும்.

`0.7.2`-ஐ நீங்கள் பதிவிறக்கிய பதிப்பால் மாற்றுங்கள். நிறுவிய பின் பயன்பாடுகள் பட்டியலிலிருந்து VaultCenter-ஐத் திறந்து [தொடக்க வழிகாட்டியைப்](quickstart.md) பின்பற்றுங்கள்.

!!! note "RPM, DEB தொகுப்புகளில் CLI"
    கணினித் தொகுப்புகள் CLI-ஐ `PATH`-க்கு வெளியே `/usr/lib/vaultcenter/bin`-இல் வைக்கின்றன. முனையத்தில் `vaultcenter` பயன்படுத்த, உங்கள் தனிப்பட்ட கோப்புறையில் ஒரு இணைப்பை உருவாக்குங்கள்:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## புதுப்பித்தல் {#atualizar}

புதிய தொகுப்பைப் பழையதின் மேல் நிறுவுங்கள். பட்டியல், கடவுச்சொல், திட்டங்கள், இணைப்புகள் இருந்த இடத்திலேயே இருக்கும். பெரிய புதுப்பிப்புக்கு முன் [குறியாக்கப்பட்ட காப்புப்பிரதியை](local-vault.md#criar-uma-copia) உருவாக்குங்கள். ஒவ்வொரு பதிப்பின் குறிப்புகளும் [பதிப்புகள்](releases.md) பக்கத்தில் உள்ளன.

## கோப்புகள் எங்கே இருக்கின்றன {#onde-ficam-os-arquivos}

Linux-இல் பட்டியல் `~/.local/share/vaultcenter`-இல் இருக்கும், அல்லது `$XDG_DATA_HOME` வரையறுக்கப்பட்டிருந்தால் `$XDG_DATA_HOME/vaultcenter`-இல். இரண்டு நிறுவல்களைத் தனித்தனியாக வைக்க, செயலியையோ CLI-ஐயோ திறக்கும் முன் `VAULTCENTER_HOME`-ஐ முழுப் பாதையுடன் வரையறுங்கள். [உள்ளகப் பாதுகாப்பக வழிகாட்டி](local-vault.md#recuperar-em-outro-computador) ஓர் எடுத்துக்காட்டைக் காட்டுகிறது.

## மூலக் குறியீட்டிலிருந்து தொகுத்தல் {#compilar}

நிலையான Rust, Node.js 22.12 அல்லது 22 தொடரின் புதிய பதிப்பு, [Tauri 2-இன் முன்தேவைகள்](https://v2.tauri.app/start/prerequisites/) ஆகியவற்றை நிறுவுங்கள். Linux-இல் D-Bus, WebKitGTK 4.1, GTK 3 ஆகியவற்றின் மேம்பாட்டுக் கோப்புகளையும் நிறுவுங்கள்.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Linux x86-64 தொகுப்புகளை உருவாக்க, திட்டத்தின் மூலக் கோப்புறையில் இயக்குங்கள். மேப்பிங் மாறிகள், உங்கள் தனிப்பட்ட கோப்புறையின் பாதை பைனரிகளில் பதிவாகாமல் தடுக்கின்றன.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

இயங்குகோப்புகள் `target/release`-இல் இருக்கும். `$out` கோப்புறை நான்கு தொகுப்புகளையும் `SHA256SUMS`-ஐயும் பெறும். டெஸ்க்டாப் இல்லாமல் CLI மட்டும்:

```sh
cargo install --locked --path cli
```

## நீக்குதல் {#desinstalar}

கணினியில் தொகுப்பின் பெயர் `vault-center`. `sudo dnf remove vault-center` அல்லது `sudo apt remove vault-center` மூலம் நீக்குங்கள். `~/.local/share/vaultcenter` பட்டியலும் கீரிங்கில் உள்ள பதிவும் கணினியிலேயே இருக்கும். அந்தக் கோப்புறையை அழிக்கும் முன், மீட்கக்கூடிய காப்புப்பிரதி உங்களிடம் உள்ளதா என்று சரிபாருங்கள்: அது இல்லாவிட்டால் மதிப்புகள் திரும்ப வராது.
