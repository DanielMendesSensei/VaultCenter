# ইনস্টলেশন

VaultCenter Linux x86-64-এর জন্য বিতরণ করা হয়। প্যাকেজগুলো পাওয়া যায় [GitHub-এর সংস্করণ পৃষ্ঠা](https://github.com/DanielMendesSensei/VaultCenter/releases) থেকে, সঙ্গে সবসময় একটি `SHA256SUMS` ফাইল থাকে ডাউনলোড মেলানোর জন্য।

!!! tip "AI-কে দিয়ে ইনস্টল করাতে চান?"
    আপনি যদি কমান্ড চালাতে পারে এমন এজেন্ট ব্যবহার করেন, যেমন Claude Code বা Codex, তাহলে [ইনস্টলেশনের অনুরোধ](ai-setup.md) কপি করে কথোপকথনে পেস্ট করুন। এই পৃষ্ঠার ধাপগুলো সে নিজে করে, আর যেখানে শুধু আপনি পারেন সেখানে থামে।

## প্রয়োজনীয়তা {#requisitos}

| বিষয় | কীসের জন্য |
| --- | --- |
| glibc 2.39 বা নতুন সংস্করণের Linux x86-64 | প্রকাশিত বিল্ডগুলোতে এই সংস্করণ লাগে। Fedora 40+, Ubuntu 24.04+ ও Debian 13+ পূরণ করে। |
| আনলক করা Secret Service-সহ গ্রাফিক্যাল সেশন, যেমন GNOME Keyring | স্থানীয় ভল্টের এনক্রিপশন কী রাখে। কী-রিং ছাড়া অ্যাপ মান সংরক্ষণ করতে অস্বীকার করে। |
| Zenity | সিস্টেমের নিশ্চিতকরণ উইন্ডো এবং MCP-র প্রকল্প নির্বাচক। RPM ও DEB প্যাকেজ এটি নির্ভরতা হিসেবে নিজেই ইনস্টল করে। |
| AWS CLI v2 (ঐচ্ছিক) | শুধু AWS অ্যাকাউন্ট যুক্ত করা, প্রোফাইল তালিকা দেখা ও লগ-ইন খোলার জন্য। |
| Python 3 ও ব্যবহারকারীর systemd (ঐচ্ছিক) | শুধু [S3-এ স্বয়ংক্রিয় ব্যাক-আপ](s3-backup.md) এবং [স্থানীয় প্রোগ্রামের লঞ্চার](local-apps.md)-এর জন্য। |

## প্যাকেজ বাছুন {#escolher-o-pacote}

| ফাইল | বিষয়বস্তু |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Fedora ও তার অনুসারীদের জন্য ডেস্কটপ। `/usr/lib/vaultcenter/bin`-এ CLI ও ঐচ্ছিক প্রোগ্রামও থাকে। |
| `VaultCenter_<versão>_amd64.deb` | Debian ও Ubuntu-র জন্য একই বিষয়বস্তু। |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | ইনস্টলার ছাড়া পূর্ণ প্যাকেজ: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, S3-এর স্ক্রিপ্ট ও systemd ইউনিট। |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | Codex ও ChatGPT Desktop-এর জন্য স্থানীয় প্লাগইন হিসেবে MCP App। Claude-এ একই কার্ড `vaultcenter mcp` সার্ভার থেকে আসে, বাড়তি প্যাকেজ লাগে না। দেখুন [এজেন্ট ও MCP](agents.md#widget-e-revisao-em-lote)। |
| `SHA256SUMS` | উপরের সব ফাইলের যাচাই-যোগফল। |

## ডাউনলোড মিলিয়ে দেখুন {#conferir-os-downloads}

প্যাকেজগুলোর একই ফোল্ডারে `SHA256SUMS` ডাউনলোড করুন এবং চালান:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

ডাউনলোড করা প্রতিটি ফাইলের পাশে `OK` আসতে হবে। যোগফল নিশ্চিত করে কপিটি অক্ষত, কিন্তু কে সেটি বানিয়েছে তা বলে না। প্যাকেজগুলো লেখক নিজের কম্পিউটারে কম্পাইল করেন এবং ডিজিটাল স্বাক্ষর নেই। প্রত্যয়ন থাকলে তা কীভাবে মেলাবেন সেটি [বিতরণ](security.md#distribuicao) অংশে বলা আছে।

## ইনস্টল করুন {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.3-1.x86_64.rpm
    ```

=== "Debian ও Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.3_amd64.deb
    ```

=== "পূর্ণ প্যাকেজ (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.3-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.3-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    `~/.local/bin` যে `PATH`-এ আছে তা দেখে নিন। ডেস্কটপ খোলে `vaultcenter-desktop` দিয়ে।

`0.7.3`-এর জায়গায় আপনার ডাউনলোড করা সংস্করণ বসান। ইনস্টলের পর অ্যাপ্লিকেশন মেনু থেকে VaultCenter খুলুন এবং [প্রথম ধাপ](quickstart.md) অনুসরণ করুন।

!!! note "RPM ও DEB প্যাকেজে CLI"
    সিস্টেমের প্যাকেজগুলো CLI রাখে `/usr/lib/vaultcenter/bin`-এ, যা `PATH`-এর বাইরে। টার্মিনালে `vaultcenter` ব্যবহার করতে নিজের হোম ফোল্ডারে একটি লিঙ্ক বানান:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## হালনাগাদ {#atualizar}

নতুন প্যাকেজ আগেরটির ওপর ইনস্টল করুন। ক্যাটালগ, পাসওয়ার্ড, প্রকল্প ও লিঙ্ক যেখানে ছিল সেখানেই থাকে। বড় হালনাগাদের আগে একটি [এনক্রিপ্ট করা ব্যাক-আপ](local-vault.md#criar-uma-copia) তৈরি করুন। প্রতিটি সংস্করণের নোট আছে [সংস্করণ](releases.md)-এ।

## ফাইলগুলো কোথায় থাকে {#onde-ficam-os-arquivos}

Linux-এ ক্যাটালগ থাকে `~/.local/share/vaultcenter`-এ, অথবা `XDG_DATA_HOME` ভেরিয়েবল সেট থাকলে `$XDG_DATA_HOME/vaultcenter`-এ। দুটি ইনস্টলেশন আলাদা রাখতে অ্যাপ বা CLI খোলার আগে `VAULTCENTER_HOME`-এ একটি পূর্ণ পাথ দিন। একটি উদাহরণ আছে [স্থানীয় ভল্টের গাইডে](local-vault.md#recuperar-em-outro-computador)।

## সোর্স কোড থেকে কম্পাইল করুন {#compilar}

স্থিতিশীল Rust, Node.js 22.12 বা 22 সিরিজের নতুন সংস্করণ এবং [Tauri 2-এর পূর্বশর্ত](https://v2.tauri.app/start/prerequisites/) ইনস্টল করুন। Linux-এ D-Bus, WebKitGTK 4.1 ও GTK 3-এর ডেভেলপমেন্ট ফাইলও ইনস্টল করুন।

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Linux x86-64 প্যাকেজ বানাতে প্রকল্পের মূল ফোল্ডারে নিচেরটি চালান। ম্যাপিং ভেরিয়েবলগুলো আপনার হোম ফোল্ডারের পাথ বাইনারিতে লেখা হওয়া ঠেকায়।

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

এক্সিকিউটেবলগুলো `target/release`-এ থাকে। `$out` ফোল্ডারে চারটি প্যাকেজ ও `SHA256SUMS` আসে। ডেস্কটপ ছাড়া শুধু CLI:

```sh
cargo install --locked --path cli
```

## আনইনস্টল করুন {#desinstalar}

সিস্টেমে প্যাকেজের নাম `vault-center`। `sudo dnf remove vault-center` বা `sudo apt remove vault-center` দিয়ে সরান। `~/.local/share/vaultcenter`-এর ক্যাটালগ এবং কী-রিংয়ের এন্ট্রি কম্পিউটারে থেকে যায়। ওই ফোল্ডার মোছার আগে দেখে নিন আপনার একটি পুনরুদ্ধারযোগ্য ব্যাক-আপ আছে: ছাড়া মানগুলো ফিরবে না।
