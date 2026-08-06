# Architecture

`product.md`의 역량 ①②③④(MVP)를 개발 계획으로 옮긴 것이다. 참조 저장소의 사실은
`docs/reference-atlas/`가 정본이며, 여기서는 그 사실 위에 내린 **결정**만 적는다.

## Components

```
✔ Tauri Rust core       PTY 소유·바이트 흐름 제어·상태 판정·영속. 웹뷰는 프로세스를 소유할 수 없다
✔ WebView 프론트엔드     ①②③ 화면 전부. 터미널 렌더도 여기 (xterm.js)
✔ 로컬 hook 수신구       ③의 유일한 신뢰 신호. AI CLI가 상태를 알려주는 입구
✘ 외부 서버·계정         전부 로컬. 동기화 요구 없음
✘ DB                    프로젝트·그룹·배치는 수 KB JSON. sqlite는 ⑤ 실행 이력이 생길 때 재검토
✘ 별도 sidecar 프로세스   Tauri 프로세스 안에서 PTY 소유
✘ 백그라운드 daemon      앱을 닫아도 세션이 사는 요구가 MVP에 없다 (orca는 있고 우리는 없다)
```

## Stack

| 항목 | 선택 | 이유 |
|---|---|---|
| 앱 셸 | Tauri 2 | 웹뷰 UI + Rust 권위 계층. 프로젝트 전제 |
| 터미널 렌더 | `@xterm/xterm` + `addon-webgl`·`addon-unicode11`·`addon-fit`·`addon-serialize` | 웹에서 유일한 GPU 경로이자 유일하게 한국어 IME가 실증된 엔진. 근거는 [ADR-001](decisions/ADR-001-terminal-engine.md) |
| PTY | `portable-pty` | herdr가 검증한 크레이트. Windows는 kernel32 내장 ConPTY exports로 고정 |
| VT 파싱 | xterm.js (웹뷰) | Rust VT 소유는 채택하지 않는다. ADR-001 |
| 프론트엔드 | React 19 + zustand + Tailwind 4 | orca와 동형이라 UI 구조를 번역 없이 읽어올 수 있다 |
| Rust↔웹뷰 계약 | `tauri-specta` 생성 타입 | 수기 facade의 drift가 orca의 알려진 문제 |
| 영속 | Rust 소유 `state.json` (serde_json) | 웹뷰 저장소를 정본으로 두면 PTY 복원과 원자적으로 맞출 수 없다 |
| hook 수신 | `127.0.0.1` HTTP + 세션 토큰 | 훅은 curl 한 줄. Windows 10+·macOS 모두 curl 기본 탑재 |
| 상태 판정 | hook 정본 + 프로세스 신원 + 화면 스크래핑 보조 | 화면은 `addon-serialize`로 웹뷰에서 떠서 Rust로 넘긴다 |
| 검증 | computer-use 스킬 | 데스크톱 창의 스크린샷과 접근성 트리를 직접 읽는다 |

### 터미널 바이트 경로 — 이 아키텍처의 심장

orca가 겪는 증상(타이핑 밀림, 스크롤 튐, 붙여넣기 실패)의 원인은 렌더러가 아니라
**흐름 제어 부재**다. AI CLI는 초당 수백 개 작은 청크를 뱉고, 청크마다 `write()`가 재렌더와
뷰포트 리플로를 유발한다. 그래서 이 경로는 Rust가 소유한다.

```
PTY read (blocking thread)
  → 코얼레싱 버퍼 (flush 8ms, 프레임 상한 64 KiB)
  → tauri::ipc::Channel (바이너리)
  → xterm.js write()
  ← xterm.js onData (사용자 키 입력 **및 터미널 응답**) → spike_write → PTY
```

프론트엔드는 **raw 청크를 직접 받지 않는다.** 프레임 cadence로 모아서 받는다.

