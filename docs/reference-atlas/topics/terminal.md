---
id: terminal
topics: [terminal, pty, scrollback, lifecycle, recovery]
sources: [herdr, orca]
source_sha:
  herdr: "../sources.lock.yaml#sources.herdr.sha"
  orca: "../sources.lock.yaml#sources.orca.sha"
verified_on: 2026-08-04
status: verified
---

# Terminal dossier

## 실행 요약

- Herdr의 영속 상태 소유자는 `TerminalState`, 라이브 PTY 소유자는 서버 계층의 `TerminalRuntimeRegistry`다.
- Herdr의 `TerminalRuntime`은 아직 `PaneRuntime`을 감싸지만 호출자는 terminal 계층만 의존한다.
- Orca의 PTY·직렬화·preview 계약은 main/runtime에 있고, renderer는 split/tab과 장기 생존 xterm surface를 투영한다.
- Orca의 숨은 surface parking은 PTY를 재생할 수 있을 때만 허용하며, watcher가 출력 부작용을 계속 소비한다.
- 양쪽 모두 UI가 런타임 권위를 소유한다고 간주하면 종료, 재연결, 중복 소유권 경쟁에서 오류가 난다.
- 아래 사실은 잠금 SHA의 현재 checkout과 clean tracked diff에서 검증했다.

## 범위와 도메인 소유권

| 경계 | Herdr (Rust TUI) | Orca (Electron + TypeScript) |
|---|---|---|
| 순수/영속 모델 | `src/terminal/state.rs:119::TerminalState` | renderer store의 `tabsByWorktree`, `terminalLayoutsByTabId`, `ptyIdsByTabId`는 UI 투영/바인딩 |
| 라이브 런타임 | `src/terminal/runtime_registry.rs:5::TerminalRuntimeRegistry`가 PTY·parser·detector·channel을 소유 | main의 `OrcaRuntimeService`와 PTY handler가 프로세스/버퍼/직렬화를 소유 |
| 화면 | `PaneRuntime`/`PaneTerminal`이 Ghostty-backed terminal을 render | renderer `PaneManager`/xterm surface; 숨김 시 park하거나 계속 mount |
| 식별자 | durable `TerminalId`로 state와 runtime을 결합 | `ptyId`가 live truth, `tabId:leafId`는 UI/agent attribution 주소 |

UI 투영은 런타임 소유권이 아니다. 특히 Orca의 persisted layout에 남은 `ptyId`는 재시작 후 죽었을 수 있어 dashboard preview는 live `ptyIdsByTabId`와 다시 교차 검증한다(E-O4).

## 사용자 가시 흐름

### Herdr

1. pane 생성/복원 시 `TerminalState`가 durable id·cwd·agent metadata를 보존한다.
2. `TerminalRuntime::spawn`이 `PaneRuntime`/PTY actor를 만들고 registry에 같은 `TerminalId`로 등록한다.
3. actor가 PTY bytes를 읽어 `PaneTerminal::process_pty_bytes`로 넘기고 Ghostty VT 상태와 render dirty/event 경로를 갱신한다.
4. 스크롤/읽기는 `history_read::{snapshot_text, merge_scrolled_up}`가 화면 row를 텍스트 snapshot으로 합친다.
5. 종료는 registry에서 runtime을 제거해 명시적 `shutdown`; Unix handoff는 먼저 write를 닫고 actor를 quiesce한 뒤 FD/소유권을 넘긴다.

### Orca

1. tab/split은 renderer store가 `tabId`, layout leaf, live `ptyId` 바인딩을 투영하고 main/runtime이 실제 PTY를 유지한다.
2. 숨은 worktree/tab은 authoritative snapshot 또는 복구 가능한 SSH/paired runtime일 때만 cold park된다.
3. park 중 watcher가 bytes/title/bell/exit 부작용을 받아 surface unmount와 PTY 생존을 분리한다.
4. dashboard preview는 live subscription을 먼저 열고 snapshot을 직렬화한 뒤 중간 bytes를 replay하여 atomic 경계를 만든다.
5. suspend/resume 뒤 renderer는 visible surface만 즉시/settled RAF 두 번 복구하고, 실제 system resume에서만 glyph atlas를 비운 뒤 PTY size를 재확인한다.

## 정상·실패·종료·복구 경로

| 경로 | Herdr | Orca |
|---|---|---|
| 정상 | bounded channel + wake pipe로 input/control을 actor에 전달 | live `ptyId` → renderer binding; preview snapshot + replay |
| backpressure/경쟁 | async write는 permit 뒤 `accepting`을 다시 검사; terminal response는 mutex로 순서화 | preview overflow는 snapshot을 한 번 재취득하고 재발 시 `resyncRequired`; stale fit 결과는 symbol token으로 거부 |
| 종료 | `shutdown`이 user writes를 닫고 control command로 actor를 깨움 | graceful kill 또는 immediate flush/force-kill 후 physical exit 대기; tab reopen은 old PTY/scrollback을 되살리지 않고 새 shell 생성 |
| handoff/복구 | quiesce timeout이면 rollback해 writes를 다시 허용; registry가 ownership assume/nudge 지원 | park eligibility 불명은 mount 유지; wake는 focus/visibility/system-resume 신호를 합치고 size 재assert |
| 실패 | spawn/input 실패 시 runtime 미등록 또는 즉시 shutdown | snapshot/lookup 실패는 subscription/fit claim을 해제; remote-owned tab의 local reopen을 거부 |

