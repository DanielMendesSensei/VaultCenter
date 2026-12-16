---
title: Güvenlik
---

# VaultCenter güvenliği

VaultCenter'ın bağımsız bir güvenlik sertifikası yoktur. Kasaya güvenmeden önce kurtarmayı kurgusal verilerle test edin. İsteğe bağlı AWS için asgari ayrıcalıklı bir geliştirme kimliği kullanın ve hesapları, çevreleri ve ekipleri ayırın.

## Güven sınırları {#limites-de-confianca}

- Kendi sistem kullanıcınızı, ekran kilidini, disk şifrelemesini ve geçici bir AWS oturumunu kullanın. Kök hesaptan kaçının. Uygulama; işletim sistemine, kurulu ikili dosyalara, AWS profillerine ve projelerin klasörünün bütünlüğüne güvenir.
- Arayüz ve terminal, rastgele salt'lı ve en az 12 karakterlik parolalı aynı Argon2id doğrulayıcıyı kullanır. Pencere beş dakikalık hareketsizlikten sonra kilitlenir ve yanlış denemeleri sınırlar. CLI; yazma, onay, karşılaştırma ve dışa aktarma için etkileşimli kimlik doğrulama ister. Meta veriler, erişim istekleri ve zaten yetkilendirilmiş çalıştırmalar kullanılabilir kalır. Pencerenin kilitlenmesi bu izinleri iptal etmez.
- [Yerel kasada](local-vault.md) şifreleme anahtarını sistem saklar. Kullanıcıyla aynı izinlere sahip başka bir uygulama anahtarlığa, dosyalara veya AWS oturumuna erişebilir. Güvenilmeyen ajanlar için kullanıcıları ve kimlik bilgilerini ayırın ve dosya sistemine erişimi kısıtlayın. MCP protokolü ve sürecin indirgenmiş ortamı bir sandbox değildir.
- Katalog, görevlerin tam argümanları dahil, potansiyel olarak hassas meta veriler içerir. Adlara, yollara veya argümanlara asla belirteç, parola ya da ortam değeri koymayın. Yedekleri ve manifestoları da koruyun.
- MCP sunucusu yalnızca önceden onaylanmış sabit bir görevi çalıştırabilir. Ajanın terminale, AWS profiline veya kullanıcı dosyalarına bağımsız erişimi varsa bu erişimler MCP dışında da kullanılabilir kalır.
- Linux'ta [isteğe bağlı yerel program başlatıcısı](local-apps.md), varsayılan olarak 24 saatlik ya da sahibin açık tercihiyle iptale kadar süren kendi onaylarına sahiptir. Bunlar MCP araçlarını etkinleştirmez. Aynı hesabın bir süreci onaylı bir profili çağırabilir. Argüman alan bağdaştırıcılar, uygulamayı başlatmadan önce bunları doğrulamalıdır. Sabitlenmiş dosyalar, çalıştırmadan önce yol ve karma ile doğrulanır; kontrol ile yorumlayıcının dosyayı açması arasında değişmezlik garantisi yoktur.
- Her yetkilendirme; kasayı, projenin revizyonunu, çevreyi, bağlantıları, klasörü, programı, SHA-256 değerini ve argümanları tanımlar. Çekirdek, değiştirilmiş, tekrarlanmış veya beş dakikadan eski onayları atar. İzinler 1 ile 1440 dakika sürer, varsayılan 60'tır. Bir anahtarı değiştirmek bağlantıyı korur ve görevin yeni sürümü bir sonraki çalıştırmada okumasına izin verir. Klasörü veya bağlantıları değiştirmek onayı geçersiz kılar.
- Çalıştırılabilir dosyanın doğrulanması, onun yüklediği her şeyi kapsamaz. Betikleri, proje kodunu, kütüphaneleri ve bağımlılıkları inceleyin. Program ve alt süreçleri değerleri iletebilir. Bir görevi iptal etmek yeni çalıştırmaları engeller, zaten teslim edilmiş değerleri geri almaz. Linux'ta ELF ikili dosyaları doğrulanmış tanımlayıcıyla başlatılır. Betikler yine yolun bütünlüğüne bağlıdır.
- Demo, kilit açılmadan önce kullanılabilir. İçinde adlar veya başka özel veriler kullanmayın.

