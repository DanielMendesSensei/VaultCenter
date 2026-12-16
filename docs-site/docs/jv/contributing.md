# Nyumbang

VaultCenter iku kode mbukak ing sangisore [lisensi MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). Gunakna data fiktif lan folder sementara kanggo nyoba. Aja nglampirake file `.env`, tangkapan layar akun nyata, utawa katalog SQLite. Kanggo cacat keamanan, gunakna [saluran pribadi](security.md#comunicar-problemas).

## Struktur kode {#estrutura-do-codigo}

| Folder | Isi |
| --- | --- |
| `core/` | Inti ing Rust: brankas lokal, enkripsi, AWS, otorisasi, panjaluk, rotasi, lan serep. |
| `cli/` | CLI `vaultcenter`, server MCP, lan binari `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, lan `vaultcenter-session`. |
| `src-tauri/` | Desktop ing Tauri 2. |
| `src/` | Antarmuka ing React, katalog basa, lan gaya. |
| `scripts/` | Pengemasan Linux, layanan S3, unit systemd, lan tes gantungan kunci. |
| `plugins/` | Plugin lokal nganggo kertu pamriksan kanggo klien MCP. |
| `tests/` | Tes antarmuka nganggo Playwright. |
| `docs-site/` | Dokumentasi iki ing MkDocs. |

## Verifikasi lokal {#verificacao-local}

Yen [prasyarat kompilasi](install.md#compilar) wis diinstal, jalanna ing oyod:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

Tes gantungan kunci nggunakake sesi sing bisa dibuwang. Aja tau nglakokake tes ing brankas nyata sampeyan.

## Dokumentasi {#documentacao}

Basa Portugis Brasil iku basa sumber. Kaca-kacane ana ing `docs-site/docs/pt-BR/` lan saben terjemahan ana ing folder nganggo kode basa, nganggo jeneng file sing padha. Label navigasi lan teks tema saben basa ana ing `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` nggawe `mkdocs.yml` lan mung nyakup basa sing kabeh kacane wis diterjemahake. Yen ngowahi kaca ing basa Portugis, anyarana terjemahane utawa wartakna ing pull request endi sing kari. Jaga pengenal judul (`{#...}`), blok kode, lan jalur tetep ora diterjemahake.

## Terjemahan app {#traducoes-do-app}

Proses kanggo mbenerake utawa nambah basa antarmuka ana ing [Basa](languages.md#como-contribuir).

## Merek {#marca}

Huruf V nggabungake rong pita sing dilipat nganggo ijo lan mint. Ing tengah, potongan heksagonal ngelingake pas-pasane mekanisme brankas. File aslie yaiku `public/vaultcenter.png`, PNG 1024 × 1024 nganggo transparansi, lan ikon distribusi digawe saka `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. Rancangan lan kode nggunakake lisensi MIT sing padha.

Ikon-ikon ing dokumentasi iki saka [Lucide](https://lucide.dev/), set sing padha karo sing digunakake ing app, ing sangisore lisensi ISC.
