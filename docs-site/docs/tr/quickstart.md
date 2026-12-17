# İlk adımlar

Bu kılavuz sizi ilk kilit açmadan, bir programın doğru anahtarı almasına kadar götürür. Yaklaşık on dakika sürer. Önce uygulamanın çalıştığını görmek isterseniz [örnek verilerle demodan](#experimentar-com-dados-de-exemplo) başlayın.

## Yerel parolayı oluşturun {#criar-a-senha-local}

VaultCenter'ı grafik oturumunuzda açın ve en az 12 karakterlik bir parola oluşturun. Bu parola pencerenin kilidini açar ve uygulamada ve terminalde hassas işlemleri korur. 0.1 sürümünü kullananlar aynı parolayla girer.

Dil, ilk açılışta sistemin dilini izler. Değiştirmek için giriş ekranındaki seçiciyi ya da daha sonra **Ayarlar** bölümünü kullanın.

## İlk anahtarı saklayın {#guardar-a-primeira-chave}

1. **Yerel kasa** içinde **Anahtarlar**'ı açın ve **Yeni anahtar**'a tıklayın. Kasa boşken düğmenin adı **Anahtar oluştur**'dur.
2. **Kasa yolu** alanına anahtarın ne işe yaradığını anlatan bir ad girin, örneğin `/local/shared/model`. Değeri **Anahtarın değeri** alanına yapıştırın.
3. Kaydedin. Anahtar, `v1` sürümüyle listede görünür.

Değeri sonra kontrol etmek için **Anahtarı göster** içeriği 15 saniye gösterir; **Anahtarı kopyala** ise panodaki kopyayı 30 saniye sonra silmeyi dener. Her iki eylem de yerel parolayı ister.

Bir dosyanın tamamını almak için **.env dosyasını içe aktar** seçeneğini kullanın. Uygulama adları gösterir, yinelenenleri işaretler ve her değişkenin hedefini seçmenize izin verir. Özgün dosya olduğu yerde kalır ve içe aktarma, zaten kayıtlı farklı bir değerin üzerine yazmayı reddeder.

!!! warning "Anahtarlık kullanılabilir olmalı"
    Linux'ta kasa, GNOME Keyring gibi oturumun Secret Service'ini kullanır. Uygulama anahtarlığın kullanılamadığını bildirirse anahtarlığın kilidini açın ve yeniden deneyin. [Sorun giderme](troubleshooting.md#chaveiro-indisponivel) sayfasına bakın.

## Anahtarı bir projeye bağlayın {#ligar-a-chave-a-um-projeto}

1. **Projeler** bölümünde projenin klasörünü ve ortamı kaydedin; çoğunlukla `dev`.
2. **Bağla** düğmesine tıklayın ve programın beklediği adı, örneğin `MODEL_KEY`, `/local/shared/model` yoluyla eşleştirin.
3. İsterseniz başka bir projede tekrarlayın. Her proje aynı anahtar için farklı bir ad kullanabilir.

| Proje | Alınan değişken | Kaynak |
| --- | --- | --- |
| Düzenleyici | `MODEL_KEY` | `/local/shared/model` |
| Dizinleyici | `API_KEY` | `/local/shared/model` |

## Yetkilendirin ve çalıştırın {#autorizar-e-executar}

VaultCenter değerleri yalnızca sizin incelediğiniz bir komuta verir. Yetki vermeden önce çalıştırılabilir dosyayı, klasörü ve argümanları kontrol edin. Yetki sınırlı bir süre geçerlidir ve projenin klasörünü ya da bağlamalarını değiştirdiğinizde kendiliğinden düşer.

Terminalde akış şöyledir:

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

Program değişkenleri ortamında alır. Anahtarın yeni bir sürümü olduğunda, program onu bir sonraki çalıştırmada alır. `vaultcenter -p editor doctor` komutu, eski sürümü hâlâ kimin kullandığını gösterir. Ayrıntılar [Terminalde VaultCenter](cli.md#autorizar-e-executar) sayfasındadır.

## İlk yedeği oluşturun {#criar-o-primeiro-backup}

**Ayarlar → Yedek Yap** yolunu açın, parolayı onaylayın ve en az 16 karakterlik bir kurtarma cümlesi seçin. `.vcbackup` dosyasını başka bir aygıtta, cümleyi ise başka bir yerde saklayın.

!!! danger "Parola tek başına hiçbir şeyi kurtarmaz"
    Değerler, sistem anahtarlığında saklanan anahtara bağlıdır. Özgün anahtarlık kaybolursa ve kurtarılabilir bir yedek yoksa VaultCenter parolası değerleri geri getirmez. [Yerel kasa kılavuzu](local-vault.md#criar-uma-copia), kurtarmanın nasıl test edileceğini anlatır.

## Örnek verilerle deneyin {#experimentar-com-dados-de-exemplo}

İlk ekranda **Örnek verilerle dene** seçeneğini seçin. Demo yapay değerler kullanır, AWS'yi çağırmaz, gizli değer dosyalarını açmaz ve program başlatmaz.

1. **OpenAI**'yi seçin. İki proje aynı anahtarı farklı adlarla kullanır.
2. **Anahtar yenilemeyi simüle et** düğmesine tıklayın. Anahtarın sürümü ilerler ve iki proje de güncelliğini yitirmiş olarak işaretlenir.
3. Yalnızca bir projede **Yeniden Başlat**'a tıklayın. Sürümleri karşılaştırın ve bir geri yüklemeyi simüle etmek için **Geçmiş**'i açın.

Demo, durumu oturumlar arasında saklar. Aynı senaryo terminalde de vardır:

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## Sonraki adımlar {#proximos-passos}

- Uygulamanın sözlüğünü [Kavramlar](concepts.md) sayfasında öğrenin.
- Anahtarları ekiple paylaşmak için bir AWS hesabını [AWS Parameter Store](aws.md) sayfasından bağlayın.
- Bir yapay zekâ ajanının değerleri görmeden anahtar istemesini [Ajanlar ve MCP](agents.md) sayfasından ayarlayın.
- Son kullanma hatırlatmalarını [Anahtar yenileme ve uyarılar](rotation.md) sayfasından yapılandırın.
