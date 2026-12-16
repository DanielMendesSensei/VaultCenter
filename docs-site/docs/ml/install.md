# ഇൻസ്റ്റലേഷൻ

VaultCenter Linux x86-64-ന് വേണ്ടിയാണ് വിതരണം ചെയ്യുന്നത്. പാക്കേജുകൾ [GitHub-ലെ റിലീസ് പേജിൽ](https://github.com/DanielMendesSensei/VaultCenter/releases) ലഭിക്കും, ഡൗൺലോഡുകൾ പരിശോധിക്കാൻ എപ്പോഴും ഒരു `SHA256SUMS` ഫയലും ഉണ്ടാകും.

!!! tip "AI ഇൻസ്റ്റാൾ ചെയ്യണോ?"
    Claude Code അല്ലെങ്കിൽ Codex പോലെ കമാൻഡുകൾ പ്രവർത്തിപ്പിക്കുന്ന ഒരു ഏജന്റ് നിങ്ങൾ ഉപയോഗിക്കുന്നുവെങ്കിൽ, [ഇൻസ്റ്റലേഷൻ അഭ്യർത്ഥന](ai-setup.md) പകർത്തി സംഭാഷണത്തിൽ ഒട്ടിക്കുക. ഈ പേജിലെ ഘട്ടങ്ങൾ അത് ചെയ്യും, നിങ്ങൾക്ക് മാത്രം ചെയ്യാവുന്ന ഇടത്ത് നിർത്തും.

## ആവശ്യകതകൾ {#requisitos}

| ഇനം | എന്തിന് |
| --- | --- |
| glibc 2.39 അല്ലെങ്കിൽ പുതിയതുള്ള Linux x86-64 | പ്രസിദ്ധീകരിച്ച ബിൽഡുകൾക്ക് ഈ പതിപ്പ് വേണം. Fedora 40+, Ubuntu 24.04+, Debian 13+ എന്നിവ ഇത് പാലിക്കുന്നു. |
| അൺലോക്ക് ചെയ്ത Secret Service ഉള്ള ഗ്രാഫിക്കൽ സെഷൻ, ഉദാഹരണത്തിന് GNOME Keyring | ലോക്കൽ വോൾട്ടിന്റെ എൻക്രിപ്ഷൻ കീ സൂക്ഷിക്കുന്നു. കീച്ചെയിൻ ഇല്ലെങ്കിൽ മൂല്യങ്ങൾ സേവ് ചെയ്യാൻ ആപ്പ് വിസമ്മതിക്കും. |
| Zenity | സിസ്റ്റം സ്ഥിരീകരണ വിൻഡോകളും MCP-യുടെ പ്രോജക്റ്റ് തിരഞ്ഞെടുപ്പും. RPM, DEB പാക്കേജുകൾ ഇത് ആശ്രിതത്വമായി ഇൻസ്റ്റാൾ ചെയ്യുന്നു. |
| AWS CLI v2 (ഓപ്ഷണൽ) | AWS അക്കൗണ്ടുകൾ ബന്ധിപ്പിക്കാനും പ്രൊഫൈലുകൾ പട്ടികപ്പെടുത്താനും ലോഗിൻ തുറക്കാനും മാത്രം. |
| Python 3, യൂസർ systemd (ഓപ്ഷണൽ) | [S3-ലേക്കുള്ള സ്വയമേവ ബാക്കപ്പിനും](s3-backup.md) [ലോക്കൽ പ്രോഗ്രാം ലോഞ്ചറിനും](local-apps.md) മാത്രം. |

## പാക്കേജ് തിരഞ്ഞെടുക്കുക {#escolher-o-pacote}

| ഫയൽ | ഉള്ളടക്കം |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Fedora-യ്ക്കും അതിൽനിന്നുള്ള ഡിസ്ട്രോകൾക്കുമുള്ള ഡെസ്ക്ടോപ്പ്. `/usr/lib/vaultcenter/bin`-ൽ CLI-യും ഓപ്ഷണൽ പ്രോഗ്രാമുകളും ഉൾപ്പെടുന്നു. |
| `VaultCenter_<versão>_amd64.deb` | Debian, Ubuntu എന്നിവയ്ക്ക് അതേ ഉള്ളടക്കം. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | ഇൻസ്റ്റാളർ ഇല്ലാത്ത പൂർണ്ണ പാക്കേജ്: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, S3 സ്ക്രിപ്റ്റുകൾ, systemd യൂണിറ്റുകൾ. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | Codex-നും ChatGPT Desktop-നുമുള്ള ലോക്കൽ പ്ലഗിൻ ആയി MCP App. Claude-ൽ അതേ കാർഡ് `vaultcenter mcp` സെർവറിൽ നിന്ന് വരുന്നു, അധിക പാക്കേജ് വേണ്ട. [ഏജന്റുകളും MCP-യും](agents.md#widget-e-revisao-em-lote) കാണുക. |
| `SHA256SUMS` | മുകളിലുള്ള എല്ലാ ഫയലുകളുടെയും ചെക്ക്സം. |

## ഡൗൺലോഡുകൾ പരിശോധിക്കുക {#conferir-os-downloads}

`SHA256SUMS` പാക്കേജുകളുടെ അതേ ഫോൾഡറിൽ ഡൗൺലോഡ് ചെയ്ത് ഇത് പ്രവർത്തിപ്പിക്കുക:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

ഡൗൺലോഡ് ചെയ്ത ഓരോ ഫയലും `OK` എന്ന് കാണിക്കണം. പകർപ്പ് കേടുകൂടാതെ ഇരിക്കുന്നുവെന്ന് ചെക്ക്സം ഉറപ്പാക്കുന്നു, പക്ഷേ അത് ആര് നിർമ്മിച്ചു എന്ന് പറയുന്നില്ല. പാക്കേജുകൾ രചയിതാവ് സ്വന്തം മെഷീനിൽ കംപൈൽ ചെയ്യുന്നതാണ്, ഡിജിറ്റൽ ഒപ്പ് ഇല്ല. ഒരു സാക്ഷ്യപത്രം ഉള്ളപ്പോൾ അത് എങ്ങനെ പരിശോധിക്കാമെന്ന് [വിതരണം](security.md#distribuicao) എന്ന വിഭാഗം വിശദീകരിക്കുന്നു.

## ഇൻസ്റ്റാൾ ചെയ്യുക {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.1-1.x86_64.rpm
    ```

=== "Debian, Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.1_amd64.deb
    ```

=== "പൂർണ്ണ പാക്കേജ് (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.1-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.1-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    `~/.local/bin` `PATH`-ൽ ഉണ്ടെന്ന് ഉറപ്പാക്കുക. ഡെസ്ക്ടോപ്പ് `vaultcenter-desktop` ഉപയോഗിച്ച് തുറക്കും.

`0.7.1`-ന് പകരം നിങ്ങൾ ഡൗൺലോഡ് ചെയ്ത പതിപ്പ് ഉപയോഗിക്കുക. ഇൻസ്റ്റാൾ ചെയ്ത ശേഷം ആപ്ലിക്കേഷൻ മെനുവിൽ നിന്ന് VaultCenter തുറന്ന് [തുടങ്ങാം](quickstart.md) പിന്തുടരുക.

!!! note "RPM, DEB പാക്കേജുകളിലെ CLI"
    സിസ്റ്റം പാക്കേജുകൾ CLI-യെ `PATH`-ന് പുറത്തുള്ള `/usr/lib/vaultcenter/bin`-ൽ വയ്ക്കുന്നു. ടെർമിനലിൽ `vaultcenter` ഉപയോഗിക്കാൻ നിങ്ങളുടെ ഹോം ഫോൾഡറിൽ ഒരു ലിങ്ക് ഉണ്ടാക്കുക:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## അപ്ഡേറ്റ് ചെയ്യുക {#atualizar}

പുതിയ പാക്കേജ് പഴയതിന് മുകളിൽ ഇൻസ്റ്റാൾ ചെയ്യുക. കാറ്റലോഗും പാസ്‌വേഡും പ്രോജക്റ്റുകളും ലിങ്കുകളും ഉണ്ടായിരുന്നിടത്ത് തന്നെ തുടരും. വലിയ അപ്ഡേറ്റിന് മുൻപ് ഒരു [എൻക്രിപ്റ്റ് ചെയ്ത ബാക്കപ്പ്](local-vault.md#criar-uma-copia) ഉണ്ടാക്കുക. ഓരോ പതിപ്പിന്റെയും കുറിപ്പുകൾ [പതിപ്പുകൾ](releases.md)-ൽ ഉണ്ട്.

## ഫയലുകൾ എവിടെ ഇരിക്കുന്നു {#onde-ficam-os-arquivos}

Linux-ൽ കാറ്റലോഗ് `~/.local/share/vaultcenter`-ൽ ഇരിക്കുന്നു, `$XDG_DATA_HOME` നിർവചിച്ചിട്ടുണ്ടെങ്കിൽ `$XDG_DATA_HOME/vaultcenter`-ൽ. രണ്ട് ഇൻസ്റ്റലേഷനുകൾ വേർതിരിച്ച് നിലനിർത്താൻ, ആപ്പോ CLI-യോ തുറക്കുന്നതിന് മുൻപ് `VAULTCENTER_HOME`-ന് ഒരു സമ്പൂർണ്ണ പാത്ത് നൽകുക. [ലോക്കൽ വോൾട്ട് ഗൈഡ്](local-vault.md#recuperar-em-outro-computador) ഒരു ഉദാഹരണം കാണിക്കുന്നു.

## സോഴ്സ് കോഡിൽ നിന്ന് കംപൈൽ ചെയ്യുക {#compilar}

സ്റ്റേബിൾ Rust, Node.js 22.12 അല്ലെങ്കിൽ 22 സീരീസിലെ പുതിയ പതിപ്പ്, [Tauri 2-ന്റെ മുൻവ്യവസ്ഥകൾ](https://v2.tauri.app/start/prerequisites/) എന്നിവ ഇൻസ്റ്റാൾ ചെയ്യുക. Linux-ൽ D-Bus, WebKitGTK 4.1, GTK 3 എന്നിവയുടെ ഡെവലപ്‌മെന്റ് ഫയലുകളും ഇൻസ്റ്റാൾ ചെയ്യുക.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Linux x86-64 പാക്കേജുകൾ ഉണ്ടാക്കാൻ, പ്രോജക്റ്റിന്റെ റൂട്ടിൽ ഇത് പ്രവർത്തിപ്പിക്കുക. മാപ്പിംഗ് വേരിയബിളുകൾ നിങ്ങളുടെ ഹോം ഫോൾഡറിന്റെ പാത്ത് ബൈനറികളിൽ രേഖപ്പെടുത്തുന്നത് തടയുന്നു.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

എക്സിക്യൂട്ടബിളുകൾ `target/release`-ൽ ഉണ്ടാകും. `$out` ഫോൾഡറിൽ നാല് പാക്കേജുകളും `SHA256SUMS`-ഉം ലഭിക്കും. ഡെസ്ക്ടോപ്പ് ഇല്ലാതെ CLI മാത്രം:

```sh
cargo install --locked --path cli
```

## അൺഇൻസ്റ്റാൾ ചെയ്യുക {#desinstalar}

സിസ്റ്റത്തിലെ പാക്കേജിന്റെ പേര് `vault-center` ആണ്. `sudo dnf remove vault-center` അല്ലെങ്കിൽ `sudo apt remove vault-center` ഉപയോഗിച്ച് നീക്കം ചെയ്യുക. `~/.local/share/vaultcenter`-ലെ കാറ്റലോഗും കീച്ചെയിനിലെ എൻട്രിയും കമ്പ്യൂട്ടറിൽ തുടരും. ആ ഫോൾഡർ ഇല്ലാതാക്കുന്നതിന് മുൻപ് വീണ്ടെടുക്കാവുന്ന ഒരു ബാക്കപ്പ് നിങ്ങളുടെ പക്കലുണ്ടെന്ന് ഉറപ്പാക്കുക: അതില്ലെങ്കിൽ മൂല്യങ്ങൾ തിരിച്ചുവരില്ല.
