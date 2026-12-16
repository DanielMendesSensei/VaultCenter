---
title: 터미널
---

# 터미널에서 쓰는 VaultCenter

`vaultcenter` 바이너리는 데스크톱 앱과 같은 카탈로그, 비밀번호, 연결을 사용합니다. `-w`를 생략하면 대상은 로컬 보관함입니다. 보호된 작업에서는 비밀번호를 터미널에서 화면에 표시하지 않고 읽습니다. 처음 보호된 작업을 쓸 때 비밀번호를 설정할 수 있습니다. 메타데이터 조회와, 유효한 인증이 있는 작업의 실행은 창이 잠겨 있어도 계속 가능합니다.

전체 패키지에는 선택 프로그램 두 개가 있습니다. 이미 승인된 정책을 처리하고 OpenAI 서비스 계정을 관리하려면 [`vaultcenter-rotate`](rotation.md)를 쓰세요. AWS 임시 자격 증명으로 작업을 인증하려면 [`vaultcenter-session`](temporary-sessions.md)을 쓰세요. RPM과 DEB 패키지에서는 이 프로그램들이 `/usr/lib/vaultcenter/bin`에 있습니다.

## 로컬 보관함 {#cofre-local}

프로젝트 폴더에서 실행하세요. 사본에는 로컬 키의 모든 버전이 들어갑니다. 프로젝트 밖에 새 파일을 고르세요.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

보관함이 빈 설치에서는 `vaultcenter recover "$HOME/VaultCenter.vcbackup"`를 사용하세요. 컴퓨터를 바꾸기 전에 [복구 가이드](local-vault.md)를 읽어 보세요.

## AWS 계정 없이 테스트하기 {#teste-sem-conta-aws}

저장소 루트에서 안정 버전 Rust로 CLI를 설치하세요.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

`demo` 프로파일에는 가짜 버전과 데이터만 저장됩니다. `simular` 명령은 프로세스를 시작하지 않고 사용 중인 버전만 갱신합니다. 데모는 `save`의 입력을 무시하고, 시크릿 파일의 읽기와 내보내기를 거부합니다.

모든 명령은 `--help`를 지원합니다. 결과마다 JSON 한 줄을 받으려면 `--json`을 쓰세요. 기본 환경은 `dev`입니다. AWS 계정과 데모는 `-w`로, 프로젝트는 `-p`로 명시적으로 선택하세요. 현재 디렉터리가 임의로 계정을 정하는 일은 없습니다.

## 계정 연결하기 {#conectar-uma-conta}

다음 예시는 가상의 이름을 씁니다. AWS CLI v2에 접두사에 대한 최소 권한만 가진 프로파일을 설정하세요. IAM Identity Center에는 `--sso`를 쓰세요. 프로파일이 `aws login`을 쓴다면 이 옵션을 빼세요. `ACCOUNT_ID`에 예상하는 계정의 12자리를 넣고, 연결하기 전에 `identify` 결과와 비교하세요.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter는 STS에서 신원을 확인하고 참조를 선택한 접두사로 제한합니다. AWS 프로파일과 IAM 정책도 같은 분리를 따라야 합니다. 개인 계정, 회사, 접근 수준이 다른 환경에는 서로 다른 워크스페이스를 쓰세요.

## 키 만들고 공유하기 {#criar-e-compartilhar-uma-chave}

`save` 명령은 값을 화면에 표시하지 않고 입력받습니다. 시크릿을 인자에 넣지 마세요. `--stdin`을 쓰면 다른 프로세스의 비공개 채널로 값을 직접 전달하세요. 읽기 로직은 끝의 줄바꿈 하나를 제거하고 최대 4096바이트를 받습니다. 경로가 이미 있으면 일반 생성은 실패합니다.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

각 프로젝트의 폴더 안에서 환경마다 `init`을 한 번씩 쓰세요. 아래에서 첫 블록은 편집기 폴더에, 둘째 블록은 인덱서 폴더에 해당합니다.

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

애플리케이션마다 같은 파라미터에 다른 이름을 쓸 수 있습니다. `bind`는 참조를 병합합니다. 기존 연결의 경로를 바꾸려면 원본을 검토한 뒤 `bind --replace NOME=/caminho`를 쓰세요. 로컬 연결만 지우려면 `unbind NOME`을 쓰세요. 폴더나 연결을 바꾸면 그 환경의 실행 인증이 무효가 됩니다.

