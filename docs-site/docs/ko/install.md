# 설치

VaultCenter는 Linux x86-64용으로 배포됩니다. 패키지는 [GitHub 릴리스 페이지](https://github.com/DanielMendesSensei/VaultCenter/releases)에서 받을 수 있으며, 다운로드를 검증할 `SHA256SUMS` 파일이 항상 함께 있습니다.

!!! tip "AI가 설치해 주길 원하나요?"
    Claude Code나 Codex처럼 명령을 실행하는 에이전트를 쓴다면 [설치 요청문](ai-setup.md)을 복사해 대화에 붙여 넣으세요. 에이전트가 이 페이지의 단계를 수행하고, 사용자만 할 수 있는 곳에서는 멈춥니다.

## 요구 사항 {#requisitos}

| 항목 | 용도 |
| --- | --- |
| glibc 2.39 이상의 Linux x86-64 | 배포된 빌드에 필요한 버전입니다. Fedora 40+, Ubuntu 24.04+, Debian 13+가 해당합니다. |
| GNOME Keyring 같은, 잠금이 풀린 Secret Service가 있는 그래픽 세션 | 로컬 보관함의 암호화 키를 보관합니다. 키링이 없으면 앱이 값 저장을 거부합니다. |
| Zenity | 시스템 확인 창과 MCP의 프로젝트 선택기입니다. RPM과 DEB 패키지는 의존성으로 함께 설치됩니다. |
| AWS CLI v2(선택 사항) | AWS 계정 연동, 프로파일 목록, 로그인 열기에만 필요합니다. |
| Python 3와 사용자 systemd(선택 사항) | [S3 자동 백업](s3-backup.md)과 [로컬 프로그램 실행기](local-apps.md)에만 필요합니다. |

## 패키지 고르기 {#escolher-o-pacote}

| 파일 | 내용 |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | Fedora 및 파생 배포판용 데스크톱 앱입니다. CLI와 선택 프로그램도 `/usr/lib/vaultcenter/bin`에 포함됩니다. |
| `VaultCenter_<versão>_amd64.deb` | Debian과 Ubuntu용으로, 내용은 같습니다. |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | 설치 프로그램 없는 전체 패키지: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session`, S3 스크립트, systemd 유닛. |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | Codex와 ChatGPT Desktop용 로컬 플러그인으로 제공되는 MCP App입니다. Claude에서는 같은 카드가 `vaultcenter mcp` 서버에서 오므로 추가 패키지가 필요 없습니다. [에이전트와 MCP](agents.md#widget-e-revisao-em-lote)를 참고하세요. |
| `SHA256SUMS` | 위 모든 파일의 체크섬입니다. |

## 다운로드 확인 {#conferir-os-downloads}

`SHA256SUMS`를 패키지와 같은 폴더에 받고 다음을 실행합니다.

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

내려받은 파일마다 `OK`가 나와야 합니다. 체크섬은 사본이 손상되지 않았음을 확인할 뿐, 누가 만들었는지는 알려 주지 않습니다. 패키지는 작성자가 로컬에서 컴파일하며 디지털 서명이 없습니다. [배포](security.md#distribuicao) 절에서 증명(attestation)이 있을 때 확인하는 방법을 설명합니다.

## 설치하기 {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.1-1.x86_64.rpm
    ```

=== "Debian 및 Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.1_amd64.deb
    ```

=== "전체 패키지 (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.1-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.1-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    `~/.local/bin`이 `PATH`에 있는지 확인하세요. 데스크톱 앱은 `vaultcenter-desktop`으로 실행합니다.

`0.7.1`은 받은 버전으로 바꾸세요. 설치한 뒤에는 애플리케이션 메뉴에서 VaultCenter를 열고 [시작하기](quickstart.md)를 따라 하세요.

!!! note "RPM과 DEB 패키지의 CLI"
    시스템 패키지는 CLI를 `PATH` 밖인 `/usr/lib/vaultcenter/bin`에 둡니다. 터미널에서 `vaultcenter`를 쓰려면 홈 폴더에 링크를 만드세요.

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## 업데이트 {#atualizar}

새 패키지를 이전 설치 위에 설치하세요. 카탈로그, 비밀번호, 프로젝트, 연결은 그대로 유지됩니다. 큰 업데이트 전에는 [암호화된 백업](local-vault.md#criar-uma-copia)을 만들어 두세요. 각 버전의 노트는 [릴리스](releases.md)에 있습니다.

## 파일 위치 {#onde-ficam-os-arquivos}

Linux에서 카탈로그는 `~/.local/share/vaultcenter`에 있으며, `$XDG_DATA_HOME`이 설정되어 있으면 `$XDG_DATA_HOME/vaultcenter`에 있습니다. 설치 두 개를 분리해 두려면, 앱이나 CLI를 열기 전에 `VAULTCENTER_HOME`을 절대 경로로 지정하세요. [로컬 보관함 가이드](local-vault.md#recuperar-em-outro-computador)에 예시가 있습니다.

## 소스에서 빌드하기 {#compilar}

안정 버전 Rust, Node.js 22.12 이상(22 시리즈), [Tauri 2 사전 요구 사항](https://v2.tauri.app/start/prerequisites/)을 설치하세요. Linux에서는 D-Bus, WebKitGTK 4.1, GTK 3의 개발 파일도 설치합니다.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Linux x86-64 패키지를 만들려면 프로젝트 루트에서 다음을 실행합니다. 경로 매핑 변수는 홈 폴더 경로가 바이너리에 남지 않게 막아 줍니다.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

실행 파일은 `target/release`에 생깁니다. `$out` 폴더에는 패키지 네 개와 `SHA256SUMS`가 들어갑니다. 데스크톱 앱 없이 CLI만 필요하면 다음을 실행합니다.

```sh
cargo install --locked --path cli
```

## 제거 {#desinstalar}

시스템의 패키지 이름은 `vault-center`입니다. `sudo dnf remove vault-center` 또는 `sudo apt remove vault-center`로 제거하세요. `~/.local/share/vaultcenter`의 카탈로그와 키링 항목은 컴퓨터에 그대로 남습니다. 그 폴더를 지우기 전에 복구 가능한 백업이 있는지 확인하세요. 백업이 없으면 값을 되돌릴 수 없습니다.
