---
title: AWS Parameter Store
---

# AWS Parameter Store

1 人で作業するなら、ローカル保管庫で十分です。チームでキーを共有するには、AWS Systems Manager Parameter Store のプレフィックスを接続します。VaultCenter は、階層構造の `SecureString` パラメーターを扱い、ローカル保管庫と AWS の間で値を転送することはありません。

## アプリから接続する {#conectar-pelo-app}

1. [プロジェクトのプレフィックスに限定したアクセス](#exemplo-de-politica-de-leitura)を持つ AWS CLI v2 のプロファイルを設定します。保管庫セレクターを開き、アカウントの接続を選びます。プロファイルとリージョンを選択します。
2. STS が識別したアカウントを確認します。保管庫に名前を付け、`/equipe/dev` のようなフォルダーを指定します。個人のアカウントと組織のアカウントでは、別々の保管庫を使ってください。
3. **キー** で既存のパラメーターを選ぶか、`SecureString` を作成します。**プロジェクト** で、フォルダーと環境を登録します。**リンク** を使って、パスとプログラムが期待する名前を対応付けます。
4. ファイルから移行するには、**.env ファイルをインポート** を開きます。名前、重複、保存先を確認します。元のファイルは保持され、インポートは異なる値の置き換えを拒否します。
5. 信頼できるコマンドを認可して実行します。プロセスは変数を環境として受け取り、次回の実行では更新されたバージョンを受け取ります。

1 つのパラメーターで、同じ保管庫内の複数のプロジェクトをまかなえます。

| プロジェクト | 受け取る変数 | SSM での取得元 |
| --- | --- | --- |
| エディター | `MODEL_KEY` | `/equipe/dev/shared/model` |
| インデクサー | `API_KEY` | `/equipe/dev/shared/model` |

重複の比較は任意で、メモリ上で行われます。通常のキー一覧の取得では、メタデータだけを取得します。履歴からは、以前のバージョンを新しいバージョンとして復元できます。SSM での変更は、外部プロバイダーでキーを発行したり失効させたりしません。ターミナルでの同じ手順は、[ターミナルでの VaultCenter](cli.md#conectar-uma-conta)にあります。

## コンソールでパラメーターを探す {#encontrar-os-parametros-no-console}

Parameter Store は AWS Systems Manager (SSM) の一部です。[Systems Manager コンソール](https://console.aws.amazon.com/systems-manager/parameters/)で、保管庫と同じアカウントとリージョンを選び、**Parameter Store** を開きます。

## プロファイル {#perfis}

権限を絞った開発用の ID を使ってください。IAM Identity Center の場合は、`aws configure sso` でプロファイルを設定し、`aws sso login --profile equipe-dev` でセッションを更新します。コンソールログイン方式のプロファイルは、AWS CLI v2 のインストールが対応していれば、`aws login --profile equipe-dev` を使います。

デスクトップ版は、`PATH` にある AWS CLI を使ってプロファイルの一覧表示とログインの起動を行います。Rust SDK は選択したプロファイルを解決し、STS でアカウントを確認します。`credential_process` に依存するプロファイルはサポートされていません。パーティション `aws` の商用リージョンを使ってください。STS と SSM のエンドポイントはアプリが定義します。カスタムエンドポイントや中国のリージョンは使えません。

## 読み取りポリシーの例 {#exemplo-de-politica-de-leitura}

この例では架空のアカウントを使っています。権限を割り当てる前に、リージョン、アカウント、プレフィックスを調整してください。まずテスト環境から始め、ほかのポリシーですでに付与されている権限も確認します。

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Sid": "ListMetadataInRegion",
      "Effect": "Allow",
      "Action": "ssm:DescribeParameters",
      "Resource": "*",
      "Condition": { "StringEquals": { "aws:RequestedRegion": "us-east-1" } }
    },
    {
      "Sid": "ReadOnlyProjectParameters",
      "Effect": "Allow",
      "Action": ["ssm:GetParameter"],
      "Resource": "arn:aws:ssm:us-east-1:123456789012:parameter/equipe/dev/*"
    }
  ]
}
```

[DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) アクションには `Resource: "*"` が必要です。画面側で結果を絞り込んでいても、この権限があれば、アプリの外からリージョン内のほかのパラメーターのメタデータを照会できます。名前や説明にシークレットを入れないでください。名前そのものを隔離する必要がある場合は、アカウントを分けてください。

- バージョンの照会と復元を行うには、2 つ目のブロックに `ssm:GetParameterHistory` を追加します。この権限は現在のバージョンも公開する可能性があります。シークレットへの読み取りアクセスとして扱ってください。
- 作成、インポート、更新、復元を行うには、2 つ目のブロックに `ssm:PutParameter` を追加します。書き込みの検証には読み取りが必要です。削除の権限を必要とするフローはありません。
- 比較と実行では、`GetParameter` を 1 件ずつ使います。`GetParametersByPath` を許可したり、すべてのパスへ広くアクセスさせたりする必要はありません。
- カスタマー管理の KMS キーで保護されたパラメーターでは、そのキーのポリシーも確認してください。権限は正しいキーに限定します。読み取りには `kms:Decrypt` が必要で、Standard の書き込みは `kms:Encrypt`、Advanced は `kms:GenerateDataKey` を使います。[Parameter Store の暗号化に関するドキュメント](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html)を参照してください。
- 新しいパラメーターは Standard 階層を使います。書き込みに専用のキーを必須にするには、スペースを接続するときに KMS キーの完全な ARN を指定するか、`connect --kms-key-id ARN` を使います。キーは、選択したリージョンとアカウントに属している必要があります。ARN がない場合、作成時の既定は `alias/aws/ssm` です。更新では既存のキーと階層が保持され、識別子が必須の ARN と異なる場合は拒否されます。このオプションは、既存のパラメーターを移行することも、KMS による読み取りを制限することもしません。読み取りの制限は、IAM とキーのポリシーで適用してください。アプリの書き込み上限は 4096 バイトです。

アプリは、ユーザーの作成、IAM ポリシーの変更、アカウント間のアクセス許可、KMS キーのプロビジョニングを行いません。書き込みを有効にする前に、[Parameter Store のアクセスに関するガイド](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html)を確認してください。
