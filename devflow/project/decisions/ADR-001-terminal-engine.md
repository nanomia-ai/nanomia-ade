# ADR-001 — 터미널 엔진은 xterm.js, VT 소유는 하지 않는다

- 상태: 채택
- 날짜: 2026-08-06
- 관련: [arch.md](../arch.md) 터미널 바이트 경로, `docs/reference-atlas/topics/terminal.md`

## 배경

이 제품의 정체성은 터미널 품질이다. orca를 실사용하며 관찰된 증상이 출발점이었다:
버벅댐, 스크롤 위치 튐, 스크롤백 초반 유실, 타이핑 밀림과 줄바꿈 지연, 붙여넣기 간헐 실패.
"웹뷰라서 어쩔 수 없는 것인가, 아니면 herdr처럼 Rust가 VT를 소유하면 사라지는가"가 질문이었다.

증상별 원인을 먼저 갈랐다. 참조 저장소 코드와 상류 이슈에서 확인한 것:

| 증상 | 원인 | 렌더러 탓인가 |
|---|---|---|
| 스크롤백 초반 유실 | orca 설정 `DESKTOP_TERMINAL_SCROLLBACK_ROWS_DEFAULT = 5_000` (max 50,000). 설정 문구도 "새로 열리는 패널에 적용" | 아니오 — 설정 |
| 버벅댐 | 흐름 제어 부재. AI CLI가 초당 수백 청크를 뱉고 청크마다 재렌더+뷰포트 리플로. 더해 orca 자신의 주석: 3분 주기 재직렬화(#461)가 메인 스레드를 수 초간 정지 | 아니오 — 구조 |
| 타이핑 밀림·줄바꿈 지연 | 에코 왕복이 renderer→preload→main→node-pty를 거치고, 위 백로그 뒤에 줄 섬 | 아니오 — 구조 |
| 붙여넣기 간헐 실패 | bracketed paste 상태 추적. herdr는 VT 상태의 `bracketed_paste`를 실제로 읽어 결정한다 (`src/app/api_helpers.rs:26`) | 아니오 — 상태 소유 |
| TUI 중 스크롤 점프 | xterm.js 뷰포트 버그. 7.0에서 수정 예정 (PR #5770) | 예 — 상류 버그 |

5개 중 4개가 우리가 소유하는 경로의 문제였다.

## 검토한 선택지

**A. xterm.js + Rust가 바이트 경로 소유 (채택)**
Rust가 PTY 바이트를 프레임 cadence로 모아 credit/ack와 함께 보낸다. 위 4개가 사라지고,
남는 1개는 상류가 고친다. Zig 없음.

> **갱신 2026-08-06** — 이 선택지를 쓸 때 전제했던 "credit/ack와 함께"는 01.3의 실측으로
> 바뀌었다. **credit/ack는 채택하지 않는다.** 프레임 크기 상한(64 KiB)이 이미 역압 역할을
>하고, 그 상태에서 3.3 MB 부하 중 rAF p95가 유휴와 동일했기 때문이다. 결정 자체(A 채택)는
> 유효하며 오히려 더 적은 기계로 성립했다. 확정값과 도입 신호는 arch.md 「터미널 바이트 경로」에
> 있다. 근거: `tree/01-foundation.done/01.3-research-terminal-byte-path.done.md`.

**B. Rust가 VT 소유 (libghostty-vt) + diff된 ANSI를 xterm.js로**
herdr의 `RenderEncoding::TerminalAnsi` 모드. 흐름 제어·스크롤백·paste 상태·화면 스크래핑이
한꺼번에 해결되고 IME는 xterm.js가 지킨다. 대가: Zig 툴체인 + 18 MB/698파일 벤더링, 그리고
Rust와 xterm.js가 셀 폭을 다르게 계산하면 한글이 밀린다 — 성공 기준 2와 정면 충돌 가능.

**C. 순수 herdr 방식 — Rust 셀 그리드 + 자체 웹뷰 렌더러**
herdr는 셀 그리드 와이어 프로토콜을 이미 갖고 있다 (`CellData`, `FrameData`, `CursorState`,
`ClientInputEvent`, `AttachScrollDirection`; Apache-2.0). 하지만 herdr는 ratatui로 **진짜
터미널에** 그리므로 글리프를 그려본 적이 없고, IME는 호스트 터미널에 위임한다
(`ImmSetOpenStatus`로 끄고 켤 뿐 조합은 하지 않는다). 웹뷰 셀 렌더러·한국어 조합 입력·
선택복사·링크·검색을 전부 새로 만들어야 한다.

**D. coder/ghostty-web — libghostty WASM, xterm.js API 호환**
2,673★, MIT. 그러나 마지막 stable이 2025-12-09로 **8개월**, 레포도 5주째 조용.
`#119 Korean (Hangul) IME input not working` 6개월째 열림, `#141 WASM memory corruption
after freeing terminal that processed multi-codepoint…` 열림 — 터미널을 여러 개 열고 닫는
우리에겐 치명적.

**E. vercel-labs/wterm — libghostty WASM, Vercel Labs**
3,361★, Apache-2.0, 어제 푸시, 4일 전 배포로 활발하다. 그러나 시작이 2026-04로 **4개월**,
버전 0.3.2. `#50 support IME composition (Japanese/Chinese/Korean input)`이 3.5개월째 병합
안 된 PR이고, `#102 treat wide characters as two cells`를 **4일 전**에 닫았다 — 광폭 문자
기본을 지금 잡고 있다. 렌더러 패키지는 `dom` 하나뿐으로 GPU 경로가 없다.

## 결정

**A를 채택한다.** xterm.js가 VT 파싱과 렌더를 하고, Rust는 바이트 경로를 소유해 흐름 제어를
제대로 한다.

판단 기준은 신뢰성·성능·유지 기간이었다.

- **유지 기간** — xterm.js는 2014년 시작, 21,016★, npm 484 버전, 레포는 어제 푸시. stable
  태그가 드문 것은 정책이지 방치가 아니다(상시 beta 배포, orca가 쓰는 것이 `6.1.0-beta.287`).
  VS Code와 Cursor가 생존을 보증한다. D는 8개월째 stable 없음, E는 4개월 된 0.3.x.
- **신뢰성** — D·E 모두 한국어 IME 이슈가 열려 있다. 이 제품의 사용자는 한국어로 타이핑하고,
  성공 기준 2는 "한글·이모지 폭이 어긋나지 않는다"이다.
- **성능** — D·E가 교체하는 것은 **파서**인데, 우리 증상은 파서 병목이 아니었다. 렌더러는
  xterm.js WebGL이 웹에서 유일한 GPU 경로다.

결정적 단서 두 개:

1. herdr에서 한글 입력이 멀쩡했던 것은 herdr가 해결해서가 아니라 **호스트 터미널이 조합을
   대신 해줬기 때문**이다. 웹뷰로 옮기면 그 층이 사라진다 — D·E가 막힌 자리가 정확히 거기다.
2. **orca 불만 목록에 한글 입력이 없었다.** xterm.js의 IME는 이 환경에서 이미 작동한다.

직접 써본 두 시스템 모두 한글이 멀쩡했고, 한글이 깨지는 것은 새 WASM 후보들뿐이다.
B·C는 그 검증된 입력 레이어를 우리가 새로 만드는 선택이므로 지금은 손해다.

## 결과

- 얻는 것: 증상 4개가 사라진다. Zig 툴체인·18 MB 벤더링·셀 폭 정합성 리스크가 없다.
  IME·선택복사·링크·검색이 공짜다.
- 잃는 것: TUI 실행 중 스크롤 점프는 xterm.js 7.0(PR #5770)까지 안고 간다.
- 지는 빚: 흐름 제어를 우리가 직접 짜야 한다. orca가 안 한 일이고, 안 하면 orca가 된다.
- 파생: 화면 스크래핑은 Rust가 아니라 `addon-serialize`로 웹뷰에서 떠서 넘긴다.
- 파생: 한글 IME × prefix 단축키 문제는 herdr가 OS API로 푼 것을 웹뷰 composition 이벤트로
  다시 풀어야 한다 (arch.md Risk 2).

## 재평가 방아쇠

아래 셋이 **모두** 모이면 다시 판단한다. 하나씩으로는 움직이지 않는다.

1. `@wterm/*` 또는 `ghostty-web`이 1.0에 도달
2. 해당 저장소의 한국어 IME 조합 이슈가 전부 종료 (wterm #50·#70·#85 / ghostty-web #119·#120)
3. GPU 렌더러 제공 (wterm은 현재 `dom` 뿐)

xterm.js 자신도 `#5686 Explore adopting libghostty`를 열어두었고, libghostty 임베딩 C API는
2026-08 현재 unstable이다. 방향은 libghostty가 맞고, 시점이 아직 아니다.
