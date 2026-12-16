---
title: Ajanlar ve MCP
---

# MCP üzerinden ajanlar için VaultCenter

Sunucu [stdio üzerinden MCP](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports) konuşur. İstemcinin yapılandırmasında çalışma alanını, projeyi, çevreyi ve gerekirse tek bir görevi sabitlersiniz. Yapay zekâ bağlantılarda değişiklik isteyebilir. Onay uygulamada verilir. Sohbet üzerinden hiçbir zaman kimlik bilgisi göndermeyin.

[Anahtar yenileme](rotation.md) ve [STS oturumları](temporary-sessions.md), MCP dışında yerel onay gerektirir. Ajan zamanlama yapılandıramaz, AWS oturumu veremez ve yönetici anahtarını alamaz. Önceden yetkilendirilmiş bir görev, bir sonraki çalıştırmada geçerli sürümü kullanır. Bu erişime izin vermeden önce programı ve bağımlılıklarını inceleyin.

## Tek yapılandırmayla birden çok yerel projeyi kullanın {#usar-varios-projetos-locais-com-uma-configuracao}

İstemci MCP sürecini projenin klasöründe başlatıyorsa `vaultcenter mcp --project-map /caminho/absoluto/projetos.json` ile bir sunucu kaydedin. Bu kip yalnızca yerel kasayı, `dev` çevresinde, komut çalıştırmadan kullanır. Sunucu `-w`, `-p`, başka bir çevre ve `--` sonrasındaki görevleri reddeder.

Haritayı depoların dışında, özel bir klasörde saklayın. Unix'te dosya sizin kullanıcınıza ait olmalı, `0600` izninde olmalı ve bağlantısız, normal bir dosya olmalıdır. `pwd -P` çıktısı gibi kanonik mutlak yollar kullanın ve her klasör için benzersiz bir tanımlayıcı verin. Yalnızca yetki vermek istediğiniz kökleri ekleyin. Dosya sınırı 1 MiB'dir.

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

`mcpServers` bölümü olan istemcilerde yapılandırma şöyle görünür.

```json
{
  "mcpServers": {
    "vaultcenter": {
      "command": "/opt/tools/vaultcenter",
      "args": ["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json"]
    }
  }
}
```

Süreç, başlarken en belirli kökü seçer. Örnekte `editor/api/src` için `editor-api`, `editor/docs` için `editor` kullanılır ve `editor-old` haritanın dışında kalır. Eşleşme yoksa MCP, kataloğu açmadan boş bir araç listesiyle bağlanır. Depo içindeki hiçbir dosya kapsamı seçmez. Ajan kapsamı argümanlarla değiştiremez. Aynı kimliğe sahip bir kaydın başka bir klasörde bulunması bağlantıyı keser.

Varsayılan olarak her kayıt alt klasörlerini de kapsar. Bağımsız projeleri bir araya getiren klasörlerde `"exact": true` kullanın. Örnekte `site` yetkilidir ve `site/cliente` araçsız kalır; haritada daha geniş bir kök olsa bile. Daha derindeki açık bir kayıt geçerli olmaya devam eder. Bir klasör kaldırılırsa diğer rotalar kullanılabilir kalır. Yolun yeniden kullanılmasını önlemek için eski kaydı silin.

İlk kayıttan önce kuyruğun dört istek türü, makbuz sorgusu ve yerel inceleme kullanılabilir. Projenin oluşturulmasını, klasörü ve ilk bağlantıyı uygulamada kontrol edin. Onayladığınızda uygulama projeyi ve bağlantıları birlikte kaydeder. Reddetmek ya da süresinin dolmasına izin vermek klasörü kayıtsız bırakır. Onaydan sonra asıl oturum makbuzu hâlâ sorgulayabilir. Yeni bağlantılarla çalışmak için yeniden bağlanın.

Kapsam, süreç başlarkenki klasörü izler. Proje değiştirirken ya da haritayı düzenlerken süreci kapatın ve yeniden bağlanın. İstemci her zaman sabit bir klasörde başlıyorsa ya da süreci projeler arasında yeniden kullanıyorsa yerel seçiciyi kullanın veya proje başına açık bir sunucu yapılandırın.

