# Fífi sórí ẹ̀rọ

A ń pín VaultCenter fún Linux x86-64. Àwọn àpò wà ní [ojú ìwé àwọn ẹ̀yà lórí GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), nígbà gbogbo pẹ̀lú fáìlì `SHA256SUMS` láti ṣàyẹ̀wò àwọn ohun tí o gbà sílẹ̀.

!!! tip "Ṣé o fẹ́ kí AI fi sórí ẹ̀rọ?"
    Tí o bá ń lo aṣojú tí ó lè ṣe àṣẹ, bíi Claude Code tàbí Codex, ṣẹ̀dà [ìbéèrè fífi sórí ẹ̀rọ](ai-setup.md) kí o sì lẹ̀ ẹ́ mọ́ ìfọ̀rọ̀wérọ̀. Ó máa ṣe àwọn ìgbésẹ̀ ojú ìwé yìí, ó sì máa dúró níbi tí ìwọ nìkan lè ṣe nǹkan.

## Àwọn ohun tí a nílò {#requisitos}

| Ohun kan | Ète rẹ̀ |
| --- | --- |
| Linux x86-64 pẹ̀lú glibc 2.39 tàbí èyí tí ó tún tuntun jù | Àwọn ẹ̀yà tí a tẹ̀ jáde nílò ẹ̀yà yìí. Fedora 40+, Ubuntu 24.04+ àti Debian 13+ tó. |
| Àkókò iṣẹ́ onírísí àwòrán pẹ̀lú Secret Service tí a ti ṣí, bíi GNOME Keyring | Ó ń pa kọ́kọ́rọ́ ìfipamọ́ àpótí ààbò lórí ẹ̀rọ mọ́. Láìsí ibi ìpamọ́ kọ́kọ́rọ́, ohun èlò náà kọ̀ láti fi àwọn iye pamọ́. |
| Zenity | Àwọn fèrèsé ìjẹ́rìí ẹ̀rọ àti olùyan iṣẹ́ àkànṣe ti MCP. Àwọn àpò RPM àti DEB ti fi sórí ẹ̀rọ gẹ́gẹ́ bí ìgbẹ́kẹ̀lé. |
| AWS CLI v2 (àṣàyàn) | Fún sísopọ̀ àwọn àkáǹtì AWS, kíkọ àwọn pròfáìlì àti ṣíṣí ìwọlé nìkan. |
| Python 3 àti systemd olùlò (àṣàyàn) | Fún [afẹyinti àdáṣe sí S3](s3-backup.md) àti [olùbẹ̀rẹ̀ àwọn ètò lórí ẹ̀rọ](local-apps.md) nìkan. |

## Yan àpò {#escolher-o-pacote}

