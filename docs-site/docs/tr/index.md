---
title: Ana sayfa
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# Birçok proje için tek anahtar, diske saçılmış `.env` dosyaları olmadan

VaultCenter, geliştirme sırasında kullandığınız gizli değerleri bilgisayarınızda, sistem anahtarlığıyla şifreleyerek saklar ve her değeri yalnızca yetki verdiğiniz programa teslim eder. Bir ekiple paylaşmanız gerektiğinde AWS Parameter Store'u bağlayabilirsiniz.

<div class="vc-actions" markdown>
[:lucide-download: Kur](install.md){ .md-button .md-button--primary }
[:lucide-bot: Yapay zekâyla kur](ai-setup.md){ .md-button }
[:lucide-circle-play: İlk adımlar](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![VaultCenter anahtar ekranı: OpenAI anahtarı 2. sürümde ve iki projeye değer sağlıyor; biri güncel, diğeri hâlâ 1. sürümde.](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">Sürüm 0.7.1 · Linux x86-64 · MIT lisansı</span>

## Neler yapabilirsiniz {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **Yerel kasa**

    ---

    Anahtar oluşturun, bir `.env` dosyasını içe aktarın ve her sürümü XChaCha20-Poly1305 ile saklayın. Çevrimdışı çalışır, hiçbir yerde hesap istemez.

    [Yerel kasa ve kurtarma](local-vault.md)

-   :lucide-folder:{ .lg } **Projeler ve bağlantılar**

    ---

    Aynı anahtarı, programın beklediği değişken adıyla birçok projeye bağlayın ve eski sürümü hâlâ kimin kullandığını görün.

    [Kavramlar](concepts.md)

-   :lucide-bot:{ .lg } **Yapay zekâ istekleri**

    ---

    Ajan, MCP üzerinden bir anahtar oluşturmayı, kaydetmeyi, içe aktarmayı veya bağlamayı ister. Siz uygulamada parolanız ve sistem onayıyla onaylarsınız. Değer sohbetten asla geçmez.

    [Ajanlar ve MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **Anahtar yenileme ve uyarılar**

    ---

    Son kullanma hatırlatmaları alın, dahili gizli değerleri belirli aralıklarla yeniden üretin ve OpenAI hizmet hesabı anahtarlarını yenileyin.

    [Anahtar yenileme ve uyarılar](rotation.md)

-   :lucide-cloud:{ .lg } **İsteğe bağlı AWS**

    ---

    Parameter Store öneklerini profil, hesap ve bölgeye göre bağlayın ya da bir programa dakikalar içinde sona eren bir AWS oturumu verin.

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **Şifreli yedek**

    ---

    Bir kurtarma cümlesiyle korunan bir kopya oluşturun. Linux'ta her değişiklikte yeni bir kopyayı S3 bucket'ınıza gönderin.

    [S3'e otomatik yedekleme](s3-backup.md)

-   :lucide-terminal:{ .lg } **Terminal**

    ---

    `vaultcenter` CLI'ı uygulamayla aynı kasayı kullanır: içe aktarır, bağlar, sürümleri denetler ve yetkili görevleri çalıştırır.

    [Terminalde VaultCenter](cli.md)

-   :lucide-languages:{ .lg } **50 dil**

    ---

    Arayüz sistemin diline uyar ve ağ olmadan çalışır. Bu belgeler de aynı dilleri izler.

    [Diller](languages.md)

</div>

## Nasıl çalışır {#como-funciona}

1. **Anahtarı bir kez saklarsınız.** Değer yerel kasada şifreli durur. Şifreleme anahtarı veritabanının dışında, sistem anahtarlığındadır.
2. **Her proje ona işaret eder.** Düzenleyici `MODEL_KEY`, dizinleyici `API_KEY` alır; ikisi de `/local/shared/model` yolundan okunur.
3. **Değeri yalnızca yetkili program alır.** Çalıştırılabilir dosyayı, klasörü ve argümanları kontrol eder, yetki verir ve çalıştırırsınız. Programın bir sonraki çalıştırmasında anahtarın yeni sürümü zaten gelmiş olur.

!!! tip "Denemek için kimlik bilgisi gerekmez"
    Uygulamanın ilk ekranında **Örnek verilerle dene** seçeneğini seçin. Demo yapay değerler kullanır, AWS'yi çağırmaz ve program başlatmaz. Adımlar [İlk adımlar](quickstart.md#experimentar-com-dados-de-exemplo) sayfasındadır.

## Gerçek verilerle kullanmadan önce {#antes-de-usar-com-dados-reais}

Masaüstü uygulaması Fedora 44 x86-64 üzerinde test edildi. Windows ve macOS henüz doğrulanmadı. Yetkili bir program aldığı değişkenleri okuyabilir ve iletebilir; bu yüzden yalnızca incelediğiniz programlara yetki verin. Üretim ortamına ait gizli değerleri kasaya koymadan önce [güvenlik modelini](security.md) okuyun.
