# Orca project map

Orca는 **Electron + TypeScript** 앱이다. `main`(권한·런타임), `preload`(typed bridge), `renderer`(React projection)를 섞지 않는다. 이 문서는 Layer 1 지도이며 기준 checkout은 [`sources.lock.yaml`](sources.lock.yaml)의 Orca SHA다.

## 소유권 경계

| 영역 | main / runtime | preload | renderer | 상세 |
|---|---|---|---|---|
| terminal | PTY, buffer, serializer, preview stream | typed terminal facade/events | tab/split/xterm surface, parking/wake | [terminal](topics/terminal.md) |
| project/worktree | repo metadata, Git/FS authority, local/WSL/SSH adapters, destructive gates | `worktrees.*` facade | list, lineage and tab projection | [project/worktree](topics/project_worktree.md) |
| agent state | `AgentHookServer`, authority/status snapshot | agent-status subscription facade | pane routing, sidebar/dashboard/unseen | [agent state](topics/agent_state.md) |
| shortcuts/navigation | keybinding file IPC; host terminal focus | keybinding facade | shared registry matching, App/routes/drawers | [shortcuts](topics/shortcuts.md), [navigation](topics/navigation.md) |
| persistence | `Store`, durable state/backups, scrollback/history files | commands/events only | hydrated UI projection | [persistence](topics/persistence.md) |
| Git | local/WSL/SSH execution, validation, leases/caches | `git.*` facade | source-control UI | [Git](topics/git_integration.md) |
| IPC/events | `ipcMain.handle`, runtime emitters/streams | `PreloadApi`, listener lifecycle | consumers/store updates | [IPC/events](topics/ipc_events.md) |

## 고가치 진입점

| 질문 | 먼저 볼 파일/심볼 |
|---|---|
| 앱 표면과 navigation | `src/renderer/src/App.tsx`, `src/renderer/src/store/right-sidebar-route.ts` |
| preload 계약 | `src/preload/index.ts`, `src/preload/api-types.ts::PreloadApi` |
| terminal preview/backpressure | `src/main/ipc/terminal-preview.ts::registerTerminalPreviewHandlers`, `terminal-preview-output-stream.ts` |
| worktree 생성/삭제 | `src/main/ipc/worktrees.ts::registerWorktreeHandlers`, `worktree-logic.ts`, `worktree-remote.ts` |
| agent hook authority | `src/main/agent-hooks/server.ts::AgentHookServer`, `src/main/ipc/agent-hooks.ts` |
| persisted state | `src/main/persistence.ts::Store`, `src/shared/persisted-state-file-bounds.ts` |
| Git status/diff | `src/main/ipc/filesystem.ts::registerFilesystemHandlers`, `src/main/git/status.ts` |

## 주 흐름

```text
renderer action -> window.api.* -> preload invoke -> main handler/service -> typed result
main event/stream -> preload listener/dispatcher -> renderer store -> React projection
PTY runtime -> snapshot + sequenced live replay -> xterm/preview -> ack 또는 resync
hook event -> AgentHookServer -> snapshot/live IPC -> live pane binding -> dashboard/sidebar
worktree request -> host adapter + Git/FS gates -> metadata/instance identity -> renderer index
renderer mutation -> main Store debounce/durable write -> hydrate -> runtime 재검증
```

Persisted `ptyId`, tab hint, renderer row는 runtime authority가 아니다. main-owned live binding과 host ownership을 다시 검증해야 한다. 정확한 IPC 이름, payload, 상수, 타이밍은 dossier의 trigger에 따라 Layer 3에서 확인한다.

## 빠른 라우팅

- PTY surface, preview, parking, close/reopen: [terminal](topics/terminal.md)
- repo/folder/local/WSL/SSH worktree, lineage, delete: [project/worktree](topics/project_worktree.md)
- hook server, pane authority, dashboard: [agent state](topics/agent_state.md)
- action registry와 입력 정책: [shortcuts](topics/shortcuts.md)
- App/sidebar/drawer/focus route: [navigation](topics/navigation.md)
- state/backups/scrollback/history: [persistence](topics/persistence.md)
- status/diff/remote/lease: [Git integration](topics/git_integration.md)
- main/preload/renderer 계약과 streams: [IPC/events](topics/ipc_events.md)

