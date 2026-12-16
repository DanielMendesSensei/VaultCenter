---
title: Anahtar yenileme ve uyarılar
---

# Yerel kasada anahtar yenileme ve uyarılar

Güncelleme mevcut anahtarları korur. **Hiçbir otomatik değişim etkin gelmez.** VaultCenter, yerel anahtarların yaşını gösterir ve her referans için bir politika seçmenize izin verir. Parameter Store bağlantısı tek başına, kimlik bilgisi vermek veya iptal etmek için yetki vermez.

## Son kullanma tarihlerini izleyin {#acompanhar-vencimentos}

1. İstediğiniz anahtarda **Yerel kasa → Anahtarlar → Anahtar yenileme ve uyarılar** yolunu açın. Yolu, sürümü ve bağlı uygulamaları kontrol edin.
2. Zamanlamayı etkinleştirin ve dış hizmetlerin verdiği kimlik bilgileri için hatırlatıcıyı kullanın. 1 ile 365 gün arasında bir aralık ve aralıktan kısa bir ön bildirim süresi belirleyin. Geçerli sürümün sağlayıcıdaki son kullanma tarihini de girebilirsiniz.
3. Revizyonu kontrol edin, yerel parolayı yazın ve yerel onayı kabul edin. Politika geçmişi, tarih, sonuç ve sürümlerle en son 50 olayı gösterir. Değer geçmişi ayrı tutulur.

Sonraki uyarı, yerel sürümün yaşı ile girilen tarih arasından önce gelen süreyi dikkate alır. Yaş hesabı yerel kayıttan başlar; bu, verilmeden sonra olmuş olabilir. Girilen son kullanma tarihi, yerel saat diliminde günün sonuna kadar geçerlidir ve sürüm değiştiğinde geçerliliğini yitirir. Daha erken sona erebilecek bir kimlik bilgisini değiştirmek için son günü beklemeyin. Ekran ayrıca politikası olmayan referansları 83. günden itibaren işaretler ve 90. günde inceleme önerir. Bu bir yaş uyarısıdır; değerler silinmez veya değiştirilmez.

## Dahili kullanım için bir gizli değer üretin {#gerar-um-segredo-de-uso-interno}

**Yeni bir dahili gizli değer oluştur** seçeneğini yalnızca entegrasyonun tüm tarafları aynı referansı okuyorsa ve onları eşgüdümlü biçimde yeniden başlatabiliyorsanız kullanın. Yolun son bileşeni `internal_service_token`, `internal_token`, `internal_shared_secret`, `local_service_token` veya `landing_bff_service_token` olmalıdır. Ad yalnızca ilk süzgeçtir. Programın gerektirdiği amacı ve biçimi kontrol edin.

Seçenek, 64 onaltılık karakterle gösterilen 32 rastgele bayt üretir. Kasa geçerli sürümü doğrular, adayı yazar, değeri okur ve aynı işlemde karşılaştırır. Bir hata yazmayı iptal eder. İnceleme; bağlı projeleri, çevreleri ve değişkenleri içerir. Sürümdeki veya bağlantılardaki değişiklikler yeni bir inceleme gerektirir. Değişimi öne almak için zaten onaylı bir üretim politikasında **Anahtarı şimdi yenile**'yi kullanın.

**Tüketicileri yeniden başlatın.** Mevcut süreçler eski ortamı korur. Yerel doğrulama yazmayı korur ama dış hizmetleri test etmez. Sürümler arasında bir geçişi tolere etmeyen bir entegrasyonu otomatikleştirmekten kaçının. JWT, veri şifreleme, webhook'lar, veritabanları ve üçüncü tarafların parolaları için hatırlatıcıları ve veren tarafın prosedürünü kullanın.

## Hizmet hesabıyla OpenAI {#openai-com-conta-de-servico}

