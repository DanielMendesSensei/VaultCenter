---
title: AWS 임시 세션
---

# 로컬 작업을 위한 AWS 임시 세션

`vaultcenter-session`은 보관함 소유자가 고른 프로그램에 임시 자격 증명을 전달합니다. [이미 연결된 AWS 워크스페이스](aws.md)의 프로파일, 계정, 리전을 씁니다. 터미널에서 동작하며, MCP에 실행 도구가 없고, 보관함이나 SSM, `.env` 파일에 키를 만들지 않습니다.

## 사용하는 경우 {#quando-usar}

종료 코드나 서비스에서 기대하는 효과로 결과를 확인할 수 있는 짧은 작업에 쓰세요. 프로그램은 표준 입력, 표준 출력, 표준 오류 없이 현재 폴더에서 실행됩니다. VaultCenter가 종료 코드를 알려 줍니다. 계속 실행되어야 하는 서비스나 대화형 터미널을 열어야 하는 경우에는 쓰지 마세요.

`cargo build --release --locked -p vaultcenter --bin vaultcenter-session`으로 컴파일하세요. 예시는 가상의 이름을 씁니다. 워크스페이스, 역할, 경로를 설치된 프로그램에 맞게 바꾸세요.

### 역할을 15분 동안 수임하기 {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

역할은 워크스페이스의 계정에 있어야 하며 프로파일의 주체가 맡을 수 있도록 허용해야 합니다. 작업에 필요한 최소 권한의 역할을 고르세요. [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html)은 승인 뒤에 새 세션을 발급합니다. 이 명령에서 기본값은 15분이고 최대는 60분입니다. 프로파일의 영구 자격 증명이 STS 요청에 서명할 수는 있지만 프로그램에는 절대 전달되지 않습니다. 역할을 만들거나 IAM 정책을 바꾸지는 않습니다.

### 프로파일 세션의 남은 시간 재사용하기 {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

`--role-arn`이 없으면, 프로파일이 토큰이 있고 만료 시점이 알려진 임시 자격 증명을 제공해야 하며 남은 유효 시간이 30초에서 60분 사이여야 합니다. SSO 세션이 그보다 길다면 더 짧은 역할을 쓰세요. 이 명령은 브라우저를 열거나, 로그인을 대화형으로 갱신하거나, 영구 자격 증명을 대안으로 받지 않습니다.

## 승인하기 전에 확인할 것 {#o-que-conferir-antes-de-aprovar}

1. 계정, 프로파일, 리전, 역할 또는 세션 모드, 폴더, 실행 파일, SHA-256, 인자를 검토하세요. 인자에 시크릿을 넣지 마세요. 인자는 검토 화면에 나타나며 터미널 기록에 남을 수 있습니다.
2. `EXECUTAR`를 입력하고 VaultCenter의 로컬 비밀번호를 입력하세요. 검토는 5분 뒤에 만료되며 한 번만 유효합니다. 프로그램은 시작 전에 다시 확인됩니다. 다시 실행하려면 새로 인증해야 합니다.
3. 종료 코드를 확인하세요. `awsSession` 이벤트는 시도 뒤에 워크스페이스, 리전, 시각, 결과를 기록하며 인자나 자격 증명 값은 기록하지 않습니다.

클라이언트는 [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html)로 원본의 계정을 확인합니다. 역할이 있으면 발급된 자격 증명으로 새 세션의 신원도 확인합니다. 계정이 다르거나, 역할이 어긋나거나, 토큰이 없거나, 영구 키이거나, 만료 시점을 알 수 없거나, 기간이 범위를 벗어나면 작업이 중단됩니다.

프로그램은 깨끗한 환경에서 `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `AWS_REGION`, `AWS_DEFAULT_REGION`을 받습니다. EC2 메타데이터 조회와 설정에 의한 엔드포인트 재정의는 꺼져 있습니다. 원본 프로파일과 보관함의 다른 키는 주입되지 않습니다. 실행기는 세션의 남은 기한까지만 기다리며, 그 한계에 닿으면 작업을 종료하려고 시도합니다. 실제 만료는 AWS가 적용합니다.

**프로그램과 그 자손은 자격 증명을 쓰거나 복사할 수 있습니다.** 신뢰하는 코드만 실행하세요. 실행 파일의 검토는 의존성, 인자로 넘긴 스크립트, 프로그램 자체가 하는 접근을 확인하지 않습니다. 워크스페이스의 SSM 접두사는 VaultCenter의 작업을 제한할 뿐, 세션이 IAM에서 갖는 권한을 제한하지 않습니다. 작업을 끝내도 AWS의 세션이 폐기되지는 않습니다. 자격 증명은 만료될 때까지 유효할 수 있습니다.

## Amazon Bedrock {#amazon-bedrock}

SigV4 인증을 쓰는 AWS SDK를 사용하는 프로그램은, 역할이 해당 작업과 모델을 허용한다면 위의 세션을 쓸 수 있습니다. `AWS_BEARER_TOKEN_BEDROCK`이 필요한 클라이언트에는 다른 형식이 필요합니다. AWS는 Python, JavaScript, Java용으로 [Bedrock 단기 토큰의 공식 생성기](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html)를 제공합니다. 호환되는 소비자는 임시 세션에서 메모리 안에서 생성기를 호출할 수 있습니다. 토큰은 주체의 권한을 상속하고 길어야 원본 세션과 함께 만료됩니다. VaultCenter는 Bedrock의 영구 키를 변환하지 않으며 생성된 토큰을 저장하지 않습니다.
