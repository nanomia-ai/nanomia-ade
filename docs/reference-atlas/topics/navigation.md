---
id: navigation
topics: [navigation, layout, focus, sidebar, dashboard, drawer]
sources: [herdr, orca]
source_sha:
  herdr: "../sources.lock.yaml#sources.herdr.sha"
  orca: "../sources.lock.yaml#sources.orca.sha"
verified_on: 2026-08-04
status: verified
---

# Navigation / 레이아웃·포커스

## 실행 요약

- Herdr는 BSP `Node` 트리와 `PaneId` focus를 `TileLayout`이 소유하며 split/close/resize를 계산한다.
- Herdr 방향 이동은 화면 rect의 방향·겹침을 필터링한 뒤 edge distance, overlap, center distance로 이웃을 고른다.
- Herdr UI 액션은 workspace/tab/agent/pane 이동을 한 `NavigateAction` 집합으로 라우팅하고 runtime/API 경계에서 실제 focus를 바꾼다.
- Orca renderer `App`은 active view, workspace, terminal workbench, 좌·우 sidebar를 조합한다.
- Orca 좌측 Sidebar는 worktree list와 두 companion drawer를 소유하며 board/dashboard 상호 배제를 보장한다.
- Orca right-sidebar route는 persisted/legacy/plugin route를 정규화하고, terminal chrome selector는 유효 active tab fallback을 계산한다.
- 상호작용 개념은 채택 가능하지만 React mount 유지, Electron host focus, Radix Sheet는 Orca 전용 구현이다.

## 범위와 도메인 소유권

| 개념 | 소유자 | 경계 |
|---|---|---|
| pane tree/geometry/focus | Herdr `layout.rs::TileLayout` | Rust TUI core |
| workspace/tab/action routing | Herdr `workspace/tab.rs`, `app/input/navigate.rs` | TUI state/API mutation |
| page/workbench composition | Orca renderer `App.tsx` | React renderer |
| left sidebar/drawers | Orca renderer `components/sidebar`, `components/dashboard` | React/Radix UI |
| right route normalization | Orca renderer store | persisted renderer state |
| exclusive host terminal focus | Orca main runtime coalescer | Electron main/host navigation |

## 사용자 가시 흐름

| 경로 | Herdr | Orca |
|---|---|---|
| 정상 | key action → workspace/tab/pane target → geometry 이웃 선택 → focus/resize/split | action/store state → `activeView`/workspace route → App surface, sidebar 또는 drawer 표시 |
| 실패 | 이웃/active tab이 없으면 no-op; 마지막 pane close 거부; runtime spawn 실패 시 split rollback | invalid/legacy right route는 explorer/files로 normalize; surface render는 recoverable boundary로 격리 |
| 종료 | pane close는 tree를 축약하고 다음/이전 pane으로 focus 이동 | drawer/effect가 Escape 및 unmount cleanup을 처리; 숨은 terminal workbench는 필요 시 mounted 상태 유지 |
| 복구 | 저장 tree는 `from_saved`; split 실패 시 이전 focus 복원 | active tab이 null이면 첫 tab fallback; 최신 terminal-focus 요청만 host navigation 성공으로 인정 |

## 검증된 사실 (Evidence Cards)

### N-H1 — BSP 레이아웃 소유권

```yaml
fact: "Herdr TileLayout은 BSP Node root와 focused PaneId를 소유하고, split은 새 pane을 focus하며 close는 마지막 pane을 거부하고 인접 순서의 pane으로 focus를 옮긴다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/layout.rs:11; src/layout.rs:65; src/layout.rs:73; src/layout.rs:84; src/layout.rs:126; src/layout.rs:165"
symbol: "PaneId; NavDirection; Node; TileLayout; split_focused; close_focused"
tool: 'codegraph explore --path ../../references/herdr "TileLayout focus_direction split_focused close_focused resize_focused exact source and Tab rollback paths"'
verified_on: 2026-08-04
notes: "split ratio 변경은 0.1..0.9로 clamp된다(src/layout.rs:209)."
```

### N-H2 — 방향 이웃과 resize 선택

```yaml
fact: "Herdr 방향 focus 후보는 요청 방향에 있고 직교축 범위가 겹치는 pane으로 제한되며 edge distance, 큰 overlap, center distance, 입력 순서로 최솟값을 선택한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/layout.rs:279; src/layout.rs:287; src/layout.rs:308; src/layout.rs:332; src/layout.rs:215"
symbol: "find_in_direction; TileLayout::resize_focused"
tool: 'codegraph explore --path ../../references/herdr "src/layout.rs find_in_direction exact source scoring"'
verified_on: 2026-08-04
notes: "resize는 같은 split 축의 nearest border를 찾고 없으면 반대 edge를 시도한다."
```

### N-H3 — tab split 실패 복구

