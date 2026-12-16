---
title: 홈
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# 키 하나로 여러 프로젝트를, 디스크 곳곳의 `.env` 없이

VaultCenter는 개발용 시크릿을 내 컴퓨터에 시스템 키링으로 암호화해 보관하고, 각 값을 사용자가 인증한 프로그램에만 전달합니다. 팀과 나눠야 할 때는 AWS Parameter Store를 연결하세요.

<div class="vc-actions" markdown>
[:lucide-download: 설치](install.md){ .md-button .md-button--primary }
[:lucide-bot: AI로 설치하기](ai-setup.md){ .md-button }
[:lucide-circle-play: 시작하기](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![VaultCenter의 키 화면: OpenAI 키는 버전 2이며 두 프로젝트에 값을 제공합니다. 한 프로젝트는 최신이고 다른 프로젝트는 아직 버전 1입니다.](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">버전 0.7.1 · Linux x86-64 · MIT 라이선스</span>

## 할 수 있는 일 {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **로컬 보관함**

    ---

    키를 만들고 `.env`를 가져와 각 버전을 XChaCha20-Poly1305로 보관합니다. 오프라인에서도 동작하며 어디에도 계정이 필요하지 않습니다.

    [로컬 보관함과 복구](local-vault.md)

-   :lucide-folder:{ .lg } **프로젝트와 연결**

    ---

    같은 키를 여러 프로젝트에 연결하되, 프로젝트마다 프로그램이 기대하는 변수 이름을 쓰고, 아직 이전 버전을 쓰는 곳이 어디인지 확인하세요.

    [개념](concepts.md)

-   :lucide-bot:{ .lg } **AI 요청**

    ---

    에이전트가 MCP로 키 생성, 저장, 가져오기, 연결을 요청합니다. 승인은 앱에서 비밀번호와 시스템 확인으로 직접 하며, 값은 채팅을 거치지 않습니다.

    [에이전트와 MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **교체 및 알림**

    ---

    만료 알림을 받고, 새 내부 시크릿을 주기적으로 생성하고, OpenAI 서비스 계정의 키를 갱신하세요.

    [교체 및 알림](rotation.md)

-   :lucide-cloud:{ .lg } **선택 사항인 AWS**

    ---

    프로파일, 계정, 리전별로 Parameter Store 접두사를 연결하거나, 몇 분 뒤 만료되는 AWS 세션을 프로그램에 전달합니다.

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **암호화된 백업**

    ---

    복구 문구로 보호되는 사본을 만들고, Linux에서는 변경이 생길 때마다 새 사본을 S3 버킷으로 보냅니다.

    [S3 자동 백업](s3-backup.md)

-   :lucide-terminal:{ .lg } **터미널**

    ---

    `vaultcenter` CLI는 앱과 같은 보관함을 사용합니다. 가져오기, 연결, 버전 확인, 인증된 작업 실행을 지원합니다.

    [터미널에서 쓰는 VaultCenter](cli.md)

-   :lucide-languages:{ .lg } **50개 언어**

    ---

    인터페이스는 시스템 언어를 따르고 네트워크 없이 동작합니다. 이 문서도 같은 언어로 제공됩니다.

    [언어](languages.md)

</div>

## 작동 방식 {#como-funciona}

1. **키는 한 번만 보관합니다.** 값은 로컬 보관함에 암호화되어 저장됩니다. 암호화 키는 데이터베이스 밖, 시스템 키링에 있습니다.
2. **각 프로젝트가 그 키를 가리킵니다.** 편집기는 `MODEL_KEY`를, 인덱서는 `API_KEY`를 받으며, 둘 다 `/local/shared/model`에서 읽습니다.
3. **인증된 프로그램만 값을 받습니다.** 실행 파일, 폴더, 인자를 확인하고 인증한 뒤 실행합니다. 다음 실행부터 프로그램은 이미 새 버전의 키를 받습니다.

!!! tip "자격 증명 없이 체험하기"
    앱의 첫 화면에서 **샘플 데이터로 시도하기**를 선택하세요. 데모는 가짜 값을 사용하고, AWS를 호출하지 않으며, 프로그램을 시작하지도 않습니다. 단계별 안내는 [시작하기](quickstart.md#experimentar-com-dados-de-exemplo)에 있습니다.

## 실제 데이터로 쓰기 전에 {#antes-de-usar-com-dados-reais}

데스크톱 앱은 Fedora 44 x86-64에서 테스트했습니다. Windows와 macOS는 아직 검증하지 않았습니다. 인증된 프로그램은 받은 변수를 읽고 외부로 전송할 수 있으므로, 직접 검토한 것만 인증하세요. 운영 환경의 시크릿을 보관함에 넣기 전에 [보안 모델](security.md)을 읽어 보세요.