## Anahtar yenileme ve geçici oturumlar {#rotacao-e-sessoes-temporarias}

[Anahtar yenileme](rotation.md), yetkilendirme ve anahtarlık erişimi varsa pencere kilitliyken de sürer. Kasa; politikayı, sürümü ve dahili gizli değerler için onaylanan bağlantı kümesini doğrular. Uygun bir ad, uygulamanın bir değişimi kabul ettiğini kanıtlamaz. Tüm tüketicileri yeniden başlatmayı planlayın. Yerel yaş, kasaya yapılan son yazmadan itibaren hesaplanır; bu, özgün verilmeden sonra olabilir.

İsteğe bağlı OpenAI entegrasyonu, şifreli bir yönetici kimlik bilgisini projelerin sürümlerinin ve taşınabilir yedeğin dışında saklar. Kuruluşa geniş erişim verebilir. Mevcut en düşük ayrıcalığı kullanın ve mümkün olduğunda geçici kimlikleri tercih edin. Uygulama için verilen sürümler yedeğe girer. Başarı kayıtları yereldir ve proje ve çevre başına bir komutun çıkışını gösterir. Her iznin doğru kullanıldığını ya da bağımsız süreçlerin taşındığını kanıtlamaz. Uzak sonucu belirsiz hatalar, sağlayıcıda uzlaştırma gerektirir.

[Geçici AWS oturumu](temporary-sessions.md), IAM'deki kimliğin izinlerini devralır. Parameter Store öneki, programa verilen oturumu kısıtlamaz. Süreç ve torunları, son kullanma tarihine kadar kimlik bilgilerini kopyalayabilir. Görev için özel bir rol kullanın ve çalıştırılabilir dosyayı, yüklenen kodu ve argümanları inceleyin.

## İsteğe bağlı otomatik yedekleme {#backup-automatico-opcional}

[S3 yedek serisini](s3-backup.md) etkinleştirdiğinizde, anahtarlık kullanılabilir olduğu sürece önceki sürümler dahil tüm kasanın içeriğini okuyup şifrelemesi için yerel bir sürece yetki verirsiniz. Yetkilendirme MCP'den bağımsızdır ve iptale kadar etkin kalır. Anahtarlığa ve kullanıcının dosyalarına erişimi olan bir program, serinin türetilmiş anahtarını edinebilir.

Gönderim, Secret Service'te saklanan ayrılmış bir IAM kimlik bilgisi kullanır. Yalnızca hedef nesneye yazma izni verin ve bucket'ı özel ve sürümlü tutun. Her gönderim; hesabı ve asıl kimliği STS'te, bucket'ın sahibini, dosyanın sağlama toplamını ve S3'ün döndürdüğü sürümü doğrular. Gönderim kimlik bilgisini ele geçiren biri yeni sürümler yazabilir ve maliyet doğurabilir. Yedekleri düzenli olarak kontrol edin ve kurulumu emekliye ayırırken kimlik bilgisini IAM'de devre dışı bırakın.

## Yapay zekâ istekleri {#pedidos-da-ia}

[MCP](agents.md), yapılandırılmış proje ve çevre için oluşturma, kaydetme, içe aktarma ve bağlama isteklerini kabul eder. Hiçbir araç, girdi olarak gizli bir değer veya dosya kabul etmez. İstemci, kasanın içinde bir referans önerebilir. İstekleri, doğrulanmamış kaynaklı öneriler olarak değerlendirin. Değişkenin adını tanısanız bile her hedefi yerel pencerede kontrol edin.

