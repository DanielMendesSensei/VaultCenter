---
title: 제공업체
---

# 제공업체별 교체와 임시 접근

2026년 12월 15일 기준입니다. 표는 **제공업체**가 제공하는 기능을 설명합니다. 보관함에 키가 있다는 사실만으로는 키의 유형, 발급한 쪽의 권한, 연동 가능 여부를 확인할 수 없습니다.

**교체**란 다른 자격 증명을 발급하고, 사용하는 쪽을 갱신하고, 테스트한 뒤, 원래 서비스에서 이전 자격 증명을 무효로 하는 것을 말합니다. 보관함에 저장된 값만 바꾸면 제공업체에서는 이전 키가 계속 유효합니다. **임시 접근**은 만료되는 자격 증명을 씁니다. 신원 연합(WIF)에서는 서비스가 신뢰할 수 있는 신원 증명을 짧은 토큰으로 바꿔 줍니다.

**VaultCenter 0.7.0에서** 앱은 [키별 알림과 내부 시크릿 생성](rotation.md)을 제공합니다. 터미널은 OpenAI 서비스 계정의 새 참조에 대한 교체와 [AWS 임시 세션](temporary-sessions.md)을 제공합니다. 표의 나머지 기능은 제공업체의 옵션이며 이 버전에는 기본 자동화가 없습니다. 연동을 고르려면 서비스와 자격 증명을 발급한 신원을 확인해야 합니다.

