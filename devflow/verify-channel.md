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

## 한계

- **macOS는 이 채널로 볼 수 없다.** 개발 머신에 Mac이 없다. macOS는 CI가 빌드만 확인한다
  (`.github/workflows/build.yml`, product.md 성공 기준 1b)
- 터미널 렌더 품질(글리프, 한글·이모지 폭)은 접근성 트리에 안 잡힌다. **스크린샷으로 본다**
- 타이핑 지연 같은 체감은 스크린샷으로도 안 보인다. 01.3에서 측정 방법을 따로 만든다
