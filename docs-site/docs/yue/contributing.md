# 參與貢獻

VaultCenter 係 [MIT 授權](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE) 嘅開源軟件。測試時請用虛構數據同暫存資料夾。唔好附上 `.env` 檔案、真實帳號嘅截圖或者 SQLite 目錄。如果係安全漏洞，請用 [私人管道](security.md#comunicar-problemas)。

## 程式碼結構 {#estrutura-do-codigo}

| 資料夾 | 內容 |
| --- | --- |
| `core/` | Rust 核心：本機密鑰庫、加密、AWS、授權、請求、輪換同備份。 |
| `cli/` | `vaultcenter` CLI、MCP 伺服器，同 `vaultcenter-app`、`vaultcenter-backup`、`vaultcenter-rotate` 同 `vaultcenter-session` 執行檔。 |
| `src-tauri/` | 用 Tauri 2 做嘅桌面版。 |
| `src/` | React 介面、語言目錄同樣式。 |
| `scripts/` | Linux 打包、S3 服務、systemd 單元同鑰匙圈測試。 |
| `plugins/` | 俾 MCP 客戶端用、帶審核卡片嘅本機外掛。 |
| `tests/` | 用 Playwright 做嘅介面測試。 |
| `docs-site/` | 呢份 MkDocs 文件。 |

## 本機驗證 {#verificacao-local}

裝好 [編譯先決條件](install.md#compilar) 之後，喺根目錄執行：

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

鑰匙圈測試用一個用完即棄嘅工作階段。千祈唔好對住你嘅真實密鑰庫執行測試。

## 文件 {#documentacao}

巴西葡萄牙語係原文語言。頁面放喺 `docs-site/docs/pt-BR/`，每個翻譯放喺以語言代碼命名嘅資料夾，檔案名稱相同。每種語言嘅導覽標籤同主題文字，放喺 `docs-site/i18n/<código>.json`。

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` 會產生 `mkdocs.yml`，並且只包含所有頁面都已翻譯嘅語言。改咗葡萄牙語頁面之後，請更新翻譯，或者喺 pull request 入面講明邊啲落後咗。請保留標題識別碼（`{#...}`）、程式碼區塊同路徑，唔好翻譯。

## 應用程式嘅翻譯 {#traducoes-do-app}

修正或者新增介面語言嘅流程，見 [語言](languages.md#como-contribuir)。

## 品牌 {#marca}

個 V 字由兩條摺埋嘅綠色同薄荷色帶組成。中間嘅六角形切口，令人諗起保險箱機關嘅扣合。原始檔案係 `public/vaultcenter.png`，一個 1024 × 1024、帶透明度嘅 PNG，而發佈用嘅圖示由 `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` 產生。設計同程式碼用同一個 MIT 授權。

呢份文件入面嘅圖示來自 [Lucide](https://lucide.dev/)，即係應用程式用嘅同一套，採用 ISC 授權。
