# 參與貢獻

VaultCenter 是開放原始碼，採用 [MIT 授權](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE)。測試的時，請用虛構的資料佮暫時的資料夾。毋通附上 `.env` 檔案、真實帳戶的截圖，抑是 SQLite 目錄。若是安全漏洞，請用[私人管道](security.md#comunicar-problemas)。

## 程式碼結構 {#estrutura-do-codigo}

| 資料夾 | 內容 |
| --- | --- |
| `core/` | Rust 寫的核心：本機金鑰庫、加密、AWS、授權、請求、輪替佮備份。 |
| `cli/` | `vaultcenter` CLI、MCP 伺服器，佮 `vaultcenter-app`、`vaultcenter-backup`、`vaultcenter-rotate` 佮 `vaultcenter-session` 這幾个執行檔。 |
| `src-tauri/` | Tauri 2 的桌面版。 |
| `src/` | React 寫的介面、語言目錄佮樣式。 |
| `scripts/` | Linux 打包、S3 服務、systemd 單元，佮鑰匙圈測試。 |
| `plugins/` | 予 MCP 用戶端的審核卡片本機外掛程式。 |
| `tests/` | 用 Playwright 做的介面測試。 |
| `docs-site/` | 這份 MkDocs 文件。 |

## 本機驗證 {#verificacao-local}

裝好[編譯的前置需求](install.md#compilar)了後，佇根目錄執行：

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

鑰匙圈測試用的是用過就丟的工作階段。永遠毋通對你真正的金鑰庫執行測試。

## 文件 {#documentacao}

巴西葡萄牙語是來源語言。頁面囥佇 `docs-site/docs/pt-BR/`，逐種翻譯攏囥佇用語言代碼號名的資料夾，檔案名稱仝款。逐種語言的導覽標籤佮主題文字囥佇 `docs-site/i18n/<código>.json`。

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` 會產生 `mkdocs.yml`，干焦收錄所有頁面攏翻譯完成的語言。改葡萄牙文頁面的時，請更新翻譯，抑是佇 pull request 講明佗一寡落後。標題識別碼（`{#...}`）、程式碼區塊佮路徑，攏毋免翻譯。

## 應用程式的翻譯 {#traducoes-do-app}

修正抑是新增介面語言的流程，佇[語言](languages.md#como-contribuir)。

## 商標 {#marca}

這个 V 結合兩條折起來的色帶，色彩是綠佮薄荷。中央的六角形缺口，予人想著金庫機關的卡榫。原始檔案是 `public/vaultcenter.png`，1024 × 1024、有透明度的 PNG，發行用的圖示是用 `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` 產生的。設計佮程式碼用仝款的 MIT 授權。

這份文件的圖示來自 [Lucide](https://lucide.dev/)，佮應用程式用仝一組，授權是 ISC。
