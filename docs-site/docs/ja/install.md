# インストール

VaultCenter は Linux x86-64 向けに配布されています。パッケージは [GitHub のリリースページ](https://github.com/DanielMendesSensei/VaultCenter/releases)から入手できます。ダウンロードの確認用に、必ず `SHA256SUMS` ファイルが付いています。

!!! tip "AI にインストールしてもらいたいですか?"
    Claude Code や Codex のようにコマンドを実行できるエージェントを使っているなら、[インストール依頼](ai-setup.md)をコピーして会話に貼り付けてください。エージェントはこのページの手順を進め、あなたにしかできない操作のところで止まります。

## 要件 {#requisitos}

| 項目 | 用途 |
| --- | --- |
| glibc 2.39 以降の Linux x86-64 | 公開されているビルドはこのバージョンを必要とします。Fedora 40 以降、Ubuntu 24.04 以降、Debian 13 以降が対応しています。 |
| GNOME Keyring のような、ロック解除済みの Secret Service があるグラフィカルセッション | ローカル保管庫の暗号化キーを保存します。キーリングがないと、アプリは値の保存を拒否します。 |
| Zenity | システムの確認ウィンドウと、MCP のプロジェクト選択画面に使います。RPM と DEB パッケージでは依存関係として自動的にインストールされます。 |
| AWS CLI v2(任意) | AWS アカウントの接続、プロファイルの一覧表示、ログインを開くときだけ必要です。 |
| Python 3 とユーザー用 systemd(任意) | [S3 への自動バックアップ](s3-backup.md)と[ローカルプログラムのランチャー](local-apps.md)にだけ必要です。 |

## パッケージを選ぶ {#escolher-o-pacote}

| ファイル | 内容 |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Fedora と派生ディストリビューション向けのデスクトップ版です。CLI と任意のプログラムも `/usr/lib/vaultcenter/bin` に含まれます。 |
| `VaultCenter_<versão>_amd64.deb` | Debian と Ubuntu 向けの同じ内容です。 |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | インストーラーなしの完全版パッケージです。`vaultcenter-desktop`、`vaultcenter`、`vaultcenter-app`、`vaultcenter-backup`、`vaultcenter-rotate`、`vaultcenter-session`、S3 のスクリプト、systemd のユニットが入っています。 |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | Codex と ChatGPT Desktop 向けのローカルプラグインとしての MCP App です。Claude では、同じカードが `vaultcenter mcp` サーバーから提供されるため、追加のパッケージは不要です。[エージェントと MCP](agents.md#widget-e-revisao-em-lote)を参照してください。 |
| `SHA256SUMS` | 上記すべてのファイルのチェックサムです。 |

## ダウンロードを検証する {#conferir-os-downloads}

`SHA256SUMS` をパッケージと同じフォルダーにダウンロードして、次を実行します。

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

ダウンロードした各ファイルが `OK` と表示される必要があります。チェックサムはコピーが壊れていないことを確認するものですが、誰が作成したかまでは保証しません。パッケージは作者がローカルでビルドしており、電子署名はありません。証明がある場合の確認方法は、[配布](security.md#distribuicao)のセクションで説明しています。

## インストールする {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.3-1.x86_64.rpm
    ```

=== "Debian と Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.3_amd64.deb
    ```

=== "完全版パッケージ (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.3-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.3-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    `~/.local/bin` が `PATH` に入っていることを確認してください。デスクトップ版は `vaultcenter-desktop` で起動します。

`0.7.3` は、ダウンロードしたバージョンに置き換えてください。インストールしたら、アプリケーションメニューから VaultCenter を開き、[はじめに](quickstart.md)に進みます。

!!! note "RPM と DEB パッケージの CLI"
    システムのパッケージは CLI を `/usr/lib/vaultcenter/bin` に置きます。ここは `PATH` に入っていません。ターミナルで `vaultcenter` を使うには、ホームフォルダーにシンボリックリンクを作成します。

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## アップデートする {#atualizar}

新しいパッケージを、以前のものの上からインストールします。カタログ、パスワード、プロジェクト、紐付けはそのまま残ります。大きなアップデートの前には、[暗号化バックアップ](local-vault.md#criar-uma-copia)を作成してください。各バージョンのリリースノートは[リリース](releases.md)にあります。

## ファイルの場所 {#onde-ficam-os-arquivos}

Linux では、カタログは `~/.local/share/vaultcenter` にあります。`$XDG_DATA_HOME` が定義されている場合は `$XDG_DATA_HOME/vaultcenter` です。2 つのインストールを分けたいときは、アプリや CLI を開く前に、`VAULTCENTER_HOME` に絶対パスを設定します。[ローカル保管庫のガイド](local-vault.md#recuperar-em-outro-computador)に例があります。

## ソースコードからビルドする {#compilar}

安定版の Rust、Node.js 22.12 以降(22 系)、そして [Tauri 2 の前提条件](https://v2.tauri.app/start/prerequisites/)をインストールします。Linux では、D-Bus、WebKitGTK 4.1、GTK 3 の開発用ファイルも必要です。

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Linux x86-64 のパッケージを作るには、プロジェクトのルートで次を実行します。マッピング用の変数により、ホームフォルダーのパスがバイナリに書き込まれるのを防ぎます。

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

実行ファイルは `target/release` に作成されます。`$out` フォルダーには 4 つのパッケージと `SHA256SUMS` が出力されます。デスクトップ版なしで CLI だけをインストールするには、次のようにします。

```sh
cargo install --locked --path cli
```

## アンインストールする {#desinstalar}

システム上のパッケージ名は `vault-center` です。`sudo dnf remove vault-center` または `sudo apt remove vault-center` で削除します。`~/.local/share/vaultcenter` のカタログとキーリングのエントリは、コンピューターに残ります。このフォルダーを削除する前に、復元できるバックアップがあるか確認してください。バックアップがないと、値は戻りません。