## 검증된 사실 (Evidence Cards)

### E-H1 — Herdr state/runtime 분리

```yaml
fact: "TerminalRuntimeRegistry는 AppState 밖의 서버 소유 map이며 durable TerminalId별 PTY, parser backend, detector task, channel을 보관한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/terminal/runtime_registry.rs:5"
symbol: "TerminalRuntimeRegistry"
tool: 'codegraph explore --path ../../references/herdr "TerminalState TerminalRuntime TerminalId registry PTY actor event draining"'
verified_on: 2026-08-04
notes: "TerminalState는 src/terminal/state.rs:119의 순수/영속 모델이다."
```

### E-H2 — Herdr runtime/actor 동시성

```yaml
fact: "Unix PTY actor는 bounded data channel, 별도 control channel과 wake pipe를 쓰며 user input은 reserve 전후로 write gate를 검사한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/pty/actor/unix.rs:87"
symbol: "PtyIoActorHandle::write_user_input"
tool: 'codegraph explore --path ../../references/herdr "TerminalState TerminalRuntime TerminalId registry PTY actor event draining"'
verified_on: 2026-08-04
notes: "response_order/controls mutex는 terminal response와 resize control의 경쟁을 직렬화한다."
```

### E-H3 — Herdr 종료/handoff

```yaml
fact: "begin_handoff는 먼저 user writes를 금지하고 actor quiesce를 기다리며 실패·timeout이면 rollback하고, shutdown도 writes를 닫은 뒤 actor를 깨운다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/pty/actor/unix.rs:228"
symbol: "PtyIoActorHandle::begin_handoff"
tool: 'codegraph explore --path ../../references/herdr "TerminalRuntime registry PTY handoff shutdown race protections"'
verified_on: 2026-08-04
notes: "shutdown anchor는 같은 파일 :331, registry handoff drain은 runtime_registry.rs:71."
```

### E-H4 — Herdr VT와 history

```yaml
fact: "PaneTerminal은 PTY bytes를 Ghostty-backed terminal에 처리하고, history_read는 screen snapshot 및 scrolled-up row 병합을 별도 순수 함수로 제공한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/pane/terminal.rs:184"
symbol: "PaneTerminal::process_pty_bytes"
tool: 'codegraph explore --path ../../references/herdr "history_read terminal event drain on_read terminal output batching"'
verified_on: 2026-08-04
notes: "history anchors: src/terminal/history_read.rs:44 merge_scrolled_up, :83 snapshot_text."
```

### E-O1 — Orca preview의 atomic snapshot/live 경계

```yaml
fact: "terminal preview는 raw/live subscription을 먼저 만들고 snapshot 동안 쌓인 bytes를 sequence 경계 뒤 replay하며, 두 번째 overflow에서는 resync를 요구한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/main/ipc/terminal-preview.ts:87"
symbol: "registerTerminalPreviewHandlers"
tool: 'codegraph explore --path ../../references/orca "registerTerminalPreviewHandlers terminal surface retention split tab PTY contracts"'
verified_on: 2026-08-04
notes: "invalid sender/id와 serialization failure는 null snapshot 후 subscription을 해제한다."
```

### E-O2 — Orca hidden surface parking

```yaml
fact: "숨은 terminal renderer는 visible/measure/activity/pending spawn 조건을 통과하고 모든 PTY가 snapshot 또는 명시된 restore 경로를 가질 때만 cold park된다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/renderer/src/components/terminal-pane/terminal-hidden-view-parking.ts:125"
symbol: "canParkTerminalWorktreeRenderers"
tool: 'codegraph explore --path ../../references/orca "terminal surface retention detached terminal panes tab switching hidden tabs preserve xterm"'
verified_on: 2026-08-04
notes: "parked watcher coverage gate는 terminal-parked-tab-watchers.ts:69."
```

### E-O3 — Orca wake recovery

```yaml
fact: "visible terminal은 focus/visibility/system-resumed를 coalesce하고 즉시 및 settled RAF 복구를 수행하며, system resume만 glyph atlas clear를 승격하고 PTY size를 재assert한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/renderer/src/components/terminal-pane/use-terminal-window-wake-recovery.ts:19"
symbol: "useTerminalWindowWakeRecovery"
tool: 'codegraph explore --path ../../references/orca "useTerminalWindowWakeRecovery PaneManager sleep wake"'
verified_on: 2026-08-04
notes: "pending RAF는 clearGlyphAtlases를 false로 낮추지 못하게 OR-승격한다."
```

