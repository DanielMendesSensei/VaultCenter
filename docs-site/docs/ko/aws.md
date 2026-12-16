---
title: AWS Parameter Store
---

# AWS Parameter Store

혼자 일한다면 로컬 보관함으로 충분합니다. 팀과 키를 나누려면 AWS Systems Manager Parameter Store의 접두사를 연결하세요. VaultCenter는 `SecureString` 유형의 계층형 파라미터로 동작하며, 로컬 보관함과 AWS 사이에서 값을 옮기지 않습니다.

## 앱에서 연결하기 {#conectar-pelo-app}

1. [프로젝트 접두사로 접근을 제한한](#exemplo-de-politica-de-leitura) AWS CLI v2 프로파일을 설정하세요. 보관함 선택기를 열고 계정 연결을 고르세요. 프로파일과 리전을 선택하세요.
2. STS가 식별한 계정을 확인하세요. 보관함에 이름을 붙이고 `/equipe/dev` 같은 폴더를 지정하세요. 개인 계정과 조직 계정에는 서로 다른 보관함을 쓰세요.
3. **키**에서 기존 파라미터를 고르거나 `SecureString`을 새로 만드세요. **프로젝트**에서 폴더와 환경을 등록하세요. **링크**로 경로를 프로그램이 기대하는 이름에 연결하세요.
4. 파일에서 옮기려면 **.env 파일 가져오기**를 여세요. 이름, 중복, 대상을 검토하세요. 원본 파일은 보존되며, 가져오기는 다른 값을 덮어쓰기를 거부합니다.
5. 신뢰하는 명령을 인증하고 실행하세요. 프로세스는 환경 변수로 값을 받고, 다음 실행에서는 갱신된 버전을 받습니다.

파라미터 하나가 같은 보관함의 여러 프로젝트에 쓰일 수 있습니다.

| 프로젝트 | 받는 변수 | SSM의 출처 |
| --- | --- | --- |
| 편집기 | `MODEL_KEY` | `/equipe/dev/shared/model` |
| 인덱서 | `API_KEY` | `/equipe/dev/shared/model` |

중복 비교는 선택 사항이며 메모리에서 이루어집니다. 일반적인 키 조회는 메타데이터만 가져옵니다. 기록에서는 이전 버전을 새 버전으로 복원할 수 있습니다. SSM에서 값을 바꾼다고 외부 제공업체의 키가 발급되거나 폐기되지는 않습니다. 같은 단계를 터미널에서 하는 방법은 [터미널에서 쓰는 VaultCenter](cli.md#conectar-uma-conta)에 있습니다.

## 콘솔에서 파라미터 찾기 {#encontrar-os-parametros-no-console}

Parameter Store는 AWS Systems Manager(SSM)의 일부입니다. [Systems Manager 콘솔](https://console.aws.amazon.com/systems-manager/parameters/)에서 보관함과 같은 계정, 같은 리전을 고르고 **Parameter Store**를 여세요.

## 프로파일 {#perfis}

권한이 제한된 개발용 신원을 쓰세요. IAM Identity Center라면 `aws configure sso`로 프로파일을 설정하고 `aws sso login --profile equipe-dev`로 세션을 갱신하세요. 콘솔 로그인 프로파일은 설치된 AWS CLI v2가 지원하는 경우 `aws login --profile equipe-dev`를 씁니다.

데스크톱 앱은 `PATH`에 있는 AWS CLI로 프로파일을 나열하고 로그인을 엽니다. Rust SDK가 선택한 프로파일을 해석하고 STS로 계정을 확인합니다. `credential_process`에 의존하는 프로파일은 지원되지 않습니다. `aws` 파티션의 상용 리전을 쓰세요. STS와 SSM 엔드포인트는 애플리케이션이 정합니다. 사용자 지정 엔드포인트나 중국 리전은 쓰지 마세요.

## 읽기 정책 예시 {#exemplo-de-politica-de-leitura}

예시는 가상의 계정을 씁니다. 권한을 부여하기 전에 리전, 계정, 접두사를 조정하세요. 테스트 환경에서 시작하세요. 다른 정책으로 이미 부여된 권한도 확인하세요.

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

[DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) 작업은 `Resource: "*"`가 필요합니다. 화면이 결과를 걸러 보여 주더라도, 이 권한이 있으면 애플리케이션 밖에서 리전의 다른 파라미터 메타데이터를 조회할 수 있습니다. 이름이나 설명에 시크릿을 넣지 마세요. 이름 자체를 격리해야 한다면 계정을 분리하세요.

- 버전을 조회하고 복원하려면 두 번째 블록에 `ssm:GetParameterHistory`를 추가하세요. 이 권한은 현재 버전도 노출할 수 있습니다. 시크릿에 대한 읽기 접근으로 취급하세요.
- 생성, 가져오기, 갱신, 복원을 하려면 두 번째 블록에 `ssm:PutParameter`를 추가하세요. 쓰기 검증에는 읽기가 필요합니다. 삭제 권한이 필요한 흐름은 없습니다.
- 비교와 실행은 `GetParameter`를 하나씩 사용합니다. `GetParametersByPath`를 허용하거나 모든 경로에 넓게 접근시킬 필요가 없습니다.
- 고객 관리형 KMS 키로 보호하는 파라미터라면 그 키의 정책도 확인하세요. 권한은 올바른 키로 제한하세요. 읽기에는 `kms:Decrypt`가, Standard 쓰기에는 `kms:Encrypt`가, Advanced 쓰기에는 `kms:GenerateDataKey`가 필요합니다. [Parameter Store 암호화 문서](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html)를 참고하세요.
- 새 파라미터는 Standard 티어를 씁니다. 쓸 때 자체 키를 강제하려면 워크스페이스를 연결할 때 KMS 키의 전체 ARN을 입력하거나 `connect --kms-key-id ARN`을 쓰세요. 키는 선택한 리전과 계정에 속해야 합니다. ARN이 없으면 생성 기본값은 `alias/aws/ssm`입니다. 갱신은 기존 키와 티어를 유지하며, 식별자가 필요한 ARN과 다르면 거부됩니다. 이 옵션은 기존 파라미터를 옮기지 않으며 KMS 읽기도 제한하지 않습니다. 읽기 제한은 IAM과 키 정책으로 적용하세요. 애플리케이션의 쓰기 제한은 4096바이트입니다.

애플리케이션은 사용자를 만들거나, IAM 정책을 바꾸거나, 계정 간 접근을 허용하거나, KMS 키를 프로비저닝하지 않습니다. 쓰기를 활성화하기 전에 [Parameter Store 접근 설정 안내](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html)를 검토하세요.
