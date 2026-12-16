# 参与贡献

VaultCenter 是开源嘞，用 [MIT 许可证](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE)。测试嘞时候用虚构嘞数据和临时文件夹。不要附上 `.env` 文件、真实账户嘞截图或者 SQLite 数据库。安全漏洞请走[私密渠道](security.md#comunicar-problemas)。

## 代码结构 {#estrutura-do-codigo}

| 文件夹 | 内容 |
| --- | --- |
| `core/` | Rust 写嘞核心：本机密钥库、加密、AWS、授权、申请、轮换和备份。 |
| `cli/` | 命令行工具 `vaultcenter`、MCP 服务器，还有 `vaultcenter-app`、`vaultcenter-backup`、`vaultcenter-rotate` 和 `vaultcenter-session` 这些二进制程序。 |
| `src-tauri/` | Tauri 2 写嘞桌面应用。 |
| `src/` | React 写嘞界面、语言目录和样式。 |
| `scripts/` | Linux 打包、S3 服务、systemd 单元和密钥环测试。 |
| `plugins/` | 给 MCP 客户端用嘞本地插件，带审核卡片。 |
| `tests/` | 用 Playwright 写嘞界面测试。 |
| `docs-site/` | 这份 MkDocs 文档。 |

## 本地验证 {#verificacao-local}

装好[编译前置条件](install.md#compilar)以后，在根目录运行：

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

密钥环测试用一次性嘞会话。千万别拿你真实嘞密钥库跑测试。

## 文档 {#documentacao}

巴西葡萄牙语是源语言。页面放在 `docs-site/docs/pt-BR/`，每种译文放在以语言代码命名嘞文件夹里，文件名都一样。每种语言嘞导航标签和主题文字放在 `docs-site/i18n/<código>.json` 里。

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` 会生成 `mkdocs.yml`，只收所有页面都翻译完嘞语言。改咧葡萄牙语嘞页面以后，要么更新译文，要么在 pull request 里说明哪些译文落后咧。标题标识符（`{#...}`）、代码块和路径不要翻译。

## 应用嘞翻译 {#traducoes-do-app}

要改正或者新增一种界面语言，流程见[语言](languages.md#como-contribuir)。

## 品牌 {#marca}

字母 V 由两条折起来嘞绿色和薄荷色带子拼成。中间嘞六边形缺口，让人想起保险柜机关嘞咬合。原始文件是 `public/vaultcenter.png`，一张 1024 × 1024 嘞透明 PNG，分发用嘞图标由 `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` 生成。设计和代码用同一个 MIT 许可证。

这份文档里嘞图标来自 [Lucide](https://lucide.dev/)，跟应用用嘞是同一套，许可证是 ISC。
