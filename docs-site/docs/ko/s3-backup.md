---
title: S3 백업
---

# Linux에서 S3로 만드는 이동 가능한 백업

사용자가 로그인해 있는 동안 서비스가 로컬 보관함을 지켜봅니다. SQLite에 기록이 생기면 2초를 기다린 뒤, 마지막으로 확인된 전송과 상태를 비교하고 변경이 있으면 사본을 만듭니다. 로그인 뒤와 약 5분마다에도 검사가 실행됩니다. 변경이 빠르게 이어지면 키의 여러 버전을 담은 사본 하나만 만들어질 수 있습니다.

파일은 계속 `VCBACK01` 형식입니다. 시리즈를 활성화할 때 정한 사본의 복구 문구를 그대로 쓰세요. 복원하려면 원하는 버전을 내려받아 빈 보관함에서 **백업 복원**을 여세요. 사본에는 참조, 값, 버전 기록이 들어 있습니다. 프로젝트 매니페스트와 실행 권한은 따로 있습니다. 서비스는 SQLite 데이터베이스, 인증 데이터, 키링 항목을 AWS에 복사하지 않습니다.

## 처음 설치하기 {#primeira-instalacao}

이 설정은 선택 사항입니다. 설치 프로그램은 계정, 버킷, IAM 사용자를 만들지 않습니다. 사용자 systemd와 잠금이 풀린 Secret Service가 있는 Linux 그래픽 세션에서 기본 로컬 보관함을 사용합니다. 컴퓨터에 이미 서비스가 있다면 [운영](#operacao-no-computador-configurado) 절에서 상태를 확인하세요. 기존 설정 위에 설치를 반복하지 마세요.

1. VaultCenter에서 현재 이동 가능한 사본을 만들고, 빈 보관함에서 복구가 되는지 확인하세요. 문구는 따로 보관하세요. 설정이 끝날 때까지 키를 수정하지 마세요.
2. 대상 AWS 계정에 범용 비공개 S3 버킷을 준비하세요. ACL은 끄고, 퍼블릭 액세스 차단을 모두 켜고, SSE-S3와 [버전 관리 활성화](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html)를 적용합니다. 버전 관리를 처음 켠 뒤에는 15분을 기다리세요. 이름에는 점을 쓰지 마세요. `portable/VaultCenter.vcbackup` 객체가 비어 있어야 합니다. 보관함마다 다른 버킷을 쓰세요.
3. 업로드 전용 IAM 사용자를 만드세요. 사용자 지정 경로, 콘솔 로그인, 그룹, 다른 권한은 없어야 합니다. 아래의 `meu-bucket-de-backup`을 고른 이름으로 바꾸고 정책을 사용자에게 연결하세요. 전용 액세스 키를 만들고 터미널에서 입력할 준비를 하세요. 관리자 자격 증명은 쓰지 마세요.

```json
{
  "Version": "2012-10-17",
  "Statement": [{
    "Effect": "Allow",
    "Action": "s3:PutObject",
    "Resource": "arn:aws:s3:::meu-bucket-de-backup/portable/VaultCenter.vcbackup",
    "Condition": {
      "Bool": { "aws:SecureTransport": "true" },
      "StringEquals": { "s3:x-amz-server-side-encryption": "AES256" }
    }
  }]
}
```

4. Python 3.11 이상, `/usr/bin/secret-tool`, `/usr/bin/systemctl`, `~/.local/bin/aws`의 AWS CLI v2가 있는지 확인하세요. AWS CLI v2를 다른 경로에서 쓰고 있다면 그 실행 파일을 가리키는 링크를 기대하는 위치에 만드세요. 보관함을 소유한 같은 Linux 계정으로, `sudo` 없이 진행하세요.
5. RPM이나 DEB를 설치했다면 `/usr/lib/vaultcenter`로 이동하세요. 전체 `.tar.gz` 패키지라면 `bin/`과 `scripts/`가 있는 압축 해제 폴더로 이동하세요. Bash에서 아래 명령을 실행하세요. 처음 네 필드는 대상을 식별하며, 어느 것도 액세스 키 ID가 아닙니다.

```bash
read -r -p 'Nome do bucket S3: ' bucket
read -r -p 'Número da conta AWS (12 dígitos): ' account
read -r -p 'Região do bucket: ' region
read -r -p 'Nome do usuário IAM exclusivo: ' uploader
read -r -p 'Caminho absoluto do backup portátil: ' backup
python3 -I -B scripts/install-portable-s3.py \
  --bucket "$bucket" --account "$account" --region "$region" \
  --user "$uploader" --backup "$backup"
```

대상을 확인하고 `ATIVAR`를 입력한 뒤, 숨겨진 입력란에 로컬 비밀번호와 사본의 문구를 입력하세요. 그다음 설치 프로그램의 숨겨진 입력란 두 곳에 IAM 액세스 ID와 시크릿 액세스 키를 입력하세요. 이 값들을 명령줄에 넣지 마세요. 첫 전송에는 확인을 마친 사본 자체를 씁니다. 모니터는 S3가 저장을 확인한 뒤에야 활성화됩니다.

설치 프로그램이 이어서 진행할 수 있다고 알리면, 같은 배포판에서 같은 매개변수에 `--resume`을 붙여 명령을 반복하세요. 객체가 로컬 영수증 없이 이미 존재한다면, 다시 시도하기 전에 AWS에서 버전과 파일을 확인하세요. 첫 전송은 기존 객체를 절대 대체하지 않습니다.

## 권한과 한계 {#autorizacao-e-limites}

- 권한은 로컬이며 MCP와 독립적입니다. `vaultcenter-backup enable` 명령은 터미널에서 확인, 로컬 비밀번호, 이미 테스트한 백업의 문구를 요구합니다. 허용하기 전에 파일을 검증하고 그 내용을 보관함과 비교합니다.
- 시리즈는 새 Argon2id salt를 씁니다. VaultCenter는 salt와 시리즈의 파생 키만 보관하며, 이는 시스템 키로 암호화되고 보관함의 신원과 S3 대상에 묶입니다. 파일마다 무작위 192비트 nonce와 XChaCha20-Poly1305를 씁니다. 비밀번호와 복구 문구는 설정에 들어가지 않습니다.
- 파생 키가 있으면 그 시리즈의 자동 사본을 열 수 있습니다. 로컬 세션과 키링을 보호하세요. 파일을 만드는 프로세스는 메모리에서 값에 접근해야 합니다. S3 연동은 암호화된 파일을 받습니다.
- 권한은 폐기할 때까지 유지됩니다. 새 수동 백업을 만들거나 로컬 비밀번호를 바꿔도 자동 시리즈의 문구는 바뀌지 않습니다. 문구를 바꾸려면 접근을 폐기하고 같은 보관함의 최근 사본으로 새 시리즈를 허용하세요. 이전 버전은 그것을 만든 문구를 계속 요구합니다.
- 전송 프로그램은 Secret Service의 전용 자격 증명과 AWS CLI용으로 봉인된 익명 디스크립터를 씁니다. 컴퓨터의 관리자 프로파일은 쓰지 않습니다. 필요한 IAM 권한은 `portable/VaultCenter.vcbackup` 객체에 대한 `s3:PutObject`이며, HTTPS와 SSE-S3 AES256이 조건입니다. 전송 프로그램에 읽기, 목록, 삭제 권한을 주지 마세요. 복구에는 읽기 권한이 있는 별도 로그인이 필요합니다.
- 비공개 버킷에 ACL을 끄고, 버전 관리를 켜고, 퍼블릭 액세스를 차단하세요. 시스템은 STS로 계정과 사용자를, 그리고 예상하는 버킷 소유자, SHA-256 체크섬 응답, 버전 식별자를 확인합니다. 로컬 파일과 영수증은 S3가 확인한 뒤에야 갱신됩니다. 응답이 유실되면 재전송할 때 새 버전이 생길 수 있습니다.
- 버전 관리는 이전 세대를 보존합니다. 관리자 권한이 있는 사람은 여전히 삭제할 수 있습니다. 서비스는 Object Lock을 쓰지 않으며 만료나 자동 삭제를 정하지 않습니다.

## 설정된 컴퓨터에서의 운영 {#operacao-no-computador-configurado}

보조 명령 `vaultcenter-backup`은 Linux에서 따로 컴파일됩니다. 서비스 설치는 선택 사항이며 로컬에서 이루어집니다. 기본 애플리케이션은 AWS 계정을 활성화하거나 클라우드 리소스를 만들지 않습니다.

| 구성 요소 | 위치 |
| --- | --- |
| 권한 부여 명령 | `~/.local/bin/vaultcenter-backup` |
| 생성기와 전송 프로그램 | `~/.local/libexec/vaultcenter-backup`과 `~/.local/libexec/vaultcenter-s3.py` |
| 비공개 설정 | `~/.config/vaultcenter-s3/config.json` |
| 마지막으로 확인된 사본 | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| S3 영수증 | `~/.local/state/vaultcenter-s3/latest.json` |
| 사용자 유닛 | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

영수증에는 UTC 날짜, 개수, S3 버전 식별자, 대상, 암호화된 파일의 다이제스트가 기록됩니다. `~/.local/state/vaultcenter-s3/pending` 표시는 마지막 시도가 실패했음을 나타냅니다. 세션이 열려 있으면 서비스는 실패 알림을 한 시간에 최대 한 번 표시합니다. 변경이 없는 사본은 AWS로 트래픽을 만들지 않습니다.

모니터와 최근 시도를 확인하려면 다음을 사용하세요.

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

전송을 일시 중지하려면 다음을 사용하세요.

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

권한이 아직 유효한 동안 다시 시작하려면 다음을 사용하세요.

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

시리즈를 취소하려면 전송을 멈추고 로컬 터미널에서 `vaultcenter-backup revoke`를 실행하세요. 이 명령은 암호화된 권한을 제거합니다. 이전 백업은 남습니다. 컴퓨터를 완전히 퇴역시킬 때는 IAM의 전용 자격 증명도 비활성화하고 Secret Service 항목을 제거하세요. 로컬 접근을 폐기해도 네트워크 자격 증명은 무효가 되지 않습니다.

## 격리된 테스트 {#teste-isolado}

테스트는 메모리 상의 임시 폴더, 다른 키링, 네트워크 연결 없는 S3 API 시뮬레이션을 씁니다. Linux, Bubblewrap, GNOME Secret Service, D-Bus, Python 3, pexpect가 필요합니다.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
