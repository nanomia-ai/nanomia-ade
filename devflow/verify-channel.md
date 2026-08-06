# 검증 채널 — 실행 절차

`arch.md`가 정한 검증 수단의 실행 방법이다. 카드의 완료 신호에서 "화면을 확인한다"는 말은
아래 절차를 뜻한다. **읽고 판단하는 것은 검증이 아니다. 실행한 결과만 검증이다.**

## 앱 띄우기

```bash
npm run tauri dev
```

Vite dev server(1420)와 Tauri 창이 함께 뜬다. Rust를 고치면 워처가 다시 빌드하고 재시작한다.
`bindings.ts`도 이때 다시 생성된다.

## 창 읽기

Orca의 computer-use CLI를 쓴다. 셋 다 필요하다 — 앱을 찾고, 상태를 뜨고, 결과를 읽는다.

```bash
# 1. 앱 목록에서 pid 찾기 (bundleId·name 모두 "nanomia-ade")
orca computer list-apps --json

# 2. 접근성 트리 + 스크린샷. --restore-window로 다른 창에 가려지지 않게 한다
orca computer get-app-state --app pid:<PID> --restore-window --json > state.json
```

`state.json`에서 볼 것:

| 경로 | 무엇 |
|---|---|
| `result.snapshot.treeText` | 접근성 트리. 화면의 텍스트와 요소 인덱스가 여기 있다 |
| `result.snapshot.window` | 창 제목·위치·크기 |
| `result.screenshot.path` | PNG 파일 경로. Read 도구로 직접 본다 |
| `result.snapshot.elementCount` | 요소 수. **인덱스를 여기서 추론하지 말 것** — 트리의 번호만 유효 |

> **함정**: Windows 콘솔 코드페이지가 트리의 한글 라벨(`제목`, `텍스트`, `용어`)을 깨뜨린다.
> 데이터는 멀쩡하고 표시만 깨진다. JSON을 파일로 떨군 뒤 Read 도구로 읽거나
> `encoding='utf-8'`로 파싱하면 제대로 보인다.

트리는 이렇게 생겼다 (01.1에서 실제로 얻은 것):

```
15 문서 nanomia-ade, Value: http://localhost:1420/
  16 그룹 root
    18 제목 nanomia-ade
    19 LIST
      20 용어 name      22 텍스트 nanomia-ade
      23 용어 version   25 텍스트 0.1.0
      26 용어 platform  28 텍스트 windows
```

## 조작하기

요소 인덱스는 트리에 찍힌 번호다. **행동할 때마다 상태를 다시 뜬다** — 인덱스는 스크롤·포커스
변경·재렌더 후 즉시 낡는다.

```bash
orca computer click     --app pid:<PID> --element-index <N> --json
orca computer type-text --app pid:<PID> --text "..." --json
orca computer press-key --app pid:<PID> --key Return --json
```

## 검증을 위한 화면 작성 규칙

접근성 트리에 잡히게 쓴다. 이건 접근성이자 곧 우리의 검증 능력이다.

- 의미 있는 태그를 쓴다 (`<h1>`, `<dl>`, `<button>`). `<div>`만 쌓으면 트리가 `영역`으로만 차서
  아무것도 읽어낼 수 없다
- 상태를 색이나 아이콘으로만 표시하지 않는다. 텍스트나 `aria-label`이 함께 있어야
  세션 상태 5종을 트리에서 확인할 수 있다
- 오류는 `role="alert"`로 낸다

## 스크린샷을 믿을 수 없는 경우 — 자가검사로 대체한다

**Windows에서는 대상 창의 좌표에 해당하는 화면 픽셀을 뜬다.** 그 창이 다른 창에 가려져
있으면 가린 창이 찍힌다. `--restore-window`로도 앞으로 나오지 않는 경우가 있다
(01.3에서 두 번 다 다른 창이 찍혔다).

게다가 `--restore-window`는 사용자가 작업 중인 데스크톱의 창 포커스를 뺏는다.
**작업 중인 기계에서는 쓰지 않는다.** 기본은 `--no-screenshot` + 접근성 트리다.

그래서 **화면이 필요한 검증은 화면 대신 코드로 판정하고 결과를 텍스트로 낸다.**
01.3에서 실제로 쓴 방법:

| 무엇을 | 어떻게 |
|---|---|
| 한글·이모지 셀 폭 | `term.buffer.active.getLine(y).getCell(x).getWidth()`를 읽어 2/1 검사 |
| 전체화면 TUI 전환 | `term.buffer.active.type`이 `normal`→`alternate`→`normal`인지 |
| UI가 멎는가 | `requestAnimationFrame` 간격을 표본 수집해 p95 비교 |
| 리사이즈 전달 | 셸에 `COLS:<n>` 마커를 찍게 하고 버퍼에서 정규식으로 읽음 |

판정 결과를 `<li>[PASS] 항목 — 근거`처럼 DOM에 쓰면 접근성 트리로 그대로 읽힌다.
포커스도 픽셀도 필요 없고, 눈으로 보는 것보다 엄밀하다.

## 프로세스 안전 (반드시 지킬 것)

사용자는 이 기계에서 **Orca와 Herdr로 다수의 터미널을 실제 업무에** 쓰고 있다.

- **이름 기반 종료 금지.** `taskkill /IM`, `Stop-Process -Name` 금지. 내가 띄운 셸도
  이름이 `powershell.exe`라 사용자 것과 구분되지 않는다
- 실행 **전에** 전체 프로세스를 기준선으로 저장하고, 실행 후 차집합으로 내 PID를 특정한다.
  단 차집합에는 무관한 프로세스(서비스 등)도 섞이므로 **귀속이 확실한 것만** 종료한다
- 종료 전 그 PID의 `ExecutablePath`·부모·생성시각을 대조한다
- **ConPTY가 띄운 셸은 앱의 자식이 아니라 `conhost.exe` 아래에 붙는다.**
  `taskkill /PID <app> /T`로 안 잡힐 수 있으니 앱이 스스로 회수하게 만든다
- 프로토타입은 PTY 상한과 종료 처리를 **먼저** 넣고 실행한다. HMR·StrictMode처럼 자동
  재실행되는 경로에서 프로세스를 spawn하지 않는다
- 누수를 발견하면 진행보다 정리가 우선이다

## 한계

- **macOS는 이 채널로 볼 수 없다.** 개발 머신에 Mac이 없다. macOS는 CI가 빌드만 확인한다
  (`.github/workflows/build.yml`, product.md 성공 기준 1b)
- 터미널 렌더 품질(글리프, 한글·이모지 폭)은 접근성 트리에 안 잡힌다. **스크린샷으로 본다**
- 타이핑 지연 같은 체감은 스크린샷으로도 안 보인다. 01.3에서 측정 방법을 따로 만든다
