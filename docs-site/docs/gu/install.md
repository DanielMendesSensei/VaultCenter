# ઇન્સ્ટૉલેશન

VaultCenter Linux x86-64 માટે વિતરિત થાય છે. પૅકેજ [GitHubના રિલીઝ પાના](https://github.com/DanielMendesSensei/VaultCenter/releases)પરથી મળે છે, હંમેશાં ડાઉનલોડ ચકાસવા માટેની `SHA256SUMS` ફાઇલ સાથે.

!!! tip "AI ઇન્સ્ટૉલ કરે તે ગમે?"
    જો તમે આદેશો ચલાવતો એજન્ટ વાપરો છો, જેમ કે Claude Code કે Codex, તો [ઇન્સ્ટૉલેશનની વિનંતી](ai-setup.md) કૉપિ કરીને વાતચીતમાં પેસ્ટ કરો. તે આ પાનાનાં પગલાં કરે છે અને જ્યાં ફક્ત તમે જ કરી શકો ત્યાં અટકે છે.

## જરૂરિયાતો {#requisitos}

| વસ્તુ | શેના માટે |
| --- | --- |
| glibc 2.39 કે નવા સાથે Linux x86-64 | પ્રકાશિત બિલ્ડ આ સંસ્કરણ માગે છે. Fedora 40+, Ubuntu 24.04+ અને Debian 13+ પૂરાં પાડે છે. |
| અનલૉક થયેલ Secret Service સાથેનું ગ્રાફિક સત્ર, જેમ કે GNOME Keyring | સ્થાનિક તિજોરીની એન્ક્રિપ્શન કી રાખે છે. કીરિંગ વિના ઍપ મૂલ્યો સાચવવાનો ઇનકાર કરે છે. |
| Zenity | સિસ્ટમની પુષ્ટિની વિન્ડો અને MCPનું પ્રોજેક્ટ પસંદગીકર્તા. RPM અને DEB પૅકેજ તેને નિર્ભરતા તરીકે પહેલેથી ઇન્સ્ટૉલ કરે છે. |
| AWS CLI v2 (વૈકલ્પિક) | ફક્ત AWS એકાઉન્ટ જોડવા, પ્રોફાઇલની યાદી મેળવવા અને લૉગિન ખોલવા. |
| Python 3 અને યુઝર systemd (વૈકલ્પિક) | ફક્ત [S3માં આપમેળે બેકઅપ](s3-backup.md) અને [સ્થાનિક પ્રોગ્રામના લૉન્ચર](local-apps.md) માટે. |

## પૅકેજ પસંદ કરો {#escolher-o-pacote}

| ફાઇલ | સામગ્રી |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Fedora અને તેના જેવી ડિસ્ટ્રિબ્યુશન માટે ડેસ્કટૉપ. `/usr/lib/vaultcenter/bin`માં CLI અને વૈકલ્પિક પ્રોગ્રામ પણ આવે છે. |
| `VaultCenter_<versão>_amd64.deb` | Debian અને Ubuntu માટે એ જ સામગ્રી. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | ઇન્સ્ટૉલર વિનાનું પૂર્ણ પૅકેજ: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, S3ની સ્ક્રિપ્ટ અને systemd યુનિટ. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | Codex અને ChatGPT Desktop માટે સ્થાનિક પ્લગિન તરીકે MCP App. Claudeમાં એ જ કાર્ડ `vaultcenter mcp` સર્વરથી આવે છે, વધારાના પૅકેજ વિના. [એજન્ટ અને MCP](agents.md#widget-e-revisao-em-lote) જુઓ. |
| `SHA256SUMS` | ઉપરની બધી ફાઇલોના ચકાસણી સરવાળા. |

## ડાઉનલોડ ચકાસો {#conferir-os-downloads}

`SHA256SUMS` પૅકેજ જ્યાં છે ત્યાં જ ડાઉનલોડ કરો અને ચલાવો:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

ડાઉનલોડ કરેલી દરેક ફાઇલ `OK` સાથે દેખાવી જોઈએ. સરવાળો પુષ્ટિ કરે છે કે નકલ અકબંધ છે, પણ તે કોણે બનાવી તે કહેતો નથી. પૅકેજ લેખક સ્થાનિક રીતે કમ્પાઇલ કરે છે અને તેમાં ડિજિટલ સહી નથી. પ્રમાણપત્ર હોય ત્યારે તેને કેવી રીતે ચકાસવું તે [વિતરણ](security.md#distribuicao) વિભાગ સમજાવે છે.

## ઇન્સ્ટૉલ કરો {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.1-1.x86_64.rpm
    ```

=== "Debian અને Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.1_amd64.deb
    ```

=== "પૂર્ણ પૅકેજ (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.1-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.1-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    `~/.local/bin` `PATH`માં છે કે નહીં તે ચકાસો. ડેસ્કટૉપ `vaultcenter-desktop` વડે ખુલે છે.

`0.7.1`ની જગ્યાએ તમે ડાઉનલોડ કરેલું સંસ્કરણ મૂકો. ઇન્સ્ટૉલ કર્યા પછી, ઍપ્લિકેશન મેનુમાંથી VaultCenter ખોલો અને [શરૂઆતનાં પગલાં](quickstart.md) અનુસરો.

!!! note "RPM અને DEB પૅકેજમાં CLI"
    સિસ્ટમનાં પૅકેજ CLI ને `/usr/lib/vaultcenter/bin`માં મૂકે છે, `PATH`ની બહાર. ટર્મિનલમાં `vaultcenter` વાપરવા, તમારા અંગત ફોલ્ડરમાં લિંક બનાવો:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## અપડેટ કરો {#atualizar}

નવું પૅકેજ અગાઉના પર ઇન્સ્ટૉલ કરો. કૅટલૉગ, પાસવર્ડ, પ્રોજેક્ટ અને લિંક જ્યાં હતાં ત્યાં જ રહે છે. મોટા અપડેટ પહેલાં [એન્ક્રિપ્ટેડ બેકઅપ](local-vault.md#criar-uma-copia) બનાવો. દરેક સંસ્કરણની નોંધ [સંસ્કરણો](releases.md)માં છે.

## ફાઇલો ક્યાં રહે છે {#onde-ficam-os-arquivos}

Linux પર કૅટલૉગ `~/.local/share/vaultcenter`માં રહે છે, અથવા જ્યારે તે ચલ સેટ હોય ત્યારે `$XDG_DATA_HOME/vaultcenter`માં. બે ઇન્સ્ટૉલેશન અલગ રાખવા, ઍપ કે CLI ખોલતાં પહેલાં `VAULTCENTER_HOME` ને સંપૂર્ણ પાથ સાથે સેટ કરો. [સ્થાનિક તિજોરીની માર્ગદર્શિકા](local-vault.md#recuperar-em-outro-computador)માં ઉદાહરણ છે.

## કોડમાંથી કમ્પાઇલ કરો {#compilar}

સ્થિર Rust, Node.js 22.12 કે 22 શ્રેણીનું તેનાથી નવું સંસ્કરણ અને [Tauri 2ની પૂર્વશરતો](https://v2.tauri.app/start/prerequisites/) ઇન્સ્ટૉલ કરો. Linux પર D-Bus, WebKitGTK 4.1 અને GTK 3ની ડેવલપમેન્ટ ફાઇલો પણ ઇન્સ્ટૉલ કરો.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Linux x86-64 પૅકેજ બનાવવા પ્રોજેક્ટના રૂટમાં ચલાવો. મૅપિંગના ચલ તમારા અંગત ફોલ્ડરનો પાથ બાઇનરીમાં નોંધાતો અટકાવે છે.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

એક્ઝિક્યુટેબલ `target/release`માં રહે છે. `$out` ફોલ્ડરમાં ચાર પૅકેજ અને `SHA256SUMS` મળે છે. ડેસ્કટૉપ વિના ફક્ત CLI:

```sh
cargo install --locked --path cli
```

## અનઇન્સ્ટૉલ કરો {#desinstalar}

સિસ્ટમમાં પૅકેજનું નામ `vault-center` છે. `sudo dnf remove vault-center` કે `sudo apt remove vault-center` વડે કાઢી નાખો. `~/.local/share/vaultcenter`માંનું કૅટલૉગ અને કીરિંગની એન્ટ્રી કમ્પ્યુટર પર રહે છે. તે ફોલ્ડર ભૂંસતાં પહેલાં ચકાસો કે તમારી પાસે પુનઃપ્રાપ્ત કરી શકાય એવો બેકઅપ છે: તે વિના મૂલ્યો પાછાં આવતાં નથી.
