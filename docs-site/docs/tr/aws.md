---
title: AWS Parameter Store
---

# AWS Parameter Store

Yalnız çalışanlar için yerel kasa yeterlidir. Anahtarları bir ekiple paylaşmak için bir AWS Systems Manager Parameter Store önekini bağlayın. VaultCenter, `SecureString` türündeki hiyerarşik parametrelerle çalışır ve yerel kasa ile AWS arasında hiçbir zaman değer aktarmaz.

## Uygulamadan bağlanın {#conectar-pelo-app}

1. [Projenin önekiyle sınırlı erişime](#exemplo-de-politica-de-leitura) sahip bir AWS CLI v2 profili yapılandırın. Kasa seçiciyi açın ve bir hesap bağlamayı seçin. Profili ve bölgeyi seçin.
2. STS'in tanıdığı hesabı kontrol edin. Kasaya bir ad verin ve bir klasör girin, örneğin `/equipe/dev`. Kişisel hesap ve kuruluş hesabı için farklı kasalar kullanın.
3. **Anahtarlar** bölümünde mevcut bir parametreyi seçin ya da bir `SecureString` oluşturun. **Projeler** bölümünde klasörü ve ortamı kaydedin. Yolu programın beklediği adla ilişkilendirmek için **Bağla** düğmesini kullanın.
4. Bir dosyadan geçmek için **.env dosyasını içe aktar** seçeneğini açın. Adları, yinelenenleri ve hedefleri inceleyin. Özgün dosya korunur ve içe aktarma, farklı bir değerin üzerine yazmayı reddeder.
5. Güvendiğiniz bir komutu yetkilendirin ve çalıştırın. Süreç, değişkenleri ortamında, sonraki çalıştırmada ise güncellenmiş sürümleri alır.

Tek bir parametre, aynı kasadaki birden fazla projeye hizmet edebilir.

| Proje | Alınan değişken | SSM'deki kaynak |
| --- | --- | --- |
| Düzenleyici | `MODEL_KEY` | `/equipe/dev/shared/model` |
| Dizinleyici | `API_KEY` | `/equipe/dev/shared/model` |

Yinelenenlerin karşılaştırılması isteğe bağlıdır ve bellekte gerçekleşir. Normal anahtar sorgusu yalnızca meta verileri getirir. Geçmiş, önceki bir sürümü yeni sürüm olarak geri yüklemeye izin verir. SSM'deki değişiklik, dış sağlayıcıdaki anahtarı ne yayımlar ne de iptal eder. Aynı adımlar terminalde [Terminalde VaultCenter](cli.md#conectar-uma-conta) sayfasındadır.

## Parametreleri konsolda bulun {#encontrar-os-parametros-no-console}

Parameter Store, AWS Systems Manager'ın (SSM) bir parçasıdır. [Systems Manager konsolunda](https://console.aws.amazon.com/systems-manager/parameters/) kasayla aynı hesabı ve bölgeyi seçin ve **Parameter Store**'u açın.

## Profiller {#perfis}

Sınırlı izinlere sahip bir geliştirme kimliği kullanın. IAM Identity Center için profili `aws configure sso` ile yapılandırın ve oturumu `aws sso login --profile equipe-dev` ile yenileyin. Konsol üzerinden oturum açan profiller, AWS CLI v2 kurulumunuzla uyumluysa `aws login --profile equipe-dev` kullanır.

Masaüstü uygulaması, profilleri saymak ve oturum açmayı başlatmak için `PATH` içindeki AWS CLI'ı kullanır. Rust SDK'sı seçilen profili çözer ve hesabı STS ile doğrular. `credential_process` kullanan profiller desteklenmez. `aws` bölümündeki ticari bölgeleri kullanın. STS ve SSM uç noktalarını uygulama belirler. Özel uç noktaları veya Çin bölgelerini kullanmayın.

## Okuma politikası örneği {#exemplo-de-politica-de-leitura}

Örnek, kurgusal bir hesap kullanır. İzinleri atamadan önce bölgeyi, hesabı ve öneki ayarlayın. Bir test ortamında başlayın. Başka politikaların verdiği izinleri de kontrol edin.

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Sid": "ListMetadataInRegion",
      "Effect": "Allow",
      "Action": "ssm:DescribeParameters",
      "Resource": "*",
      "Condition": { "StringEquals": { "aws:RequestedRegion": "us-east-1" } }
    },
    {
      "Sid": "ReadOnlyProjectParameters",
      "Effect": "Allow",
      "Action": ["ssm:GetParameter"],
      "Resource": "arn:aws:ssm:us-east-1:123456789012:parameter/equipe/dev/*"
    }
  ]
}
```

[DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) eylemi `Resource: "*"` gerektirir. Ekran sonuçları süzse bile bu izin, uygulama dışında bölgedeki diğer parametrelerin meta verilerinin sorgulanmasına izin verir. Adlara veya açıklamalara gizli değerler koymayın. Adların kendisinin yalıtılması gerekiyorsa hesapları ayırın.

- Sürümleri sorgulamak ve geri yüklemek için ikinci bloğa `ssm:GetParameterHistory` ekleyin. Bu izin geçerli sürümü de açığa çıkarabilir. Onu gizli değerlere okuma erişimi olarak değerlendirin.
- Oluşturmak, içe aktarmak, güncellemek veya geri yüklemek için ikinci bloğa `ssm:PutParameter` ekleyin. Yazma doğrulaması okuma gerektirir. Hiçbir akış silme izni gerektirmez.
- Karşılaştırma ve çalıştırma, `GetParameter` işlemini tek tek kullanır. `GetParametersByPath` izni ya da tüm yollara geniş erişim vermek gerekmez.
- Müşteri tarafından yönetilen bir KMS anahtarıyla korunan parametreler için o anahtarın politikasını da kontrol edin. İzinleri doğru anahtarla sınırlayın. Okuma `kms:Decrypt`, Standard yazma `kms:Encrypt`, gelişmiş yazma ise `kms:GenerateDataKey` gerektirir. [Parameter Store şifreleme belgelerine](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html) bakın.
- Yeni parametreler Standard katmanını kullanır. Yazmalarda kendi anahtarınızı zorunlu kılmak için çalışma alanını bağlarken KMS anahtarının tam ARN'sini girin ya da `connect --kms-key-id ARN` kullanın. Anahtar, seçilen bölgeye ve hesaba ait olmalıdır. ARN yoksa oluşturma varsayılanı `alias/aws/ssm` olur. Güncellemeler mevcut anahtarı ve katmanı korur; tanımlayıcı, gerekli ARN'den farklıysa reddedilir. Seçenek mevcut parametreleri taşımaz ve okumaları KMS ile kısıtlamaz. Okuma kısıtlamasını IAM ve anahtarın politikasıyla uygulayın. Uygulamanın yazma sınırı 4096 bayttır.

Uygulama kullanıcı oluşturmaz, IAM politikalarını değiştirmez, hesaplar arası erişim vermez veya KMS anahtarları hazırlamaz. Yazmayı etkinleştirmeden önce [Parameter Store erişim yönergelerini](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html) inceleyin.
