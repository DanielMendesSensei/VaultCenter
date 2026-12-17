---
title: ターミナル
---

# ターミナルでの VaultCenter

`vaultcenter` バイナリは、デスクトップ版と同じカタログ、パスワード、紐付けを使います。`-w` を付けない場合の対象は、ローカル保管庫です。保護された操作では、パスワードはターミナルでエコーなしで読み取られます。最初に保護された操作を行うときに、パスワードを設定できます。メタデータの参照と、有効な認可があるタスクの実行は、ウィンドウがロックされていても引き続き利用できます。

完全版パッケージには、任意のプログラムが 2 つ含まれています。承認済みのポリシーの処理と OpenAI のサービスアカウントの管理には、[`vaultcenter-rotate`](rotation.md) を使います。一時的な AWS 認証情報でタスクを認可するには、[`vaultcenter-session`](temporary-sessions.md) を使います。RPM と DEB パッケージでは、これらのプログラムは `/usr/lib/vaultcenter/bin` にあります。

## ローカル保管庫 {#cofre-local}

プロジェクトのフォルダーで実行します。コピーには、ローカルキーのすべてのバージョンが含まれます。プロジェクトの外にある新しいファイルを選んでください。

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

保管庫が空のインストールでは、`vaultcenter recover "$HOME/VaultCenter.vcbackup"` を使います。コンピューターを移行する前に、[復元ガイド](local-vault.md)を確認してください。

## AWS アカウントなしでテストする {#teste-sem-conta-aws}

リポジトリのルートで、安定版の Rust を使って CLI をインストールします。

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

`demo` プロファイルには、架空のバージョンとデータだけが保存されます。`simular` コマンドは、プロセスを起動せずに、使用中のバージョンを更新します。デモでは `save` の入力は無視され、シークレットのファイルの読み取りとエクスポートは拒否されます。

すべてのコマンドが `--help` を受け付けます。結果ごとに 1 行の JSON が必要なときは `--json` を使います。標準の環境は `dev` です。AWS アカウントとデモは `-w` で、プロジェクトは `-p` で、明示的に選択してください。現在のディレクトリだけでアカウントが決まることはありません。

## アカウントを接続する {#conectar-uma-conta}

以下の例は架空の名前を使っています。AWS CLI v2 で、自分のプレフィックスに必要な最小限の権限を持つプロファイルを設定します。IAM Identity Center では `--sso` を使います。プロファイルが `aws login` を使う場合は、このオプションを外してください。`ACCOUNT_ID` に、期待するアカウントの 12 桁の番号を設定し、接続する前に `identify` の結果と照合します。

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter は STS で ID を検証し、参照を選択したプレフィックスに限定します。AWS のプロファイルと IAM ポリシーも、この分離に従う必要があります。個人のアカウント、会社、必要なアクセスレベルが異なる環境には、別々のワークスペースを使ってください。

## キーを作成して共有する {#criar-e-compartilhar-uma-chave}

`save` コマンドは、エコーなしで値を求めます。引数にシークレットを入れないでください。`--stdin` を使うと、別のプロセスからのプライベートなチャネルで直接値を渡せます。読み取りでは末尾の改行を 1 つ取り除き、最大 4096 バイトまで受け付けます。通常の作成は、パスがすでにある場合は失敗します。

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

各プロジェクトのフォルダー内で、環境ごとに 1 回 `init` を使います。以下では、最初のブロックがエディターのフォルダー、2 つ目のブロックがインデクサーのフォルダー用です。

```sh
vaultcenter -w equipe -p editor init
vaultcenter -w equipe -p editor bind MODEL_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p editor doctor
```

```sh
vaultcenter -w equipe -p indexador init
vaultcenter -w equipe -p indexador bind API_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p indexador doctor
```

アプリごとに、同じパラメーターに別の名前を使えます。`bind` は参照をマージします。既存の紐付けのパスを変更するには、取得元を確認してから `bind --replace NOME=/caminho` を使います。ローカルの紐付けだけを削除するには、`unbind NOME` を使います。フォルダーや紐付けを変更すると、その環境の実行の認可は無効になります。