Bu entegrasyon isteğe bağlıdır ve bir OpenAI projesinde ayrılmış bir hizmet hesabı gerektirir. Ortamınız kalıcı bir yönetici kimlik bilgisinden vazgeçebiliyorsa [kimlik federasyonunu](https://developers.openai.com/api/docs/guides/workload-identity-federation) tercih edin. VaultCenter 0.7.0, yeni bir referans oluşturmak için [Admin API](https://developers.openai.com/api/docs/guides/api-keys)'yi kullanır. Kişisel veya mevcut anahtarları benimsemez. Etkinleştirmeden önce kuruluşun izinlerini ve geçerlilik sınırlarını kontrol edin.

Örnek kurgusal tanımlayıcılar kullanır ve yalnızca modellerin okunmasına izin verir. Gerçek bir uygulama için gereken kapsamları inceleyin ve her ek izin için `--scope` seçeneğini tekrarlayın. Hesabın rolü ve anahtar `api.model.read` iznine izin vermelidir. Yönetici kimlik bilgisini asla argümanlara, proje dosyalarına veya sohbete koymayın.

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. Planı yerel terminalde kontrol edin. `ATIVAR` ve kasanın parolasıyla onay, ilk vermeyi hemen ve sonraki değişimleri yetkilendirir. Yönetici anahtarını yalnızca gizli alana girin. Bu kurulumda şifreli tutulur ve bağlantıların, MCP'nin ve taşınabilir yedeğin dışında kalır.
2. İstemci, geçerlilik süresinin onaylanmasını ister; projeyi, sahibi ve durumu doğrular ve modelleri listeleyerek kimlik doğrulamayı sınar. Bu sorgu çıkarım yürütmez. Sağlayıcı, yanıtta kapsamları atlayabilir. Bir erişim politikasını değiştirmeden önce panelde izinleri de gözden geçirin.
3. Uygulamada `/local/managed/openai/exemplo` yolunu bağlayın. Entegrasyonu gerçekten çalıştıran her proje ve çevrede yetkili bir komutu test edin. Yerel başlatıcıda tüm bağlantıları alan bir doğrulama kullanın. İlk döngü en az bir bağlantıyı ve geçerli sürümle başarı kayıtlarını bekler.
4. Süre dolduğunda VaultCenter başka bir sürüm verir, doğrular ve yazar. Önceki sürüm beklemede kalır. Doğrulamaları bitirmeden önce diğer süreçleri yeniden başlatın. **Proje ve çevre başına sıfır çıkışlı bir komut, tüm süreçlerin geçtiğini kanıtlamaz.** Önceki anahtarın, yalnızca VaultCenter'ın ürettiği anahtarın iptalinden önce kimlik doğrulama ve bağlantılar yeniden kontrol edilir.
5. Bilgisayar kapalı kalsa, ağ başarısız olsa, anahtarlık kilitli olsa ya da bir tüketici beklemede kalsa bile sağlayıcıdaki son kullanma tarihi geçerliliğini sürdürür. Aralıktan uzun, testler için yeterli payı olan bir geçerlilik süresi seçin. Önceki değişim beklemedeyken başka bir verme yapılmaz.

### Bir hatayı durdurun veya uzlaştırın {#interromper-ou-reconciliar-uma-falha}

Sağlayıcı bir vermeyi ya da silmeyi doğrulamazsa otomasyon, o işlemin yeni denemelerini durdurur. Panelde hizmet hesabını ve `VaultCenter-<alias>-v<N>` adını kontrol edin. Eksik bir yanıt, bir anahtarın oluşturulduğu anlamına gelebilir. Kimlik bilgilerini çıkarmadan önce hangi sürümün kullanımda olduğunu belirleyin. Bir vermeyi asla körü körüne tekrarlamayın.

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

Devre dışı bırakma, onay ve parola gerektirir. Yerel yönetici yetkisini kaldırır ve verilmiş anahtarları korur. Devre dışı bıraktıktan sonra yeniden başlamak için sağlayıcıyı inceleyin, başka bir takma ad kullanın ve bağlantıları taşıyın. Bir yedeği başka bir kurulumda kurtardıktan sonra şifreli geçmiş, önceki makinenin politikalarını veya yetkilendirmelerini içe aktarmadan kullanılabilir kalır.

## Zamanlayıcı ne zaman çalışır {#quando-o-agendador-roda}

Masaüstü açıkken zamanlayıcı politikaları başlangıçta, sonra her 15 dakikada bir sorgular. Pencere kilitli olabilir. Oturumun anahtarlığı kullanılabilir olmalıdır. Uygulamayı kapatmak bu zamanlayıcıyı durdurur. Linux'ta isteğe bağlı kullanıcı zamanlayıcısı, masaüstü kapalıyken bile saatte bir kontrol eder. Güncelleme hiçbir zamanlayıcı kurmaz veya açmaz.

`vaultcenter-rotate tick --notify` komutu, vadesi gelmiş yetkili eylemleri işler. **Gerçek değişimler yapabilir.** Çıktı yalnızca sayıları içerir. İsteğe bağlı bildirimler `/usr/bin/notify-send` kullanır. İki çalıştırma biçimi, eşzamanlı döngüleri önlemek için aynı kilidi kullanır.

İsteğe bağlı zamanlayıcıyı RPM veya DEB paketinin dosyalarıyla kurmak için birimleri etkinleştirmeden önce içeriklerini kontrol edin. Taşınabilir pakette ilk satırı çıkarılan klasörle değiştirin. `~/.local/bin` içinde aynı adlı bir çalıştırılabilir dosya zaten varsa onu değiştirmeden önce kaynağını doğrulayın.

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

Zamanlayıcıyı durdurmak için `systemctl --user disable --now vaultcenter-rotate.timer` komutunu çalıştırın. Masaüstünden çalışmayı durdurmak için her anahtarın politikasını da devre dışı bırakın. Dağıtılan zamanlayıcı, Linux'ta varsayılan veri klasörünü varsayar.

[Geçici AWS oturumları](temporary-sessions.md), [sağlayıcıya göre yetenekler](providers.md) ve [güvenlik sınırları](security.md) sayfalarına da bakın.