**수치는 01.3에서 실측으로 확정됐다.** 3.3MB 부하에서 평균 프레임이 65,618B로 상한에 딱
붙었고 — 즉 타이머가 아니라 **크기 상한이 지배한다** — 그 상태에서 rAF 간격이 유휴와
동일(p95 16.8ms)했다. 프레임 크기 상한이 이미 backpressure 역할을 하므로 **credit/ack는
넣지 않는다.** 넣어야 할 신호: 크기 상한을 유지해도 rAF p95가 100ms를 넘거나, 웹뷰 쪽
큐가 쌓여 메모리가 증가할 때. 근거는 `tree/01-foundation.done/01.3-research-terminal-byte-path.done.md`.

**되돌아오는 방향이 경로의 절반이다.** `xterm.js`의 `onData`는 사용자 키 입력만 내보내지
않는다 — DSR(`ESC[6n`) 같은 **터미널 응답**도 같은 경로로 나온다. 이걸 PTY로 돌려주지 않으면
ConPTY가 커서 위치 답을 기다리며 4바이트 뒤로 영원히 멈춘다. 01.3에서 실제로 겪은 버그다.

## Code structure

**A — 도메인 수직 모듈.** 폴더 이름 = `product.md`의 역량 이름. 언어 관례상 Rust는
snake_case, 프론트엔드는 kebab-case를 쓰되 **단어는 동일**하다.

```
src-tauri/src/
  main.rs
  ipc.rs                    # specta command/event 등록. 경계 계약은 여기 한 곳
  project_vault             # ① 프로젝트 보관함
  terminal_workspace        # ② 터미널 작업면 — PTY 소유, 흐름 제어, 분할 배치
  session_watch             # ③ 세션 관제 — hook 수신구, 제공자 어댑터, 상태 중재
  workspace_restore         # ④ 작업면 복원 — state.json, 스키마, 원자 저장
src/
  app/                      # 창 레이아웃, 단축키 레지스트리
  project-vault/
  terminal-workspace/
  session-watch/
  lib/bindings.ts           # tauri-specta 생성물. 손으로 고치지 않는다
```

각 역량 안에 그 역량의 타입·로직·테스트가 함께 산다. 모듈 경계를 넘는 계약은 역량의
`contract.rs` / `contract.ts` 한 파일에 모은다.

Rust 역량 모듈은 `project_vault.rs`로 시작해 하위 모듈이 생길 때 `project_vault/`로 승격한다 —
둘은 같은 모듈이고, 내용 없는 `mod.rs`만 든 폴더를 미리 만들지 않는다. 프론트엔드 역량 폴더도
그 역량을 열 때 생긴다.

## Data

영속되는 것 (`state.json`, Rust 소유):

```
PersistedState { schema_version, groups[], projects[], terminals[], layout }
Group          { id, name, order }
Project        { id, path, name, group_id?, default_preset }
Terminal       { id, project_id, cwd, preset }          # 구조만. 프로세스는 아니다
Layout         { splits, focused_terminal_id }           # 1단계 좌우/상하
```

영속되지 않는 것 (런타임):

```
TerminalRuntime { terminal_id, pty, reader_thread, output_channel, in_flight_bytes }
SessionStatus   { terminal_id, state, provider, source, updated_at }
```

`SessionStatus.state`는 glossary의 5종만 쓴다. `terminal_id`는 안정적 식별자이고, 이벤트를
받거나 mutation을 적용하기 전에 **live binding을 매번 재확인**한다 — persisted layout에 남은
죽은 id를 살아있는 것으로 오인하는 것이 두 참조 저장소가 공통으로 방어하는 버그다.

## Provisional

추측으로 적은 값이다. 각 행은 이것을 해소할 카드 번호를 단다. 해소되면 **이 표에서 지우고**
위의 결정으로 올리거나, 불필요한 것으로 판명되면 그냥 지운다. 자기 해소 카드보다 오래
살아남는 행은 세부사항이 아니라 절차의 버그다.

| 항목 | 잠정값 | 출처 | 해소 카드 |
|---|---|---|---|
| 터미널 스크롤백 상한 | 50,000줄 | 01.3 스파이크에서 시험한 값. 메모리 실측 안 함 | 03 |
| hook 왕복 지연 목표 | 2초 (성공 기준 4) | 근거 없는 잠정치 | 04 |
| `state.json` 저장 debounce | 1초 + max wait 5초 | orca 값 차용 | 05 |