異なるパスにすでに保存されている重複を調べるには、`vaultcenter -w equipe compare --confirm` を使います。この確認により、そのアカウントで紐付けられた最大 60 個のパラメーターについて、復号した状態での読み取りが認可されます。比較はメモリ上で行われ、同じ値を持つパスのグループだけが返されます。参照が自動的に置き換えられることはありません。

## インポートとエクスポート {#importar-e-exportar}

プロジェクトのルートで、`scan` を使ってローカルのファイル名を一覧し、`--apply` なしの `import` でプレビューを読み取ります。名前、機密データの兆候、重複を確認してください。名前による分類は、確認の補助です。

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- リーダーが受け付けるのは、`.env`、`.env.sufixo`、`nome.env` の形式で、最大 1 MiB、最大 512 変数の UTF-8 の通常ファイルです。インポートにはプロジェクト内のファイルが必要です。シェルの実行や変数展開は行われません。
- 複数の変数を選択するには、`--map` を繰り返します。`--apply` を付けると、CLI はファイルを再読み込みし、書き込み中にその読み取りの一貫性を確認して、その実行時点の値を使います。以前のプレビューが、ファイルのバージョンを保持することはありません。
- 保存先にすでに同じ値がある場合は、再利用できます。異なる値がある場合は、インポートが中止されます。複数の作成の途中でネットワークが失敗すると、一部のパラメーターだけが SSM に残ることがあります。繰り返す前に、`list` と `audit` で確認してください。元のファイルはそのまま残ります。
- エクスポートは、プログラムがディスク上のデータを必要とする場合だけにしてください。`vaultcenter -w equipe -p editor export .env.local --confirm` は、プロジェクトのフォルダーに、Unix ではモード `0600` のプレーンテキストの新しいファイルを作成します。既存のファイルは置き換えられません。ディレクトリの権限と Git の除外ルールを確認してください。

## 認可して実行する {#autorizar-e-executar}

実行ファイル、ディレクトリ、スクリプト、依存関係を確認します。可能なら絶対パスを使ってください。パッケージマネージャーを承認すると、それが起動するコードへのアクセスも与えることになります。引数はローカルの登録に含まれるため、シークレットを含めてはいけません。

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

承認では、パスワードとターミナルでの確認が求められます。標準では 60 分間有効で、1 分から 1440 分の間で設定できます。呼び出しでは、`--` の後ろに、まったく同じコマンドと引数を繰り返す必要があります。コアは、リビジョン、フォルダー、紐付け、実行ファイルの SHA-256 を確認します。インタープリターが読み込むスクリプトと依存関係は、引き続きあなたの責任です。

3 つのストリームが対話型のターミナルにつながっているとき、プログラムはそのターミナルを受け取ります。いずれかのストリームがリダイレクトされている場合は、入出力なしで 5 分の上限がある、[エージェント](agents.md)の制限モードが適用されます。`run` コマンドは、プログラムの終了コードが 0 から 255 の間であれば、それを返します。

## キーをローテーションして利用側を探す {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

履歴にある実際の番号を使ってください。復元すると、SSM に別のバージョンが作成されます。このサービスには、確認と書き込みの間のアトミックな条件付き交換はありません。不一致や失敗があったときは、繰り返す前に履歴を確認してください。パラメーターを更新しても、外部プロバイダーの認証情報が作成されたり失効したりすることはありません。

診断では、利用可能なパラメーターを、VaultCenter が記録した最後の実行と比較します。新しいキーは、次回の起動時にだけプログラムに届きます。`doctor` は、すべてが最新なら 0、名前の欠落や古いバージョンがあれば 2、照会に失敗した場合は 1 で終了します。

## 参照だけを持ち運ぶ {#transportar-apenas-referencias}

現在のフォルダーに新しい `vault.toml` を作成するには、`vaultcenter -w equipe -p editor manifest write` を実行します。マニフェストには、プロジェクトに登録されている環境が含まれます。環境が 1 つのプロジェクトなら、ファイルは次のようになります。

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

