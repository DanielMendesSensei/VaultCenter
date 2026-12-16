# Sorun giderme

Yaygın sorunlar, ne anlama geldikleri ve ne yapılacağı. Durumunuz burada yoksa kurgusal verilerle bir [GitHub issue'su](https://github.com/DanielMendesSensei/VaultCenter/issues) açın. Güvenlik açıkları için [özel kanalı](security.md#comunicar-problemas) kullanın.

## Anahtarlık kullanılamıyor {#chaveiro-indisponivel}

Yerel kasa, şifreleme anahtarını sistem anahtarlığında saklar. Linux'ta bu, GNOME Keyring gibi bir Secret Service'li grafik oturum gerektirir.

1. Yalnızca SSH ile değil, grafik oturumla girdiğinizi kontrol edin.
2. Anahtarlığın kilidini açın ve yeniden deneyin.
3. Anahtarlıktaki kayıt kaybolduysa kataloğu silmeyin ve uygulamayı yeniden kurmayın: bu anahtarı geri getirmez. Eski klasörü koruyun ve [yerel kasa kılavuzunda](local-vault.md#recuperar-em-outro-computador) gösterildiği gibi bir yedeği ayrı bir kurulumda kurtarın.

## Uygulama açılmıyor: glibc sürümü {#o-app-nao-abre-versao-da-glibc}

Yayımlanan derlemeler glibc 2.39 veya daha yenisini gerektirir. Daha eski dağıtımlar `GLIBC_2.39 not found` içeren bir hata gösterir. Dağıtımı güncelleyin ya da [kaynak koddan derleyin](install.md#compilar).

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

RPM ve DEB paketleri CLI'ı `PATH` dışındaki `/usr/lib/vaultcenter/bin` içine koyar. [Kurulumda](install.md#instalar) gösterildiği gibi `~/.local/bin` içinde bir bağlantı oluşturun.

## Ajan VaultCenter araçlarını görmüyor {#o-agente-nao-ve-as-ferramentas}

Özel proje haritasıyla MCP sunucusu, yalnızca süreç kayıtlı bir klasörün içinde başladığında araç sunar. Haritanın dışında bilerek araçsız kalır.

- İstemcinin oturumu projenin klasöründe açıp açmadığını kontrol edin.
- Klasörün `~/.config/vaultcenter/projects.json` içinde olup olmadığını kontrol edin.
- Bağlantıları değiştirdikten sonra MCP oturumunu yeniden başlatın. Eski oturum önceki revizyonla devam eder.

Ayrıntılar [Ajanlar ve MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao) sayfasındadır.

## Yapay zekâ isteği kayboldu {#o-pedido-da-ia-sumiu}

Bekleyen isteklerin süresi 15 dakika sonra dolar. Ajandan yeniden isteyin ve ilgili kasada **Yapay zekâ istekleri**'ni açın. İnceleme kartı sohbette görünmüyorsa **Yerel kasa → Yapay zekâ istekleri → Toplu incele** yolunu kullanın.

## Kart düğmesiz görünüyor {#o-cartao-aparece-sem-botoes}

0.6.0 ve 0.7.0 sürümlerinde MCP App kartı "Review in VaultCenter" üzerinde takılı kalır ve **Bu bilgisayarda incele** görünmez. İstemci kartın betiğini engeller, çünkü kartın güvenlik politikasındaki (CSP) karma değeri bu sürümlerde güncel değildi. 0.7.1 sürümü hatayı düzeltir: VaultCenter'ı güncelleyin ve yapay zekâ istemcisini yeniden başlatın. Güncelleyene kadar istek geçerli kalır: uygulamada **Yerel kasa → Yapay zekâ istekleri**'ni açın ve oradan onaylayın.

## Proje seçici görünmüyor {#o-seletor-de-projeto-nao-aparece}

Claude Desktop gibi sabit klasörü olmayan istemcilerde kullanılan `--choose-project` kipi, seçiciyi Zenity ile açar. Zenity'yi kurun ve istemcinin grafik oturumunuzda çalıştığını kontrol edin.

## `doctor` 2 koduyla bitiyor {#doctor-termina-com-codigo-2}

Tanılama üç çıkış kodu kullanır:

| Kod | Anlamı |
| --- | --- |
| `0` | Her şey güncel. |
| `2` | Bazı adlar eksik ya da bir program eski bir sürümle çalıştı. Programı yeniden başlatın veya bağlantıları kontrol edin. |
| `1` | Sorgu başarısız oldu, örneğin AWS oturumunun süresi dolduğu için. |

## Çalıştırma reddedildi {#a-execucao-foi-recusada}

Klasör, bağlantı veya çalıştırılabilir dosya değiştiğinde yetkilendirme düşer. Çekirdek her çalıştırmada çalıştırılabilir dosyanın SHA-256 değerini karşılaştırır; bu yüzden programın bir güncellemesi de yeni onay ister. Komutu inceleyin ve yeniden yetkilendirin.

Etkileşimli bir terminalin dışında çalıştırma kısıtlı kipte yürür: girdisiz ve çıktısız, beş dakika sınırıyla.

## AWS oturumunun süresi doldu {#a-sessao-aws-expirou}

Profilin girişini `aws sso login --profile <perfil>` veya `aws login --profile <perfil>` ile yenileyin ve yeniden deneyin. `credential_process` kullanan profiller ve Çin bölgeleri desteklenmez. [AWS Parameter Store](aws.md#perfis) sayfasına bakın.

## İçe aktarma bir değeri reddetti {#a-importacao-recusou-um-valor}

İçe aktarma, hedefte zaten kayıtlı farklı bir değerin yerine geçmez. Başka bir yol seçin ya da yeni bir sürüm yazmadan önce ikisinden hangisinin doğru olduğunu kontrol edin. Bir ağ hatası AWS'deki birkaç oluşturmayı yarıda keserse tekrarlamadan önce `list` ve `audit` komutlarını kontrol edin.

## Bir çeviri yanlış görünüyor {#uma-traducao-parece-errada}

Uygulamanın ve bu belgelerin çevirileri yapay zekâyla yapıldı ve henüz anadili konuşanlardan geçmedi. Uygulamanın iletişim kutularında **English** düğmesi başvuru metnini gösterir. Bir şeyi onaylamadan önce klasörü, çevreyi, eylemi ve hedefi kontrol edin. Düzeltmeler memnuniyetle karşılanır; [Diller](languages.md#como-contribuir) sayfasına bakın.
