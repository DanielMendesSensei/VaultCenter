# Kurulum

VaultCenter, Linux x86-64 için dağıtılır. Paketler [GitHub sürümler sayfasından](https://github.com/DanielMendesSensei/VaultCenter/releases) çıkar ve indirmeleri doğrulamak için her zaman bir `SHA256SUMS` dosyasıyla gelir.

!!! tip "Kurulumu yapay zekâ yapsın ister misiniz?"
    Komut çalıştıran bir ajan kullanıyorsanız, örneğin Claude Code veya Codex, [kurulum isteğini](ai-setup.md) kopyalayıp sohbete yapıştırın. Ajan bu sayfadaki adımları uygular ve yalnızca sizin yapabileceğiniz yerde durur.

## Gereksinimler {#requisitos}

| Öğe | Ne için |
| --- | --- |
| glibc 2.39 veya daha yeni Linux x86-64 | Yayımlanan derlemeler bu sürümü gerektirir. Fedora 40+, Ubuntu 24.04+ ve Debian 13+ karşılar. |
| Kilidi açık Secret Service'li grafik oturum, örneğin GNOME Keyring | Yerel kasanın şifreleme anahtarını saklar. Anahtarlık yoksa uygulama değer kaydetmeyi reddeder. |
| Zenity | Sistem onay pencereleri ve MCP proje seçici. RPM ve DEB paketleri bunu bağımlılık olarak zaten kurar. |
| AWS CLI v2 (isteğe bağlı) | Yalnızca AWS hesaplarını bağlamak, profilleri listelemek ve oturum açmayı başlatmak için. |
| Python 3 ve kullanıcı systemd'si (isteğe bağlı) | Yalnızca [S3'e otomatik yedekleme](s3-backup.md) ve [yerel program başlatıcısı](local-apps.md) için. |

## Paketi seçin {#escolher-o-pacote}

| Dosya | İçerik |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Fedora ve türevleri için masaüstü uygulaması. CLI'ı ve isteğe bağlı programları da `/usr/lib/vaultcenter/bin` içinde getirir. |
| `VaultCenter_<versão>_amd64.deb` | Debian ve Ubuntu için aynı içerik. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | Yükleyicisiz tam paket: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, S3 betikleri ve systemd birimleri. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | MCP App'in Codex ve ChatGPT Desktop için yerel eklenti hâli. Claude'da aynı kart, ek paket olmadan `vaultcenter mcp` sunucusundan gelir. [Ajanlar ve MCP](agents.md#widget-e-revisao-em-lote) sayfasına bakın. |
| `SHA256SUMS` | Yukarıdaki tüm dosyaların doğrulama toplamları. |

## İndirmeleri doğrulayın {#conferir-os-downloads}

`SHA256SUMS` dosyasını paketlerle aynı klasöre indirin ve çalıştırın:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

İndirilen her dosya `OK` ile görünmelidir. Toplam, kopyanın bozulmadığını doğrular ama onu kimin ürettiğini söylemez. Paketler yazar tarafından yerel olarak derlenir ve dijital imzaları yoktur. [Dağıtım](security.md#distribuicao) bölümü, bir tasdik olduğunda onun nasıl doğrulanacağını açıklar.

## Kurun {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.1-1.x86_64.rpm
    ```

=== "Debian ve Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.1_amd64.deb
    ```

=== "Tam paket (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.1-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.1-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    `~/.local/bin` klasörünün `PATH` içinde olup olmadığını kontrol edin. Masaüstü uygulaması `vaultcenter-desktop` ile açılır.

`0.7.1` yerine indirdiğiniz sürümü yazın. Kurduktan sonra VaultCenter'ı uygulama menüsünden açın ve [ilk adımları](quickstart.md) izleyin.

!!! note "RPM ve DEB paketlerinde CLI"
    Sistem paketleri CLI'ı `PATH` dışındaki `/usr/lib/vaultcenter/bin` içine koyar. Terminalde `vaultcenter` kullanmak için kişisel klasörünüzde bir bağlantı oluşturun:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## Güncelleyin {#atualizar}

Yeni paketi öncekinin üzerine kurun. Katalog, parola, projeler ve bağlantılar olduğu yerde kalır. Büyük bir güncellemeden önce [şifreli bir yedek](local-vault.md#criar-uma-copia) oluşturun. Her sürümün notları [Sürümler](releases.md) sayfasındadır.

## Dosyalar nerede durur {#onde-ficam-os-arquivos}

Linux'ta katalog `~/.local/share/vaultcenter` içindedir; bu değişken tanımlıysa `$XDG_DATA_HOME/vaultcenter` içindedir. İki kurulumu ayrı tutmak için uygulamayı veya CLI'ı açmadan önce `VAULTCENTER_HOME` değişkenini mutlak bir yolla tanımlayın. [Yerel kasa kılavuzu](local-vault.md#recuperar-em-outro-computador) bir örnek gösterir.

## Kaynak koddan derleyin {#compilar}

Kararlı Rust'ı, Node.js 22.12 veya 22 serisinin daha yeni bir sürümünü ve [Tauri 2 ön koşullarını](https://v2.tauri.app/start/prerequisites/) kurun. Linux'ta D-Bus, WebKitGTK 4.1 ve GTK 3 geliştirme dosyalarını da kurun.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Linux x86-64 paketlerini üretmek için projenin kökünde çalıştırın. Eşleme değişkenleri, kişisel klasörünüzün yolunun ikili dosyalara yazılmasını önler.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

Çalıştırılabilir dosyalar `target/release` içinde olur. `$out` klasörü dört paketi ve `SHA256SUMS` dosyasını alır. Masaüstü uygulaması olmadan yalnızca CLI için:

```sh
cargo install --locked --path cli
```

## Kaldırın {#desinstalar}

Sistemdeki paket adı `vault-center`'dır. `sudo dnf remove vault-center` veya `sudo apt remove vault-center` ile kaldırın. `~/.local/share/vaultcenter` içindeki katalog ve anahtarlıktaki kayıt bilgisayarda kalır. Bu klasörü silmeden önce kurtarılabilir bir yedeğiniz olup olmadığını kontrol edin: yedek yoksa değerler geri gelmez.
