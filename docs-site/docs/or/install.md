# ଇନଷ୍ଟଲେସନ୍

VaultCenter Linux x86-64 ପାଇଁ ବିତରଣ ହୁଏ। ପ୍ୟାକେଜ୍‌ଗୁଡ଼ିକ [GitHub ର ସଂସ୍କରଣ ପୃଷ୍ଠା](https://github.com/DanielMendesSensei/VaultCenter/releases) ରୁ ମିଳେ, ସବୁବେଳେ ଡାଉନଲୋଡ୍ ଯାଞ୍ଚ କରିବା ପାଇଁ ଏକ `SHA256SUMS` ଫାଇଲ୍ ସହ।

!!! tip "AI ଇନଷ୍ଟଲ୍ କରିବାକୁ ଚାହୁଁଛନ୍ତି କି?"
    ଆପଣ ଯଦି କମାଣ୍ଡ୍ ଚଲାଇପାରୁଥିବା ଏଜେଣ୍ଟ୍ ବ୍ୟବହାର କରନ୍ତି, ଯେପରି Claude Code କିମ୍ବା Codex, [ଇନଷ୍ଟଲେସନ୍ ଅନୁରୋଧ](ai-setup.md) କପି କରି କଥାବାର୍ତ୍ତାରେ ପେଷ୍ଟ କରନ୍ତୁ। ସେ ଏହି ପୃଷ୍ଠାର ପଦକ୍ଷେପଗୁଡ଼ିକ କରେ ଏବଂ କେବଳ ଆପଣ କରିପାରୁଥିବା ସ୍ଥାନରେ ଅଟକେ।

## ଆବଶ୍ୟକତା {#requisitos}

| ବିଷୟ | କାହିଁକି |
| --- | --- |
| glibc 2.39 କିମ୍ବା ତା'ଠାରୁ ନୂଆ ସହ Linux x86-64 | ପ୍ରକାଶିତ ବିଲ୍ଡ୍‌ଗୁଡ଼ିକ ଏହି ସଂସ୍କରଣ ଆବଶ୍ୟକ କରେ। Fedora 40+, Ubuntu 24.04+ ଓ Debian 13+ ଏହା ପୂରଣ କରେ। |
| ଅନଲକ୍ ହୋଇଥିବା Secret Service ସହ ଗ୍ରାଫିକ୍ ସେସନ୍, ଯେପରି GNOME Keyring | ସ୍ଥାନୀୟ ଭଣ୍ଡାରର ଏନକ୍ରିପ୍ସନ୍ କୀ ସାଇତି ରଖେ। କୀରିଂ ନ ଥିଲେ, ଆପ୍ ମୂଲ୍ୟ ସେଭ୍ କରିବାକୁ ମନା କରେ। |
| Zenity | ସିଷ୍ଟମ୍ ନିଶ୍ଚିତକରଣ ୱିଣ୍ଡୋ ଓ MCP ପ୍ରକଳ୍ପ ଚୟନକାରୀ। RPM ଓ DEB ପ୍ୟାକେଜ୍ ଏହାକୁ ନିର୍ଭରଶୀଳ ଭାବରେ ଇନଷ୍ଟଲ୍ କରେ। |
| AWS CLI v2 (ବୈକଳ୍ପିକ) | କେବଳ AWS ଆକାଉଣ୍ଟ ସଂଯୋଗ କରିବା, ପ୍ରୋଫାଇଲ୍ ତାଲିକା ଦେଖିବା ଏବଂ ଲଗଇନ୍ ଖୋଲିବା ପାଇଁ। |
| Python 3 ଓ ୟୁଜର୍ systemd (ବୈକଳ୍ପିକ) | କେବଳ [S3 ରେ ସ୍ୱୟଂଚାଳିତ ବ୍ୟାକଅପ୍](s3-backup.md) ଓ [ସ୍ଥାନୀୟ ପ୍ରୋଗ୍ରାମ ଲଞ୍ଚର୍](local-apps.md) ପାଇଁ। |

## ପ୍ୟାକେଜ୍ ବାଛନ୍ତୁ {#escolher-o-pacote}

| ଫାଇଲ୍ | ବିଷୟବସ୍ତୁ |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Fedora ଓ ତା'ର ଶାଖାଗୁଡ଼ିକ ପାଇଁ ଡେସ୍କଟପ୍। `/usr/lib/vaultcenter/bin` ରେ CLI ଓ ବୈକଳ୍ପିକ ପ୍ରୋଗ୍ରାମ ମଧ୍ୟ ଆଣେ। |
| `VaultCenter_<versão>_amd64.deb` | Debian ଓ Ubuntu ପାଇଁ ସମାନ ବିଷୟବସ୍ତୁ। |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | ଇନଷ୍ଟଲର୍ ବିନା ସମ୍ପୂର୍ଣ୍ଣ ପ୍ୟାକେଜ୍: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, S3 ସ୍କ୍ରିପ୍ଟ ଓ systemd ୟୁନିଟ୍। |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | Codex ଓ ChatGPT Desktop ପାଇଁ ସ୍ଥାନୀୟ ପ୍ଲଗଇନ୍ ଭାବରେ MCP App। Claude ରେ ସେହି କାର୍ଡ୍ `vaultcenter mcp` ସର୍ଭରରୁ ଆସେ, ଅତିରିକ୍ତ ପ୍ୟାକେଜ୍ ବିନା। [ଏଜେଣ୍ଟ୍ ଓ MCP](agents.md#widget-e-revisao-em-lote) ଦେଖନ୍ତୁ। |
| `SHA256SUMS` | ଉପରୋକ୍ତ ସମସ୍ତ ଫାଇଲ୍‌ର ଯାଞ୍ଚ ଯୋଗଫଳ। |

## ଡାଉନଲୋଡ୍ ଯାଞ୍ଚ କରନ୍ତୁ {#conferir-os-downloads}

`SHA256SUMS` କୁ ପ୍ୟାକେଜ୍‌ଗୁଡ଼ିକ ଥିବା ସମାନ ଫୋଲ୍ଡରରେ ଡାଉନଲୋଡ୍ କରନ୍ତୁ ଏବଂ ଚଲାନ୍ତୁ:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

ଡାଉନଲୋଡ୍ ହୋଇଥିବା ପ୍ରତ୍ୟେକ ଫାଇଲ୍ `OK` ସହ ଦେଖାଯିବା ଦରକାର। ଯୋଗଫଳ ନିଶ୍ଚିତ କରେ ଯେ କପି ଅକ୍ଷତ ଅଛି, କିନ୍ତୁ ଏହାକୁ କିଏ ତିଆରି କଲା ତାହା କହେ ନାହିଁ। ପ୍ୟାକେଜ୍‌ଗୁଡ଼ିକ ଲେଖକଙ୍କ ଦ୍ୱାରା ସ୍ଥାନୀୟ ଭାବରେ କମ୍ପାଇଲ୍ ହୁଏ ଏବଂ ଡିଜିଟାଲ୍ ସ୍ୱାକ୍ଷର ନାହିଁ। [ବିତରଣ](security.md#distribuicao) ବିଭାଗ ବୁଝାଏ ଯେ ଥିଲେ ଏକ ପ୍ରମାଣପତ୍ର କିପରି ଯାଞ୍ଚ କରାଯିବ।

## ଇନଷ୍ଟଲ୍ କରନ୍ତୁ {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.2-1.x86_64.rpm
    ```

=== "Debian ଓ Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.2_amd64.deb
    ```

=== "ସମ୍ପୂର୍ଣ୍ଣ ପ୍ୟାକେଜ୍ (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.2-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.2-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    `~/.local/bin` `PATH` ରେ ଅଛି କି ଯାଞ୍ଚ କରନ୍ତୁ। ଡେସ୍କଟପ୍ `vaultcenter-desktop` ଦ୍ୱାରା ଖୋଲେ।

`0.7.2` କୁ ଆପଣ ଡାଉନଲୋଡ୍ କରିଥିବା ସଂସ୍କରଣ ସହ ବଦଳାନ୍ତୁ। ଇନଷ୍ଟଲ୍ ପରେ, ଆପ୍ଲିକେସନ୍ ମେନୁରୁ VaultCenter ଖୋଲନ୍ତୁ ଏବଂ [ଆରମ୍ଭ](quickstart.md) ଅନୁସରଣ କରନ୍ତୁ।

!!! note "RPM ଓ DEB ପ୍ୟାକେଜ୍‌ରେ CLI"
    ସିଷ୍ଟମ୍ ପ୍ୟାକେଜ୍ CLI କୁ `/usr/lib/vaultcenter/bin` ରେ ରଖେ, ଯାହା `PATH` ବାହାରେ। ଟର୍ମିନାଲ୍‌ରେ `vaultcenter` ବ୍ୟବହାର କରିବାକୁ ଆପଣଙ୍କ ହୋମ୍ ଫୋଲ୍ଡରରେ ଏକ ଲିଙ୍କ୍ ତିଆରି କରନ୍ତୁ:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## ଅଦ୍ୟତନ କରନ୍ତୁ {#atualizar}

ନୂଆ ପ୍ୟାକେଜ୍‌କୁ ପୂର୍ବ ପ୍ୟାକେଜ୍ ଉପରେ ଇନଷ୍ଟଲ୍ କରନ୍ତୁ। କ୍ୟାଟାଲଗ୍, ପାସୱାର୍ଡ, ପ୍ରକଳ୍ପ ଓ ଲିଙ୍କ୍ ଯେଉଁଠି ଥିଲା ସେଠାରେ ରହେ। ବଡ଼ ଅଦ୍ୟତନ ପୂର୍ବରୁ ଏକ [ଏନକ୍ରିପ୍ଟ ହୋଇଥିବା ବ୍ୟାକଅପ୍](local-vault.md#criar-uma-copia) ତିଆରି କରନ୍ତୁ। ପ୍ରତ୍ୟେକ ସଂସ୍କରଣର ଟିପ୍ପଣୀ [ସଂସ୍କରଣ](releases.md) ରେ ଅଛି।

## ଫାଇଲ୍ କେଉଁଠି ରହେ {#onde-ficam-os-arquivos}

Linux ରେ କ୍ୟାଟାଲଗ୍ `~/.local/share/vaultcenter` ରେ ରହେ, କିମ୍ବା ସେହି ଭେରିଏବଲ୍ ସେଟ୍ ଥିଲେ `$XDG_DATA_HOME/vaultcenter` ରେ। ଦୁଇଟି ଇନଷ୍ଟଲେସନ୍ ଅଲଗା ରଖିବାକୁ, ଆପ୍ କିମ୍ବା CLI ଖୋଲିବା ପୂର୍ବରୁ `VAULTCENTER_HOME` କୁ ଏକ ସମ୍ପୂର୍ଣ୍ଣ ପଥ ସହ ସେଟ୍ କରନ୍ତୁ। [ସ୍ଥାନୀୟ ଭଣ୍ଡାର ଗାଇଡ୍](local-vault.md#recuperar-em-outro-computador) ଏକ ଉଦାହରଣ ଦେଖାଏ।

## ସୋର୍ସ କୋଡ୍ ରୁ କମ୍ପାଇଲ୍ କରନ୍ତୁ {#compilar}

ସ୍ଥିର Rust, Node.js 22.12 କିମ୍ବା 22 ସିରିଜ୍‌ର ତା'ଠାରୁ ନୂଆ ସଂସ୍କରଣ, ଏବଂ [Tauri 2 ର ପୂର୍ବ ଆବଶ୍ୟକତା](https://v2.tauri.app/start/prerequisites/) ଇନଷ୍ଟଲ୍ କରନ୍ତୁ। Linux ରେ D-Bus, WebKitGTK 4.1 ଓ GTK 3 ର ଡେଭେଲପମେଣ୍ଟ ଫାଇଲ୍ ମଧ୍ୟ ଇନଷ୍ଟଲ୍ କରନ୍ତୁ।

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Linux x86-64 ପ୍ୟାକେଜ୍ ତିଆରି କରିବାକୁ ପ୍ରକଳ୍ପର ମୂଳରେ ଚଲାନ୍ତୁ। ମ୍ୟାପିଂ ଭେରିଏବଲ୍ ଆପଣଙ୍କ ହୋମ୍ ଫୋଲ୍ଡରର ପଥକୁ ବାଇନାରୀରେ ସାଇତି ରହିବାକୁ ଦିଏ ନାହିଁ।

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

ଏକ୍ସିକ୍ୟୁଟେବଲ୍‌ଗୁଡ଼ିକ `target/release` ରେ ରହେ। `$out` ଫୋଲ୍ଡରରେ ଚାରିଟି ପ୍ୟାକେଜ୍ ଓ `SHA256SUMS` ମିଳେ। ଡେସ୍କଟପ୍ ବିନା କେବଳ CLI:

```sh
cargo install --locked --path cli
```

## ଅନଇନଷ୍ଟଲ୍ କରନ୍ତୁ {#desinstalar}

ସିଷ୍ଟମ୍ ରେ ପ୍ୟାକେଜ୍‌ର ନାମ `vault-center`। `sudo dnf remove vault-center` କିମ୍ବା `sudo apt remove vault-center` ଦ୍ୱାରା ହଟାନ୍ତୁ। `~/.local/share/vaultcenter` ର କ୍ୟାଟାଲଗ୍ ଓ କୀରିଂର ଏଣ୍ଟ୍ରି କମ୍ପ୍ୟୁଟରରେ ରହିଯାଏ। ସେହି ଫୋଲ୍ଡର୍ ଲିଭାଇବା ପୂର୍ବରୁ ଆପଣଙ୍କ ପାଖରେ ପୁନରୁଦ୍ଧାର ଯୋଗ୍ୟ ବ୍ୟାକଅପ୍ ଅଛି କି ଯାଞ୍ଚ କରନ୍ତୁ: ତାହା ବିନା ମୂଲ୍ୟଗୁଡ଼ିକ ଫେରେ ନାହିଁ।