### Linux'ta her istekte projeyi seçin {#escolher-o-projeto-a-cada-pedido-no-linux}

Claude Desktop gibi güvenilir bir çalışma klasörü olmayan istemcide, öncekilerin yerine şu argümanları kullanın.

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

Seçici geçerli klasörü yok sayar. Anahtar oluşturma, kaydetme, içe aktarma veya bağlama isteklerinin her biri için VaultCenter, `/usr/bin/zenity` ile yerel bir proje listesi açar. Projeyi ve klasörü kontrol edin. Hedefi seçmek isteği yalnızca kuyruğa koyar. Onay uygulamada kalır. İptal etmek, pencereyi 45 saniye açık bırakmak veya grafik arayüz olmadan denemek isteği keser.

İstemci tanımlayıcıyı, durumu ve süreyi alır. Kart, onaydan sonra sayıyı da gösterir. Harita ve bağlantılar yanıtın dışında kalır. Sorgu yalnızca aynı bağlantının verdiği en son 50 tanımlayıcıyı kabul eder. Yeniden bağlanmak bu sorguyu sonlandırır. Bu kipte genel tanılama, tek seferlik erişim isteği veya görev çalıştırma yoktur.

## MCP App ve toplu inceleme {#widget-e-revisao-em-lote}

0.5.0 sürümünden beri VaultCenter, yerel sunucuya bir [MCP App](https://modelcontextprotocol.io/extensions/apps/overview) ekler: sohbetin içinde görünen bir inceleme kartı. Önceki sürümlerde buna widget deniyordu. `ui://vaultcenter/review.html` kaynağı MCP Apps protokolünü kullanır ve OpenAI'nin widget köprüsünü kabul eder; bu yüzden aynı kart hem Claude'a hem Codex'e hizmet eder. HTTP sunucusu, tünel veya bulut hesabı olmadan çalışır. Görüntülenmesi istemciye ve sürüme bağlıdır: terminalde istek metin olarak görünür. Yerel `stdio` yapılandırması, kasanın bulunduğu bilgisayarda olmalıdır. Uzak bir sohbeti bilgisayara bağlamaz.

Kart, uygulamanın renklerini, yazı tipini ve simgelerini kullanır ve istemcinin açık ya da koyu temasını izler. İsteğin durumunu, süresini ve onaylanan sayıyı gösterir; değişken adlarını, yolları veya değerleri asla göstermez.

![Bekleyen kurgusal bir istek ve Bu bilgisayarda incele düğmesiyle MCP App kartı](../assets/images/review-widget.png)

1. Bir projeye göre içe aktarma isteyin ya da mevcut bir referansı bağlayın. İstek 15 dakika sonra sona erer. Yapay zekâyı VaultCenter'a yönlendirin ve dosyayı açmamasını, içeriğini göstermemesini söyleyin.
2. Kartta **Bu bilgisayarda incele**'ye tıklayın. İstemci yalnızca metin gösteriyorsa isteğin tanımlayıcısıyla `vaultcenter_review` çağırmasını isteyin ya da **Yerel kasa → Yapay zekâ istekleri → Toplu incele** yolunu açın. Yerel penceredeki kasanın kilidini açın. Vurgulanan projeyi ve dahil edilen diğer istekleri kontrol edin.
3. İnceleme, `dev` çevresinde en fazla 20 ayrı yerel projeyi bir araya getirir. Her içe aktarma için uygulama kökteki `.env` dosyasını dener; o yoksa, `.env` ile biten tek bir dosyayı arar. Şüphe varsa dosyayı uygulamada seçin. **Önerileri seç**'i kullanın ve adları kontrol edin. Açık referanslı bir bağlantı, projenin veya değişkenin kutusunu işaretlemenizi gerektirir. Farklı bir referans seçmek veya kasada aynı anahtarları aramak için bireysel incelemeyi kullanın.
4. **İnceleme**'ye tıklayın, dışarıda kalacak projeleri, dosyaları ve hedefleri kontrol edin. Onayı işaretleyin, yerel parolayı yazın ve **Toplu onayla**'yı seçin. Sistem penceresini kontrol edin. İşlem, ilk yazma hatasında durur ve zaten onaylananı korur. Seçimin dışındaki istekler, karşılanana veya süresi dolana kadar kuyrukta kalır.
5. O isteği sorgulamak için kartı yenileyin. `vaultcenter_review_status` aracı yalnızca tanımlayıcıyı, durumu, süreyi ve onaylanan sayıyı döndürür. Sabit bir projenin genel `vaultcenter_request_status` sorgusu, onaylanan adları ve referansları da döndürebilir. Bu araçların hiçbiri değer sağlamaz veya komut yetkilendirmez.

![Uygulamada, üç kurgusal projeden birinin seçili olduğu inceleme](../assets/images/review-batch.png)

### Yerel istemcilere kurun {#instalar-nos-clientes-locais}

- **Codex ve Claude Code**, yukarıda anlatılan klasör haritasını kullanabilir. İkili dosyaları güncelledikten sonra MCP sürecini yeniden başlatın. Otomatik açılış için aynı sürümün `vaultcenter` ve `vaultcenter-desktop` dosyalarını aynı güvenilir klasöre kurun.
- **Claude Desktop**, kartı `mcpServers` yapılandırması ve yukarıdaki Linux seçiciyle gösterir. Linux'ta dosya `~/.config/Claude/claude_desktop_config.json` yoludur. Diğer sunucuların gizli değerlerini içerebilir; bu yüzden kendiniz düzenleyin ve içeriğini bir sohbete yapıştırmayın. İstemci bağlantıyı yeniden başlatırsa önceki istekleri doğrudan VaultCenter'da izleyin.
- [Yerel eklentileri](https://developers.openai.com/plugins/deploy/desktop-only) destekleyen **ChatGPT Desktop ve Codex**, sürümler sayfasındaki `vaultcenter-widget` paketini kullanır; bu paket MCP App'i eklenti olarak getirir. Her istekte projeyi Zenity ile sorar. Önce haritayı `0600` izniyle `~/.config/vaultcenter/projects.json` içinde oluşturun ve paketi `SHA256SUMS` ile doğrulayın.

```sh
tar -xzf vaultcenter-widget-0.7.1-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.1"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

İstemciyi yeniden açın ve eklentinin etkin olduğunu kontrol edin. Klasör başına bir sunucu zaten varsa her isteği göndermek için yalnızca birini seçin. Paket, ikili dosyaları ve eklentinin herkese açık yapılandırmalarını içerir. Haritayı özel tutun, pakete koymayın. Her sürümde yeni paketi kurun. Paketi kaynak koddan üretmek için iki çalıştırılabilir dosyayı [derleme kılavuzuna](install.md#compilar) göre derleyin ve depo dışındaki yeni bir klasörle `bash scripts/package-widget.sh` komutunu çalıştırın.

## Yerel bir projeyi bağlayın {#conectar-um-projeto-local}

Projeyi ve çevreyi uygulamada kaydedin ya da projenin klasöründe `vaultcenter -p editor -e dev init` komutunu çalıştırın. MCP istemcisini, kurulu ikili dosyanın mutlak yoluyla yapılandırın. Örnek, bir göreve erişim olmadan varsayılan yerel kasayı kullanır.

```json
{
  "mcpServers": {
    "vaultcenter-editor": {
      "command": "/opt/tools/vaultcenter",
      "args": ["-p", "editor", "-e", "dev", "mcp"]
    }
  }
}
```

Uygulamayla aynı kullanıcıyı ve veri dizinini kullanın. Kayıtlı bir AWS çalışma alanı için `"-p"` öncesine `"-w", "equipe"` ekleyin. Her proje ve çevre için ayrı bir yapılandırma oluşturun.

## Bir isteği onaylayın {#aprovar-um-pedido}

Örneğin yapay zekâdan `JWT_SECRET` değerini VaultCenter ile oluşturmasını ve onayınızı beklemesini isteyin. Başka bir hizmetin verdiği kimlik bilgisi için değişkenin kaydını ada göre istemesini söyleyin.

1. Yapay zekâ bir tanımlayıcı, isteğin durumu ve Unix saniyesi cinsinden bir süre alır. İstek, uygulama kapalıyken de gelebilir.
2. Uygulamada ilgili çalışma alanını açın, **Yapay zekâ istekleri** bölümüne girin ve eylemi, projeyi, klasörü, çevreyi ve bağlantıları kontrol edin. Reddetmek için **Reddet**'i kullanın.
3. Harici bir kimlik bilgisini kaydetmek için değeri uygulamanın korumalı alanına yazın. İçe aktarmak için projenin içinden bir dosya seçin ve önizlemede değişkenleri seçin. Bağlamak için mevcut bir anahtarı seçin ya da önerilen referansı kontrol edin.
4. Hedefi inceleyin ve onayı parolanız ve sistem penceresiyle doğrulayın. Yapay zekâ makbuzu tanımlayıcıyla sorgulayabilir. Yalnızca sabit projeli bir oturumda onaylanmış bir isteğin sorgusu, yetkilendirilen bağlantıların adlarını ve yollarını içerir.

| Araç | Örnek girdi | Onaydan sonraki etki |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | VaultCenter içinde 32 rastgele bayt üretir, 64 onaltılık karakter olarak kaydeder ve değişkeni bağlar. |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | Sizin uygulamada girdiğiniz değeri kaydeder ve bağlar. |
| `vaultcenter_import` | `{}` | Uygulamada yaptığınız seçimi içe aktarır ve bağlar. Ajan dosya yolunu vermez ve önizlemeyi almaz. |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | Aynı çalışma alanındaki bir anahtarı bağlar. Yapay zekâ bilinen bir referans önerebilir, örneğin `{"name":"API_KEY","reference":"/local/shared/api"}`. |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | İsteği aynı çalışma alanı, proje ve çevrede sorgular. İsteği onaylamaz ve yenilemez. |

Bir anahtar oluşturmak, kaydetmek veya bağlamak için çevrede henüz kullanılmayan bir değişken adı seçin. İçe aktarma mevcut bağlantıları korur ve aynı değere sahip referansların yeniden kullanılmasına izin verir. Yerel kasada önizleme, yinelenenleri önermek için en fazla 60 anahtarı karşılaştırır. AWS çalışma alanında önizleme, eşit değerler için kasayı taramaz.

Aşağıdaki ekranda ilk değişken mevcut bir anahtarı yeniden kullanır, ikincisi bir anahtar oluşturur, üçüncüsü içe aktarmanın dışında kalır. MCP istemcisi, onaydan sonra yalnızca seçilen iki bağlantıyı alır.

![Kurgusal bir proje ve gizlenmiş değerlerle uygulamadaki içe aktarma önizlemesi](../assets/images/pedidos-da-ia.png)

İstek bekliyor (`pending`), yürütülüyor (`processing`), onaylandı (`approved`), reddedildi (`rejected`), süresi doldu (`expired`), eskidi (`stale`) veya başarısız (`failed`) olabilir. Bekleyen isteklerin süresi 15 dakika sonra dolar. Çalışma alanı başına açık istek sınırı 50'dir. Makbuz, oluşturulmasından sonra 24 saate kadar kullanılabilir. Bir hata olursa işlemi tekrarlamadan önce kasayı kontrol edin.

Bağlantıları değiştirmek, o çevredeki komut yetkilendirmelerini iptal eder. Yeni revizyonla çalışmak için MCP sunucusunu yeniden başlatın. Önceki oturum makbuzu hâlâ tanımlayıcıyla sorgulayabilir. İstekler; değer okumaya, onaylamaya, anahtar listelemeye, dosya seçmeye veya protokolden gelen değerleri kaydetmeye izin vermez.

## Kurgusal verilerle test edin {#testar-com-dados-ficticios}

[CLI](cli.md)'ı kurun, `vaultcenter demo` komutunu bir kez çalıştırın ve MCP istemcisine yerel bir sunucu kaydedin. Aşağıdaki örnek, `mcpServers` bölümü olan istemcilerin biçimini kullanır. İkili dosyanın güvendiğiniz kurulumunun mutlak yolunu kullanın.

```json
{
  "mcpServers": {
    "vaultcenter-demo": {
      "command": "/opt/tools/vaultcenter",
      "args": ["-w", "demo", "-p", "transcritor", "-e", "dev", "mcp", "--", "simular"]
    }
  }
}
```

Ajandan `vaultcenter_status` çağırmasını isteyin. Demo tek bir değişkenle başlar. Bir değişimi simüle etmek için yeni bir demo profilinde `vaultcenter -w demo save /demo/shared/openai --expected-version 1` komutunu çalıştırın. Sonraki tanılama güncel olmayan referansı belirler. `vaultcenter_run`, yapay sürümü günceller. Onay kuyruğunun beş aracı yalnızca yerel veya AWS çalışma alanlarında görünür.

## Diğer araçlar {#outras-ferramentas}

| Araç | Girdi | Etki |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | `ok` değerini, eksik veya güncel olmayan değişkenlerin sayısını ve adlarını döndürür. |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | Yerel etkinliğe adlandırılmış bir istek kaydeder. Erişim vermez ve mesaj göndermez. |
| `vaultcenter_run` | `{}` | Yalnızca yapılandırmada sabit bir görev varsa görünür. Süreç çıktısı olmadan başarı veya başarısızlık döndürür. |

İsteklerde `MODEL_KEY` gibi tanımlayıcılar kullanın. Eski `vaultcenter_request_access` aracı yalnızca etkinliğe bir kayıt oluşturur. Uygulamada onay gerektiren bir değişiklik istemek için kuyruk araçlarını kullanın.

## Bir görev bağlayın {#vincular-uma-tarefa}

Süresi sınırlı, etkileşimli girdisi olmayan bir program seçin. Depoyu, çalıştırılabilir dosyayı, betikleri ve bağımlılıkları kontrol edin. Komut değerleri ortamında alır; onları devralan her alt süreç de alır. Yine de işletim sisteminin izinlerine göre dosyalara ve ağa erişebilir.

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

Sonra sunucu yapılandırmasında aynı argümanları kullanın.

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

Çekirdek her çalıştırmada projenin revizyonunu, klasörün kimliğini, çalıştırılabilir dosyayı ve SHA-256 değerini, argümanları, değişkenleri ve süreyi doğrular. Onay varsayılan olarak 60 dakika geçerlidir. `approve --ttl-minutes 15 -- ...` ile 1 ile 1440 arasında bir aralık belirleyin. Pencerenin kilitlenmesi, geçerli bir yetkilendirmeyi iptal etmez. Sunucu revizyonu başlangıçta sabitler. Bağlantılar değişirse MCP'yi yeniden başlatın ve izinleri inceleyin.

Süreç temiz bir ortamla, yalnızca yetkilendirilmiş değişkenlerle ve Unix'te sabit bir `PATH` ile başlar. Ajan kipi kontrol değişkenlerini reddeder, sürecin üç akışını atar ve çalıştırmayı beş dakikayla sınırlar. Ajan yalnızca sonucu alır. İşlem yerel kataloğa kaydedilir.

Yeni çalıştırmaları engellemek için `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check` komutunu çalıştırın. İptal etmek, değişkenleri zaten almış bir süreci sonlandırmaz. Bağlantıları değiştirmek de önceki onayları geçersiz kılar.

## Güven sınırı {#fronteira-de-confianca}

- Sunucuyu, sahibin kontrol ettiği bir konumda, üçüncü tarafların depolarının dışında yapılandırın. Her çevre için bir süreç ve asgari erişimli bir AWS kimliği kullanın.
- Ajanın terminale, AWS profiline veya kullanıcının dosyalarına da kısıtsız erişimi varsa protokolün sınırlamalarının dışında hareket edebilir. Risk buysa ajanı kimlik bilgilerini tutan kullanıcıdan yalıtın.
- `vaultcenter_run` aracını yalnızca güvenilir görevlerle kullanın. Sunucu aynı anda tek bir isteği karşılar ve görevin bitmesini ya da beş dakikalık sınırı bekler.
- İletişim, satır başına bir JSON-RPC iletisi kullanır ve alınan her ileti için sınır 64 KiB'dir. İstemci `initialize` ve `notifications/initialized` ile başlar. Sunucu bir ağ portu açmaz.
