# 기여하기

VaultCenter는 [MIT 라이선스](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE)의 오픈 소스입니다. 테스트에는 가짜 데이터와 임시 폴더를 쓰세요. `.env` 파일, 실제 계정의 스크린샷, SQLite 카탈로그는 첨부하지 마세요. 보안 결함은 [비공개 채널](security.md#comunicar-problemas)로 알려 주세요.

## 코드 구조 {#estrutura-do-codigo}

| 폴더 | 내용 |
| --- | --- |
| `core/` | Rust 코어: 로컬 보관함, 암호화, AWS, 권한, 요청, 교체, 백업. |
| `cli/` | `vaultcenter` CLI, MCP 서버, 그리고 `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session` 바이너리. |
| `src-tauri/` | Tauri 2 기반 데스크톱 앱. |
| `src/` | React 인터페이스, 언어 카탈로그, 스타일. |
| `scripts/` | Linux 패키징, S3 서비스, systemd 유닛, 키링 테스트. |
| `plugins/` | MCP 클라이언트용 검토 카드가 있는 로컬 플러그인. |
| `tests/` | Playwright로 하는 인터페이스 테스트. |
| `docs-site/` | MkDocs로 만든 이 문서. |

## 로컬 검증 {#verificacao-local}

[빌드 사전 요구 사항](install.md#compilar)을 설치한 뒤 루트에서 실행하세요.

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

키링 테스트는 일회용 세션을 씁니다. 실제 보관함을 대상으로 테스트를 돌리지 마세요.

## 문서 {#documentacao}

원본 언어는 브라질 포르투갈어입니다. 페이지는 `docs-site/docs/pt-BR/`에 있고, 번역은 각각 언어 코드 이름의 폴더에 같은 파일 이름으로 둡니다. 언어별 내비게이션 레이블과 테마 문구는 `docs-site/i18n/<código>.json`에 있습니다.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py`는 `mkdocs.yml`을 만들고, 모든 페이지가 번역된 언어만 포함합니다. 포르투갈어 페이지를 바꾸면 번역도 갱신하거나, 뒤처진 번역을 풀 리퀘스트에 알려 주세요. 제목 식별자(`{#...}`), 코드 블록, 경로는 번역하지 마세요.

## 앱 번역 {#traducoes-do-app}

인터페이스 언어를 고치거나 추가하는 과정은 [언어](languages.md#como-contribuir)에 있습니다.

## 브랜드 {#marca}

V는 초록과 민트색으로 접힌 두 줄을 결합한 모양입니다. 가운데의 육각형 절개는 보관함 잠금 장치의 맞물림을 떠올리게 합니다. 원본 파일은 `public/vaultcenter.png`로, 투명도가 있는 1024 × 1024 PNG이며, 배포용 아이콘은 `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`로 만듭니다. 디자인과 코드는 같은 MIT 라이선스를 씁니다.

이 문서의 아이콘은 앱과 같은 세트인 [Lucide](https://lucide.dev/)에서 가져왔으며 ISC 라이선스입니다.
