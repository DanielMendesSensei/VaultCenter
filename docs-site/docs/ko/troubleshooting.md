# 문제 해결

흔한 문제와 그 의미, 해야 할 일입니다. 해당하는 경우가 없다면 가짜 데이터로 [GitHub 이슈](https://github.com/DanielMendesSensei/VaultCenter/issues)를 열어 주세요. 보안 결함은 [비공개 채널](security.md#comunicar-problemas)을 쓰세요.

## 키링을 사용할 수 없음 {#chaveiro-indisponivel}

로컬 보관함은 암호화 키를 시스템 키링에 보관합니다. Linux에서는 GNOME Keyring 같은 Secret Service가 있는 그래픽 세션이 필요합니다.

1. SSH로만이 아니라 그래픽 세션으로 로그인했는지 확인하세요.
2. 키링의 잠금을 풀고 다시 시도하세요.
3. 키링 항목이 사라졌다면 카탈로그를 지우거나 앱을 다시 설치하지 마세요. 키는 복구되지 않습니다. 이전 폴더를 보존하고, [로컬 보관함 가이드](local-vault.md#recuperar-em-outro-computador)에 나온 대로 별도의 설치에서 백업을 복구하세요.

## 앱이 열리지 않음: glibc 버전 {#o-app-nao-abre-versao-da-glibc}

배포된 빌드에는 glibc 2.39 이상이 필요합니다. 더 오래된 배포판에서는 `GLIBC_2.39 not found` 오류가 나옵니다. 배포판을 업데이트하거나 [소스에서 컴파일](install.md#compilar)하세요.

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

RPM과 DEB 패키지는 CLI를 `PATH` 밖인 `/usr/lib/vaultcenter/bin`에 둡니다. [설치](install.md#instalar)에 나온 대로 `~/.local/bin`에 링크를 만드세요.

## 에이전트가 VaultCenter 도구를 보지 못함 {#o-agente-nao-ve-as-ferramentas}

비공개 프로젝트 맵을 쓰면 MCP 서버는 등록된 폴더 안에서 프로세스가 시작될 때만 도구를 제공합니다. 맵 밖에서는 의도적으로 도구가 없습니다.

- 클라이언트가 프로젝트 폴더에서 세션을 열었는지 확인하세요.
- 폴더가 `~/.config/vaultcenter/projects.json`에 있는지 확인하세요.
- 연결을 바꾼 뒤에는 MCP 세션을 다시 시작하세요. 이전 세션은 이전 리비전을 유지합니다.

자세한 내용은 [에이전트와 MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao)에 있습니다.

## AI 요청이 사라짐 {#o-pedido-da-ia-sumiu}

대기 중인 요청은 15분 뒤에 만료됩니다. 에이전트에게 다시 요청하고 해당 보관함의 **AI 요청**을 여세요. 검토 카드가 채팅에 나타나지 않으면 **로컬 보관함 → AI 요청 → 일괄 검토**를 쓰세요.

## 카드에 버튼이 없음 {#o-cartao-aparece-sem-botoes}

0.6.0과 0.7.0에서는 MCP App 카드가 "Review in VaultCenter"에서 멈추고 **이 컴퓨터에서 검토** 버튼이 나타나지 않습니다. 이 버전들에서 카드의 보안 정책(CSP)에 있는 스크립트 해시가 오래되어 클라이언트가 카드의 스크립트를 차단합니다. 0.7.1에서 이 결함이 수정되었습니다. VaultCenter를 업데이트하고 AI 클라이언트를 다시 시작하세요. 업데이트하기 전에도 요청은 유효합니다. 앱에서 **로컬 보관함 → AI 요청**을 열어 그곳에서 승인하세요.

## 프로젝트 선택기가 나타나지 않음 {#o-seletor-de-projeto-nao-aparece}

Claude Desktop처럼 고정된 폴더가 없는 클라이언트에서 쓰는 `--choose-project` 모드는 Zenity로 선택기를 엽니다. Zenity를 설치하고, 클라이언트가 그래픽 세션에서 실행 중인지 확인하세요.

## `doctor`가 코드 2로 끝남 {#doctor-termina-com-codigo-2}

진단은 종료 코드 세 가지를 씁니다.

| 코드 | 의미 |
| --- | --- |
| `0` | 모두 최신입니다. |
| `2` | 이름이 없거나 어떤 프로그램이 오래된 버전으로 실행되었습니다. 프로그램을 다시 시작하거나 연결을 확인하세요. |
| `1` | 조회가 실패했습니다. 예를 들어 AWS 세션이 만료되었습니다. |

## 실행이 거부됨 {#a-execucao-foi-recusada}

폴더, 연결, 실행 파일이 바뀌면 인증이 해제됩니다. 코어는 실행할 때마다 실행 파일의 SHA-256을 비교하므로 프로그램을 업데이트해도 새로 승인해야 합니다. 명령을 검토하고 다시 인증하세요.

대화형 터미널이 아니면 실행은 입력과 출력이 없고 5분 제한이 있는 제한 모드로 동작합니다.

## AWS 세션이 만료됨 {#a-sessao-aws-expirou}

`aws sso login --profile <perfil>` 또는 `aws login --profile <perfil>`로 프로파일의 로그인을 갱신하고 다시 시도하세요. `credential_process`에 의존하는 프로파일과 중국 리전은 지원되지 않습니다. [AWS Parameter Store](aws.md#perfis)를 참고하세요.

## 가져오기가 값을 거부함 {#a-importacao-recusou-um-valor}

가져오기는 대상에 이미 저장된 다른 값을 대체하지 않습니다. 다른 경로를 고르거나, 새 버전을 저장하기 전에 둘 중 어느 쪽이 맞는지 확인하세요. 네트워크 실패로 AWS에서 여러 생성이 중단되었다면 반복하기 전에 `list`와 `audit`를 확인하세요.

## 번역이 잘못된 것 같음 {#uma-traducao-parece-errada}

앱과 이 문서의 번역은 AI로 만들었으며 아직 원어민의 검토를 거치지 않았습니다. 앱의 대화 상자에서는 **English** 버튼이 참조 텍스트를 보여 줍니다. 무엇이든 승인하기 전에 폴더, 환경, 동작, 대상을 확인하세요. 수정 제안은 환영합니다. [언어](languages.md#como-contribuir)를 참고하세요.