| Fáìlì | Àkóónú |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Ẹ̀rọ orí tábìlì fún Fedora àti àwọn tí ó ti ọ̀dọ̀ rẹ̀ wá. Ó tún kó CLI àti àwọn ètò àṣàyàn wá sí `/usr/lib/vaultcenter/bin`. |
| `VaultCenter_<versão>_amd64.deb` | Àkóónú kan náà fún Debian àti Ubuntu. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | Àpò kíkún láìsí olùfisórí ẹ̀rọ: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, àwọn àkọsílẹ̀ S3 àti àwọn ẹyọ systemd. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | MCP App gẹ́gẹ́ bí plugin lórí ẹ̀rọ fún Codex àti ChatGPT Desktop. Nínú Claude, káàdì kan náà wá láti inú olùpèsè `vaultcenter mcp`, láìsí àpò afikún. Wo [Àwọn aṣojú àti MCP](agents.md#widget-e-revisao-em-lote). |
| `SHA256SUMS` | Àwọn àkópọ̀ ìṣàyẹ̀wò fún gbogbo fáìlì tí ó wà lókè. |

## Ṣàyẹ̀wò ohun tí o gbà sílẹ̀ {#conferir-os-downloads}

Gba `SHA256SUMS` sínú àpò kan náà pẹ̀lú àwọn àpò, kí o sì ṣe:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

Fáìlì kọ̀ọ̀kan tí o gbà gbọdọ̀ farahàn pẹ̀lú `OK`. Àkópọ̀ náà jẹ́rìí pé ẹ̀dà náà wà ní pípé, ṣùgbọ́n kò sọ ẹni tí ó ṣe é. Òǹkọ̀wé ni ó ń kó àwọn àpò jọ lórí ẹ̀rọ rẹ̀, wọn kò sì ní ìbuwọ́lù oní-nọ́ńbà. Abala [Pípín](security.md#distribuicao) ṣàlàyé bí a ṣe ń ṣàyẹ̀wò ìjẹ́rìí nígbà tí ó bá wà.

## Fi sórí ẹ̀rọ {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.2-1.x86_64.rpm
    ```

=== "Debian àti Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.2_amd64.deb
    ```

=== "Àpò kíkún (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.2-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.2-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    Rí i dájú pé `~/.local/bin` wà nínú `PATH`. Ẹ̀rọ orí tábìlì náà ṣí pẹ̀lú `vaultcenter-desktop`.

Fi `0.7.2` rọ́pò ẹ̀yà tí o gbà. Lẹ́yìn tí o bá ti fi sórí ẹ̀rọ, ṣí VaultCenter láti inú àtòjọ àwọn ohun èlò kí o sì tẹ̀lé [àwọn ìgbésẹ̀ àkọ́kọ́](quickstart.md).

!!! note "CLI nínú àwọn àpò RPM àti DEB"
    Àwọn àpò ẹ̀rọ ń gbé CLI sí `/usr/lib/vaultcenter/bin`, lóde `PATH`. Láti lo `vaultcenter` nínú tẹ́mínà, ṣẹ̀dá ìsopọ̀ kan nínú àpò ara ẹni rẹ:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## Ṣe ìmúdójúìwọ̀n {#atualizar}

Fi àpò tuntun sórí èyí tí ó ti wà tẹ́lẹ̀. Àkójọ, ọ̀rọ̀ aṣínà, àwọn iṣẹ́ àkànṣe àti àwọn ìsopọ̀ wà níbi tí wọ́n wà. Kí o tó ṣe ìmúdójúìwọ̀n ńlá, ṣẹ̀dá [afẹyinti tí a fi pamọ́](local-vault.md#criar-uma-copia). Àwọn àkíyèsí ẹ̀yà kọ̀ọ̀kan wà nínú [Àwọn ẹ̀yà](releases.md).

## Ibi tí àwọn fáìlì wà {#onde-ficam-os-arquivos}

Lórí Linux, àkójọ náà wà ní `~/.local/share/vaultcenter`, tàbí ní `$XDG_DATA_HOME/vaultcenter` nígbà tí a bá ti ṣàlàyé àyípadà yẹn. Láti pa fífi sórí ẹ̀rọ méjì sọ́tọ̀, ṣàlàyé `VAULTCENTER_HOME` pẹ̀lú ọ̀nà pípé kí o tó ṣí ohun èlò tàbí CLI. [Ìtọ́sọ́nà àpótí ààbò lórí ẹ̀rọ](local-vault.md#recuperar-em-outro-computador) fi àpẹẹrẹ hàn.

## Kọ́ láti inú kóòdù {#compilar}

Fi Rust tó dúró ṣinṣin, Node.js 22.12 tàbí èyí tí ó tún tuntun jù nínú ẹgbẹ́ 22 àti [àwọn ohun tí Tauri 2 nílò](https://v2.tauri.app/start/prerequisites/) sórí ẹ̀rọ. Lórí Linux, fi àwọn fáìlì ìdàgbàsókè D-Bus, WebKitGTK 4.1 àti GTK 3 sórí ẹ̀rọ pẹ̀lú.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Láti ṣẹ̀dá àwọn àpò Linux x86-64, ṣe èyí ní gbòǹgbò iṣẹ́ àkànṣe náà. Àwọn àyípadà ìyàwòrán ń dènà kí ọ̀nà àpò ara ẹni rẹ wà nínú àwọn fáìlì ìṣiṣẹ́.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

Àwọn fáìlì ìṣiṣẹ́ wà nínú `target/release`. Àpò `$out` gba àwọn àpò mẹ́rin àti `SHA256SUMS`. CLI nìkan, láìsí ẹ̀rọ orí tábìlì:

```sh
cargo install --locked --path cli
```

## Yọ kúrò {#desinstalar}

Orúkọ àpò náà nínú ẹ̀rọ ni `vault-center`. Yọ ọ́ kúrò pẹ̀lú `sudo dnf remove vault-center` tàbí `sudo apt remove vault-center`. Àkójọ tó wà ní `~/.local/share/vaultcenter` àti ohun tí a kọ sínú ibi ìpamọ́ kọ́kọ́rọ́ ṣì wà lórí kọ̀ǹpútà. Kí o tó pa àpò yẹn rẹ́, rí i dájú pé o ní afẹyinti tí a lè gbàpadà: láìsí i, àwọn iye kì í padà.
