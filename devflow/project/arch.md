# Architecture

`product.md`의 역량을 개발 계획으로 옮긴 것이다. MVP는 ①②이고 ③④는 그 다음이다
(2026-08-06 범위 축소 — product.md Boundary 참조). 이 문서는 ①②③④를 함께 다룬다.
참조 저장소의 사실은 `docs/reference-atlas/`가 정본이며, 여기서는 그 사실 위에 내린
**결정**만 적는다.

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
  → 코얼레싱 버퍼 (flush 8ms, 프레임 크기 상한 64 KiB)
  → tauri::ipc::Channel (바이너리)
  → xterm.js write()
```

프론트엔드는 **raw 청크를 직접 받지 않는다.** 프레임 cadence로 모아서 받는다.

**수치는 01.3에서 실측으로 확정했다 (Windows).**

| 값 | 결정 |
|---|---|
| flush 주기 | 8 ms |
| 프레임 크기 상한 | 64 KiB |
| in-flight credit/ack | **넣지 않는다** |

credit/ack를 넣지 않는 근거: 3.3 MB 부하에서 평균 프레임이 65,618 B로 상한(65,536 B)에 딱
붙었다 — 타이머가 아니라 **크기 상한이 지배**한다. 그 상태에서 rAF 간격이 유휴와 동일했고
(p95 16.8 ms, 최대 17 ms) 초당 9프레임이라 렌더 예산에 여유가 컸다. 즉 프레임 크기 상한이
이미 역압 역할을 한다. 근거: `tree/01-foundation.done/01.3-research-terminal-byte-path.done.md`.

**넣어야 할 신호**: 크기 상한을 유지해도 rAF p95가 100 ms를 넘거나, 웹뷰 쪽 큐가 쌓여
메모리가 증가할 때. 그때 atlas가 P1로 둔 credit/ack를 도입한다.

**반드시 지킬 것 — `term.onData`를 PTY로 돌려준다.** xterm.js의 `onData`는 사용자 키 입력만
내보내지 않는다. DSR(`ESC[6n`) 같은 **터미널 응답도 같은 경로로 나온다.** 돌려주지 않으면
ConPTY가 커서 위치 답을 기다리며 4바이트 뒤로 영원히 멈춘다 — 01.3에서 실제로 겪었다.
이 경로는 "사용자 입력 채널"이 아니라 양방향 프로토콜의 반쪽이다.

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

추측한 값만 적는다. 각 행은 그 값을 해소할 카드를 지목한다. 해소 카드가 없으면 그것은
잠정값이 아니라 결정이고, 위 절에 있어야 한다. 해소 카드가 닫힐 때 이 행은 **교체된다**.

| 항목 | 잠정값 | 어디서 왔나 | 해소 카드 |
|---|---|---|---|
| xterm 스크롤백 줄 수 | 50,000 | 01.3 스파이크에서 쓴 값. orca가 허용하는 최대치와 같다. 이 길이의 메모리 비용은 재지 않았다 | 03 |
| 세션 상태가 좌측 목록에 반영되기까지 | 2초 | product.md 성공 기준 4에 쓴 값. hook 왕복을 재보지 않고 정했다 | 04 |

이미 해소되어 이 표에서 내려간 것:

- **터미널 바이트 경로의 flush 주기·프레임 크기 상한·credit/ack 필요 여부** — 01.3이 실측으로
  확정해 위 「터미널 바이트 경로」 절의 결정으로 승격했다 (2026-08-06).

## Risks

가장 먼저 깨질 것 4개와 확인 방법:

1. **본 구현에서 흐름 제어를 다시 틀린다.** 01.3이 스파이크로 "이 구조면 된다"를 증명했을
   뿐 본 코드는 아직 없다. 가장 구체적인 함정은 `term.onData`를 PTY로 돌려주지 않는 것으로,
   그러면 ConPTY가 시작부터 멈춘다(01.3에서 실제로 겪었고 원인 규명에 세 가설을 태웠다).
   → 확인: 성공 기준 8·9·11을 본 코드에서 재실행한다.
2. **한글 IME가 단축키를 먹는다.** 01.3에서 조합 **입력**은 통과했다(「한글조합테스트」 셀 폭
   2,2,2). 그러나 단축키와의 충돌은 아직 미검증이다 — 그 단축키가 존재하지 않기 때문이다.
   herdr는 Windows `ImmSetOpenStatus`와 macOS 입력 소스 전환으로 풀었고 웹뷰에는 그 층이 없다.
   → 03의 단축키 카드 완료 신호에 "한글 입력 상태에서 단축키가 동작한다"를 넣는다.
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
frontend: needed                        # 화면 있는 비웹(데스크톱 앱)
verify_channel:
  work server: npm run tauri dev        # Vite dev server + Tauri 창
  means: 화면·접근성 트리를 읽는 도구 — computer-use 스킬
         운영 절차 문서(프로세스 안전 포함): devflow/verify-channel.md
  macos: GitHub Actions macOS 러너 — 빌드만 검증하고 .dmg를 아티팩트로 남긴다.
         체감·IME·렌더는 러너가 볼 수 없다 (product.md 성공 기준 1b)
```

창이 가려지면 스크린샷을 믿을 수 없고(Windows는 창 좌표의 화면 픽셀을 뜬다), 포커스를
뺏는 명령은 사용자 작업을 방해한다. 그래서 이 프로젝트의 화면 검증은 **접근성 트리 + 자가검사
결과를 DOM에 텍스트로 내는 방식**이 기본이다. 절차와 프로세스 안전 규칙은 위 문서에 있다.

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
