# Sürümler

VaultCenter anlamsal sürümleme kullanır. Yayımlanan her sürümün paketleri, `SHA256SUMS` dosyasıyla birlikte [GitHub sürümler sayfasındadır](https://github.com/DanielMendesSensei/VaultCenter/releases). 0.7.3 ve 0.7.2, 17/12/2026'da, 0.7.1 ise 16/12/2026'da çıktı; aşağıdaki diğer sürümler 15/12/2026'da çıktı.

## 0.7.3 {#0-7-3}

Uygulama mesajlarının gözden geçirilmesi.

- Arayüz mesajları 20 dilde gözden geçirildi. Başka anlamda kelimeler, orijinalin tersini söyleyen cümleler ve ilgili dil çeşidi yerine komşu standart dilde yazılmış bölümler vardı.
- Bu belgelerin sayfaları 16 dilde yeni etiketlere uyarlandı.

Çeviriler henüz ana dili konuşan kişiler tarafından incelenmedi.

## 0.7.2 {#0-7-2}

Uygulama ve MCP App dilleri.

- MCP App kartı artık uygulamanın 50 dilinde görünüyor. Yapay zekâ istemcisinin dilini izliyor ve gereken dillerde sağdan sola yazılıyor.
- Arayüz etiketleri 46 dilde düzeltildi. Makine çevirisinden gelen, başka anlamda kelimeler vardı; aynı kavramın da iki ya da üç adı vardı.
- Proje alanındaki örnek, `aws login` komutu, `desktop.phc` dosyası ve sürüm numarası artık çevrilmiyor.

Çeviriler henüz ana dili konuşan kişiler tarafından incelenmedi. Kart `vaultcenter` içinde gelir. Güncelledikten sonra, MCP sürecinin yeni sürümü yüklemesi için yapay zekâ istemcisini yeniden başlatın.

## 0.7.1 {#0-7-1}

MCP App düzeltmesi.

- İnceleme kartı Claude ve Codex'te yeniden çalışıyor. 0.6.0 ve 0.7.0 sürümlerinde istemci, kartın betiğini engelliyordu, çünkü güvenlik politikasındaki (CSP) karma değeri güncel değildi.
- Kartın adı artık MCP App ve uygulamanın tasarım sistemini izliyor.
- Yeni bir test, betiğin karmasını CSP ve yayımlanan sürümle karşılaştırır; böylece hata geri dönmez.

Kart `vaultcenter` içinde gelir. Güncelledikten sonra, MCP sürecinin yeni sürümü yüklemesi için yapay zekâ istemcisini yeniden başlatın.

## 0.7.0 {#0-7-0}

Anahtar yenileme ve geçici kimlik bilgileri.

- **Yerel kasa → Anahtarlar → Anahtar yenileme ve uyarılar** altında anahtar başına son kullanma uyarıları ve geçmiş.
- Anahtar başına onaylanmış politikayla, uyumlu dahili gizli değerlerin periyodik üretimi.
- OpenAI hizmet hesaplarının yeni anahtarları için isteğe bağlı anahtar yenileme.
- `vaultcenter-session`: terminalde onaylanmış bir program için 15 ile 60 dakikalık AWS STS oturumları.
- [Sağlayıcıya göre yetenekler](providers.md) matrisi.

Anahtar yenileme ve oturum yetkilendirmeleri, MCP dışında yerel onay gerektirir. İçe aktarılan anahtarlar yalnızca hatırlatmalarla devam eder.

## 0.6.0 {#0-6-0}

S3'e otomatik yedekleme.

- Kasada her değişiklikte yeni bir şifreli kopya gönderen, Linux için isteğe bağlı hizmet.
- Hizmetin yükleyicisi artık RPM, DEB ve tam paketle birlikte geliyor.
- Düzeltme: uzun yollar artık anahtar ve proje satırlarını taşırmıyor.

## 0.5.0 {#0-5-0}

Sohbet üzerinden ve toplu inceleme.

- İncelemeyi uygulamada açan ve isteğin durumunu ve süresini değer göstermeden izleyen MCP App kartı.
- Tek parola ve onayla en fazla 20 geliştirme projesinin toplu incelemesi.
- `vaultcenter-app`: MCP'den ayrı, Linux'ta yerel programların yetkilendirmesi.

## 0.4.0 {#0-4-0}

Diller ve klasöre göre projeler.

- Ağ olmadan değiştirilebilen, 50 dilde arayüz.
- Sürümü, lisansı ve kaynak kodu gösteren **Ayarlar → VaultCenter hakkında**.
- Aynı MCP istemcisini birçok klasörde kullanmak için, uygulamada onaylanan kayıtlı özel proje haritası.

## 0.3.0 {#0-3-0}

Yapay zekâ istekleri.

- **Yapay zekâ istekleri** kuyruğu: ajan oluşturmayı, kaydetmeyi, içe aktarmayı veya bağlamayı ister, siz parolanız ve sistem onayıyla onaylarsınız.
- İsteklerin süresi 15 dakika sonra dolar. Bağlamaları değiştirmek, o ortamın yetkilendirmelerini iptal eder.

## 0.2.0 {#0-2-0}

Varsayılan olarak yerel kasa. Dahili sürüm, yayımlanmış paketi yok.

- Anahtarı sistem anahtarlığında olan şifreli yerel kasa. AWS isteğe bağlı oldu.
- Bir kurtarma cümlesiyle korunan taşınabilir yedek.
- Gerçek programların eski yetkilendirmelerinin süresi, geçişte doldu.

## 0.1.0 {#0-1-0}

İlk sürüm: projelerin gizli değerlerini AWS Parameter Store'da düzenlemek için Rust ve Tauri ile masaüstü uygulaması, CLI ve MCP sunucusu.
