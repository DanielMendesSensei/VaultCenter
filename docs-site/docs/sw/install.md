# Usakinishaji

VaultCenter inasambazwa kwa Linux x86-64. Vifurushi vinatoka kwenye [ukurasa wa matoleo kwenye GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), kila mara pamoja na faili ya `SHA256SUMS` ya kukagua vipakuliwa.

!!! tip "Unapendelea AI isakinishe?"
    Ukitumia wakala anayeendesha amri, kama Claude Code au Codex, nakili [ombi la usakinishaji](ai-setup.md) na ulibandike kwenye mazungumzo. Atafanya hatua za ukurasa huu na kusimama pale ambapo ni wewe pekee unaweza kuchukua hatua.

## Mahitaji {#requisitos}

| Kipengee | Kinatumika kwa nini |
| --- | --- |
| Linux x86-64 yenye glibc 2.39 au mpya zaidi | Matoleo yaliyochapishwa yanahitaji toleo hili. Fedora 40+, Ubuntu 24.04+ na Debian 13+ vinakidhi. |
| Kipindi cha kielelezo chenye Secret Service iliyofunguliwa, kama GNOME Keyring | Huhifadhi ufunguo wa usimbaji wa hazina ya ndani. Bila kiweka funguo, programu inakataa kuhifadhi thamani. |
| Zenity | Madirisha ya uthibitisho wa mfumo na kichaguzi cha mradi cha MCP. Vifurushi vya RPM na DEB huisakinisha kama kitegemezi. |
| AWS CLI v2 (si lazima) | Kwa kuunganisha akaunti za AWS, kuorodhesha wasifu na kufungua kuingia tu. |
| Python 3 na systemd ya mtumiaji (si lazima) | Kwa [nakala rudufu ya kiotomatiki kwenye S3](s3-backup.md) na [kizinduzi cha programu za ndani](local-apps.md) tu. |

## Kuchagua kifurushi {#escolher-o-pacote}

| Faili | Maudhui |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Desktop kwa Fedora na zinazotokana nayo. Inaleta pia CLI na programu za hiari kwenye `/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | Maudhui yaleyale kwa Debian na Ubuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | Kifurushi kamili bila kisakinishi: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, hati za S3 na vipengele vya systemd. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | MCP App kama programu-jalizi ya ndani ya Codex na ChatGPT Desktop. Kwenye Claude, kadi hiyohiyo hutoka kwenye seva ya `vaultcenter mcp`, bila kifurushi cha ziada. Tazama [Mawakala na MCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | Jumla za ukaguzi za faili zote zilizo juu. |

## Kukagua vipakuliwa {#conferir-os-downloads}

Pakua `SHA256SUMS` kwenye folda ileile ya vifurushi na uendeshe:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

Kila faili iliyopakuliwa lazima ionekane na `OK`. Jumla inathibitisha kwamba nakala haijaharibika, lakini haisemi ni nani aliyeitengeneza. Vifurushi vinakusanywa ndani ya kompyuta ya mwandishi na havina saini ya kidijitali. Sehemu ya [Usambazaji](security.md#distribuicao) inaeleza jinsi ya kukagua cheti cha uthibitisho kitakapopatikana.

## Kusakinisha {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.2-1.x86_64.rpm
    ```

=== "Debian na Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.2_amd64.deb
    ```

=== "Kifurushi kamili (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.2-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.2-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    Hakikisha `~/.local/bin` iko kwenye `PATH`. Desktop inafunguliwa kwa `vaultcenter-desktop`.

Badilisha `0.7.2` kwa toleo ulilopakua. Baada ya kusakinisha, fungua VaultCenter kutoka kwenye menyu ya programu na ufuate [hatua za kwanza](quickstart.md).

!!! note "CLI kwenye vifurushi vya RPM na DEB"
    Vifurushi vya mfumo huweka CLI kwenye `/usr/lib/vaultcenter/bin`, nje ya `PATH`. Ili kutumia `vaultcenter` kwenye terminali, tengeneza kiungo kwenye folda yako ya nyumbani:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## Kusasisha {#atualizar}

Sakinisha kifurushi kipya juu ya cha awali. Katalogi, nenosiri, miradi na viungo vinabaki palepale. Kabla ya sasisho kubwa, tengeneza [nakala rudufu iliyosimbwa](local-vault.md#criar-uma-copia). Madokezo ya kila toleo yako kwenye [Matoleo](releases.md).

## Faili ziko wapi {#onde-ficam-os-arquivos}

Kwenye Linux, katalogi iko kwenye `~/.local/share/vaultcenter`, au kwenye `$XDG_DATA_HOME/vaultcenter` kigeu hicho kikiwa kimewekwa. Ili kuweka usakinishaji miwili tofauti, weka `VAULTCENTER_HOME` kwa njia kamili kabla ya kufungua programu au CLI. [Mwongozo wa hazina ya ndani](local-vault.md#recuperar-em-outro-computador) unaonyesha mfano.

## Kukusanya kutoka kwenye msimbo {#compilar}

Sakinisha Rust thabiti, Node.js 22.12 au mpya zaidi katika mfululizo wa 22 na [mahitaji ya awali ya Tauri 2](https://v2.tauri.app/start/prerequisites/). Kwenye Linux, sakinisha pia faili za uundaji za D-Bus, WebKitGTK 4.1 na GTK 3.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Ili kutengeneza vifurushi vya Linux x86-64, endesha kwenye mzizi wa mradi. Vigeu vya ramani huzuia njia ya folda yako ya nyumbani isiandikwe ndani ya faili za mfumo wa jozi.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

Faili zinazotekelezwa zinabaki kwenye `target/release`. Folda ya `$out` hupokea vifurushi vinne na `SHA256SUMS`. CLI pekee, bila desktop:

```sh
cargo install --locked --path cli
```

## Kuondoa {#desinstalar}

Jina la kifurushi kwenye mfumo ni `vault-center`. Kiondoe kwa `sudo dnf remove vault-center` au `sudo apt remove vault-center`. Katalogi kwenye `~/.local/share/vaultcenter` na kipengee kwenye kiweka funguo vinabaki kwenye kompyuta. Kabla ya kufuta folda hiyo, hakikisha una nakala rudufu inayoweza kurejeshwa: bila hiyo, thamani hazirudi.
