---
title: 로컬 프로그램
---

# Linux의 로컬 프로그램

선택 바이너리인 `vaultcenter-app`은 로컬 보관함의 개발 프로젝트에 연결된 프로그램을 시작합니다. 검토는 보관함 소유자가 터미널에서 합니다. 이 권한은 MCP 명령 승인과 독립적이며 MCP 서버에 도구를 추가하지 않습니다.

## 사용하기 전에 {#antes-de-usar}

개인 세션에서, 코드를 직접 검토한 어댑터로만 사용하세요. 어댑터는 로컬 Python 프로그램입니다. 어댑터는 환경 변수로 변수 값을 받습니다. 애플리케이션의 코드와 자식 프로세스가 자격 증명에 접근할 수 있습니다. 필요한 이름만 고르고, 변수를 쓰지 않는 하위 프로세스의 환경에서는 변수를 제거하세요. 같은 사용자의 프로세스 중 실행기를 실행할 수 있는 것은 모두 허용된 프로파일을 요청할 수 있습니다. 그 시스템 계정도 함께 보호하세요.

실행기는 경로, 폴더 식별자, 연결, 인터프리터, 어댑터, 프로파일에 나열된 파일을 확인합니다. 이 확인은 모든 의존성을 자동으로 다루지 않으며, 같은 계정의 다른 프로세스가 동시에 파일을 바꾸는 것도 막지 못합니다. 비공개 폴더를 쓰고, 검토하지 않은 제3자 코드를 실행하는 프로젝트는 피하세요. 네트워크 격리는 프로젝트별 검증기에서 구현해야 합니다. `check` 옵션은 표준 입력을 닫고 출력을 버립니다.

## 프로파일 준비하기 {#preparar-um-perfil}

`cargo build --release --locked -p vaultcenter --bin vaultcenter-app`으로 컴파일하세요. 바이너리를 보호된 개인 폴더에 설치하세요. 어댑터를 둘 비공개 폴더를 `~/.local/lib/vaultcenter/consumers/`에 만드세요. 각 파일의 권한은 `0600` 또는 `0700`이어야 합니다. 시스템 Python이 `-I -B`로 파일을 실행합니다. 실행기와 어댑터 사이에는 명령 인터프리터가 없습니다.

계획은 저장소 밖의 비공개 JSON에 보관하세요. 실제 절대 경로를 쓰세요. 예시는 프로젝트가 이미 `dev` 환경에 등록되어 있다고 가정합니다.

```json
[
  {
    "id": "exemplo-check",
    "project": "exemplo",
    "dir": "/home/usuario/projeto",
    "source": ".env",
    "script": "/home/usuario/.local/lib/vaultcenter/consumers/conferir.py",
    "args": [],
    "files": ["/home/usuario/projeto/carregador.py"],
    "forward": false,
    "check": true,
    "names": ["EXAMPLE_TOKEN"]
  }
]
```

`names` 필드가 없거나 비어 있으면 모든 연결이 포함됩니다. `source` 필드는 초기 비교에 쓰는 파일을 가리킵니다. `forward`를 켜면 어댑터는 인자를 쓰기 전에 검증해야 합니다. 호출한 쪽이 고른 임의의 프로그램, 셸 명령, 플러그인 디렉터리, 설정 파일을 절대 받지 마세요. 인자에 자격 증명을 넣지 마세요.

## 확인하고 허용하기 {#conferir-e-autorizar}

로컬 승인에서는 `ATIVAR`를 입력하고 VaultCenter 비밀번호를 쓰세요. 입력은 화면에 보이지 않습니다. 검토마다 최대 세 번 시도할 수 있고, 빈 입력에서 Enter를 누르면 취소됩니다.

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

`--compare` 옵션은 권한을 기록하기 전에 보관함의 연결된 값과 원본 파일의 값을 비교합니다. 차이가 있으면 일괄 처리가 취소됩니다. 쓸 만한 테스트는 마이그레이션한 줄을 뺀 비공개 설정 사본으로 애플리케이션의 로더를 여는 것입니다. 원본에서 그 줄을 지우기 전에 결과를 확인하세요. 암호화된 사본을 보관하고 교체한 뒤 테스트를 반복하세요.

일반적으로 쓰는 프로파일을 포함하려면 같은 계획을 검토하고 `--checks-only` 없이 승인하세요. 기본 유효 시간은 24시간입니다. 명시적 옵션 `--until-revoked`는 폐기하거나 연결이 바뀔 때까지 프로파일을 허용된 상태로 유지합니다. 파일을 정리한 뒤에는 갱신할 때 `--compare`를 생략하세요. 고정된 파일이 바뀌면 새로 검토하기 전까지 실행되지 않습니다.

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

폐기는 새 실행에 영향을 줍니다. 이미 실행 중인 프로세스는 다시 시작할 때까지 이전 자격 증명을 계속 가질 수 있습니다. 프로파일은 보관함의 이동 가능한 사본에 포함되지 않습니다. 계획과 어댑터는 따로 보관하고, 설치를 복구할 때 권한을 검토하세요.

## 마이그레이션 후 식별자 추가하기 {#acrescentar-identificadores-depois-da-migracao}

공개 식별자의 텍스트가 테스트 자격 증명과 같다면 참조를 따로 두세요. 그러면 자격 증명을 바꿔도 식별자는 바뀌지 않습니다. 한 프로젝트의 모든 프로파일, 같은 폴더, 같은 원본 파일로 계획을 준비하세요. `approve`에 `--add-id=EXAMPLE_CLIENT_ID` 옵션을 붙이기 전에 `review`를 쓰세요. 이름이 `_CLIENT_ID` 또는 `_ACCESS_KEY_ID`로 끝나는 변수에는 이 옵션을 반복할 수 있습니다. 변수마다 `/local/<projeto>/dev/` 아래에 자체 참조가 생깁니다.

검토에서 이름과 대상이 표시됩니다. 확인할 때까지 파일은 그대로여야 합니다. 프로젝트의 새 리비전은 이전 권한을 무효로 하고 승인된 프로파일만 기록합니다. 이 작업은 원본 파일의 줄을 지우지 않습니다. 파일을 수정하기 전에 정리된 설정으로 테스트를 반복하세요. 변경 후 매니페스트와 사본을 갱신하세요.
