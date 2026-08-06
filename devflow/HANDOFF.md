# HANDOFF · 2026-08-07 (01 foundation 폐쇄 직후)

## Next single step

**`01.5`가 증거 대기 중이다.** GitHub Actions가 major_outage(2026-08-06 15:22 UTC 시작)라
완료 신호를 얻을 수 없다. **장애 복구 후 `840a58a`와 `03e9e3c` 두 실행이 모두 `cancelled`가
아닌 결론에 도달하는지 확인**하고, 되면 카드를 닫고 `01-foundation` 폴더에 `.done`을 돌려준다.
증거 대기 카드는 다음 카드를 막지 않으므로, 급하면 02를 먼저 열어도 된다.

그다음: `devflow/tree/02-project-vault.md` — split으로 이 역량을 연다.
능력 폴더 개방은 트리에서 가장 큰 단일 약속이므로, 크기를 보고하고 승인받는 것이 첫 관문이다.

## Just learned

- **이 기계에서 프로세스를 띄우는 것은 위험하다.** 01.3에서 PTY를 통제 없이 띄워 PowerShell
  35개가 쌓였고, 그 결과 **사용자가 작업에 쓰던 터미널이 전부 — Orca의 것도, 다른 AI를
  돌리려고 켜둔 것도 — 그리고 이 작업 세션 자신의 터미널까지** 무너졌다.
  → 규칙 전문: `devflow/verify-channel.md` 「프로세스 안전」.
  **핵심은 허용 목록이다: 이번 작업에서 내가 spawn하고 PID를 기록한 것만 종료한다.**
  이름 기반 종료(`taskkill /IM`·`Stop-Process -Name`)는 사용자 작업 파괴이자 자해다.
- **창이 가려지면 스크린샷을 믿을 수 없다** (Windows는 창 좌표의 화면 픽셀을 뜬다).
  `--restore-window`는 포커스를 뺏어 사용자 작업을 방해한다. → 자가검사 결과를 DOM에
  텍스트로 내고 접근성 트리로 읽는다. 방법: 같은 문서.
- `gh`는 `jmp-develop`으로 로그인됨 (`repo`·`workflow`). CI 로그·아티팩트 바로 접근 가능.
- Orca에 고아 데몬 2개가 남아 있었다(10:55·12:50 기동). **사용자 소유라 손대지 않았다.**

## Traps

전부 01.3에서 실제로 겪은 것이다. 상세는 **01.3 카드**의 진행 로그에 있다
(`devflow/tree/01-foundation*/01.3-*.md` — 폴더·파일의 상태 접미사는 변하므로 번호로 찾는다).

- **`term.onData`를 PTY로 돌려주지 않으면 ConPTY가 시작부터 멈춘다** — DSR(`ESC[6n`) 응답이
  그 경로로 나간다. 4바이트 뒤 완전 정지로 나타나고 가설 3개를 태운 뒤에야 찾았다.
  → arch.md 「터미널 바이트 경로」에 의무로 명시됨.
- **Windows에서 이 크레이트의 `cargo test`가 뜨지 않는다** (`STATUS_ENTRYPOINT_NOT_FOUND`).
  `crate-type`·`WebView2Loader.dll` 둘 다 원인 아님. → `ipc.rs`의 `ponytail:` 주석 참조.
- **`bindings.ts`는 생성물이지만 커밋한다** — 손으로 고치지 않는다(앱 1회 실행이 재생성).
  이유는 code-style.md.
- **specta는 `u64`/`usize` 경계 노출을 금지**한다(→`f64`, TS는 `number | null`).
  `Result<T,E>`는 예외가 아니라 `{status}` 객체 — `.catch()`로 안 잡힌다.
- **ConPTY가 띄운 셸은 `conhost.exe` 아래에 붙는다** — `taskkill /PID <app> /T`로 안 잡힐 수
  있으니 앱이 스스로 회수해야 한다.
- **Git이 D 드라이브**(`D:\Program Files\Git`). 경로 하드코딩은 조용히 실패한다.
- **arch가 지목한 의존성 일부가 미설치**다(`zustand`, `@xterm/*`, `portable-pty`).
  01.3에서 검증 후 규약대로 제거했다. 쓸 때 **검증된 정확한 버전**으로 설치:
  `@xterm/xterm 6.1.0-beta.292` · `addon-fit 0.12.0-beta.292` ·
  `addon-unicode11 0.10.0-beta.292` · `addon-webgl 0.20.0-beta.291` (베타라 캐럿 없이 고정) ·
  `portable-pty 0.9.0`.

## Open decisions (needs a human)

- **① 프로젝트 보관함에 최소 지속을 포함할 것인가 — 02 split 전에 결정.**
  MVP를 ①②로 줄이며 ④ 작업면 복원이 빠졌는데, product.md의 ①은 "등록하고 좌측에서 **관리**"라
  지속을 함의한다. 지금 범위면 앱을 껄 때마다 프로젝트가 사라져 "직접 만져보며 검증"이라는
  축소 목적이 흔들린다. arch.md 상 `state.json`은 `workspace_restore`(④) 소유다.
  (a) ①에 프로젝트·그룹만의 최소 지속 포함, 분할 배치는 ④에 유지 (b) 매 실행 재등록 감수.
  **권고 (a).** product.md 범위 변경이라 사용자 확인 필요.
- **02 개방 크기 보고** — 4장 안팎 예상. 열기 전에 보고하고 묻는다.
- **macOS 체감 검증 시점** — 지금은 CI가 빌드만 지킨다. Mac 구매 예정이며 그전에 Mac 사용자가
  아티팩트(`nanomia-ade-macos-universal-dmg`)로 검증할 가능성도 열려 있다. 성공 기준 1b.
- **한글 IME × 단축키 미검증** — 조합 입력은 01.3에서 통과. 단축키 충돌은 그 단축키가 없어
  판정 불가. 03의 단축키 카드 완료 신호에 넣기로 했다.