- Kuyruk, tanımlayıcı, klasör, revizyon, süre, işlem ve önerilen referans dahil, SQLite'ta meta veri saklar. MCP üzerinden sorgu, tanımlayıcıyı ve aynı kasayı, projeyi ve çevreyi gerektirir. Onay makbuzu yalnızca seçilen bağlantıları içerir. Girdiler 24 saat sonra kullanılamaz hâle gelir ve kuyruğa bir sonraki erişimde temizlenir. Etkinliğin ayrı bir saklama süresi vardır.
- Bireysel içe aktarma önizlemesi ve onay; kilit açmayı, parolayı ve yerel doğrulamayı gerektirir. Çekirdek, yazmadan önce klasörün kimliğini ve revizyonu kontrol eder. Onayı reddetmek veya iptal etmek anahtar oluşturmaz. İptal edildiğinde istek, reddedilene, onaylanana veya süresi dolana kadar beklemede kalır.
- İçe aktarma, projenin içinde bir dosya gerektirir. Uygulama, dosyanın önizlemeden beri değişip değişmediğini bellekte kontrol eder. Yerel bireysel önizlemeyi yetkilendirirken en fazla 60 anahtarla karşılaştırmaya izin verirsiniz. AWS'deki önizleme yalnızca dosyanın değerlerini karşılaştırır. İçe aktarmada uygulama, seçilen yollardaki çakışmaları kontrol eder ve yazmadan sonra yeni değerleri doğrular.
- Toplu işlemde kilidi açık pencere, adları ve hedefleri göstermek için incelemeye dahil edilen projelerin dosyalarını okuyabilir. Çekirdek önerileri yerel olarak hesaplar, değerleri kasayla karşılaştırmaz. Onay, tüm seçim için parolayı ve sistem penceresini gerektirir. `dev` çevresinde en fazla 20 ayrı yerel projeyi kabul eder. Bekleyen diğer isteklerin satırları dahil, tüm satırları inceleyin. Ada göre sınıflandırma yanılabilir ve insan incelemesinin yerini almaz.
- Toplu önizlemelerin tanımlayıcıları geçici ve tek kullanımlıktır. Seçim yalnızca önizlemede sunulan hedefleri içerebilir. Çekirdek, yazmadan önce istekleri, dosyaları ve sürümleri yeniden doğrular. Yazma sırasında bir hata, önceki projeleri onaylı bırakabilir. Kalan işlemler durur. Yeniden denemeden önce proje başına sonucu ve zaten oluşturulmuş anahtarları kontrol edin.
- İstek, anahtarların yerini almaz ya da bağlantıları yönlendirmez. Dolaylı erişimi önlemek için VaultCenter, katalogdaki projelerin zaten başvurduğu eksik bir yolun bu akışla oluşturulmasını engeller. Katalogun dışındaki harici tüketicileri bilmez. Yetkilendirilmiş bir bağlantı, bir sonraki yetkili çalıştırmada anahtarı projeye sağlayabilir.
- Bekleyen istek 15 dakika sonra sona erer. Zaten başlamış bir işlem süreden sonra bitebilir. Bir kesintiden sonra uygulama yazmaları kendiliğinden tekrarlamaz. Başka bir istekte bulunmadan önce kasayı ve bağlantıları kontrol edin.
- MCP Apps kartı; isteğin tanımlayıcısını, durumunu, son kullanma tarihini ve onaydan sonra sayıyı alır. Sunucu, pencereyi işaretlemeden önce oturumu ve hedefi doğrular. Yerel sinyal yalnızca bir UUID içerir, bir dakikada sona erer ve uygulamanın kilidini asla açmaz. Pencere kuyruğu yeniden kontrol eder. Beklenmeyen her isteği güvenilmez olarak değerlendirin.

## Gerçek değerlerle işlemler {#operacoes-com-valores-reais}

