# Katkıda bulunun

VaultCenter, [MIT lisansı](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE) altında açık kaynaklıdır. Test için kurgusal veriler ve geçici bir klasör kullanın. `.env` dosyalarını, gerçek hesapların ekran görüntülerini veya SQLite kataloglarını eklemeyin. Güvenlik açıkları için [özel kanalı](security.md#comunicar-problemas) kullanın.

## Kodun yapısı {#estrutura-do-codigo}

| Klasör | İçerik |
| --- | --- |
| `core/` | Rust çekirdeği: yerel kasa, şifreleme, AWS, yetkilendirmeler, istekler, anahtar yenileme ve yedek. |
| `cli/` | `vaultcenter` CLI'ı, MCP sunucusu ve `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` ve `vaultcenter-session` ikili dosyaları. |
| `src-tauri/` | Tauri 2 ile masaüstü uygulaması. |
| `src/` | React arayüzü, dil katalogları ve stiller. |
| `scripts/` | Linux paketleme, S3 hizmeti, systemd birimleri ve anahtarlık testleri. |
| `plugins/` | MCP istemcileri için inceleme kartı içeren yerel eklenti. |
| `tests/` | Playwright ile arayüz testleri. |
| `docs-site/` | MkDocs ile hazırlanan bu belgeler. |

## Yerel doğrulama {#verificacao-local}

[Derleme ön koşulları](install.md#compilar) kuruluyken kökte çalıştırın:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

Anahtarlık testleri atılabilir bir oturum kullanır. Testleri hiçbir zaman gerçek kasanıza karşı çalıştırmayın.

## Belgeler {#documentacao}

Kaynak dil Brezilya Portekizcesidir. Sayfalar `docs-site/docs/pt-BR/` içinde durur ve her çeviri, dil koduyla adlandırılmış bir klasörde, aynı dosya adlarıyla bulunur. Her dilin gezinme etiketleri ve tema metinleri `docs-site/i18n/<código>.json` içindedir.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py`, `mkdocs.yml` dosyasını üretir ve yalnızca tüm sayfaları çevrilmiş dilleri ekler. Portekizce bir sayfayı değiştirdiğinizde çevirileri güncelleyin ya da hangilerinin geride kaldığını pull request'te belirtin. Başlık tanımlayıcılarını (`{#...}`), kod bloklarını ve yolları çevirmeden bırakın.

## Uygulama çevirileri {#traducoes-do-app}

Arayüz dilini düzeltme veya ekleme süreci [Diller](languages.md#como-contribuir) sayfasındadır.

## Marka {#marca}

V, yeşil ve nane renginde iki katlanmış şeridi birleştirir. Ortada altıgen kesim, bir kasa mekanizmasının oturmasını andırır. Özgün dosya `public/vaultcenter.png`'dir; saydamlıklı, 1024 × 1024 boyutunda bir PNG'dir ve dağıtım simgeleri `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` komutuyla üretilir. Tasarım ve kod aynı MIT lisansını kullanır.

Bu belgelerdeki simgeler, uygulamada kullanılan aynı set olan [Lucide](https://lucide.dev/)'dendir ve ISC lisansı altındadır.
