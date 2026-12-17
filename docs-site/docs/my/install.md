# ထည့်သွင်းခြင်း

VaultCenter ကို Linux x86-64 အတွက် ဖြန့်ချိသည်။ ပက်ကေ့ဂျ်များကို [GitHub ရှိ ဗားရှင်းများစာမျက်နှာ](https://github.com/DanielMendesSensei/VaultCenter/releases) မှ ရယူနိုင်ပြီး ဒေါင်းလုဒ်များကို စစ်ဆေးရန် `SHA256SUMS` ဖိုင်ပါရှိသည်။

!!! tip "AI ကို ထည့်သွင်းခိုင်းလိုပါသလား။"
    Claude Code သို့မဟုတ် Codex ကဲ့သို့ command များ run နိုင်သော agent ကို သုံးပါက [ထည့်သွင်းရန် တောင်းဆိုချက်](ai-setup.md) ကို ကူးပြီး စကားပြောဆိုမှုထဲ paste လုပ်ပါ။ ဤစာမျက်နှာရှိ အဆင့်များကို agent က လုပ်ပေးပြီး သင်သာလုပ်နိုင်သည့်နေရာတွင် ရပ်သည်။

## လိုအပ်ချက်များ {#requisitos}

| အရာ | ရည်ရွယ်ချက် |
| --- | --- |
| glibc 2.39 သို့မဟုတ် ပိုသစ်သော Linux x86-64 | ဖြန့်ချိထားသော build များသည် ဤဗားရှင်းကို လိုအပ်သည်။ Fedora 40+၊ Ubuntu 24.04+ နှင့် Debian 13+ တို့ ကိုက်ညီသည်။ |
| GNOME Keyring ကဲ့သို့ သော့ဖွင့်ထားသော Secret Service ပါသည့် ဂရပ်ဖစ် session | စက်တွင်း လုံခြုံသေတ္တာ၏ ကုဒ်သွင်းသော့ကို သိမ်းသည်။ keyring မရှိလျှင် တန်ဖိုးများ သိမ်းရန် အက်ပ်က ငြင်းသည်။ |
| Zenity | စနစ်၏ အတည်ပြုဝင်းဒိုးများနှင့် MCP ၏ ပရောဂျက်ရွေးချယ်စနစ်။ RPM နှင့် DEB ပက်ကေ့ဂျ်များက dependency အဖြစ် ထည့်သွင်းပေးသည်။ |
| AWS CLI v2 (မဖြစ်မနေမလို) | AWS အကောင့်များ ချိတ်ဆက်ရန်၊ profile များ စာရင်းပြုစုရန်နှင့် login ဖွင့်ရန်သာ။ |
| Python 3 နှင့် user systemd (မဖြစ်မနေမလို) | [S3 သို့ အလိုအလျောက် backup](s3-backup.md) နှင့် [စက်တွင်း ပရိုဂရမ်များ စတင်ပေးသည့်စနစ်](local-apps.md) အတွက်သာ။ |

## ပက်ကေ့ဂျ်ရွေးချယ်ခြင်း {#escolher-o-pacote}

| ဖိုင် | အကြောင်းအရာ |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Fedora နှင့် ၎င်း၏ အခြေခံ distribution များအတွက် ဒက်စ်တော့ပ်။ CLI နှင့် မဖြစ်မနေမလိုသော ပရိုဂရမ်များကိုလည်း `/usr/lib/vaultcenter/bin` ထဲတွင် ပါဝင်သည်။ |
| `VaultCenter_<versão>_amd64.deb` | Debian နှင့် Ubuntu အတွက် အကြောင်းအရာတူညီသည်။ |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | installer မပါသော ပက်ကေ့ဂျ်အပြည့်အစုံ: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`၊ S3 scripts နှင့် systemd units။ |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | Codex နှင့် ChatGPT Desktop အတွက် စက်တွင်း plugin အဖြစ် MCP App။ Claude တွင် တူညီသော ကတ်ကို `vaultcenter mcp` server က ပေးသည်၊ အပို ပက်ကေ့ဂျ် မလိုပါ။ [Agent များနှင့် MCP](agents.md#widget-e-revisao-em-lote) ကို ကြည့်ပါ။ |
| `SHA256SUMS` | အထက်ပါ ဖိုင်အားလုံး၏ စစ်ဆေးရန် checksum များ။ |

## ဒေါင်းလုဒ်များကို စစ်ဆေးခြင်း {#conferir-os-downloads}

`SHA256SUMS` ကို ပက်ကေ့ဂျ်များနှင့် ဖိုလ်ဒါတူတွင် ဒေါင်းလုဒ်လုပ်ပြီး ဤသို့ run ပါ။

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

ဒေါင်းလုဒ်လုပ်ထားသော ဖိုင်တိုင်းသည် `OK` ဖြင့် ပေါ်ရမည်။ checksum သည် မိတ္တူ မပျက်စီးကြောင်းကို အတည်ပြုသော်လည်း ထုတ်လုပ်သူ မည်သူဆိုသည်ကို မပြောပါ။ ပက်ကေ့ဂျ်များကို ရေးသားသူက စက်တွင်းတွင် compile လုပ်ထားပြီး ဒစ်ဂျစ်တယ် လက်မှတ် မပါပါ။ [ဖြန့်ချိမှု](security.md#distribuicao) အပိုင်းတွင် attestation ရှိလာသောအခါ မည်သို့စစ်ရမည်ကို ရှင်းပြထားသည်။

## ထည့်သွင်းခြင်း {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.2-1.x86_64.rpm
    ```

=== "Debian နှင့် Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.2_amd64.deb
    ```

=== "ပက်ကေ့ဂျ်အပြည့်အစုံ (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.2-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.2-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    `~/.local/bin` သည် `PATH` ထဲတွင် ရှိမရှိ စစ်ပါ။ ဒက်စ်တော့ပ်ကို `vaultcenter-desktop` ဖြင့် ဖွင့်သည်။

`0.7.2` ကို သင်ဒေါင်းလုဒ်လုပ်ခဲ့သော ဗားရှင်းဖြင့် အစားထိုးပါ။ ထည့်သွင်းပြီးနောက် အက်ပ်မီနူးမှ VaultCenter ကိုဖွင့်ပြီး [စတင်အသုံးပြုရန်](quickstart.md) အဆင့်များကို လိုက်နာပါ။

!!! note "RPM နှင့် DEB ပက်ကေ့ဂျ်များရှိ CLI"
    စနစ်ပက်ကေ့ဂျ်များသည် CLI ကို `PATH` အပြင်ဘက်ရှိ `/usr/lib/vaultcenter/bin` ထဲတွင် ထားသည်။ တာမီနယ်တွင် `vaultcenter` ကို သုံးလိုလျှင် သင့်ကိုယ်ပိုင်ဖိုလ်ဒါထဲတွင် link တစ်ခု ဖန်တီးပါ။

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## အပ်ဒိတ်လုပ်ခြင်း {#atualizar}

ပက်ကေ့ဂျ်အသစ်ကို အဟောင်းအပေါ်တွင် ထည့်သွင်းပါ။ catalog၊ စကားဝှက်၊ ပရောဂျက်များနှင့် လင့်များသည် မူလနေရာတွင်ပင် ရှိနေမည်။ အပ်ဒိတ်ကြီးမတိုင်မီ [ကုဒ်သွင်းထားသော backup](local-vault.md#criar-uma-copia) တစ်ခု ဖန်တီးပါ။ ဗားရှင်းတစ်ခုစီ၏ မှတ်စုများကို [ဗားရှင်းများ](releases.md) တွင် ကြည့်ပါ။

## ဖိုင်များ ရှိရာနေရာ {#onde-ficam-os-arquivos}

Linux တွင် catalog သည် `~/.local/share/vaultcenter` ထဲတွင်ရှိသည်၊ သို့မဟုတ် `$XDG_DATA_HOME` သတ်မှတ်ထားလျှင် `$XDG_DATA_HOME/vaultcenter` ထဲတွင်ရှိသည်။ ထည့်သွင်းမှုနှစ်ခုကို ခွဲထားလိုပါက အက်ပ် သို့မဟုတ် CLI မဖွင့်မီ `VAULTCENTER_HOME` ကို absolute လမ်းကြောင်းတစ်ခုဖြင့် သတ်မှတ်ပါ။ [စက်တွင်း လုံခြုံသေတ္တာ လမ်းညွှန်](local-vault.md#recuperar-em-outro-computador) တွင် ဥပမာတစ်ခု ရှိသည်။

## ကုဒ်မှ compile လုပ်ခြင်း {#compilar}

တည်ငြိမ်သော Rust၊ Node.js 22.12 သို့မဟုတ် 22 စီးရီးတွင် ပိုသစ်သော ဗားရှင်းနှင့် [Tauri 2 ၏ ကြိုတင်လိုအပ်ချက်များ](https://v2.tauri.app/start/prerequisites/) ကို ထည့်သွင်းပါ။ Linux တွင် D-Bus၊ WebKitGTK 4.1 နှင့် GTK 3 ၏ development ဖိုင်များကိုလည်း ထည့်သွင်းပါ။

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Linux x86-64 ပက်ကေ့ဂျ်များ ထုတ်လုပ်ရန် ပရောဂျက်၏ root တွင် run ပါ။ mapping variable များက သင့်ကိုယ်ပိုင်ဖိုလ်ဒါ၏ လမ်းကြောင်းကို binary များထဲ မသိမ်းမိစေရန် တားသည်။

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

executable များသည် `target/release` ထဲတွင် ရှိသည်။ `$out` ဖိုလ်ဒါသည် ပက်ကေ့ဂျ်လေးခုနှင့် `SHA256SUMS` ကို လက်ခံသည်။ ဒက်စ်တော့ပ်မပါဘဲ CLI တစ်ခုတည်းကို ထည့်သွင်းလိုလျှင် ဤသို့လုပ်ပါ။

```sh
cargo install --locked --path cli
```

## ဖယ်ရှားခြင်း {#desinstalar}

စနစ်ထဲရှိ ပက်ကေ့ဂျ်အမည်မှာ `vault-center` ဖြစ်သည်။ `sudo dnf remove vault-center` သို့မဟုတ် `sudo apt remove vault-center` ဖြင့် ဖယ်ရှားပါ။ `~/.local/share/vaultcenter` ရှိ catalog နှင့် keyring ထဲမှ entry သည် ကွန်ပျူတာပေါ်တွင် ဆက်ရှိနေမည်။ ထိုဖိုလ်ဒါကို မဖျက်မီ ပြန်ရယူနိုင်သော backup ရှိမရှိ စစ်ပါ၊ မရှိလျှင် တန်ဖိုးများ ပြန်မရနိုင်ပါ။
