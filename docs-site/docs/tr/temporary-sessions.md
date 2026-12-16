---
title: Geçici AWS oturumları
---

# Yerel bir görev için geçici AWS oturumları

`vaultcenter-session`, kasanın sahibinin seçtiği bir programa geçici kimlik bilgileri verir. [Zaten bağlı bir AWS çalışma alanının](aws.md) profilini, hesabını ve bölgesini kullanır. Terminalde çalışır; MCP'de çalıştırma aracı yoktur ve kasada, SSM'de veya bir `.env` dosyasında anahtar oluşturmaz.

## Ne zaman kullanılır {#quando-usar}

Sonucu çıkış koduyla ya da hizmette beklenen etkiyle doğrulanabilen kısa bir görev için kullanın. Program, geçerli klasörde; standart girdi, standart çıktı ve hata çıktısı olmadan çalışır. VaultCenter çıkış kodunu bildirir. Sürekli çalışması ya da etkileşimli bir terminal açması gereken hizmetlerle kullanmayın.

`cargo build --release --locked -p vaultcenter --bin vaultcenter-session` ile derleyin. Örnekler kurgusal adlar kullanır. Çalışma alanını, rolü ve yolu kurulu programa göre değiştirin.

### Bir rolü 15 dakika için üstlenin {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

Rol, çalışma alanının hesabında bulunmalı ve profilin asıl kimliğinin onu üstlenmesine izin vermelidir. Görevin asgari izinlerine sahip bir rol seçin. [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) onaydan sonra yeni bir oturum verir. Bu komutta varsayılan 15 dakikadır ve sınır 60'tır. Profilin kalıcı bir kimlik bilgisi STS isteğini imzalayabilir ama programa asla teslim edilmez. Rol oluşturma veya IAM politikasını değiştirme yoktur.

### Bir profil oturumunun kalan süresini yeniden kullanın {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

`--role-arn` olmadan profil; belirteçli, bilinen son kullanma tarihli ve 30 saniye ile 60 dakika arasında kalan geçerlilikli geçici bir kimlik bilgisi sağlamalıdır. SSO oturumu daha uzun sürüyorsa daha kısa süreli bir rol kullanın. Komut tarayıcıyı açmaz, girişi etkileşimli olarak yenilemez ve alternatif olarak kalıcı bir kimlik bilgisini kabul etmez.

## Onaylamadan önce ne kontrol edilir {#o-que-conferir-antes-de-aprovar}

1. Hesabı, profili, bölgeyi, rolü veya oturum kipini, klasörü, çalıştırılabilir dosyayı, SHA-256 değerini ve argümanları inceleyin. Argümanlara gizli değer koymayın. İncelemede görünürler ve terminalin geçmişinde kalabilirler.
2. `EXECUTAR` yazın ve VaultCenter'ın yerel parolasını girin. İnceleme beş dakikada sona erer ve bir kez geçerlidir. Program, başlamadan önce yeniden kontrol edilir. Yeni bir çalıştırma başka bir yetkilendirme gerektirir.
3. Çıkış kodunu kontrol edin. `awsSession` olayı, denemeden sonra çalışma alanını, bölgeyi, saati ve sonucu kaydeder; argümanları veya kimlik bilgisi değerlerini kaydetmez.

İstemci, kaynağın hesabını doğrulamak için [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html)'yi sorgular. Bir rol varsa verilen kimlik bilgileriyle yeni oturumun kimliğini de doğrular. Farklı hesap, uyuşmayan rol, eksik belirteç, kalıcı anahtar, bilinmeyen son kullanma tarihi veya aralık dışı süre işlemi keser.

Program, temiz bir ortamda `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `AWS_REGION` ve `AWS_DEFAULT_REGION` değişkenlerini alır. EC2 meta veri sorgusu ve yapılandırmayla uç nokta geçersiz kılmaları devre dışıdır. Kaynak profil ve kasanın diğer anahtarları enjekte edilmez. Başlatıcı, beklemeyi oturumun kalan süresiyle sınırlar ve bu sınıra ulaşıldığında görevi sonlandırmayı dener. Etkin son kullanma AWS tarafından uygulanır.

**Program ve torunları kimlik bilgilerini kullanabilir veya kopyalayabilir.** Yalnızca güvenilir kodu çalıştırın. Çalıştırılabilir dosyanın incelenmesi; bağımlılıkları, argüman olarak verilen betikleri veya programın kendi yaptığı erişimleri doğrulamaz. Çalışma alanının SSM öneki VaultCenter'ın işlemlerini kısıtlar, oturumun IAM'deki izinlerini değil. Görevi sonlandırmak oturumu AWS'de iptal etmez. Kimlik bilgisi süresi dolana kadar geçerli kalabilir.

## Amazon Bedrock {#amazon-bedrock}

SigV4 kimlik doğrulamalı bir AWS SDK'sı kullanan bir program, rol işleme ve modele izin verdiği sürece yukarıdaki oturumu kullanabilir. `AWS_BEARER_TOKEN_BEDROCK` gerektiren bir istemci başka bir biçime ihtiyaç duyar. AWS, Python, JavaScript ve Java için [Bedrock'un kısa belirteçleri için resmî bir üretici](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html) sunar. Uyumlu bir tüketici, üreticiyi geçici oturumdan bellekte çağırabilir. Belirteç, asıl kimliğin izinlerini devralır ve en geç kaynak oturumla birlikte sona erer. VaultCenter, Bedrock'un kalıcı anahtarını dönüştürmez ve üretilen belirteci yazmaz.
