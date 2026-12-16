# 参与贡献

VaultCenter 是开源项目，采用 [MIT 许可证](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE)。测试时请使用虚构数据和临时文件夹。不要附上 `.env` 文件、真实账户的截图或 SQLite 目录。安全漏洞请使用[私密渠道](security.md#comunicar-problemas)报告。

## 代码结构 {#estrutura-do-codigo}

| 文件夹 | 内容 |
| --- | --- |
| `core/` | Rust 核心：本地密钥库、加密、AWS、授权、请求、轮换和备份。 |
| `cli/` | 命令行工具 `vaultcenter`、MCP 服务器，以及二进制文件 `vaultcenter-app`、`vaultcenter-backup`、`vaultcenter-rotate` 和 `vaultcenter-session`。 |
| `src-tauri/` | 基于 Tauri 2 的桌面版。 |
| `src/` | React 界面、语言目录和样式。 |
| `scripts/` | Linux 打包、S3 服务、systemd 单元和密钥环测试。 |
| `plugins/` | 面向 MCP 客户端的、带审核卡片的本地插件。 |
| `tests/` | 使用 Playwright 的界面测试。 |
| `docs-site/` | 这份 MkDocs 文档。 |

## 本地验证 {#verificacao-local}

安装好[编译先决条件](install.md#compilar)后，在根目录运行：

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

密钥环测试使用一次性的会话。切勿对你真实的密钥库运行测试。

## 文档 {#documentacao}

巴西葡萄牙语是源语言。页面位于 `docs-site/docs/pt-BR/`，每种译文放在以语言代码命名的文件夹中，文件名相同。每种语言的导航标签和主题文本放在 `docs-site/i18n/<código>.json` 中。

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` 会生成 `mkdocs.yml`，并且只包含所有页面都已翻译的语言。修改葡萄牙语页面时，请同步更新译文，或在 pull request 中说明哪些译文滞后了。标题标识符（`{#...}`）、代码块和路径不要翻译。

## 应用翻译 {#traducoes-do-app}

修正或新增界面语言的流程见[语言](languages.md#como-contribuir)。

## 品牌 {#marca}

字母 V 由两条绿色和薄荷色的折叠带组合而成。中央的六边形镂空让人联想到保险柜机构的咬合。原始文件是 `public/vaultcenter.png`，一张 1024 × 1024、带透明度的 PNG，分发用的图标由 `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` 生成。设计和代码使用同一个 MIT 许可证。

本文档中的图标来自 [Lucide](https://lucide.dev/)，即应用所用的同一套图标，采用 ISC 许可证。
