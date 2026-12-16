---
title: Yerel programlar
---

# Linux'ta yerel programlar

İsteğe bağlı `vaultcenter-app` ikili dosyası, yerel kasanın geliştirme projelerine bağlı programları başlatır. İnceleme, kasanın sahibi tarafından bir terminalde yapılır. Bu izin, MCP komut onaylarından bağımsızdır ve MCP sunucusuna araç eklemez.

## Kullanmadan önce {#antes-de-usar}

Yalnızca kişisel bir oturumda ve kodunu incelediğiniz bir bağdaştırıcıyla kullanın. Her bağdaştırıcı yerel bir Python programıdır. Değişkenlerin değerlerini ortam üzerinden alır. Uygulamanın kodu ve alt süreçler kimlik bilgilerine erişebilir. Yalnızca gerekli adları seçin ve değişkenleri, onları kullanmayan alt süreçlerin ortamından kaldırın. Başlatıcıyı çalıştırabilen, aynı kullanıcıya ait herhangi bir süreç yetkilendirilmiş bir profil isteyebilir. Bu sistem hesabını da koruyun.

Başlatıcı; yolu, klasörün kimliğini, bağlantıları, yorumlayıcıyı, bağdaştırıcıyı ve profilde listelenen dosyaları doğrular. Doğrulama tüm bağımlılıkları kendiliğinden kapsamaz ve aynı hesabın başka bir sürecinin eşzamanlı dosya değişikliklerini engellemez. Özel klasörler kullanın ve incelenmemiş üçüncü taraf kodu çalıştıran projelerden kaçının. Ağ yalıtımı, her projenin doğrulayıcısında uygulanmalıdır. `check` seçeneği standart girdiyi kapatır ve çıktıları atar.

## Bir profil hazırlayın {#preparar-um-perfil}

`cargo build --release --locked -p vaultcenter --bin vaultcenter-app` ile derleyin. İkili dosyayı korumalı bir kişisel klasöre kurun. Bağdaştırıcılarınız için `~/.local/lib/vaultcenter/consumers/` içinde özel bir klasör oluşturun. Her dosya `0600` veya `0700` iznine sahip olmalıdır. Sistemin Python'u dosyayı `-I -B` ile çalıştırır. Başlatıcı ile bağdaştırıcı arasında komut yorumlayıcısı yoktur.

Planı, deponun dışında özel bir JSON dosyasında saklayın. Gerçek mutlak yollar kullanın. Örnek, projenin `dev` çevresinde zaten kayıtlı olduğunu varsayar.

```json
[
  {
    "id": "exemplo-check",
    "project": "exemplo",
    "dir": "/home/usuario/projeto",
    "source": ".env",
    "script": "/home/usuario/.local/lib/vaultcenter/consumers/conferir.py",
    "args": [],
    "files": ["/home/usuario/projeto/carregador.py"],
    "forward": false,
    "check": true,
    "names": ["EXAMPLE_TOKEN"]
  }
]
```

`names` alanı yoksa ya da boşsa tüm bağlantıları içerir. `source` alanı, ilk karşılaştırmada kullanılan dosyayı gösterir. `forward` açıkken bağdaştırıcı, argümanları kullanmadan önce doğrulamalıdır. Çağıranın seçtiği rastgele bir programı, kabuk komutunu, eklenti dizinini veya yapılandırma dosyasını asla kabul etmeyin. Argümanlara kimlik bilgisi koymayın.

## Kontrol edin ve yetkilendirin {#conferir-e-autorizar}

Yerel onayda `ATIVAR` yazın ve VaultCenter parolasını kullanın. Yazılanlar gizli kalır. İnceleme başına üç denemeye kadar hakkınız vardır ya da boş alanla Enter'a basarak iptal edebilirsiniz.

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

`--compare` seçeneği, yetkilendirmeleri kaydetmeden önce kasadaki ve özgün dosyadaki bağlı değerleri kontrol eder. Bir fark, toplu işlemi iptal eder. Yararlı bir test, uygulamanın yükleyicisini, taşınan satırlar olmadan yapılandırmanın özel bir kopyasıyla açmalıdır. Bu satırları özgün dosyadan çıkarmadan önce sonucu kontrol edin. Şifreli bir kopya saklayın ve değişimden sonra testi tekrarlayın.

Normal kullanım profillerini dahil etmek için aynı planı inceleyin ve `--checks-only` olmadan onaylayın. Varsayılan geçerlilik 24 saattir. Açık `--until-revoked` seçeneği, profilleri iptal edilene ya da bağlantılar değişene kadar yetkili tutar. Dosyalar temizlendikten sonra yenilerken `--compare` kullanmayın. Sabitlenmiş bir dosyadaki değişiklik, yeni bir inceleme yapılana kadar çalıştırmayı engeller.

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

İptal, yeni çalıştırmaları etkiler. Mevcut süreçler, yeniden başlatılana kadar önceki kimlik bilgileriyle devam edebilir. Profiller, kasanın taşınabilir kopyasıyla taşınmaz. Planı ve bağdaştırıcıları ayrı saklayın ve bir kurulumu kurtarırken izinleri gözden geçirin.

## Taşıma sonrasında tanımlayıcı ekleyin {#acrescentar-identificadores-depois-da-migracao}

Herkese açık bir tanımlayıcı, bir test kimlik bilgisiyle aynı metne sahip olduğunda ayrı referanslar tutun. Böylece kimlik bilgisini değiştirmek tanımlayıcıyı değiştirmez. Tek bir projenin tüm profillerini, aynı klasörü ve aynı kaynak dosyayı içeren bir plan hazırlayın. `approve` öncesinde `review` komutunu, `--add-id=EXAMPLE_CLIENT_ID` seçeneğiyle kullanın. Seçenek, `_CLIENT_ID` veya `_ACCESS_KEY_ID` ile biten adlar için tekrarlanabilir. Her değişken, `/local/<projeto>/dev/` altında kendi referansını alır.

İnceleme adları ve hedefleri gösterir. Dosya, onaya kadar aynı kalmalıdır. Projenin yeni revizyonu önceki yetkilendirmeleri geçersiz kılar ve yalnızca onaylanan profilleri kaydeder. İşlem, kaynak dosyadan satır kaldırmaz. Dosyayı düzenlemeden önce testleri temizlenmiş yapılandırmayla tekrarlayın. Değişiklikten sonra manifestoları ve kopyaları güncelleyin.
