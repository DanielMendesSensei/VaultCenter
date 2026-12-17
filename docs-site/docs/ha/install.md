# Shigarwa

Ana rarraba VaultCenter don Linux x86-64. Fakitoci suna fitowa daga [shafin sigogi na GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), kullum tare da fayil ɗin `SHA256SUMS` don tabbatar da abubuwan da aka sauke.

!!! tip "Kana so AI ta shigar?"
    Idan kana amfani da wakili da yake gudanar da umarni, kamar Claude Code ko Codex, kwafi [buƙatar shigarwa](ai-setup.md) ka liƙa ta a hira. Yana yin matakan wannan shafin kuma yana tsayawa a inda kai kaɗai za ka iya aiki.

## Buƙatu {#requisitos}

| Abu | Don me |
| --- | --- |
| Linux x86-64 da glibc 2.39 ko sabo | Ginin da aka wallafa yana buƙatar wannan sigar. Fedora 40+, Ubuntu 24.04+ da Debian 13+ sun cika. |
| Zaman zane da Secret Service a buɗe, kamar GNOME Keyring | Yana adana maɓallin ɓoyewa na ma'ajiyar gida. Ba tare da keyring ba, manhajar tana ƙin adana ƙimomi. |
| Zenity | Tagogin tabbatarwa na tsarin da mai zaɓen aikin MCP. Fakitin RPM da DEB suna shigar da shi a matsayin dogaro. |
| AWS CLI v2 (na zaɓi) | Don haɗa asusun AWS, jera bayanan martaba da buɗe shiga kaɗai. |
| Python 3 da systemd na mai amfani (na zaɓi) | Don [ajiyar S3 ta atomatik](s3-backup.md) da [mai ƙaddamar da shirye-shiryen gida](local-apps.md) kaɗai. |

## Zaɓi fakitin {#escolher-o-pacote}

| Fayil | Abin da ke ciki |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Tebur don Fedora da makamantanta. Yana kuma ɗauke da CLI da shirye-shirye na zaɓi a `/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | Abu ɗaya don Debian da Ubuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | Cikakken fakiti ba tare da mai shigarwa ba: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, rubutun S3 da rukunin systemd. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | MCP App a matsayin plugin na gida don Codex da ChatGPT Desktop. A Claude, kati ɗaya yana zuwa daga sabar `vaultcenter mcp`, ba tare da ƙarin fakiti ba. Duba [Wakilai da MCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | Jimlolin tabbatarwa na dukkan fayilolin da ke sama. |

## Tabbatar da abubuwan da aka sauke {#conferir-os-downloads}

Sauke `SHA256SUMS` a babban fayil ɗaya da fakitin, ka gudanar:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

Kowane fayil da aka sauke dole ya bayyana da `OK`. Jimlar tana tabbatar da cewa kwafin cikakke ne, amma ba ta faɗin wanda ya ƙirƙira shi. Marubucin yana haɗa fakitin a gida kuma ba su da sa hannu na dijital. Sashen [Rarrabawa](security.md#distribuicao) yana bayanin yadda ake duba shaida idan akwai.

## Shigar {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.3-1.x86_64.rpm
    ```

=== "Debian da Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.3_amd64.deb
    ```

=== "Cikakken fakiti (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.3-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.3-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    Tabbatar `~/.local/bin` yana cikin `PATH`. Tebur yana buɗewa da `vaultcenter-desktop`.

Maye gurbin `0.7.3` da sigar da ka sauke. Bayan shigarwa, buɗe VaultCenter daga menu na manhajoji ka bi [matakan farko](quickstart.md).

!!! note "CLI a fakitin RPM da DEB"
    Fakitin tsarin suna sanya CLI a `/usr/lib/vaultcenter/bin`, wajen `PATH`. Don amfani da `vaultcenter` a tasha, ƙirƙiri hanyar haɗi a babban fayil ɗinka na kai:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## Sabuntawa {#atualizar}

Shigar da sabon fakitin a kan na baya. Kundin bayanai, kalmar sirri, ayyuka da haɗe-haɗe suna nan a wurarensu. Kafin babban sabuntawa, ƙirƙiri [madadin da aka ɓoye](local-vault.md#criar-uma-copia). Bayanan kowace sigar suna a [Sigogi](releases.md).

## Inda fayiloli suke {#onde-ficam-os-arquivos}

A Linux, kundin bayanai yana a `~/.local/share/vaultcenter`, ko `$XDG_DATA_HOME/vaultcenter` idan an saita wannan mai canji. Don raba shigarwa biyu, saita `VAULTCENTER_HOME` da cikakkiyar hanya kafin buɗe manhaja ko CLI. [Jagorar ma'ajiyar gida](local-vault.md#recuperar-em-outro-computador) tana nuna misali.

## Haɗawa daga lambar tushe {#compilar}

Shigar da Rust mai karko, Node.js 22.12 ko sabo daga jerin 22, da [abubuwan da Tauri 2 yake buƙata](https://v2.tauri.app/start/prerequisites/). A Linux, shigar kuma fayilolin ci gaba na D-Bus, WebKitGTK 4.1 da GTK 3.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Don ƙirƙirar fakitin Linux x86-64, gudanar a tushen aikin. Masu canjin taswira suna hana hanyar babban fayil ɗinka na kai ta shiga cikin binaries.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

Fayilolin da ake gudanarwa suna a `target/release`. Babban fayil `$out` yana karɓar fakiti huɗu da `SHA256SUMS`. CLI kaɗai, ba tare da tebur ba:

```sh
cargo install --locked --path cli
```

## Cirewa {#desinstalar}

Sunan fakitin a tsarin shi ne `vault-center`. Cire da `sudo dnf remove vault-center` ko `sudo apt remove vault-center`. Kundin bayanai a `~/.local/share/vaultcenter` da shigarwar keyring suna nan a kwamfuta. Kafin ka share wannan babban fayil, tabbatar kana da madadin da za a iya dawo da shi: ba tare da shi ba, ƙimomi ba za su dawo ba.