### E-O4 — Orca tab/split PTY 소유권

```yaml
fact: "ptyId의 tab 소유권은 mounted exact binding이 persisted layout보다 우선하고 동급 중복은 ambiguous로 남겨 임의 hidden tab 부착을 막는다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/renderer/src/lib/terminal-tab-for-pty-id.ts:24"
symbol: "resolveTerminalTabPtyOwnership"
tool: 'codegraph explore --path ../../references/orca "terminal surface retention split tab PTY contracts"'
verified_on: 2026-08-04
notes: "spawn 시 env tab hint는 fallback/tie-break일 뿐 binding이 아니다."
```

### E-O5 — Orca close/reopen 의미

```yaml
fact: "최근 닫은 terminal tab 복원은 같은 시작 디렉터리의 새 shell을 만들며 old PTY, scrollback, agent session을 복원하지 않는다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/renderer/src/store/slices/recently-closed-tabs.ts:117"
symbol: "ClosedTerminalTabSnapshot"
tool: 'codegraph explore --path ../../references/orca "terminal retention tabs close reopen"'
verified_on: 2026-08-04
notes: "stack pop은 set() 안에서 원자적으로 수행해 rapid reopen TOCTOU를 막는다(:226)."
```

## Herdr 대 Orca

- 공통: durable/UI 모델과 live PTY를 분리하고, live identifier 재검증과 명시적 teardown을 둔다.
- 차이: Herdr는 단일 Rust server/TUI 안에서 `TerminalId` registry로 결합한다. Orca는 Electron main이 runtime을 소유하고 renderer가 장기 생존·park 가능한 다중 surface를 투영한다.
- 직접 대응하지 않음: Herdr Unix FD handoff는 Orca의 hidden xterm parking과 동일 기능이 아니다. 전자는 PTY 소유권 이전, 후자는 UI renderer 생명주기 최적화다.
- concurrency 핵심: Herdr는 channel/write gate/mutex/quiesce rollback, Orca는 generation/token/ambiguous ownership/atomic store pop/snapshot replay를 사용한다.

## 사실과 추론

- **사실:** 위 evidence card의 심볼·분기·소유권은 고정 SHA에서 확인됐다.
- **추론:** ADE가 runtime owner를 별도 service로 두고 UI에는 opaque terminal handle과 snapshot contract만 노출하면 두 설계의 공통 안전성을 얻을 수 있다.
- **추론:** Orca의 parking 전체를 복제하기보다, ADE의 실제 hidden-surface 메모리 비용이 확인된 뒤 watcher + authoritative snapshot 조건을 도입하는 편이 낫다.

## ADE 결정

| 결정 | 항목 | 이유 |
|---|---|---|
| Adopt | runtime registry와 UI projection 분리 | 종료/복원/다중 surface 권위가 명확해진다. |
| Adopt | stable terminal id + live binding 재검증 | persisted layout의 stale PTY 오인을 막는다. |
| Adapt | snapshot + live replay 경계 | ADE transport와 buffer sequence 계약에 맞춰 독립 구현한다. |
| Defer | hidden surface parking | watcher coverage, restore capability, 메모리·접근성 실측 후 G-005에서 결정한다. |
| Reject | tab hint를 PTY 소유권으로 간주 | pane 이동 후 stale하며 중복 binding race를 숨긴다. |
| Reject | close/reopen에서 old agent session 자동 재개 | 사용자 의미와 보안/중복 실행 위험이 다르다. |
| Defer | Unix PTY FD handoff | ADE의 server hot-handoff 요구와 플랫폼 범위가 확정되지 않았다. |

## 라이브 검증 트리거

- PTY spawn/write/resize/shutdown API 이름·인자·timeout을 구현에 인용할 때.
- scrollback byte/row 상한, snapshot 파일 형식, ANSI pending-tail 의미를 고정할 때.
- Orca parking capability, SSH/paired runtime 지원 범위 또는 sleep/wake 이벤트 이름을 재사용할 때.
- `sources.lock.yaml` SHA가 바뀌거나 reference checkout에 tracked diff가 생길 때.

## 알려진 갭

- 단일 registry의 [G-002](../known-gaps.md#g-002-플랫폼별-terminalinput-deep-edge)와
  [G-005](../known-gaps.md#g-005-ade-제품-결정-미정)를 따른다.

## 재사용 CodeGraph 질의

```text
codegraph explore --path ../../references/herdr "TerminalState TerminalRuntime TerminalRuntimeRegistry PTY actor handoff shutdown"
codegraph explore --path ../../references/herdr "history_read snapshot_text merge_scrolled_up PaneTerminal process_pty_bytes"
codegraph explore --path ../../references/orca "registerTerminalPreviewHandlers snapshot replay resync fit claim"
codegraph explore --path ../../references/orca "terminal hidden view parking parked watcher authoritative snapshot wake recovery"
codegraph explore --path ../../references/orca "resolveTerminalTabPtyOwnership split tab ptyId ambiguous"
```
