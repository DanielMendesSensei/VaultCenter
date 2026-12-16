# 参与贡献

VaultCenter 是开源个，用 [MIT 许可证](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE)。测试个时候用虚构数据跟临时文件夹。莫附 `.env` 文件、真实账户个截图或者 SQLite 目录。碰到安全漏洞，用[私密渠道](security.md#comunicar-problemas)。

## 代码结构 {#estrutura-do-codigo}

| 文件夹 | 内容 |
| --- | --- |
| `core/` | Rust 写个核心：本地密钥库、加密、AWS、授权、请求、轮换跟备份。 |
| `cli/` | CLI `vaultcenter`、MCP 服务器，还有二进制文件 `vaultcenter-app`、`vaultcenter-backup`、`vaultcenter-rotate` 跟 `vaultcenter-session`。 |
| `src-tauri/` | Tauri 2 个桌面应用。 |
| `src/` | React 个界面、语言目录跟样式。 |
| `scripts/` | Linux 打包、S3 服务、systemd 单元跟密钥环测试。 |
| `plugins/` | 给 MCP 客户端用、带审核卡片个本地插件。 |
| `tests/` | 用 Playwright 写个界面测试。 |
| `docs-site/` | 这份 MkDocs 文档。 |

## 本地验证 {#verificacao-local}

装好[编译个前置条件](install.md#compilar)，在根目录运行：

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

密钥环测试用个是一次性个会话。千万莫拿你真个密钥库跑测试。

## 文档 {#documentacao}

巴西葡萄牙语是源语言。页面放得 `docs-site/docs/pt-BR/`，每种译文放得一个以语言代码命名个文件夹里，文件名都一样。每种语言个导航标签跟主题文字放得 `docs-site/i18n/<código>.json`。

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` 生成 `mkdocs.yml`，只收所有页面都翻译完哒个语言。改哒葡萄牙语页面，就要更新译文，或者在 pull request 里说明哪些落后哒。标题标识（`{#...}`）、代码块跟路径都不翻译，保持原样。

## 应用个翻译 {#traducoes-do-app}

要改正或者新增一种界面语言，流程见[语言](languages.md#como-contribuir)。

## 标志 {#marca}

这个 V 由两条折起来个绿色跟薄荷色条带组成。正中间个六边形镂空，让人想起保险柜机关个咬合。原始文件是 `public/vaultcenter.png`，一张 1024 × 1024 个透明 PNG，分发用个图标由 `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` 生成。设计跟代码用同一个 MIT 许可证。

这份文档里个图标来自 [Lucide](https://lucide.dev/)，跟应用用个是同一套，许可证是 ISC。
