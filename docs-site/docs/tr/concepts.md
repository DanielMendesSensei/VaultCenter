# Kavramlar

VaultCenter, bir `.env` dosyasında genellikle birbirine karışan üç şeyi ayırır: gizli değeri, her programın beklediği adı ve değeri kullanma iznini. Bu sayfa, uygulamada, CLI'da ve MCP'de karşınıza çıkan terimleri açıklar.

## Kasa {#cofre}

Kasa (CLI'da `-w` ile seçilen bir çalışma alanı), anahtarların durduğu yerdir. Üç türü vardır:

| Kasa | Değerler nerede durur | Ne zaman kullanılır |
| --- | --- | --- |
| **Yerel kasa** | Bu bilgisayardaki `local.sqlite3` dosyasında; sistem anahtarlığında saklanan bir anahtarla şifrelenmiş olarak | Varsayılan. Çevrimdışı çalışır. Yollar `/local/` ile başlar. |
| **AWS hesabı** | AWS Systems Manager Parameter Store içinde, `SecureString` olarak | Anahtarları bir ekiple paylaşmak için. Her AWS kasası bir profile, bir hesaba, bir bölgeye ve bir öneke bağlıdır. |
| **Demo** | Hiçbir yerde: değerler yapaydır | Uygulamayı kimlik bilgisi olmadan tanımak için. |

CLI'da `-w` verilmezse her zaman yerel kasa seçilir. Geçerli klasör hiçbir zaman kendi başına bir AWS hesabı seçmez.

## Anahtar ve sürüm {#chave-e-versao}

Anahtar, `/local/shared/model` ya da `/equipe/dev/shared/model` gibi bir yolda saklanan gizli bir değerdir. Her kayıt yeni bir sürüm (`v1`, `v2`...) oluşturur. Geçmiş önceki sürümleri tutar; geri yükleme eski bir sürümü yeni sürüm olarak kopyalar ve hiçbir şeyi silmez.

VaultCenter'da değeri değiştirmek, kaynak hizmetteki kimlik bilgisini ne yayımlar ne de iptal eder. Bu kısım sağlayıcıya bağlıdır; [Sağlayıcılar](providers.md) sayfasına bakın.

## Proje, çevre ve bağlantı {#projeto-ambiente-e-vinculo}

- **Proje**, `editor` gibi bir adla kaydedilmiş bir klasördür.
- **Çevre**, aynı projenin `dev` ve `prod` gibi yapılandırmalarını ayırır. Varsayılan `dev`'dir.
- **Bağlantı**, bir değişkenin adını bir anahtarın yoluyla ilişkilendirir, örneğin `MODEL_KEY=/local/shared/model`.

Birçok proje aynı anahtara farklı adlarla işaret edebilir. Anahtar değiştiğinde hepsi yeni sürümü bir sonraki çalıştırmada alır ve tanılama, hangilerinin önceki sürümle çalıştığını gösterir.

## Yetkilendirme {#autorizacao}

Bir yetkilendirme, tam olarak belirli bir komutun (çalıştırılabilir dosya, argümanlar ve klasör) bir proje ve çevrenin değerlerini almasına izin verir. Süresi vardır ve klasör, bağlantılar ya da çalıştırılabilir dosya değiştiğinde düşer. Çekirdek, her çalıştırmadan önce çalıştırılabilir dosyanın SHA-256 değerini kontrol eder.

Birbirinden bağımsız üç yetkilendirme yolu vardır:

| Yol | Kimin kullandığı | Nerede onaylanır |
| --- | --- | --- |
| CLI görevleri | `vaultcenter run` | Terminalde parola ve onayla, 1 ile 1440 dakika arası |
| Sabit MCP görevi | `vaultcenter_run` ile bir yapay zekâ ajanı | Aynı görevin CLI üzerinden onaylanması |
| Yerel programlar | Linux'ta `vaultcenter-app` | Terminalde inceleme, varsayılan olarak 24 saat |

## Yapay zekâ istekleri {#pedidos-da-ia}

MCP üzerinden bağlı bir ajan, anahtar oluşturmayı, kaydetmeyi, içe aktarmayı veya bağlamayı isteyebilir. İstek, uygulamadaki **Yapay zekâ istekleri** kuyruğuna girer ve 15 dakika sonra sona erer. Yerel parolanız ve sistem onayıyla onaylarsınız. Ajan yalnızca sonucu alır: onaylanan adlar ve yollar, hiçbir zaman değerler değil. [Ajanlar ve MCP](agents.md) sayfasına bakın.

## Taşınabilir yedek ve manifest {#backup-portatil-e-manifesto}

- **Taşınabilir yedek** (`.vcbackup`), yerel anahtarların tüm sürümlerini taşır ve bir kurtarma cümlesiyle korunur. Projeleri, bağlantıları ve yetkilendirmeleri taşımaz.
- **Manifest** (`vault.toml`), bir projenin yalnızca referanslarını taşır: değişken adları ve yollar, değer yok. Bağlantıları başka bir makinede yeniden oluşturmaya yarar.

## Veriler nerede durur {#onde-ficam-os-dados}

- **Yerel kasa:** her sürüm `local.sqlite3` içinde, değeri XChaCha20-Poly1305 ile şifrelenmiş olarak durur. 256 bitlik rastgele anahtar sistem anahtarlığındadır.
- **AWS:** parametreler Parameter Store'da `SecureString` olarak durur. VaultCenter, SSM'e erişmeden önce hesabı STS ile doğrular. Yeni parametreler Standard katmanını ve yazma için yapılandırılmış KMS anahtarını ya da SSM varsayılanını kullanır.
- **Bu bilgisayarda:** SQLite; ada göre profilleri, hesabı, bölgeyi, yolları, bağlantıları, gözlenen sürümleri, yetkilendirmeleri ve olayları saklar. Geçmiş, kasa başına en fazla 200 olay tutar. Linux'ta varsayılan klasör `~/.local/share/vaultcenter` yoludur.
- **Yerel parola**, pencereyi ve terminaldeki ayrıcalıklı işlemleri korur. Geçerli yetkilendirmeler, pencere kilitliyken de çalışmaya devam eder.

Yetkili bir program aldığı değişkenleri okuyabilir ve iletebilir. Açık dışa aktarma, düz metin bir dosya oluşturur. Tüm sınırlar [güvenlik modelinde](security.md) yer alır.
