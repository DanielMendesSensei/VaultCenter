---
title: Terminal
---

# Terminalde VaultCenter

`vaultcenter` ikili dosyası, masaüstü uygulamasıyla aynı kataloğu, parolayı ve bağlantıları kullanır. `-w` verilmezse hedef yerel kasadır. Korumalı işlemlerde parola, terminalde yankısız okunur. İlk korumalı kullanım parolayı yapılandırmanıza izin verir. Meta veriler ve geçerli yetkilendirmesi olan görevlerin çalıştırılması, pencere kilitliyken de kullanılabilir.

Tam paket iki isteğe bağlı program içerir. Önceden onaylanmış politikaları işlemek ve bir OpenAI hizmet hesabını yönetmek için [`vaultcenter-rotate`](rotation.md) kullanın. Bir görevi geçici AWS kimlik bilgileriyle yetkilendirmek için [`vaultcenter-session`](temporary-sessions.md) kullanın. RPM ve DEB paketlerinde bu programlar `/usr/lib/vaultcenter/bin` içindedir.

## Yerel kasa {#cofre-local}

Projenin klasöründe çalıştırın. Kopya, yerel anahtarların tüm sürümlerini içerir. Projenin dışında yeni bir dosya seçin.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

Kasası boş bir kurulumda `vaultcenter recover "$HOME/VaultCenter.vcbackup"` kullanın. Bilgisayar değiştirmeden önce [kurtarma kılavuzuna](local-vault.md) bakın.

## AWS hesabı olmadan test {#teste-sem-conta-aws}

Deponun kökünde CLI'ı kararlı Rust ile kurun.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

`demo` profili yalnızca kurgusal sürümleri ve verileri saklar. `simular` komutu, süreç başlatmadan tüketilen sürümü günceller. Demo, `save` girdisini yok sayar ve gizli değer dosyalarının okunmasını ve dışa aktarılmasını reddeder.

Her komut `--help` kabul eder. Sonuç başına bir JSON satırı için `--json` kullanın. Varsayılan çevre `dev`'dir. AWS hesaplarını ve demoyu `-w` ile, projeyi `-p` ile açıkça seçin. Geçerli dizin hiçbir zaman kendi başına bir hesap belirlemez.

## Bir hesap bağlayın {#conectar-uma-conta}

Sonraki örnekler kurgusal adlar kullanır. AWS CLI v2'de, önekiniz için asgari izinlere sahip bir profil yapılandırın. IAM Identity Center ile `--sso` kullanın. Profil `aws login` kullanıyorsa bu seçeneği kaldırın. `ACCOUNT_ID` değişkenini beklenen hesabın 12 hanesiyle tanımlayın ve bağlanmadan önce `identify` sonucuyla karşılaştırın.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter kimliği STS'te doğrular ve referansları seçilen önekle sınırlar. AWS profili ve IAM politikası da bu ayrımı izlemelidir. Kişisel hesaplar, şirketler ve farklı erişim düzeyleri gerektiren çevreler için farklı çalışma alanları kullanın.

## Bir anahtar oluşturun ve paylaşın {#criar-e-compartilhar-uma-chave}

`save` komutu değeri yankısız ister. Gizli değeri argümanlara koymayın. `--stdin` ile değeri, başka bir sürecin özel bir kanalından doğrudan verin. Okuyucu sondaki satır sonunu atar ve 4096 bayta kadar kabul eder. Yol zaten varsa normal bir oluşturma başarısız olur.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

Her projenin klasöründe, çevre başına bir kez `init` kullanın. Aşağıda ilk blok düzenleyicinin klasörü, ikincisi dizinleyicinin klasörü için geçerlidir.

```sh
vaultcenter -w equipe -p editor init
vaultcenter -w equipe -p editor bind MODEL_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p editor doctor
```

```sh
vaultcenter -w equipe -p indexador init
vaultcenter -w equipe -p indexador bind API_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p indexador doctor
```

Uygulamalar aynı parametre için farklı adlar kullanabilir. `bind` referansları birleştirir. Mevcut bir bağlantının yolunu değiştirmek için kaynağı inceleyin ve `bind --replace NOME=/caminho` kullanın. Yalnızca yerel bağlantıyı kaldırmak için `unbind NOME` kullanın. Klasörde veya bağlantılarda yapılan bir değişiklik, o çevrenin çalıştırma yetkilendirmelerini geçersiz kılar.

