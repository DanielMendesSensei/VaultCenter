---
title: ホーム
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# 1 つのキーを複数のプロジェクトで。`.env` がディスクに散らばりません

VaultCenter は開発用のシークレットをお使いのコンピューター上に保存し、システムのキーリングで暗号化します。そして、あなたが認可したプログラムにだけ、それぞれの値を渡します。チームで共有したくなったら、AWS Parameter Store に接続できます。

<div class="vc-actions" markdown>
[:lucide-download: インストール](install.md){ .md-button .md-button--primary }
[:lucide-bot: AI を使ってインストール](ai-setup.md){ .md-button }
[:lucide-circle-play: はじめに](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![VaultCenter のキー画面。OpenAI のキーはバージョン 2 で、2 つのプロジェクトで使われています。1 つは最新で、もう 1 つはまだバージョン 1 のままです。](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">バージョン 0.7.1 · Linux x86-64 · MIT ライセンス</span>

## できること {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **ローカル保管庫**

    ---

    キーを作成し、`.env` をインポートして、すべてのバージョンを XChaCha20-Poly1305 で保存します。オフラインで動作し、どこにもアカウントを作る必要はありません。

    [ローカル保管庫と復元](local-vault.md)

-   :lucide-folder:{ .lg } **プロジェクトと紐付け**

    ---

    同じキーを複数のプロジェクトに紐付けられます。変数名はプロジェクトごとに、プログラムが期待する名前を使えます。古いバージョンをまだ使っているプロジェクトも確認できます。

    [基本概念](concepts.md)

-   :lucide-bot:{ .lg } **AI からのリクエスト**

    ---

    エージェントは MCP を通じて、キーの生成、保存、インポート、紐付けを依頼します。あなたはアプリ上でパスワードとシステムの確認を使って承認します。値がチャットを通ることはありません。

    [エージェントと MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **ローテーションと通知**

    ---

    有効期限のリマインダーを受け取り、新しい内部シークレットを定期的に生成し、OpenAI のサービスアカウントのキーを更新できます。

    [ローテーションと通知](rotation.md)

-   :lucide-cloud:{ .lg } **AWS はオプション**

    ---

    プロファイル、アカウント、リージョンごとに Parameter Store のプレフィックスを接続できます。数分で失効する AWS セッションをプログラムに渡すこともできます。

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **暗号化バックアップ**

    ---

    復元フレーズで保護したコピーを作成できます。Linux では、変更のたびに新しいコピーを自分の S3 バケットへ送れます。

    [S3 への自動バックアップ](s3-backup.md)

-   :lucide-terminal:{ .lg } **ターミナル**

    ---

    `vaultcenter` CLI はアプリと同じ保管庫を使います。インポート、紐付け、バージョンの確認、認可済みタスクの実行ができます。

    [ターミナルでの VaultCenter](cli.md)

-   :lucide-languages:{ .lg } **50 言語**

    ---

    インターフェースはシステムの言語に従い、ネットワークなしで動作します。このドキュメントも同じ言語に対応しています。

    [言語](languages.md)

</div>

## 仕組み {#como-funciona}

1. **キーを 1 回だけ保存します。** 値はローカル保管庫で暗号化されます。暗号化キーは、データベースの外にあるシステムのキーリングに保管されます。
2. **各プロジェクトがそのキーを指します。** エディターは `MODEL_KEY`、インデクサーは `API_KEY` を受け取り、どちらも `/local/shared/model` から読み込まれます。
3. **認可されたプログラムだけが値を受け取ります。** 実行ファイル、フォルダー、引数を確認して認可し、実行します。次回の実行では、プログラムはキーの新しいバージョンを受け取ります。

!!! tip "認証情報がなくても試せます"
    アプリの最初の画面で **サンプルデータで試してみる** を選びます。デモでは架空の値を使い、AWS を呼び出さず、プログラムも起動しません。手順は[はじめに](quickstart.md#experimentar-com-dados-de-exemplo)にあります。

## 実際のデータで使う前に {#antes-de-usar-com-dados-reais}

デスクトップ版は Fedora 44 x86-64 でテストしています。Windows と macOS はまだ検証していません。認可されたプログラムは、受け取った変数を読み取って送信できます。そのため、確認したものだけを認可してください。本番のシークレットを保管庫に入れる前に、[セキュリティモデル](security.md)をお読みください。
