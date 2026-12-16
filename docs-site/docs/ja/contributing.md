# コントリビュート

VaultCenter は、[MIT ライセンス](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE)のオープンソースです。テストには、架空のデータと一時的なフォルダーを使ってください。`.env` ファイル、実在するアカウントのスクリーンショット、SQLite のカタログは添付しないでください。セキュリティ上の問題には、[非公開の窓口](security.md#comunicar-problemas)を使ってください。

## コードの構成 {#estrutura-do-codigo}

| フォルダー | 内容 |
| --- | --- |
| `core/` | Rust のコア: ローカル保管庫、暗号化、AWS、認可、リクエスト、ローテーション、バックアップ。 |
| `cli/` | `vaultcenter` CLI、MCP サーバー、そしてバイナリ `vaultcenter-app`、`vaultcenter-backup`、`vaultcenter-rotate`、`vaultcenter-session`。 |
| `src-tauri/` | Tauri 2 によるデスクトップ版。 |
| `src/` | React によるインターフェース、言語カタログ、スタイル。 |
| `scripts/` | Linux のパッケージング、S3 サービス、systemd のユニット、キーリングのテスト。 |
| `plugins/` | MCP クライアント向けの、確認用のカードを含むローカルプラグイン。 |
| `tests/` | Playwright によるインターフェースのテスト。 |
| `docs-site/` | MkDocs によるこのドキュメント。 |

## ローカルでの検証 {#verificacao-local}

[ビルドの前提条件](install.md#compilar)をインストールしたうえで、ルートで次を実行します。

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

キーリングのテストは、使い捨てのセッションを使います。実際の保管庫に対してテストを実行しないでください。

## ドキュメント {#documentacao}

元の言語は、ブラジルのポルトガル語です。ページは `docs-site/docs/pt-BR/` にあり、各翻訳は、言語コードを名前にしたフォルダーに、同じファイル名で置きます。各言語のナビゲーションのラベルとテーマのテキストは、`docs-site/i18n/<código>.json` にあります。

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` は `mkdocs.yml` を生成し、すべてのページが翻訳されている言語だけを含めます。ポルトガル語のページを変更したら、翻訳も更新するか、プルリクエストで遅れている翻訳を知らせてください。見出しの識別子(`{#...}`)、コードブロック、パスは翻訳しないでください。

## アプリの翻訳 {#traducoes-do-app}

インターフェースの言語を修正または追加する手順は、[言語](languages.md#como-contribuir)にあります。

## ブランド {#marca}

V は、緑とミントの 2 本の折り返されたリボンを組み合わせたものです。中央の六角形の切り抜きは、保管庫の仕掛けのかみ合わせを思わせます。元のファイルは `public/vaultcenter.png` で、透明度のある 1024 × 1024 の PNG です。配布用のアイコンは、`npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` で生成します。デザインとコードには、同じ MIT ライセンスが適用されます。

このドキュメントのアイコンは、アプリと同じセットである [Lucide](https://lucide.dev/) のもので、ISC ライセンスです。