Farklı yollara zaten kaydedilmiş yinelenenleri incelemek için `vaultcenter -w equipe compare --confirm` kullanın. Onay, o hesapta bağlı en fazla 60 parametrenin şifresi çözülmüş hâlde okunmasına izin verir. Karşılaştırma bellekte yapılır ve yalnızca eşit yol gruplarını döndürür. Hiçbir referans kendiliğinden değiştirilmez.

## İçe ve dışa aktarma {#importar-e-exportar}

Projenin kökünde yerel dosya adlarını listelemek için `scan`, önizlemeyi okumak için `--apply` olmadan `import` kullanın. Adları, hassas veri belirtilerini ve yinelenenleri inceleyin. Ada göre sınıflandırma, incelemeye yardımcı olur.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- Okuyucu, `.env`, `.env.sufixo` ve `nome.env` biçimlerinde, en fazla 1 MiB ve 512 değişkenli, normal UTF-8 dosyaları kabul eder. İçe aktarma, projenin içindeki bir dosyayı gerektirir. Kabuk çalıştırma ya da değişken genişletme yoktur.
- Birkaç değişken seçmek için `--map` seçeneğini tekrarlayın. `--apply` ile CLI dosyayı yeniden okur, yazma sırasında bu okumanın tutarlılığını kontrol eder ve o çalıştırmada bulunan değerleri kullanır. Önceki bir önizleme, dosyanın sürümünü ayırmaz.
- Hedefte aynı bir değer yeniden kullanılabilir. Farklı bir değer, içe aktarmayı engeller. Birkaç oluşturmanın ortasındaki bir ağ hatası, parametrelerin bir kısmını SSM'de bırakabilir. Tekrarlamadan önce `list` ve `audit` komutlarını kontrol edin. Özgün dosya dokunulmadan kalır.
- Yalnızca program diskte veri gerektiriyorsa dışa aktarın. `vaultcenter -w equipe -p editor export .env.local --confirm`, projenin klasöründe yeni bir düz metin dosyası oluşturur; Unix'te `0600` kipiyle. Mevcut dosyaların üzerine yazılmaz. Dizinin izinlerini ve Git'in dışlama kurallarını kontrol edin.

## Yetkilendirin ve çalıştırın {#autorizar-e-executar}

Çalıştırılabilir dosyayı, dizini, betikleri ve bağımlılıkları inceleyin. Mümkün olduğunda mutlak yol kullanın. Bir paket yöneticisini onaylamak, başlattığı koda da erişim verir. Argümanlar yerel kaydın bir parçasıdır ve asla gizli değer içermemelidir.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

Onay, parolayı ve terminalde bir doğrulamayı ister. Varsayılan olarak 60 dakika, 1 ile 1440 dakika arasında geçerlidir. Çağrı, `--` sonrasındaki komutu ve argümanları tam olarak tekrarlamalıdır. Çekirdek revizyonu, klasörü, bağlantıları ve çalıştırılabilir dosyanın SHA-256 değerini kontrol eder. Bir yorumlayıcının yüklediği betikler ve bağımlılıklar sizin sorumluluğunuzda kalır.

Üç akış da etkileşimli bir terminale bağlıysa program bu terminali alır. Herhangi bir akış yönlendirilmişse [ajanların](agents.md) girdisiz ve çıktısız, beş dakika sınırlı kısıtlı kipi geçerli olur. `run` komutu, program 0 ile 255 arasında bir çıkış kodu verdiğinde onu döndürür.

## Anahtarı değiştirin ve tüketicileri bulun {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

Geçmişteki gerçek numaraları kullanın. Geri yükleme SSM'de yeni bir sürüm oluşturur. Hizmet, kontrol ile yazma arasında atomik koşullu bir değişim sağlamaz. Bir uyuşmazlık veya hata olursa tekrarlamadan önce geçmişe bakın. Parametreyi güncellemek, dış sağlayıcıda kimlik bilgisini ne oluşturur ne de iptal eder.

Tanılama, kullanılabilir parametreleri VaultCenter'ın kaydettiği son çalıştırmayla karşılaştırır. Yeni bir anahtar programa yalnızca bir sonraki başlatmada ulaşır. `doctor`, her şey güncelse 0, eksik adlar veya eski sürümler varsa 2, sorgu başarısız olursa 1 ile çıkar.

## Yalnızca referansları taşıyın {#transportar-apenas-referencias}

