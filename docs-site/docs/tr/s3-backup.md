---
title: S3'e yedekleme
---

# Linux'tan S3'e taşınabilir yedekler

Hizmet, kullanıcı oturum açıkken yerel kasayı izler. SQLite'a bir yazmadan sonra iki saniye bekler, durumu son onaylanmış gönderimle karşılaştırır ve değişiklik varsa bir kopya oluşturur. Kontrol, oturum açıldıktan sonra ve yaklaşık her beş dakikada bir de çalışır. Hızlı değişiklikler, anahtarların birkaç sürümünü içeren tek bir kopya üretebilir.

Dosya `VCBACK01` biçiminde kalır. Seriyi etkinleştirirken seçtiğiniz kopyanın aynı kurtarma cümlesini kullanın. Geri yüklemek için istediğiniz sürümü indirin ve boş bir kasada **Yedeklemeyi Geri Yükle**'yi açın. Kopya; referansları, değerleri ve sürüm geçmişini içerir. Proje manifestoları ve çalıştırma izinleri ayrı kalır. Hizmet SQLite veritabanını, kimlik doğrulama verilerini veya anahtarlık kayıtlarını AWS'ye kopyalamaz.

## İlk kurulum {#primeira-instalacao}

Bu yapılandırma isteğe bağlıdır. Yükleyici hesap, bucket veya IAM kullanıcısı oluşturmaz. Kullanıcı systemd'si ve kilidi açık Secret Service'i olan bir Linux grafik oturumunda varsayılan yerel kasayı kullanır. Makinede hizmet zaten varsa durumunu [Operasyon](#operacao-no-computador-configurado) bölümünden kontrol edin. Kurulumu mevcut yapılandırmanın üzerinde tekrarlamayın.

1. VaultCenter'da güncel bir taşınabilir kopya oluşturun ve kurtarmayı boş bir kasada doğrulayın. Cümleyi ayrı saklayın. Yapılandırma bitene kadar anahtarları düzenlemekten kaçının.
2. Hedef AWS hesabında; ACL'leri kapalı, tüm genel erişim engelleri açık, SSE-S3'lü ve [sürümlemesi etkin](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html) özel, genel amaçlı bir S3 bucket'ı hazırlayın. Sürümlemeyi ilk kez etkinleştirdikten sonra 15 dakika bekleyin. Nokta içermeyen bir ad kullanın. `portable/VaultCenter.vcbackup` nesnesi boş olmalıdır. Her kasa için farklı bir bucket kullanın.
3. Yalnızca gönderim için, özel yolu, konsol girişi, grubu veya başka izni olmayan bir IAM kullanıcısı oluşturun. Aşağıdaki `meu-bucket-de-backup` değerini seçtiğiniz adla değiştirin ve politikayı kullanıcıya atayın. Ayrılmış bir erişim anahtarı oluşturun ve onu terminale yazmaya hazır olun. Yönetici kimlik bilgisi kullanmayın.

```json
{
  "Version": "2012-10-17",
  "Statement": [{
    "Effect": "Allow",
    "Action": "s3:PutObject",
    "Resource": "arn:aws:s3:::meu-bucket-de-backup/portable/VaultCenter.vcbackup",
    "Condition": {
      "Bool": { "aws:SecureTransport": "true" },
      "StringEquals": { "s3:x-amz-server-side-encryption": "AES256" }
    }
  }]
}
```

4. Python 3.11 veya üstüne, `/usr/bin/secret-tool`, `/usr/bin/systemctl` ve `~/.local/bin/aws` içinde AWS CLI v2'ye sahip olduğunuzu kontrol edin. AWS CLI v2'yi başka bir yolda kullanıyorsanız beklenen konumda o çalıştırılabilir dosyaya bir bağlantı oluşturun. Kasanın sahibi olan aynı Linux hesabını, `sudo` olmadan kullanın.
5. RPM veya DEB kuruluysa `/usr/lib/vaultcenter` içine girin. Tam `.tar.gz` paketinde `bin/` ve `scripts/` içeren çıkarılmış klasöre girin. Aşağıdaki komutu Bash'te çalıştırın. İlk dört alan hedefi tanımlar. Hiçbiri erişim anahtarının kimliği değildir.

```bash
read -r -p 'Nome do bucket S3: ' bucket
read -r -p 'Número da conta AWS (12 dígitos): ' account
read -r -p 'Região do bucket: ' region
read -r -p 'Nome do usuário IAM exclusivo: ' uploader
read -r -p 'Caminho absoluto do backup portátil: ' backup
python3 -I -B scripts/install-portable-s3.py \
  --bucket "$bucket" --account "$account" --region "$region" \
  --user "$uploader" --backup "$backup"
```

Hedefi kontrol edin, `ATIVAR` yazın ve yerel parolayı ve kopyanın cümlesini gizli alanlara girin. Ardından yükleyicinin iki gizli alanına IAM erişim anahtarının kimliğini ve gizli anahtarını yazın. Bu değerleri komut satırına asla koymayın. İlk gönderim, kontrol edilmiş kopyanın kendisini kullanır. İzleyici, ancak S3 yazmayı onayladıktan sonra etkinleşir.

Yükleyici devam edilebileceğini belirtirse komutu aynı parametrelerle ve aynı dağıtımda `--resume` ekleyerek tekrarlayın. Nesne yerel makbuz olmadan zaten varsa yeni bir denemeden önce AWS'deki sürümü ve dosyayı kontrol edin. İlk gönderim, mevcut bir nesnenin üzerine hiçbir zaman yazmaz.

## Yetkilendirme ve sınırlar {#autorizacao-e-limites}

- Yetkilendirme yereldir ve MCP'den bağımsızdır. `vaultcenter-backup enable` komutu terminalde onayı, yerel parolayı ve zaten test edilmiş bir yedeğin cümlesini ister. Yetki vermeden önce dosyayı doğrular ve içeriğini kasayla karşılaştırır.
- Seri, yeni bir Argon2id salt'ı kullanır. VaultCenter yalnızca salt'ı ve serinin türetilmiş anahtarını saklar; ikisi sistem anahtarıyla şifrelenir ve kasanın kimliğine ve S3 hedefine bağlanır. Her dosya, rastgele 192 bitlik bir nonce ve XChaCha20-Poly1305 kullanır. Parola ve kurtarma cümlesi yapılandırmanın dışında kalır.
- Türetilmiş anahtar, o serinin otomatik kopyalarını açmaya izin verir. Yerel oturumu ve anahtarlığı koruyun. Dosyaları üreten süreç, değerlere bellekte erişmelidir. S3 entegrasyonu şifreli dosyayı alır.
- Yetkilendirme, iptal edilene kadar sürer. Yeni bir elle yedek yapmak veya yerel parolayı değiştirmek, otomatik serinin cümlesini değiştirmez. Cümleyi değiştirmek için erişimi iptal edin ve aynı kasanın güncel bir kopyasıyla yeni bir seriyi yetkilendirin. Eski sürümler, onları üreten cümleyi gerektirmeye devam eder.
- Gönderici, Secret Service'te ayrılmış bir kimlik bilgisi ve AWS CLI için mühürlenmiş anonim bir tanımlayıcı kullanır. Makinenin yönetici profilini kullanmaz. Gereken IAM yetkisi, HTTPS ve SSE-S3 AES256 ile `portable/VaultCenter.vcbackup` nesnesinde `s3:PutObject`'tir. Göndericiye okuma, listeleme veya silme izni vermeyin. Kurtarma, okuma izni olan ayrı bir giriş gerektirir.
- ACL'leri kapalı, sürümlemesi etkin ve genel erişimi engellenmiş özel bir bucket kullanın. Sistem; hesabı ve kullanıcıyı STS ile, bucket'ın beklenen sahibini, SHA-256 sağlama toplamı yanıtını ve sürüm tanımlayıcısını doğrular. Yerel dosya ve makbuz yalnızca S3'ün onayından sonra güncellenir. Kaybolan bir yanıt, yeniden gönderimde yeni bir sürüme yol açabilir.
- Sürümleme önceki nesilleri korur. Yönetici yetkisi olan biri yine de onları kaldırabilir. Hizmet Object Lock kullanmaz ve süre sonu ya da otomatik silme belirlemez.

## Yapılandırılmış bilgisayarda operasyon {#operacao-no-computador-configurado}

`vaultcenter-backup` yardımcı komutu Linux'ta ayrı derlenir. Hizmetin kurulumu isteğe bağlı ve yereldir. Varsayılan uygulama bir AWS hesabını etkinleştirmez veya bulutta kaynak oluşturmaz.

| Bileşen | Konum |
| --- | --- |
| Yetkilendirme komutu | `~/.local/bin/vaultcenter-backup` |
| Üretici ve gönderici | `~/.local/libexec/vaultcenter-backup` ve `~/.local/libexec/vaultcenter-s3.py` |
| Özel yapılandırma | `~/.config/vaultcenter-s3/config.json` |
| Son onaylanan kopya | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| S3 makbuzu | `~/.local/state/vaultcenter-s3/latest.json` |
| Kullanıcı birimleri | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

Makbuz; UTC tarihini, sayıları, S3 sürüm tanımlayıcısını, hedefi ve şifreli dosyanın özetini kaydeder. `~/.local/state/vaultcenter-s3/pending` işaretçisi, son denemenin başarısız olduğunu gösterir. Oturum açıkken hizmet, bir hata bildirimini saatte en fazla bir kez gösterir. Değişmemiş bir kopya AWS'ye trafik üretmez.

İzleyiciyi ve son denemeleri kontrol etmek için şunu kullanın

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

Gönderimleri duraklatmak için şunu kullanın

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

Yetkilendirme hâlâ geçerliyken devam etmek için şunu kullanın

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

Seriyi iptal etmek için gönderimleri duraklatın ve yerel terminalde `vaultcenter-backup revoke` komutunu çalıştırın. Komut şifreli yetkilendirmeyi kaldırır. Önceki yedekler kalır. Makineyi kesin olarak devreden çıkarırken ayrılmış kimlik bilgisini IAM'de de devre dışı bırakın ve Secret Service kaydını silin. Yerel erişimi iptal etmek ağ kimlik bilgilerini geçersiz kılmaz.

## Yalıtılmış test {#teste-isolado}

Test, bellekte geçici bir klasör, başka bir anahtarlık ve ağ bağlantısı olmayan bir S3 API simülasyonu kullanır. Linux, Bubblewrap, GNOME Secret Service, D-Bus, Python 3 ve pexpect gerektirir.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
