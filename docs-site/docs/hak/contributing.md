# 參與貢獻

VaultCenter 係依照 [MIT 授權條款](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE)公開个開源專案。測試時請用虛構資料摎暫時資料夾。毋好附上 `.env` 檔案、真實帳戶个截圖，或者 SQLite 目錄檔。愛回報安全漏洞，請用[私人管道](security.md#comunicar-problemas)。

## 程式碼結構 {#estrutura-do-codigo}

| 資料夾 | 內容 |
| --- | --- |
| `core/` | Rust 寫个核心：本機金鑰庫、加密、AWS、授權、請求、輪替摎備份。 |
| `cli/` | CLI `vaultcenter`、MCP 伺服器，摎執行檔 `vaultcenter-app`、`vaultcenter-backup`、`vaultcenter-rotate` 摎 `vaultcenter-session`。 |
| `src-tauri/` | 用 Tauri 2 做个桌面版。 |
| `src/` | React 寫个介面、語言目錄摎樣式。 |
| `scripts/` | Linux 打包、S3 服務、systemd 單元摎鑰匙圈測試。 |
| `plugins/` | 本機外掛程式，內含給 MCP 用戶端使用个審核卡片。 |
| `tests/` | 用 Playwright 做个介面測試。 |
| `docs-site/` | 用 MkDocs 寫个這份文件。 |

## 本機驗證 {#verificacao-local}

安裝好[編譯前置需求](install.md#compilar)後，在根目錄執行：

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

鑰匙圈測試使用用完就丟个工作階段。毋好拿你真正个金鑰庫來跑測試。

## 文件 {#documentacao}

巴西葡萄牙語係原始語言。頁面放在 `docs-site/docs/pt-BR/`，每種語言个翻譯放在以語言代碼命名个資料夾，檔名都一樣。每種語言个導覽標籤摎佈景主題文字放在 `docs-site/i18n/<código>.json`。

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` 會產生 `mkdocs.yml`，而且淨會納入全部頁面都翻譯好个語言。更改葡萄牙語頁面个時節，請同步更新翻譯，或者在 pull request 內底說明哪幾種語言還吂更新。請保留標題識別碼（`{#...}`）、程式碼區塊摎路徑，毋好翻譯。

## 應用程式个翻譯 {#traducoes-do-app}

修正或者新增介面語言个流程，請看[語言](languages.md#como-contribuir)。

## 品牌 {#marca}

V 字結合兩條摺疊个綠色摎薄荷色帶子。中央个六角形缺口，像金鑰庫機關个卡榫。原始檔案係 `public/vaultcenter.png`，係一張 1024 × 1024 个透明背景 PNG，發佈用个圖示由 `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` 產生。設計摎程式碼使用同樣个 MIT 授權條款。

這份文件个圖示來自 [Lucide](https://lucide.dev/)，摎應用程式使用同一套，依 ISC 授權條款使用。