```yaml
fact: "Herdr Tab은 layout split 뒤 terminal runtime을 spawn하며, spawn 실패 시 새 focused pane을 닫고 이전 focus를 복원한 뒤 오류를 반환한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/workspace/tab.rs:38; src/workspace/tab.rs:350; src/workspace/tab.rs:364; src/workspace/tab.rs:425"
symbol: "Tab; Tab::split_focused_with_runtime"
tool: 'codegraph explore --path ../../references/herdr "TileLayout focus_direction split_focused close_focused resize_focused exact source and Tab rollback paths"'
verified_on: 2026-08-04
notes: "성공 후 pane state를 삽입하고 zoom을 해제한다(src/workspace/tab.rs:433)."
```

### N-H4 — 사용자 탐색 액션

```yaml
fact: "Herdr NavigateAction은 workspace/tab/agent/pane focus, swap, split, close, resize mode와 sidebar/settings/help를 포괄하고, handler는 유효 target을 확인한 뒤 API/runtime mutation으로 위임한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/app/input/navigate.rs:183; src/app/input/navigate.rs:235; src/app/input/navigate.rs:339; src/app/input/navigate.rs:517; src/app/input/navigate.rs:1333"
symbol: "App::execute_tui_navigate_action; App::focus_pane_direction_via_api; NavigateAction"
tool: 'codegraph explore --path ../../references/herdr "src/app/actions.rs navigate_pane swap_pane resize_pane exact source flow"'
verified_on: 2026-08-04
notes: "방향 이웃이 없거나 active workspace/tab이 없으면 동작하지 않는다."
```

### N-O1 — App surface와 terminal 유지

```yaml
fact: "Orca App은 activeView/worktree/creation 상태로 terminal workbench와 Settings·Tasks·Landing 등 page를 선택하고, 한번 mounted된 terminal workbench를 hidden 상태로 유지해 pane local state를 보존한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/renderer/src/App.tsx:498; src/renderer/src/App.tsx:543; src/renderer/src/App.tsx:548; src/renderer/src/App.tsx:559; src/renderer/src/App.tsx:2355; src/renderer/src/App.tsx:2393"
symbol: "App"
tool: 'codegraph explore --path ../../references/orca "src/renderer/src/App.tsx keyboard shortcut dispatch exact source matchKeybinding execute action terminal context"'
verified_on: 2026-08-04
notes: "React renderer 구현이며 main process navigation과 동일 계층이 아니다."
```

### N-O2 — 좌측 Sidebar와 companion drawer

```yaml
fact: "Orca Sidebar는 SidebarNav/Header/WorktreeList/Toolbar를 렌더하고, sidebar collapse 시 board/dashboard를 닫으며 workspace board와 agent dashboard가 동시에 열리지 않게 한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/renderer/src/components/sidebar/index.tsx:41; src/renderer/src/components/sidebar/index.tsx:89; src/renderer/src/components/sidebar/index.tsx:95; src/renderer/src/components/sidebar/index.tsx:102; src/renderer/src/components/sidebar/index.tsx:127"
symbol: "Sidebar"
tool: 'codegraph explore --path ../../references/orca "AgentDashboardDrawer WorkspaceKanbanDrawer Sidebar App navigation dashboard drawer terminal focus exact call paths"'
verified_on: 2026-08-04
notes: "두 drawer는 sidebar edge 옆 companion surface다."
```

### N-O3 — dashboard focus/dismiss 규칙

```yaml
fact: "AgentDashboardDrawer는 비모달 companion Sheet이며 focus가 밖에 있어도 Escape로 닫히고, open autofocus를 막으며 sidebar 상호작용은 유지한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/renderer/src/components/dashboard/AgentDashboardDrawer.tsx:88; src/renderer/src/components/dashboard/AgentDashboardDrawer.tsx:93; src/renderer/src/components/dashboard/AgentDashboardDrawer.tsx:137; src/renderer/src/components/dashboard/AgentDashboardDrawer.tsx:151; src/renderer/src/components/dashboard/AgentDashboardDrawer.tsx:188; src/renderer/src/components/dashboard/AgentDashboardDrawer.tsx:214"
symbol: "AgentDashboardDrawer"
tool: 'codegraph explore --path ../../references/orca "AgentDashboardDrawer WorkspaceKanbanDrawer Sidebar App navigation dashboard drawer terminal focus exact call paths"'
verified_on: 2026-08-04
notes: "overlay/menu가 열려 있으면 Escape 또는 outside dismiss가 보존될 수 있다."
```

### N-O4 — right route와 terminal chrome recovery

```yaml
fact: "Orca는 legacy search route를 explorer/search로 이동하고 invalid 또는 제거된 plugin route를 explorer/files로 복구하며, activeTabId가 없을 때 첫 tab을 effective active tab으로 선택한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/renderer/src/store/right-sidebar-route.ts:22; src/renderer/src/store/right-sidebar-route.ts:27; src/renderer/src/store/right-sidebar-route.ts:33; src/renderer/src/store/right-sidebar-route.ts:54; src/renderer/src/store/active-terminal-chrome-selector.ts:23"
symbol: "normalizeRightSidebarRoute; selectActiveTerminalChromeState"
tool: 'codegraph explore --path ../../references/orca "src/renderer/src/store/right-sidebar-route.ts exact source route transitions"'
verified_on: 2026-08-04
notes: "active-terminal selector는 router anchor의 selectors.ts가 아니라 전용 selector 파일에 있다."
```