서로 다른 경로에 이미 저장된 중복을 조사하려면 `vaultcenter -w equipe compare --confirm`을 쓰세요. 확인하면 그 계정에서 연결된 파라미터 최대 60개를 복호화해 읽도록 허용합니다. 비교는 메모리에서 이루어지며 같은 경로의 묶음만 돌려줍니다. 참조는 자동으로 바뀌지 않습니다.

## 가져오기와 내보내기 {#importar-e-exportar}

프로젝트 루트에서 `scan`으로 로컬 파일 이름을 나열하고, `--apply` 없는 `import`로 미리보기를 읽으세요. 이름, 민감한 데이터의 징후, 중복을 검토하세요. 이름에 따른 분류는 검토를 돕는 용도입니다.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- 읽기 로직은 `.env`, `.env.sufixo`, `nome.env` 형식의, 최대 1 MiB에 변수 512개 이하인 UTF-8 일반 파일을 받습니다. 가져오기는 프로젝트 안의 파일이 필요합니다. 셸 실행이나 변수 확장은 없습니다.
- 변수를 여러 개 고르려면 `--map`을 반복하세요. `--apply`를 쓰면 CLI가 파일을 다시 읽고, 저장하는 동안 그 읽기의 일관성을 확인하며, 이번 실행에 있는 값을 씁니다. 이전 미리보기가 파일 버전을 확보해 두지는 않습니다.
- 대상에 같은 값이 있으면 재사용할 수 있습니다. 다른 값이 있으면 가져오기가 막힙니다. 여러 개를 만드는 도중 네트워크가 실패하면 SSM에 파라미터 일부가 남을 수 있습니다. 반복하기 전에 `list`와 `audit`를 확인하세요. 원본 파일은 그대로입니다.
- 프로그램이 디스크의 데이터를 요구할 때만 내보내세요. `vaultcenter -w equipe -p editor export .env.local --confirm`은 프로젝트 폴더에 새 일반 텍스트 파일을 만들며, Unix에서는 권한이 `0600`입니다. 기존 파일은 대체되지 않습니다. 디렉터리 권한과 Git 제외 규칙을 확인하세요.

## 인증하고 실행하기 {#autorizar-e-executar}

실행 파일, 디렉터리, 스크립트, 의존성을 검토하세요. 가능하면 절대 경로를 쓰세요. 패키지 관리자를 승인하면 그것이 시작하는 코드에도 접근을 주는 셈입니다. 인자는 로컬 등록의 일부이므로 시크릿을 넣어서는 안 됩니다.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

승인은 터미널에서 비밀번호와 확인을 요구합니다. 기본 유효 시간은 60분이며 1분에서 1440분까지 지정할 수 있습니다. 호출은 `--` 뒤의 명령과 인자를 정확히 반복해야 합니다. 코어는 리비전, 폴더, 연결, 실행 파일의 SHA-256을 확인합니다. 인터프리터가 불러오는 스크립트와 의존성은 계속 사용자의 책임입니다.

세 스트림이 모두 대화형 터미널에 연결되어 있으면 프로그램이 그 터미널을 받습니다. 어느 하나라도 리디렉션되어 있으면 [에이전트](agents.md)의 제한 모드가 적용되어 입출력이 없고 5분 제한이 걸립니다. `run` 명령은 프로그램의 종료 코드가 0에서 255 사이일 때 그 값을 돌려줍니다.

## 키를 바꾸고 사용하는 곳 찾기 {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

기록에 있는 실제 번호를 쓰세요. 복원은 SSM에 다른 버전을 만듭니다. 서비스는 확인과 쓰기 사이의 원자적 조건부 교체를 제공하지 않습니다. 불일치하거나 실패하면 반복하기 전에 기록을 조회하세요. 파라미터를 갱신해도 외부 제공업체의 자격 증명이 만들어지거나 폐기되지는 않습니다.

진단은 사용 가능한 파라미터를 VaultCenter가 기록한 마지막 실행과 비교합니다. 새 키는 프로그램이 다음에 시작할 때에야 도달합니다. `doctor`는 모두 최신이면 0, 없는 이름이나 오래된 버전이 있으면 2, 조회가 실패하면 1로 종료합니다.

## 참조만 옮기기 {#transportar-apenas-referencias}

현재 폴더에 새 `vault.toml`을 만들려면 `vaultcenter -w equipe -p editor manifest write`를 실행하세요. 매니페스트에는 프로젝트의 등록된 환경이 들어갑니다. 환경이 하나뿐인 프로젝트라면 파일은 다음과 같을 수 있습니다.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

