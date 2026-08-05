# Cross-project concept map

이 표의 **관찰 사실**은 pinned Herdr/Orca dossier의 요약이며, **ADE 권고**는 아직 구현 사실이 아닌 설계 제안이다. 용어 자체가 다른 경우는 [`glossary.md`](glossary.md)를 우선한다.

| 개념 | Herdr 관찰 사실 | Orca 관찰 사실 | 의도적 차이 | Nanomia ADE 권고 |
|---|---|---|---|---|
| terminal identity/owner | `TerminalId` + Rust runtime registry | main PTY/runtime + renderer binding | 단일 Rust TUI 대 Electron 다중 surface | Rust/domain runtime registry를 정본으로 두고 UI에는 opaque handle만 노출 ([terminal](topics/terminal.md)) |
| pane/tab/layout | BSP `TileLayout`이 geometry/focus 소유 | React store/routes가 tab/split/surface 소유 | geometry tree와 UI route model은 동형이 아님 | stable pane id와 유효 target guard를 채택하고 layout 알고리즘은 UI 요구 후 결정 ([navigation](topics/navigation.md)) |
| workspace/worktree | session의 `Workspace`; managed local checkout membership | repo/worktree metadata, host-scoped lineage, `instanceId` | Herdr workspace는 TUI container, Orca workspace는 disk/runtime 문맥 | repo/worktree/folder parent와 path-independent instance identity 분리 ([project/worktree](topics/project_worktree.md)) |
| agent state | `Idle/Working/Blocked/Unknown`; hook/screen/process 중재 | `working/blocked/waiting/done`; main hook server 정본 | enum과 전이 의미를 일대일 매핑하지 않음 | ADE canonical vocabulary와 provider mapping table을 별도 정의 ([agent state](topics/agent_state.md)) |
| attention/unseen | pane/tab/workspace `seen` projection | acknowledgement timestamp와 retained rows | 모두 view state지만 schema/수명주기가 다름 | runtime state와 사용자별 attention projection 분리 ([agent state](topics/agent_state.md)) |
| shortcuts | terminal bytes, Kitty/legacy, prefix/direct keymap | DOM event, shared registry, app/terminal policy | 입력 transport와 focus model이 다름 | action-id registry와 표시/실행 계산을 공유하고 입력 adapter는 별도 구현 ([shortcuts](topics/shortcuts.md)) |
| persistence/restore | versioned JSON; restore는 새 shell 중심 | durable main store + backup + separate scrollback/history, live/cold restore | 내구성과 프로세스 수명주기 차이 | Rust-owned schema, durable commit, 구조/대용량 blob 분리, live probe 후 cold restore ([persistence](topics/persistence.md)) |
| Git | branch/ahead-behind 중심 demand-driven cache | full status/diff/remote, local/WSL/SSH adapters | 제품 범위와 권한 표면이 다름 | P0는 branch/status projection, full SCM은 bounded adapter로 단계 도입 ([Git](topics/git_integration.md)) |
| IPC/events | local socket NDJSON + cursor events + 별도 render wire | Electron handler/preload facade + feature streams | transport/process model이 다름 | generated typed command/event contract, bounded control ring, terminal credit stream ([IPC/events](topics/ipc_events.md)) |
| shutdown/delete | runtime gate 후 workspace/worktree 제거 | main이 host/Git/lock/PTY/watcher를 검증 | Orca의 원격/다중 host 안전장이 더 넓음 | 파괴 권한을 domain service에 집중하고 dirty force와 process-stop override 분리 ([project/worktree](topics/project_worktree.md)) |

## 공통 설계 축

```text
durable model != live runtime != UI projection
stable identity + current binding check -> mutation/event acceptance
bounded queue/cache + cancellation/ack -> overload recovery
typed authority boundary -> renderer/TUI request -> domain mutation
```

종료 조정의 단일 권고 순서는 `신규 mutation 차단 → in-flight worktree create/remove 정책 결과
(완료·취소 후 reconcile·복구 중 하나) 확인 → subscription/stream close → UI checkpoint → durable
flush → PTY/provider teardown`이다. quit 중 worktree 작업을 어떤 결과로 수렴시킬지는 아직
[G-006](known-gaps.md#g-006-종료-중-in-flight-파괴-작업)이며, 정책이 없으면 파괴 단계로 진행하지 않는다.

ADE 권고는 [feature catalog](feature-catalog.md)의 우선순위와 disposition으로 구체화한다. 정확한 참조 API나 enum을 재사용할 때는 [`query-router.yaml`](query-router.yaml)을 거쳐 live CodeGraph 검증을 수행한다.