- Yerel kasa AWS'ye çağrı yapmaz. Her AWS çalışma alanı bir profile, beklenen hesaba, bölgeye ve öneke bağlanır. STS ve SSM, her işlemde SDK'nın çözdüğü aynı kimlik bilgisini alır. Etkin engel, IAM izinleridir. [AWS ve IAM](aws.md) sayfasına bakın.
- Listeleme meta verileri kullanır. Değerlerin okunması; karşılaştırma, çalıştırma, dışa aktarma, geri yükleme, yazma doğrulaması ve içe aktarmada çakışma kontrolü dahil, onları gerektiren işlemlerde olur. Değerler ilgili bileşenlerin belleğinden geçer. Kütüphanelerin, işletim sisteminin veya WebView'ın yaptığı kopyaların temizleneceğinin garantisi yoktur.
- Göstermek ve kopyalamak yeniden pencerenin parolasını ister. Gösterim 15 saniyeye kadar sürer ve odak kaybedildiğinde gizlenir. Uygulama, içerik aynı kalıyorsa 30 saniye sonra ya da kilitlenirken ve çıkarken bir kopyayı temizlemeyi dener. Diğer yöneticiler geçmişi saklayabilir.
- Dışa aktarma, projenin klasöründe yeni bir düz metin dosyası oluşturur; Unix'te `0600` izinleriyle. Onu Git'in ve eşitleyicilerin dışında tutun. İçe aktarma özgün dosyayı silmez. Hedef okuyucunun tırnak ve kaçış biçimini kontrol edin. Bir değişken dosyasını asla betik olarak çalıştırmayın.
- Yerel içe aktarma, değerler kümesini tek bir işlemde yazar. Bağlantıların kaydı ayrı bir adımdır. Bu adım başarısız olursa zaten yazılmış anahtarları kontrol edin ve önizlemeyi yeniden yapın.
- SSM'de oluşturma `Overwrite=false` kullanır. Bir anahtarı değiştirmek için uygulama yazmadan önce sürümü sorgular, KMS tanımlayıcısını korur ve yazılan sürümü yeniden okuyarak doğrular. SSM atomik bir karşılaştır ve değiştir işlemi sunmaz. Eşzamanlı düzenlemelerden kaçının. Bir hatadan sonra yeniden denemeden önce geçmişe bakın. Birçok anahtarın içe aktarılması kısmen tamamlanabilir.
- Geri yükleme, parametrenin başka bir sürümünü oluşturur. Kimlik bilgisinin geçerliliği, onu verene bağlıdır. Açığa çıkma şüphesi varsa kaynakta iptal edin, bir yedek verin ve tüketicileri yeniden başlatın. 90 günlük uyarı yalnızca bir hatırlatmadır.
- Etkinlik, kasa başına son 200 olayı saklar ve sistem kullanıcısı tarafından değiştirilebilir. Bağımsız bir soruşturma için AWS hesabının denetim denetimlerini kullanın.

## Dağıtım {#distribuicao}

0.7.0 sürümünün 15/12/2026 tarihli yerel doğrulamasında `cargo audit`, `Cargo.lock` içinde `zbus_names`, `zvariant` ve `zvariant_derive` için üç bakım uyarısı kaydetti. Linux x86-64 derlemesinin bağımlılık ağacı `dbus-secret-service` kullanır ve bu üç kütüphaneyi dışlar. Platform değiştirirken veya anahtarlığın eşzamansız arka ucunu etkinleştirirken yeniden kontrol edin.

Resmî paketler yerel olarak derlenir ve test edilir. Bir etiketin ya da pull request'in yayımlanması derleme tetiklemez. `SHA256SUMS` dosyası Linux dağıtımına eşlik eder. Onu paketlerle birlikte indirin ve indirmelerin klasöründe `sha256sum --check --ignore-missing SHA256SUMS` komutunu çalıştırın. İndirilen her dosyanın adını ve sonucunu karşılaştırın.

GitHub Actions kullanılabilen bir fork sürdürenler için isteğe bağlı `checks.yml` iş akışı yalnızca elle tetiklemeyi kabul eder. Eylemleri commit'e sabitler, npm ve RustSec'i sorgular ve atılabilir bir anahtarlığı test eder. Sürümün etiketindeki elle bir çalıştırma da bir tasdik üretebilir. Yerel yayımlama bu tasdiği almaz. Kaynağı, sürüm notlarında anlatıldığı gibi kontrol edin.

Tasdikli olarak dağıtılan bir paket için dosyayı ve beklenen etiketi GitHub CLI ile kontrol edin. Alanları indirdiğiniz sürümünkilerle değiştirin.

```sh
gh attestation verify ARQUIVO --repo DanielMendesSensei/VaultCenter --source-ref refs/tags/vVERSAO --signer-workflow DanielMendesSensei/VaultCenter/.github/workflows/checks.yml
```

Tasdik edilen commit'i, kurmayı düşündüğünüz revizyonla karşılaştırın. Tek başına bir sağlama toplamı kopyanın bütünlüğünü doğrular ama onu kimin ürettiğini belirtmez.

## Sorunları bildirin {#comunicar-problemas}

Sürümü, etkiyi ve kurgusal verilerle bir yeniden üretimi anlatmak için [GitHub'ın özel güvenlik kanalını](https://github.com/DanielMendesSensei/VaultCenter/security/advisories/new) kullanın. Issue'larda anahtarları, gerçek hesap tanımlayıcılarını, yapılandırma dosyalarını, yerel veritabanlarını, tam günlükleri veya kişisel profillerin ekran görüntülerini yayımlamayın.