파일을 공유하기 전에 이름과 경로의 민감도를 검토하세요. 파일에는 값, 로컬 실행 경로, 인증이 들어 있지 않습니다. 다른 컴퓨터에서는 워크스페이스를 등록하고, 프로젝트 폴더로 들어가 확인하세요.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

두 번째 줄은 **그 환경의** 로컬 연결을 그 시점에 파일에 있는 연결로 교체합니다. 매니페스트를 자동으로 읽는 명령은 없습니다. 실행을 인증하기 전에 작업을 다시 검토하세요.

## 명령 참조 {#referencia-de-comandos}

모든 명령에 적용되는 옵션:

| 옵션 | 효과 |
| --- | --- |
| `-w`, `--workspace` | 보관함을 고릅니다. 생략하면 로컬 보관함입니다. AWS와 데모는 항상 명시적으로 선택합니다. |
| `-p`, `--project` | VaultCenter에 등록된 프로젝트입니다. |
| `-e`, `--env` | 프로젝트의 환경입니다. 기본값은 `dev`입니다. |
| `--json` | 스크립트용으로 결과마다 JSON 한 줄을 출력합니다. |

| 명령 | 하는 일 |
| --- | --- |
| `demo` | AWS에 접근하지 않는 독립된 데모를 준비합니다. |
| `profiles` | AWS CLI의 로컬 프로파일을 나열합니다. |
| `login --profile P --region R [--sso]` | 브라우저에서 프로파일 인증을 엽니다. |
| `identify --profile P --region R` | STS로 프로파일의 계정을 확인합니다. |
| `workspaces` | 등록된 보관함을 나열합니다. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | 세션을 검증한 뒤 `-w`의 보관함을 계정, 리전, 접두사에 연결합니다. |
| `list` | 키의 메타데이터만 나열합니다. |
| `compare --confirm` | 연결된 키 최대 60개를 메모리에서 비교하고 중복된 경로만 보여 줍니다. |
| `save CAMINHO [--expected-version N] [--stdin]` | 키를 만들거나 새 버전을 저장합니다. 값을 화면에 표시하지 않고 읽습니다. |
| `history CAMINHO` | 값 없이 버전을 나열합니다. |
| `restore CAMINHO --version N --expected-version M --confirm` | 이전 버전을 새 버전으로 복사합니다. |
| `projects` | 프로젝트와 연결을 나열합니다. |
| `init` | `-w`, `-p`, `-e`에 대해 현재 폴더를 등록합니다. |
| `bind NOME=/caminho... [--replace]` | 연결을 추가합니다. 변경하면 그 환경의 인증이 취소됩니다. |
| `unbind NOME...` | 키를 지우지 않고 로컬 연결만 제거합니다. |
| `manifest write` / `manifest apply [--confirm]` | 현재 폴더의 `vault.toml`을 기록하거나 적용합니다. |
| `scan` | 현재 폴더의 `.env` 파일을 열지 않고 나열합니다. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | 가져오기 미리보기를 보여 줍니다. `--map`과 `--apply`가 있을 때만 저장합니다. |
| `doctor` | 없는 이름과 오래된 버전을 알려 줍니다. 미해결 항목이 있으면 2로 종료합니다. |
| `export ARQUIVO --confirm` | 값을 일반 텍스트로 새 파일에 제한된 권한으로 기록합니다. |
| `backup ARQUIVO` | 로컬 보관함의 모든 버전의 암호화된 사본을 만듭니다. |
| `recover ARQUIVO` | 사본을 빈 로컬 보관함에 복원합니다. |
| `approve [--ttl-minutes N] -- COMANDO...` | 정확히 하나의 명령을 1분에서 1440분(기본 60분) 동안 인증합니다. |
| `revoke -- COMANDO...` | 정확히 하나의 명령의 인증을 폐기합니다. |
| `run -- COMANDO...` | 인증된 작업을 실행합니다. |
| `audit` | 값 없이 로컬 이벤트를 보여 줍니다. |
| `request NOME` | 접근을 허용하지 않고 로컬 활동에 요청을 기록합니다. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | stdio로 MCP 서버를 시작합니다. [에이전트와 MCP](agents.md)를 참고하세요. |

모든 명령은 옵션의 전체 설명을 담은 `--help`를 지원합니다.