| 서비스 | 원본에서의 발급과 폐기 | 임시 옵션과 한계 |
| --- | --- | --- |
| OpenAI API | [Admin API](https://developers.openai.com/api/docs/guides/api-keys)로 범위와 유효 기간을 지정해 [서비스 계정에 발급](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/projects/subresources/service_accounts/subresources/api_keys/methods/create)하고 [ID로 폐기](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/projects/subresources/api_keys/methods/delete)할 수 있습니다. 개인 키 발급은 다른 흐름을 따릅니다. | [WIF](https://developers.openai.com/api/docs/guides/workload-identity-federation)에는 발급자와 서비스 계정 매핑이 필요합니다. Codex 인증은 자체 설정이 있습니다. |
| Anthropic API | [Console은 선택적 만료 기한이 있는 키를 발급](https://platform.claude.com/docs/en/manage-claude/api-keys)합니다. [Admin API](https://platform.claude.com/docs/en/manage-claude/admin-api)는 기존 키를 조회하고 비활성화합니다. 대체 키 발급은 계속 대시보드에서 합니다. | 호환되는 신원이 있는 워크로드에는 [WIF](https://platform.claude.com/docs/en/manage-claude/authentication)를 씁니다. 이미 설정된 정적 키가 SDK에서 우선할 수 있습니다. |
| AWS IAM과 S3 | [IAM](https://docs.aws.amazon.com/IAM/latest/UserGuide/id-credentials-access-keys-update.html)에서는 두 번째 키 쌍을 만들고, 사용하는 쪽을 옮기고, 첫 번째를 비활성화한 뒤 제거할 수 있습니다. 권한과 두 번째 키 쌍을 위한 여유가 필요합니다. | [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html)은 유효 기간이 제한된 ID, 시크릿, 세션 토큰을 제공합니다. 계정과 역할의 신뢰 정책을 확인하세요. S3와 호환되는 스토리지라는 사실만으로 IAM이나 STS 지원이 보장되지는 않습니다. |
| Amazon Bedrock | [장기 토큰](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-how.html)은 IAM 키 쌍과 구별되는 서비스 전용 자격 증명을 씁니다. | [단기 토큰](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html)은 최대 12시간, 또는 원래 세션이 끝날 때까지 중 먼저 오는 시점까지 유효합니다. SDK는 AWS 임시 자격 증명도 받습니다. |
| Vercel | [API와 CLI](https://vercel.com/docs/accounts/access-tokens)로 토큰을 [만들고 폐기](https://vercel.com/docs/cli/tokens)할 수 있습니다. CLI가 다른 토큰을 발급하려면 기존 방식의 개인 토큰이 필요합니다. 로그인의 OAuth 세션이나 프로젝트로 제한된 토큰으로는 부족합니다. | 만료 기한을 지정하거나, 정책을 설정해 [CI의 OIDC](https://vercel.com/docs/cli/oidc)를 쓰세요. |
| Vercel AI Gateway | [게이트웨이 키](https://vercel.com/docs/ai-gateway/authentication-and-byok)는 대시보드에서 따로 관리되며 폐기할 때까지 유효합니다. | Vercel에 배포된 애플리케이션에서 게이트웨이는 OIDC를 받습니다. 다른 게이트웨이에 이 규칙을 적용하기 전에 발급자를 확인하세요. |
| Clerk | [Platform API](https://clerk.com/docs/reference/platform-api/tag/applications)는 직접 관리하는 애플리케이션에 대해 전환 기간이 있는 `rotate_secret_keys`를 제공합니다. 일반 백엔드 키는 [대시보드](https://clerk.com/docs/guides/secure/rotate-api-keys)에서 다른 키를 추가하고, 검증하고, 이전 키를 폐기할 수 있습니다. | [애플리케이션이 사용자와 조직에 발급하는 키](https://clerk.com/docs/guides/development/machine-auth/api-keys)에는 기한을 둘 수 있습니다. 백엔드의 시크릿 키를 대체하지는 않습니다. |
| Stripe | [대시보드](https://docs.stripe.com/keys)에서 키를 바꾸고 이전 키의 만료를 예약할 수 있습니다. [웹훅 서명 시크릿](https://docs.stripe.com/webhooks#roll-endpoint-signing-secrets)은 선택적 중첩 기간이 있는 자체 교체가 있습니다. | 제한된 키는 권한을 줄여 줍니다. 웹훅의 전환 기간은 결제 API에 대한 임시 접근을 주지 않습니다. |
| PostgreSQL과 Amazon RDS | [PostgreSQL](https://www.postgresql.org/docs/current/sql-alterrole.html)에서는 비밀번호를 바꾸고 유효 기간을 정할 수 있습니다. 사용자별 비밀번호는 클라이언트와의 조율이 필요합니다. [Secrets Manager](https://docs.aws.amazon.com/secretsmanager/latest/userguide/rotation-strategy.html)는 호환되는 데이터베이스에서 사용자를 번갈아 쓸 수 있습니다. | [IAM 인증이 있는 RDS](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/UsingWithRDS.IAMDBAuth.html)에서는 토큰이 연결을 여는 데 15분 동안 유효합니다. 기존 세션은 계속될 수 있습니다. |
| Supabase | Management API로 프로젝트 키를 [생성](https://supabase.com/docs/reference/api/v1-create-project-api-key)하고 [제거](https://supabase.com/docs/reference/api/v1-delete-project-api-key)합니다. [기존 키](https://supabase.com/docs/guides/getting-started/migrating-to-new-api-keys)는 별도의 마이그레이션이 필요합니다. | [데이터베이스 임시 접근](https://supabase.com/docs/guides/platform/database-token-access)은 알파 기능을 활성화해야 합니다. 이것이 프로젝트 API 키를 세션 토큰으로 바꿔 주지는 않습니다. |
| Google Cloud와 Gemini | [키 관리 API](https://docs.cloud.google.com/docs/authentication/api-keys)로 호환되는 키를 만들고 제거할 수 있습니다. 마이그레이션하기 전에 키의 유형과 권한을 확인하세요. | [Google Cloud의 WIF](https://docs.cloud.google.com/iam/docs/workload-identity-federation)는 Vertex AI 같은 호환 서비스에 짧은 토큰을 제공합니다. [Gemini Live의 임시 토큰](https://ai.google.dev/gemini-api/docs/ephemeral-tokens)은 용도가 한정되어 있습니다. |
| SMTP | 갱신은 메일 계정을 운영하는 쪽에 달려 있습니다. | [Gmail](https://developers.google.com/workspace/gmail/imap/xoauth2-protocol)은 XOAUTH2를 쓰는 OAuth 2.0을 제공합니다. [SES의 SMTP](https://docs.aws.amazon.com/ses/latest/dg/smtp-credentials.html)는 AWS 임시 자격 증명에서 파생된 비밀번호를 받지 않습니다. |
| Slaiky | [`tooling.tokens.rotate`](https://slaiky.xyz/docs/reference/methods/tooling.tokens.rotate)는 **앱 설정**의 갱신 토큰을 새 쌍으로 교체합니다. 설치된 봇의 토큰에는 이 메서드를 쓰지 마세요. | [설정 토큰](https://slaiky.xyz/docs/manifests)은 12시간 유효합니다. 갱신에는 30일간 유효한 일회용 토큰을 씁니다. |

## 운영상의 한계 {#limites-operacionais}

- [Parameter Store 정책](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-policies.html)은 파라미터에 대해 알리거나 삭제할 수 있습니다. 원본도 함께 갱신하려면 [Secrets Manager](https://docs.aws.amazon.com/secretsmanager/latest/userguide/rotating-secrets.html)에 관리형 연동이나 적절한 교체 함수가 필요합니다.
- 봇, 앱 비밀번호, 자체 서비스에서는 자동화를 켜기 전에 발급과 폐기 API가 있는지 확인하세요. 서명과 암호화에서는 그것에 의존하는 토큰이나 데이터가 남아 있는 동안 이전 버전을 읽을 수 있게 유지하세요.
- OpenAI에서는 [모델 목록 조회](https://developers.openai.com/api/reference/resources/models/methods/list)가 인증을 테스트하며 모델 읽기 권한이 필요합니다. 이 테스트는 생성 권한, 특정 모델에 대한 접근, 이전 키를 아직 쓰는 프로세스의 마이그레이션을 증명하지 않습니다. 관리자 접근은 사용하는 프로세스와 분리해 두세요.
