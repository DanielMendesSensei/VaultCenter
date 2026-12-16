---
title: プロバイダー
---

# プロバイダー別のローテーションと一時的なアクセス

2026年12月15日時点の調査です。この表は、**プロバイダー** が提供している機能を説明するものです。保管庫にキーがあるからといって、そのキーの種類、発行者の権限、連携が利用できるかどうかが確認できるわけではありません。

**ローテーション** とは、別の認証情報を発行し、利用側を更新し、テストして、発行元のサービスで以前のものを無効にすることです。保管庫に保存した値を置き換えるだけでは、プロバイダー側では以前のキーが有効なままです。**一時的なアクセス** は、期限のある認証情報を使います。ワークロード ID フェデレーション (WIF) では、サービスが信頼できる ID の証明を短期間のトークンと交換します。

**VaultCenter 0.7.0 では**、アプリが[キーごとの通知と内部シークレットの生成](rotation.md)を提供します。ターミナルでは、OpenAI のサービスアカウントの新しい参照に対するローテーションと、[一時的な AWS セッション](temporary-sessions.md)が使えます。表のそのほかの機能は、プロバイダー側のオプションであり、このバージョンにはネイティブの自動化はありません。連携を選ぶには、認証情報を発行したサービスと ID を確認する必要があります。

