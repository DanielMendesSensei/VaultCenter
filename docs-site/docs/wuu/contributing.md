# 参与贡献

VaultCenter 是开源个，用 [MIT 许可证](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE)。测试个辰光，用虚构个数据搭临时文件夹。勿要附上 `.env` 文件、真实账户个截图，或者 SQLite 目录。安全漏洞，用 [私有渠道](security.md#comunicar-problemas)。

## 代码结构 {#estrutura-do-codigo}

| 文件夹 | 内容 |
| --- | --- |
| `core/` | Rust 核心：本机密钥库、加密、AWS、授权、请求、轮换搭备份。 |
| `cli/` | CLI `vaultcenter`、MCP 服务器，搭二进制文件 `vaultcenter-app`、`vaultcenter-backup`、`vaultcenter-rotate` 搭 `vaultcenter-session`。 |
| `src-tauri/` | 用 Tauri 2 做个桌面应用。 |
| `src/` | React 界面、语言目录搭样式。 |
| `scripts/` | Linux 打包、S3 服务、systemd 单元搭密钥环测试。 |
| `plugins/` | 给 MCP 客户端用、带审核卡片个本机插件。 |
| `tests/` | 用 Playwright 做个界面测试。 |
| `docs-site/` | 搿份 MkDocs 文档。 |

## 本机验证 {#verificacao-local}

装好 [编译个前置条件](install.md#compilar) 之后，勒根目录里运行：

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

密钥环测试用一个用完就丢个会话。千万勿要对侬真实个密钥库跑测试。

## 文档 {#documentacao}

巴西葡萄牙语是原文。页面放勒 `docs-site/docs/pt-BR/` 里，每种翻译放勒一个以语言代码命名个文件夹里，文件名一样。每种语言个导航标签搭主题文本，放勒 `docs-site/i18n/<código>.json` 里。

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` 生成 `mkdocs.yml`，只包括所有页面侪翻译完个语言。改了一页葡萄牙语个辰光，要更新翻译，或者勒 pull request 里讲清楚阿里些落勒后头。标题个标识符（`{#...}`）、代码块搭路径勿要翻译。

## 应用个翻译 {#traducoes-do-app}

修正或者新增界面语言个流程，见 [语言](languages.md#como-contribuir)。

## 品牌 {#marca}

字母 V 由两条折叠个绿色搭薄荷色带子组成。中间个六边形缺口，让人想起保险柜机构个咬合。原始文件是 `public/vaultcenter.png`，1024 × 1024 个带透明度个 PNG，发行用个图标由 `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` 生成。设计搭代码用同样个 MIT 许可证。

搿份文档里个图标来自 [Lucide](https://lucide.dev/)，搭应用用个是同一套，许可证是 ISC。