### N-O5 — 설정 navigation과 host terminal focus

```yaml
fact: "Orca Settings와 Cmd+J는 같은 runtime/platform-aware navigation metadata를 사용하며, main terminal focus coalescer는 동시 요청에서 pending을 최신 요청으로 대체하고 obsolete run이 navigation 성공을 주장하지 않게 한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/renderer/src/hooks/useSettingsNavigationMetadata.ts:616; src/renderer/src/hooks/useSettingsNavigationMetadata.ts:656; src/main/runtime/terminal-focus-navigation-coalescer.ts:1; src/main/runtime/terminal-focus-navigation-coalescer.ts:43; src/main/runtime/terminal-focus-navigation-coalescer.ts:63"
symbol: "useSettingsNavigationMetadata; TerminalFocusNavigationCoalescer"
tool: 'codegraph explore --path ../../references/orca "src/renderer/src/hooks/useSettingsNavigationMetadata.ts exact source"'
verified_on: 2026-08-04
notes: "renderer metadata와 main host-focus 실행은 서로 다른 경계다."
```

## Herdr ↔ Orca 비교

| 관점 | Herdr (Rust TUI) | Orca (Electron + TypeScript) |
|---|---|---|
| 공간 모델 | BSP pane tree와 terminal rect | React surface/page/sidebar/drawer + tab/pane store |
| 방향 이동 | rect 기반 deterministic 이웃 scoring | action/store route와 host-focus coalescing |
| focus 소유자 | `TileLayout.focus`, API/runtime mutation | renderer DOM/store 및 main host focus 분리 |
| 실패/복구 | no-op, last-pane guard, spawn rollback | route normalization, first-tab fallback, error boundary |
| shutdown/보존 | close 시 tree 축약 | hidden workbench mount 유지, effect cleanup |
| 직접 대응 불가 | ratatui geometry/BSP serialization | React lifecycle, Radix Sheet, Electron main navigation |

## UI evidence

- **확인됨(코드):** App의 Sidebar/Terminal/Landing/Settings 조건부 렌더, Sidebar 구성요소, dashboard Sheet의 비모달·Escape·autofocus 정책.
- **아직 필요:** pinned build에서 좌·우 sidebar, workspace board, agent dashboard, terminal focus ring을 실제로 열어 스크린샷과 accessibility tree를 캡처해야 한다.
- **검증 기준:** keyboard-only 이동, focus return, drawer 상호 배제, 좁은 창/Windows custom chrome, terminal 입력 중 shortcut 우선순위를 각각 확인한다.

## 사실과 추론

- **사실:** 위 카드의 tree 변경, 이웃 scoring, rollback, React mount 조건, route normalization, drawer dismiss는 잠금 SHA에서 확인했다.
- **추론:** ADE는 “논리 navigation graph”와 “렌더러 surface lifecycle”을 분리하면 Herdr식 결정성 및 Orca식 surface 보존을 함께 얻을 수 있다.
- **추론:** BSP가 ADE에 적합한지는 pane resize/drag/restore 요구가 확정된 뒤 결정해야 한다.

## ADE 결정

| 결정 | 대상 | 이유 |
|---|---|---|
| Adopt | stable pane id, 유효 target guard, route normalization/fallback | 복구 가능한 navigation 상태 |
| Adapt | rect 기반 directional scoring, latest-wins host focus | ADE layout와 비동기 host 경계에 맞춰 독립 구현 |
| Reject | React/Radix 또는 Herdr tree 제어 흐름의 직접 복제 | 프레임워크 종속 및 provenance 위험 |
| Defer | BSP 채택, hidden mount retention 범위, drawer focus trap 정책 | ADE UI 성능·접근성 실측 필요 |

## 라이브 검증 트리거

- 방향 후보 scoring, split ratio, route key, active view/tab 필드명을 구현·인용할 때.
- drawer focus/dismiss, terminal focus, 복원/종료 순서를 변경할 때.
- Electron main/preload/renderer 또는 Herdr UI/layout 경계를 넘는 설명을 할 때.
- `sources.lock.yaml` SHA 또는 참조 HEAD가 달라졌을 때.

## 알려진 갭

- 단일 registry의 [G-001](../known-gaps.md#g-001-ui-런타임접근성-검증)과
  [G-004](../known-gaps.md#g-004-persistence와-event-세부-전이)를 따른다.

## 재사용 CodeGraph 질의

```text
codegraph explore --path ../../references/herdr "TileLayout Node PaneId find_in_direction split_focused close_focused resize_focused"
codegraph explore --path ../../references/herdr "NavigateAction focus_pane_direction_via_api Tab::split_focused_with_runtime rollback"
codegraph explore --path ../../references/orca "App Sidebar RightSidebar Landing Terminal activeView navigation call paths"
codegraph explore --path ../../references/orca "normalizeRightSidebarRoute useSettingsNavigationMetadata AgentDashboardDrawer WorkspaceKanbanDrawer"
codegraph explore --path ../../references/orca "selectActiveTerminalChromeState TerminalFocusNavigationCoalescer terminal focus recovery"
```