| サービス | 発行元での発行と失効 | 一時的なオプションと制限 |
| --- | --- | --- |
| OpenAI API | [Admin API](https://developers.openai.com/api/docs/guides/api-keys) では、スコープと有効期間を指定して[サービスアカウント用に発行](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/projects/subresources/service_accounts/subresources/api_keys/methods/create)し、[ID を指定して失効](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/projects/subresources/api_keys/methods/delete)できます。個人用キーの発行は別の流れになります。 | [WIF](https://developers.openai.com/api/docs/guides/workload-identity-federation) には、発行者とサービスアカウントへのマッピングが必要です。Codex の認証には独自の設定があります。 |
| Anthropic API | [Console では有効期限を任意で付けたキーを発行](https://platform.claude.com/docs/en/manage-claude/api-keys)できます。[Admin API](https://platform.claude.com/docs/en/manage-claude/admin-api) では、既存のキーの照会と無効化ができます。代わりのキーの発行は、引き続きコンソールで行います。 | 互換性のある ID を持つワークロード向けの [WIF](https://platform.claude.com/docs/en/manage-claude/authentication) があります。すでに設定された静的なキーが、SDK で優先されることがあります。 |
| AWS IAM と S3 | [IAM](https://docs.aws.amazon.com/IAM/latest/UserGuide/id-credentials-access-keys-update.html) では、2 つ目のペアを作成し、利用側を移行して、最初のペアを無効化してから削除できます。権限と、2 つ目のペア用の空きが必要です。 | [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) は、有効期間が限られた ID、シークレット、セッショントークンを提供します。アカウントと、ロールの信頼ポリシーを確認してください。S3 互換のストレージというだけでは、IAM や STS のサポートは保証されません。 |
| Amazon Bedrock | [長期トークン](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-how.html)は、IAM のキーペアとは別の、サービス固有の認証情報を使います。 | [短期トークン](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html)は、最大 12 時間、または元のセッションが終わるまでのどちらか早いほうまで有効です。SDK は一時的な AWS 認証情報も受け付けます。 |
| Vercel | [API と CLI](https://vercel.com/docs/accounts/access-tokens) では、トークンを[作成して失効](https://vercel.com/docs/cli/tokens)できます。ほかのトークンを発行するには、CLI に従来型の個人用トークンが必要です。ログインの OAuth セッションや、プロジェクトに限定されたトークンでは足りません。 | 有効期限を設定するか、ポリシーを設定した [CI での OIDC](https://vercel.com/docs/cli/oidc) を使います。 |
| Vercel AI Gateway | [ゲートウェイのキー](https://vercel.com/docs/ai-gateway/authentication-and-byok)は、ダッシュボードで別に管理され、失効させるまで有効です。 | Vercel にデプロイされたアプリケーションでは、ゲートウェイは OIDC を受け付けます。別のゲートウェイにこの規則を当てはめる前に、発行者を確認してください。 |
| Clerk | [Platform API](https://clerk.com/docs/reference/platform-api/tag/applications) には、管理下のアプリケーション向けに、移行期間つきの `rotate_secret_keys` があります。通常のバックエンドキーは、[ダッシュボード](https://clerk.com/docs/guides/secure/rotate-api-keys)で別のキーを追加して検証し、以前のものを廃止できます。 | [アプリケーションがユーザーや組織向けに発行するキー](https://clerk.com/docs/guides/development/machine-auth/api-keys)には期限を付けられます。バックエンドのシークレットキーの代わりにはなりません。 |
| Stripe | [ダッシュボード](https://docs.stripe.com/keys)では、キーを入れ替え、古いキーの失効を予約できます。[Webhook の署名シークレット](https://docs.stripe.com/webhooks#roll-endpoint-signing-secrets)には、重複期間を任意で設けられる独自のローテーションがあります。 | 制限付きキーで権限を減らせます。Webhook の移行期間は、決済 API への一時的なアクセスを与えるものではありません。 |
| PostgreSQL と Amazon RDS | [PostgreSQL](https://www.postgresql.org/docs/current/sql-alterrole.html) では、パスワードの変更と有効期限の設定ができます。ユーザーごとにパスワードを 1 つにすると、クライアント間の調整が必要です。[Secrets Manager](https://docs.aws.amazon.com/secretsmanager/latest/userguide/rotation-strategy.html) は、対応するデータベースでユーザーを交互に切り替えられます。 | [IAM 認証を使う RDS](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/UsingWithRDS.IAMDBAuth.html) では、トークンは接続を開くために 15 分間有効です。既存のセッションは継続できます。 |
| Supabase | Management API では、プロジェクトのキーを[作成](https://supabase.com/docs/reference/api/v1-create-project-api-key)および[削除](https://supabase.com/docs/reference/api/v1-delete-project-api-key)できます。[レガシーキー](https://supabase.com/docs/guides/getting-started/migrating-to-new-api-keys)には、別の移行が必要です。 | [データベースへの一時的なアクセス](https://supabase.com/docs/guides/platform/database-token-access)では、アルファ版の機能を有効にする必要があります。これでプロジェクトの API キーがセッショントークンになるわけではありません。 |
| Google Cloud と Gemini | [キー管理 API](https://docs.cloud.google.com/docs/authentication/api-keys) では、対応するキーを作成および削除できます。移行する前に、キーの種類と権限を確認してください。 | [Google Cloud の WIF](https://docs.cloud.google.com/iam/docs/workload-identity-federation) は、Vertex AI など対応するサービス向けに短期トークンを提供します。[Gemini Live の一時トークン](https://ai.google.dev/gemini-api/docs/ephemeral-tokens)は、用途が限られています。 |
| SMTP | 更新は、メールアカウントを運用している側に依存します。 | [Gmail](https://developers.google.com/workspace/gmail/imap/xoauth2-protocol) は、XOAUTH2 を使った OAuth 2.0 を提供しています。[SES の SMTP](https://docs.aws.amazon.com/ses/latest/dg/smtp-credentials.html) は、一時的な AWS 認証情報から導出したパスワードを受け付けません。 |
| Slaiky | [`tooling.tokens.rotate`](https://slaiky.xyz/docs/reference/methods/tooling.tokens.rotate) は、**アプリ設定** の更新トークンを新しいペアに交換します。インストール済みのボットのトークンには、このメソッドを使わないでください。 | [設定トークン](https://slaiky.xyz/docs/manifests)は 12 時間有効です。更新には、30 日間有効な使い捨てのトークンを使います。 |

## 運用上の制限 {#limites-operacionais}

- [Parameter Store のポリシー](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-policies.html)で、パラメーターの通知や削除ができます。発行元も同時に更新するには、[Secrets Manager](https://docs.aws.amazon.com/secretsmanager/latest/userguide/rotating-secrets.html) にマネージドな連携か、適切なローテーション用関数が必要です。
- ボット、アプリパスワード、自社サービスについては、自動化を有効にする前に、発行と失効のための API があることを確認してください。署名や暗号化では、それらに依存するトークンやデータが残っている間は、以前のバージョンを読み取れる状態に保ちます。
- OpenAI では、[モデルの一覧取得](https://developers.openai.com/api/reference/resources/models/methods/list)で認証をテストでき、モデルの読み取り権限が必要です。このテストでは、生成の権限、特定のモデルへのアクセス、古いキーをまだ使っているプロセスの移行は確認できません。管理用のアクセスは、利用側のプロセスとは分けてください。
