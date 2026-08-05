# Herdr project map

Herdr는 **Rust TUI**다. 이 문서는 소유권과 진입점만 보여 주는 Layer 1 지도이며, 동작 근거는 링크된 dossier에 한 번만 둔다. 기준 checkout은 [`sources.lock.yaml`](sources.lock.yaml)의 Herdr SHA다.

## 소유권 경계

| 영역 | 정본 소유자 | 고가치 진입점 | 상세 |
|---|---|---|---|
| terminal 모델/런타임 | `TerminalState` / `TerminalRuntimeRegistry` | `src/terminal/state.rs::TerminalState`, `src/terminal/runtime_registry.rs::TerminalRuntimeRegistry`, `src/pty/actor/` | [terminal](topics/terminal.md) |
| session/workspace/layout | app state → `Workspace` → `Tab` → `TileLayout` | `src/workspace.rs::Workspace`, `src/workspace/tab.rs`, `src/layout.rs::TileLayout` | [project/worktree](topics/project_worktree.md), [navigation](topics/navigation.md) |
| agent 상태 | terminal별 hook/screen/process 중재 | `src/terminal/state.rs::HookAuthority`, `src/detect/`, `src/app/agent_resume.rs` | [agent state](topics/agent_state.md) |
| 입력/단축키 | raw framer → key model/parser → validated keymap | `src/raw_input.rs`, `src/input/model.rs`, `src/config/keybinds.rs`, `src/app/input/navigate.rs` | [shortcuts](topics/shortcuts.md) |
| 영속화 | app capture + persist I/O/restore | `src/app/session.rs`, `src/persist/snapshot.rs`, `src/persist/io.rs`, `src/persist/restore.rs` | [persistence](topics/persistence.md) |
| Git/worktree | workspace cache + background Git operations | `src/app/git_refresh.rs`, `src/workspace/git/`, `src/worktree.rs`, `src/app/api/worktrees/deferred.rs` | [Git](topics/git_integration.md), [project/worktree](topics/project_worktree.md) |
| API/events | local-socket API와 render wire는 별도 표면 | `src/api/server.rs`, `src/api/schema.rs`, `src/api/event_hub.rs`, `src/protocol/wire.rs` | [IPC/events](topics/ipc_events.md) |

## 주 흐름

```text
host input -> RawInputFramer -> TerminalKey -> NavigateAction 또는 PTY write
PTY bytes  -> PTY actor -> PaneTerminal/VT -> TUI render
hook/screen/process evidence -> TerminalState -> tab/workspace attention projection
worktree request -> background Git op -> Workspace/Tab/runtime 생성 또는 안전한 제거
dirty app state -> debounced snapshot -> session.json -> restore 시 새 runtime/shell
API request -> server/schema dispatch -> app channel -> response/event cursor
```

UI pane은 terminal identity나 PTY 소유권의 정본이 아니다. `TerminalId`가 영속 모델과 live registry를 연결하며, workspace와 layout은 그 terminal을 투영한다. 정확한 순서·필드·상수는 해당 dossier의 live verification trigger를 따라 CodeGraph에서 다시 확인한다.

## 빠른 라우팅

- PTY, scrollback, shutdown/handoff: [terminal](topics/terminal.md)
- workspace, worktree create/remove, session lifecycle: [project/worktree](topics/project_worktree.md)
- hook authority, screen detection, resume: [agent state](topics/agent_state.md)
- key protocol, prefix/direct bindings: [shortcuts](topics/shortcuts.md)
- BSP pane focus/split/resize: [navigation](topics/navigation.md)
- snapshot/restore/durability: [persistence](topics/persistence.md)
- branch/ahead-behind and Git refresh: [Git integration](topics/git_integration.md)
- socket request/event subscription/render wire: [IPC/events](topics/ipc_events.md)

