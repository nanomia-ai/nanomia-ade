# Feature catalog

ADE 후보 기능의 비교 인덱스다. 판정의 단일 어휘는 `Adopt`(원칙을 독립 구현), `Adapt`
(ADE 경계에 맞춰 변형), `Reject`(채택 금지), `Defer`(요구/런타임 검증 뒤 결정)다. 이유와
조건의 정본은 링크된 dossier의 `ADE 결정` 절이며, 이 표는 우선순위와 위치만 제공한다.
우선순위는 `P0`(기반), `P1`(핵심 UX), `P2`(확장), `P3`(후속)이다.

| 영역 | benchmark candidate | 판정 | 근거 | 우선순위 |
|---|---|---|---|---|
| terminal management | runtime registry와 UI projection 분리 | Adopt | [terminal](topics/terminal.md) | P0 |
| terminal display | stable terminal id + live binding 재검증 | Adopt | [terminal](topics/terminal.md) | P0 |
| terminal display | snapshot + sequenced live replay + resync | Adapt | [terminal](topics/terminal.md), [IPC/events](topics/ipc_events.md) | P1 |
| terminal display | hidden surface parking | Defer | [terminal](topics/terminal.md), [navigation](topics/navigation.md), [G-005](known-gaps.md#g-005-ade-제품-결정-미정) | P2 |
| project/worktree | canonical checkout key + operation id/dedupe | Adopt | [project/worktree](topics/project_worktree.md) | P0 |
| project/worktree | path와 instance identity 분리, explicit lineage | Adopt | [project/worktree](topics/project_worktree.md) | P0 |
| project/worktree | renderer 직접 삭제 또는 단일 `force` 우회 | Reject | [project/worktree](topics/project_worktree.md) | P0 |
| agent state | canonical runtime owner와 UI attention 분리 | Adopt | [agent state](topics/agent_state.md) | P0 |
| agent state | hook/session/launch sequence authority + live pane binding | Adopt | [agent state](topics/agent_state.md) | P0 |
| agent state | provider 상태 enum 직접 통합 또는 process name 단독 판정 | Reject | [agent state](topics/agent_state.md) | P0 |
| shortcuts/navigation | action-id registry로 실행과 label 계산 공유 | Adopt | [shortcuts](topics/shortcuts.md) | P1 |
| shortcuts/navigation | stable route/pane id, normalization, deterministic fallback | Adopt | [navigation](topics/navigation.md) | P1 |
| shortcuts/navigation | BSP 방향 scoring / terminal-first 정책 | Adapt | [navigation](topics/navigation.md), [shortcuts](topics/shortcuts.md) | P1 |
| persistence | versioned Rust-owned state + structure/blob 분리 | Adopt | [persistence](topics/persistence.md) | P0 |
| persistence | debounce + max wait + final durable flush/backups | Adapt | [persistence](topics/persistence.md) | P0 |
| persistence | WebView storage를 정본 또는 secret을 일반 JSON에 저장 | Reject | [persistence](topics/persistence.md) | P0 |
| Git | domain/main-owned local/WSL/SSH adapter와 authorized root | Adopt | [Git integration](topics/git_integration.md) | P0 |
| Git | demand-driven branch/status + bounded streamed results | Adapt | [Git integration](topics/git_integration.md) | P1 |
| Git | identical-read lease, per-consumer cancel, mutation invalidation | Adopt | [Git integration](topics/git_integration.md) | P1 |
| Git | commit/push/PR UX와 remote credential policy | Defer | [Git integration](topics/git_integration.md) | P3 |
| IPC/events | generated typed request/result/error contract | Adopt | [IPC/events](topics/ipc_events.md) | P0 |
| IPC/events | bounded sequence ring + explicit cursor-gap resync | Adapt | [IPC/events](topics/ipc_events.md) | P0 |
| IPC/events | terminal byte credit/ack/resync stream | Adopt | [IPC/events](topics/ipc_events.md) | P1 |
| IPC/events | bounded inbound command admission | Adapt | [IPC/events](topics/ipc_events.md), [G-007](known-gaps.md#g-007-inbound-command-queue-예산) | P0 |
| IPC/events | 모든 event를 단일 unbounded channel로 합치기 | Reject | [IPC/events](topics/ipc_events.md) | P0 |

구현 전에 각 행의 dossier에서 live verification trigger와 provenance 제한을 확인한다. UI 체감, 접근성, 플랫폼별 PTY/키 입력처럼 아직 관찰이 부족한 항목은 [`known-gaps.md`](known-gaps.md)에 남아 있다.