해소된 것:
- ~~흐름 제어 batch / in-flight~~ → 01.3에서 확정. flush 8ms / 프레임 상한 64 KiB,
  credit/ack 없음. 위 "터미널 바이트 경로" 참조

## Risks

가장 먼저 깨질 것 4개와 확인 방법:

1. **흐름 제어가 실제로 안 된다.** orca가 실패한 바로 그 지점이고 우리 성공 기준의 절반이다.
   → `yes` 또는 대용량 로그를 쏟는 동시에 타이핑한다. 에코가 밀리거나 스크롤이 튀면 실패.
2. **한글 IME가 단축키를 먹는다.** herdr는 Windows `ImmSetOpenStatus`와 macOS 입력 소스 전환으로
   풀었고, 웹뷰에는 그 층이 없다. → 한글 입력 상태에서 분할·포커스 단축키를 전부 눌러본다.
3. **hook이 도달하지 않는다.** 도달 실패하면 ③이 통째로 죽는데, 조용히 죽는 것이 가장 나쁘다.
   → hook 없이 띄운 세션이 `미상`으로 정직하게 표시되는지, 수신 로그가 남는지 확인한다.
4. **Windows ConPTY 버전 차이로 TUI가 깨진다.** kernel32 내장 exports로 고정했으므로 구버전
   Windows에서 최신 터미널 기능이 없을 수 있다. → 성공 기준 2를 Windows 10과 11에서 각각 확인한다.

## Out of scope

이 아키텍처가 감당하지 않는 것:

- 원격·SSH·WSL 런타임, 다중 host
- 백그라운드 daemon. 앱을 닫으면 터미널 프로세스도 끝난다
- 스크롤백 영속. 재시작하면 화면은 비어 있다
- 중첩 분할 트리, 분할 비율 미세 조정
- 역량 ⑤⑥⑦ (오케스트레이션 설계도, 코드 맥락 패널, 웹 피드백 뷰어)
- 플러그인·외부 RPC. 지금 계약은 우리 웹뷰 하나만 상대한다
- 코드 서명·공증·자동 업데이트

```yaml
frontend: needed
verify_channel:
  work server: npm run tauri dev        # Vite dev server + Tauri 창
  means: computer-use 스킬 (데스크톱 창 스크린샷 + 접근성 트리)
         실행 절차는 devflow/verify-channel.md
  macos: GitHub Actions macOS 러너 — 빌드만 검증하고 .dmg를 아티팩트로 남긴다.
         체감·IME·렌더는 러너가 볼 수 없다 (product.md 성공 기준 1b)
```

### macOS를 코드로만 여는 이유

개발 머신에 Mac이 없다. 그래서 macOS는 "빌드가 깨지지 않는 것"까지만 CI가 지키고, 체감은
Mac을 확보할 때 본다. 대신 **플랫폼이 갈리는 자리를 처음부터 이름 붙은 솔기 뒤에 둔다** —
나중에 찾아다니는 비용이 리트로핏 비용의 본체이기 때문이다.

| 솔기 | 갈리는 것 | 없으면 |
|---|---|---|
| 단축키 action-id 레지스트리 | Ctrl ↔ Cmd | 모디파이어 검사가 코드 전체에 흩어진다 |
| 프리셋 셸 해석 | pwsh/cmd ↔ zsh | 프리셋이 명령 문자열로 굳는다 |
| 프로세스 신원 어댑터 | wmi/ToolHelp ↔ macOS proc | ③ 세션 관제를 통째로 다시 짠다 |
| IME 어댑터 | `ImmSetOpenStatus` ↔ 입력 소스 전환 | 한글 모드에서 단축키가 먹히는 문제를 양쪽에서 따로 만난다 |

이 넷은 macOS 때문이 아니라 그 자체로 옳은 설계다. macOS는 덤으로 딸려온다.
