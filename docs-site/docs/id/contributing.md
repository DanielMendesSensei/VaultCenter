# Berkontribusi

VaultCenter adalah kode terbuka di bawah [lisensi MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). Gunakan data fiktif dan folder sementara untuk menguji. Jangan melampirkan berkas `.env`, tangkapan layar akun nyata, atau katalog SQLite. Untuk celah keamanan, gunakan [kanal pribadi](security.md#comunicar-problemas).

## Struktur kode {#estrutura-do-codigo}

| Folder | Isi |
| --- | --- |
| `core/` | Inti dalam Rust: brankas lokal, kriptografi, AWS, otorisasi, permintaan, rotasi, dan cadangan. |
| `cli/` | CLI `vaultcenter`, server MCP, dan biner `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, dan `vaultcenter-session`. |
| `src-tauri/` | Desktop dengan Tauri 2. |
| `src/` | Antarmuka React, katalog bahasa, dan gaya. |
| `scripts/` | Pengemasan Linux, layanan S3, unit systemd, dan uji keyring. |
| `plugins/` | Plugin lokal dengan kartu peninjauan untuk klien MCP. |
| `tests/` | Uji antarmuka dengan Playwright. |
| `docs-site/` | Dokumentasi ini dalam MkDocs. |

## Verifikasi lokal {#verificacao-local}

Dengan [prasyarat kompilasi](install.md#compilar) terpasang, jalankan di root:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

Uji keyring memakai sesi sekali pakai. Jangan pernah menjalankan uji terhadap brankas nyata Anda.

## Dokumentasi {#documentacao}

Bahasa Portugis Brasil adalah bahasa sumber. Halamannya berada di `docs-site/docs/pt-BR/`, dan setiap terjemahan berada di folder dengan kode bahasa, dengan nama berkas yang sama. Label navigasi dan teks tema untuk setiap bahasa ada di `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` menghasilkan `mkdocs.yml` dan hanya menyertakan bahasa yang semua halamannya sudah diterjemahkan. Saat mengubah halaman berbahasa Portugis, perbarui terjemahannya atau beri tahu di pull request mana yang tertinggal. Pertahankan pengenal judul (`{#...}`), blok kode, dan path tanpa diterjemahkan.

## Terjemahan aplikasi {#traducoes-do-app}

Proses untuk memperbaiki atau menambah bahasa antarmuka ada di [Bahasa](languages.md#como-contribuir).

## Merek {#marca}

Huruf V menggabungkan dua pita terlipat berwarna hijau dan mint. Di tengahnya, potongan heksagonal mengingatkan pada pengait mekanisme brankas. Berkas aslinya adalah `public/vaultcenter.png`, PNG 1024 × 1024 dengan transparansi, dan ikon distribusi dibuat dari `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. Desain dan kodenya memakai lisensi MIT yang sama.

Ikon di dokumentasi ini berasal dari [Lucide](https://lucide.dev/), set yang sama dengan yang dipakai di aplikasi, di bawah lisensi ISC.
