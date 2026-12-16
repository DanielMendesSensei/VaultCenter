---
title: Yerel kasa
---

# Yerel kasa ve kurtarma

Linux'ta geliştirme programlarını bağlamak için [yerel uygulama yetkilendirmelerine](local-apps.md) bakın.

## İlk açılış {#primeira-abertura}

VaultCenter'ı grafik oturumunuzda açın. En az 12 karakterlik yerel parola, kilit açmayı ve korumalı işlemleri denetler. İşletim sistemi, her kurulum için rastgele bir şifreleme anahtarı saklar. Uygulama kayıt, sunucu veya AWS profili gerektirmez. Kasaya ilk erişim, oturumun anahtarlığının kilidini açmanızı isteyebilir.

| Sistem | Anahtarlık hizmeti | Doğrulama |
| --- | --- | --- |
| Linux | D-Bus oturumu üzerinden Secret Service, örneğin GNOME Keyring | Fedora'da test edildi |
| macOS | Keychain | Entegrasyon yapılandırıldı, yerel test bekliyor |
| Windows | Kimlik Bilgisi Yöneticisi | Entegrasyon yapılandırıldı, yerel test bekliyor |

Anahtarlık kullanılamıyorsa grafik oturumdaki girişi kontrol edin, anahtarlığın kilidini açın ve yeniden deneyin. Uygulama, değerleri korumasız kaydetmeyi reddeder. Anahtarlığın özgün kaydı kaybolduysa eski klasörü koruyun ve başka bir kurulumda bir yedek kullanın. Kataloğu silmek veya uygulamayı yeniden kurmak anahtarı geri getirmez.

## Bir kopya oluşturun {#criar-uma-copia}

1. **Yerel kasa**'yı seçin ve **Ayarlar → Yedek Yap** yolunu açın.
2. Yerel parolayı onaylayın. En az 16 karakterlik, uzun ve benzersiz bir kurtarma cümlesi seçin ve onaylayın.
3. `.vcbackup` uzantılı yeni bir dosya seçin. Kopyayı başka bir aygıtta, cümleyi ise ayrı bir yerde saklayın. Anahtarları değiştirdikten sonra kopyayı güncelleyin.
4. Test etmek için kopyayı boş bir kasada kurtarın. Anahtar sayısını ve sürümleri geçmişten kontrol edin.

Dosya, tüm yerel sürümlerin yollarını, değerlerini, sürüm numaralarını ve tarihlerini içerir. AWS profilleri, SSM parametreleri, sistem anahtarı, parola doğrulayıcı, olaylar, klasörler, projeler, bağlantılar ve yetkilendirilmiş komutlar yedeğin dışında kalır. Bağlantıları da taşımanız gerekiyorsa [referans manifestosunu](cli.md#transportar-apenas-referencias) kullanın. Komutları yeniden yetkilendirmeden önce her projeyi inceleyin.

## Başka bir bilgisayarda kurtarın {#recuperar-em-outro-computador}

Yeni kurulumun parolasını yapılandırın. Boş yerel kasa ekranında **Yedeklemeyi Geri Yükle**'yi seçin. Bu kurulumun parolasını ve kopyayı koruyan cümleyi yazın. Dosyayı seçin ve onaylayın. Geri yükleme, dosyanın özgünlüğünü kontrol eder, tüm sürümleri hedefin anahtarıyla yeniden şifreler ve kümeyi tek bir işlemde yazar. Yanlış cümle, hasarlı dosya veya anahtar içeren bir kasa işlemi durdurur.

Özgün bilgisayar anahtarlığa erişimini yitirdiyse eski dosyaları koruyun. Onların üzerine yazmadan başka bir kurulum açmak mümkündür. Linux'ta yeni bir dizin seçin ve bu kuruluma dönerken her zaman aynı mutlak yolu kullanın.

```sh
install -d -m 700 "$HOME/.local/share/vaultcenter-recovery"
VAULTCENTER_HOME="$HOME/.local/share/vaultcenter-recovery" vaultcenter-desktop
```

VaultCenter parolası, veritabanı dosyası veya cümlesiz bir kopya, değerleri kurtarmaya yetmez. Şifreli olsa bile yedeği yayımlamayın.

## Linux'ta otomatik kopyalar {#copias-automaticas-no-linux}

[İsteğe bağlı S3 hizmeti](s3-backup.md), serinin aynı cümlesiyle kurtarılabilen kopyalar üretir. Etkinleştirme; güncel bir kopya, yerel parola ve terminalde bağımsız bir yetkilendirme gerektirir. Hizmetin ayrıca kurulması ve yapılandırılması gerekir.

## 0.1 sürümünden güncelleme {#atualizar-da-versao-0-1}

Uygulama hesap kayıtlarını, projeleri, referansları ve parolayı korur. Yerel kasa boş başlar. `local` zaten bir AWS hesabının adıysa uygulama, `local-2` gibi sıradaki boş adı seçer. CLI'da `-w` verilmemesi her zaman aygıtın kasasını seçer. Yerel yollar `/local/` ile başlar.

Kataloğun ilk açılışı, gerçek komutların eski onaylarını kaldırır ve geçmişi kasa başına son 200 olayla sınırlar. Demonun yapay veritabanının izinleri 0644'ten 0600'e düşürülebilir. Linux'ta geri yüklenmiş gerçek bir katalog için uygulama, kullanıcıya ait özel bir klasör, çoğunlukla 0700, ve özel dosyalar, çoğunlukla 0600, gerektirir. İzinleri düzeltmeden önce bir yedeğin sahibini ve kaynağını kontrol edin. Bu dosyalara bağlantılar kabul edilmez.

## 1. sürümün biçimi {#formato-da-versao-1}

SQLite'taki değerler, 256 bitlik anahtarla ve her yazma için rastgele 192 bitlik nonce ile XChaCha20-Poly1305 kullanır. Kimlik doğrulama, her değeri kurulumun kimliğine, yola, sürüme ve tarihe bağlar. Adlar, sürümler ve tarihler yerel veritabanında görünür kalır. Doğrulama okunan kayıtları korur; diskin denetimini ele geçiren birinin bir dosyayı silmesini veya tüm veritabanının önceki bir sürümünü geri koymasını engellemez.

En fazla 64 MiB'lik yedek, `VCBACK01`, 16 baytlık salt ve 24 baytlık nonce ile başlar. Salt, her elle yapılan yedek için ve otomatik serinin başında bir kez seçilir. Her dosya yeni bir rastgele nonce alır. Argon2id v19 profili 64 MiB, üç yineleme, tek hat ve 32 baytlık çıktı kullanır. İçeriğin tamamı XChaCha20-Poly1305 ile doğrulanır. Uygulama dosyayı bellekte açar ve geçici bir düz metin dosyası yazmaz.
