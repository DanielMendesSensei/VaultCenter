---
title: S3 へのバックアップ
---

# Linux からの S3 へのポータブルバックアップ

このサービスは、ユーザーがログインしている間、ローカル保管庫を監視します。SQLite に書き込みがあると 2 秒待ち、最後に確認済みのアップロードとの状態を比較して、変更があればコピーを作成します。ログイン後と、およそ 5 分ごとにも確認が行われます。短時間に変更が重なった場合は、キーの複数のバージョンを含む 1 つのコピーだけが作成されることがあります。

ファイルの形式は引き続き `VCBACK01` です。シリーズを有効にしたときに選んだコピーと同じ復元フレーズを使ってください。復元するには、必要なバージョンをダウンロードし、空の保管庫で **バックアップを復元** を開きます。コピーには、参照、値、バージョン履歴が含まれます。プロジェクトのマニフェストと実行の権限は別になっています。このサービスは、SQLite のデータベース、認証データ、キーリングのエントリを AWS にコピーしません。

## 初回のインストール {#primeira-instalacao}

この設定は任意です。インストーラーは、アカウント、バケット、IAM ユーザーを作成しません。標準のローカル保管庫を使い、ユーザー用 systemd とロック解除済みの Secret Service がある Linux のグラフィカルセッションで動作します。すでにこのマシンにサービスがある場合は、[運用](#operacao-no-computador-configurado)のセクションで状態を確認してください。既存の設定の上からインストールをやり直さないでください。

1. VaultCenter で最新のポータブルコピーを作成し、空の保管庫で復元を確認します。フレーズは別に保管してください。設定が終わるまでは、キーの編集を避けます。
2. 対象の AWS アカウントで、汎用のプライベートな S3 バケットを用意します。ACL は無効、パブリックアクセスのブロックはすべて有効、SSE-S3 を使い、[バージョニングを有効](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html)にします。バージョニングを初めて有効にしたら、15 分待ってください。名前にはピリオドを含めないでください。オブジェクト `portable/VaultCenter.vcbackup` は空いている必要があります。保管庫ごとに別のバケットを使います。
3. アップロード専用の IAM ユーザーを作成します。カスタムのパス、コンソールログイン、グループ、ほかの権限は付けません。下の `meu-bucket-de-backup` を選んだ名前に置き換えて、ポリシーをユーザーに割り当てます。専用のアクセスキーを作成し、ターミナルで入力できるように準備してください。管理用の認証情報は使わないでください。

```json
{
  "Version": "2012-10-17",
  "Statement": [{
    "Effect": "Allow",
    "Action": "s3:PutObject",
    "Resource": "arn:aws:s3:::meu-bucket-de-backup/portable/VaultCenter.vcbackup",
    "Condition": {
      "Bool": { "aws:SecureTransport": "true" },
      "StringEquals": { "s3:x-amz-server-side-encryption": "AES256" }
    }
  }]
}
```

4. Python 3.11 以降、`/usr/bin/secret-tool`、`/usr/bin/systemctl`、`~/.local/bin/aws` の AWS CLI v2 があることを確認します。AWS CLI v2 を別のパスで使っている場合は、期待される場所にその実行ファイルへのシンボリックリンクを作成してください。保管庫を所有しているのと同じ Linux アカウントで、`sudo` なしで行います。
5. RPM または DEB をインストールしている場合は、`/usr/lib/vaultcenter` に移動します。完全版の `.tar.gz` パッケージの場合は、`bin/` と `scripts/` を含む展開したフォルダーに移動します。次のコマンドを Bash で実行します。最初の 4 つの項目は、宛先を指定するものです。どれもアクセスキーの ID ではありません。

```bash
read -r -p 'Nome do bucket S3: ' bucket
read -r -p 'Número da conta AWS (12 dígitos): ' account
read -r -p 'Região do bucket: ' region
read -r -p 'Nome do usuário IAM exclusivo: ' uploader
read -r -p 'Caminho absoluto do backup portátil: ' backup
python3 -I -B scripts/install-portable-s3.py \
  --bucket "$bucket" --account "$account" --region "$region" \
  --user "$uploader" --backup "$backup"
```

宛先を確認し、`ATIVAR` と入力して、非表示のフィールドにローカルパスワードとコピーのフレーズを入力します。続いて、インストーラーの 2 つの非表示フィールドに、IAM のアクセスキー ID とシークレットアクセスキーを入力します。これらの値は、コマンドラインに入れないでください。最初のアップロードでは、確認済みのコピーそのものを使います。モニターは、S3 が書き込みを確認してから有効になります。

インストーラーが再開できると示した場合は、同じパラメーターと、同じ配布物で `--resume` を付けて、コマンドをもう一度実行します。ローカルの受領確認がないのにオブジェクトがすでにある場合は、再試行する前に、AWS 上のバージョンとファイルを確認してください。最初のアップロードが、既存のオブジェクトを置き換えることはありません。

## 認可と制限 {#autorizacao-e-limites}

- 認可はローカルのもので、MCP からは独立しています。`vaultcenter-backup enable` コマンドは、ターミナルでの確認、ローカルパスワード、すでにテスト済みのバックアップのフレーズを求めます。認可する前に、ファイルを認証し、その内容を保管庫と比較します。
- このシリーズでは、新しい Argon2id のソルトを使います。VaultCenter が保管するのは、ソルトとシリーズの導出された鍵だけで、システムの鍵で暗号化され、保管庫の識別情報と S3 の宛先に結び付けられます。各ファイルは、ランダムな 192 ビットのノンスと XChaCha20-Poly1305 を使います。パスワードと復元フレーズは、設定に含まれません。
- 導出された鍵があれば、そのシリーズの自動コピーを開けます。ローカルのセッションとキーリングを保護してください。ファイルを生成するプロセスは、メモリ上で値にアクセスする必要があります。S3 との連携が受け取るのは、暗号化されたファイルです。
- 認可は、取り消すまで有効です。新しい手動バックアップを作成したり、ローカルパスワードを変更したりしても、自動シリーズのフレーズは変わりません。フレーズを入れ替えるには、アクセスを取り消し、同じ保管庫の最近のコピーで新しいシリーズを認可します。古いバージョンには、引き続きそれを作ったときのフレーズが必要です。
- 送信側は、Secret Service の専用認証情報と、AWS CLI 用の封印された匿名ディスクリプターを使います。マシンの管理用プロファイルは使いません。必要な IAM の許可は、HTTPS と SSE-S3 AES256 を条件とする、オブジェクト `portable/VaultCenter.vcbackup` への `s3:PutObject` です。送信側には、読み取り、一覧表示、削除を許可しないでください。復元には、読み取り権限のある別のログインが必要です。
- ACL を無効にし、バージョニングを有効にし、パブリックアクセスをブロックしたプライベートなバケットを使ってください。システムは、STS 経由でアカウントとユーザー、バケットの期待される所有者、SHA-256 のチェックサムの応答、バージョン識別子を確認します。ローカルのファイルと受領確認は、S3 の確認のあとにだけ更新されます。応答が失われた場合、再送信で新しいバージョンができることがあります。
- バージョニングにより、以前の世代が保存されます。管理権限を持つ人は、それらを削除できます。このサービスは Object Lock を使わず、有効期限や自動削除も設定しません。

## 設定済みのコンピューターでの運用 {#operacao-no-computador-configurado}

補助コマンド `vaultcenter-backup` は、Linux 上で別途ビルドされます。サービスのインストールは任意で、ローカルに限られます。標準のアプリが AWS アカウントを有効にしたり、クラウドのリソースを作成したりすることはありません。

| コンポーネント | 場所 |
| --- | --- |
| 認可コマンド | `~/.local/bin/vaultcenter-backup` |
| ジェネレーターと送信側 | `~/.local/libexec/vaultcenter-backup` と `~/.local/libexec/vaultcenter-s3.py` |
| プライベートな設定 | `~/.config/vaultcenter-s3/config.json` |
| 最後に確認されたコピー | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| S3 の受領確認 | `~/.local/state/vaultcenter-s3/latest.json` |
| ユーザー用ユニット | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

受領確認には、UTC の日時、件数、S3 のバージョン識別子、宛先、暗号化されたファイルのダイジェストが記録されます。マーカー `~/.local/state/vaultcenter-s3/pending` は、直近の試行が失敗したことを示します。セッションが開いている間、サービスは失敗の通知を 1 時間に最大 1 回表示します。変更のないコピーは、AWS への通信を発生させません。

モニターと最近の試行を確認するには、次を使います。

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

アップロードを一時停止するには、次を使います。

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

認可がまだ有効な間に再開するには、次を使います。

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

シリーズを取り消すには、アップロードを一時停止して、ローカルのターミナルで `vaultcenter-backup revoke` を実行します。このコマンドは、暗号化された認可を削除します。以前のバックアップは残ります。マシンを完全に廃棄するときは、IAM で専用の認証情報も無効にし、Secret Service のエントリを削除してください。ローカルのアクセスを取り消しても、ネットワーク上の認証情報が無効になるわけではありません。

## 隔離されたテスト {#teste-isolado}

このテストは、メモリ上の一時フォルダー、別のキーリング、ネットワーク接続のない S3 API のシミュレーションを使います。Linux、Bubblewrap、GNOME の Secret Service、D-Bus、Python 3、pexpect が必要です。

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