Geçerli klasörde yeni bir `vault.toml` oluşturmak için `vaultcenter -w equipe -p editor manifest write` komutunu çalıştırın. Manifest, projenin kayıtlı çevrelerini içerir. Tek çevreli bir proje için dosya şöyle olabilir.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

Dosyayı paylaşmadan önce adların ve yolların hassasiyetini kontrol edin. Değerleri, yerel çalıştırma yollarını veya yetkilendirmeleri içermez. Başka bir makinede çalışma alanını kaydedin, projenin klasörüne girin ve kontrolü yapın.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

İkinci satır, **o çevrenin** yerel bağlantılarını, o anda dosyada bulunanlarla değiştirir. Hiçbir komut manifesti kendiliğinden okumaz. Çalıştırmayı yetkilendirmeden önce görevi yeniden inceleyin.

## Komut başvurusu {#referencia-de-comandos}

Tüm komutlar için geçerli seçenekler:

| Seçenek | Etki |
| --- | --- |
| `-w`, `--workspace` | Kasayı seçer. Verilmezse yerel kasa geçerlidir. AWS ve demo için seçim her zaman açıktır. |
| `-p`, `--project` | VaultCenter'da kayıtlı proje. |
| `-e`, `--env` | Projenin çevresi. Varsayılan `dev`'dir. |
| `--json` | Betikler için sonuç başına bir JSON satırı. |

| Komut | Ne yapar |
| --- | --- |
| `demo` | AWS'ye erişmeden yalıtılmış demoyu hazırlar. |
| `profiles` | Yerel AWS CLI profillerini listeler. |
| `login --profile P --region R [--sso]` | Profilin kimlik doğrulamasını tarayıcıda açar. |
| `identify --profile P --region R` | Profilin hesabını STS ile doğrular. |
| `workspaces` | Kayıtlı kasaları listeler. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | Oturumu doğruladıktan sonra `-w` kasasını bir hesaba, bölgeye ve öneke bağlar. |
| `list` | Yalnızca anahtarların meta verilerini listeler. |
| `compare --confirm` | Bellekte en fazla 60 bağlı anahtarı karşılaştırır ve yalnızca yinelenen yolları gösterir. |
| `save CAMINHO [--expected-version N] [--stdin]` | Bir anahtar oluşturur veya yeni bir sürüm kaydeder. Değeri yankısız okur. |
| `history CAMINHO` | Sürümleri değerler olmadan listeler. |
| `restore CAMINHO --version N --expected-version M --confirm` | Eski bir sürümü yeni sürüm olarak kopyalar. |
| `projects` | Projeleri ve bağlantıları listeler. |
| `init` | Geçerli klasörü `-w`, `-p` ve `-e` için kaydeder. |
| `bind NOME=/caminho... [--replace]` | Bağlantı ekler. Değişiklikler, çevrenin yetkilendirmelerini iptal eder. |
| `unbind NOME...` | Anahtarı silmeden yerel bağlantıyı kaldırır. |
| `manifest write` / `manifest apply [--confirm]` | Geçerli klasörün `vault.toml` dosyasını yazar veya uygular. |
| `scan` | Geçerli klasördeki `.env` dosyalarını açmadan listeler. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | İçe aktarma önizlemesini gösterir. Yalnızca `--map` ve `--apply` ile yazar. |
| `doctor` | Eksik adları ve eski sürümleri gösterir. Bekleyen sorun varsa 2 ile çıkar. |
| `export ARQUIVO --confirm` | Değerleri, kısıtlı izinle yeni bir dosyaya düz metin olarak yazar. |
| `backup ARQUIVO` | Yerel kasanın tüm sürümlerinin şifreli bir kopyasını oluşturur. |
| `recover ARQUIVO` | Bir kopyayı boş bir yerel kasaya geri yükler. |
| `approve [--ttl-minutes N] -- COMANDO...` | Tam olarak bir komutu yetkilendirir, 1 ile 1440 dakika arası (varsayılan 60). |
| `revoke -- COMANDO...` | Tam olarak bir komutun yetkilendirmesini iptal eder. |
| `run -- COMANDO...` | Yetkilendirilmiş bir görevi çalıştırır. |
| `audit` | Yerel olayları değerler olmadan gösterir. |
| `request NOME` | Yerel etkinliğe bir istek kaydeder; erişim vermez. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | MCP sunucusunu stdio üzerinden başlatır. [Ajanlar ve MCP](agents.md) sayfasına bakın. |

Her komut, seçeneklerin tam açıklamasıyla `--help` kabul eder.