ファイルを共有する前に、名前とパスの機密性を確認してください。ファイルには、値、実行用のローカルパス、認可は含まれません。別のマシンでは、ワークスペースを登録し、プロジェクトのフォルダーに入って、確認を行います。

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

2 行目は、**その環境** のローカルの紐付けを、その時点でファイルにあるものに置き換えます。マニフェストを自動的に読み込むコマンドはありません。実行を認可する前に、タスクをもう一度確認してください。

## コマンドリファレンス {#referencia-de-comandos}

すべてのコマンドに共通のオプション:

| オプション | 効果 |
| --- | --- |
| `-w`, `--workspace` | 保管庫を選びます。指定しない場合は、ローカル保管庫です。AWS とデモでは、常に明示的に選択します。 |
| `-p`, `--project` | VaultCenter に登録されたプロジェクトです。 |
| `-e`, `--env` | プロジェクトの環境です。標準は `dev` です。 |
| `--json` | 結果ごとに 1 行の JSON を出力します。スクリプト向けです。 |

| コマンド | 内容 |
| --- | --- |
| `demo` | AWS にアクセスしない、独立したデモを準備します。 |
| `profiles` | AWS CLI のローカルプロファイルを一覧表示します。 |
| `login --profile P --region R [--sso]` | ブラウザーでプロファイルの認証を開きます。 |
| `identify --profile P --region R` | STS でプロファイルのアカウントを確認します。 |
| `workspaces` | 登録済みの保管庫を一覧表示します。 |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | セッションを検証したうえで、`-w` の保管庫をアカウント、リージョン、プレフィックスに結び付けます。 |
| `list` | キーのメタデータだけを一覧表示します。 |
| `compare --confirm` | 紐付けられた最大 60 個のキーをメモリ上で比較し、重複しているパスだけを表示します。 |
| `save CAMINHO [--expected-version N] [--stdin]` | キーを作成するか、新しいバージョンを書き込みます。値はエコーなしで読み取ります。 |
| `history CAMINHO` | 値を除いて、バージョンを一覧表示します。 |
| `restore CAMINHO --version N --expected-version M --confirm` | 古いバージョンを新しいバージョンとしてコピーします。 |
| `projects` | プロジェクトと紐付けを一覧表示します。 |
| `init` | `-w`、`-p`、`-e` に対して、現在のフォルダーを登録します。 |
| `bind NOME=/caminho... [--replace]` | 紐付けを追加します。変更すると、その環境の認可が取り消されます。 |
| `unbind NOME...` | キーを削除せずに、ローカルの紐付けだけを削除します。 |
| `manifest write` / `manifest apply [--confirm]` | 現在のフォルダーの `vault.toml` を書き込む、または適用します。 |
| `scan` | 現在のフォルダーの `.env` ファイルを、開かずに一覧表示します。 |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | インポートのプレビューを表示します。`--map` と `--apply` を付けたときだけ書き込みます。 |
| `doctor` | 欠落している名前と古いバージョンを示します。未解決のものがあれば、2 で終了します。 |
| `export ARQUIVO --confirm` | 値をプレーンテキストで、権限を制限した新しいファイルに書き込みます。 |
| `backup ARQUIVO` | ローカル保管庫のすべてのバージョンの暗号化コピーを作成します。 |
| `recover ARQUIVO` | 空のローカル保管庫にコピーを復元します。 |
| `approve [--ttl-minutes N] -- COMANDO...` | 特定のコマンドを、1 分から 1440 分(標準は 60 分)の間で認可します。 |
| `revoke -- COMANDO...` | 特定のコマンドの認可を取り消します。 |
| `run -- COMANDO...` | 認可されたタスクを実行します。 |
| `audit` | 値を除いて、ローカルのイベントを表示します。 |
| `request NOME` | アクセスを許可せずに、ローカルのアクティビティにリクエストを記録します。 |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | stdio 上の MCP サーバーを起動します。[エージェントと MCP](agents.md)を参照してください。 |

各コマンドは `--help` を受け付け、オプションの詳細な説明を表示します。
