---
id: project_worktree
topics: [project_worktree, workspace, session, worktree, lifecycle]
sources: [herdr, orca]
source_sha:
  herdr: "../sources.lock.yaml#sources.herdr.sha"
  orca: "../sources.lock.yaml#sources.orca.sha"
verified_on: 2026-08-04
status: verified
---

# 프로젝트·워크스페이스·워크트리

## 실행 요약

- Herdr는 세션 안에 `Workspace` 목록을 두고, 각 워크스페이스가 탭·패인과 선택 상태를 소유하는 Rust TUI다.
- Herdr의 관리형 worktree는 워크스페이스에 `WorktreeSpaceMembership`을 붙인 로컬 Git checkout이다.
- Herdr 생성/삭제는 checkout별 in-flight 키로 직렬화하고 Git 작업을 백그라운드 스레드에서 수행한다.
- Herdr 강제 삭제 복구는 Git 등록 부재와 `.git`의 동일 저장소 귀속을 모두 확인한 뒤 남은 디렉터리를 지운다.
- Herdr 세션 저장은 dirty 표시 후 debounce하며, 종료 시 동기 저장하고 복원 시 패인마다 저장된 cwd에 새 셸을 만든다.
- Orca는 Electron main이 repo/worktree 메타데이터와 Git·파일시스템 권한을 소유하고 preload가 IPC를 노출한다.
- Orca는 folder workspace, 로컬/WSL worktree, SSH worktree를 서로 다른 생성 어댑터로 분기한다.
- Orca worktree ID는 `repoId::worktreePath`이고 별도 `instanceId`가 경로 재사용 시 stale lineage 결합을 막는다.
- Orca 삭제는 호스트 소유권·Git 재조회·worktree lock·PTY 물리 종료·watcher gate를 통과해야 파괴 작업을 한다.
- Orca의 sleep/wake는 checkout 자체가 아니라 저장된 agent terminal session의 hibernation/resume 수명주기다.
- ADE에는 소유권/권한 경계와 삭제 게이트를 채택하되, 두 제품의 UI·프로세스 모델을 그대로 복제하지 않는다.

## 범위와 도메인 소유권

| 영역 | Herdr (Rust TUI) | Orca (Electron + TypeScript) |
|---|---|---|
| 세션/프로젝트 목록 | app state의 `Vec<Workspace>`; `src/workspace.rs::Workspace` | main `Store`의 repos/worktree meta와 renderer store의 표시 인덱스 |
| 워크스페이스 내용 | `Workspace` → `Vec<Tab>` → pane/layout/runtime | renderer tab/pane 상태; main runtime/PTY와 파일·Git 권한 |
| Git checkout 생성 | `src/app/api/worktrees/deferred.rs` → `src/worktree.rs` | main `registerWorktreeHandlers` → folder/local/SSH helper |
| lineage | `WorktreeSpaceMembership`로 저장소 그룹 membership | main store의 worktree/workspace lineage + host ownership |
| 영속/복원 | `src/app/session.rs`, `src/persist/restore.rs` | 이 문서에서는 worktree meta/lineage만 검증; 전체 renderer 영속은 persistence 토픽 범위 |
| sleep/wake | 세션 복원은 새 셸 생성; worktree sleep API는 확인되지 않음 | renderer가 sleeping agent records를 background mount/resume; checkout은 유지 |
| 파괴 권한 | 관리형 linked worktree만, dirty 시 force, repo 귀속 검증 | main process만, host·Git·PTY·watcher·경로 안전성 검증 후 삭제 |

## 사용자에게 보이는 흐름

### Herdr 정상 경로

1. 사용자가 source workspace에서 branch/base/checkout을 지정한다.
2. checkout canonical key가 create/remove 중이 아니면 `ApiWorktreeAddRequest`를 만들고 백그라운드에서 `git worktree add`를 수행한다.
3. 완료 이벤트가 현재 operation ID와 일치하면 기존 workspace를 focus하거나 새 workspace·root pane을 연다.
4. membership, 선택 상태, session dirty를 갱신하고 `WorktreeCreated` 응답/이벤트를 낸다.
5. 삭제 시 관리형 linked membership인지 확인하고, 필요하면 terminal runtime을 종료한 뒤 `git worktree remove`를 실행한다.
6. 성공하면 workspace를 닫고 detached runtime을 drain한 다음 closed/removed 이벤트를 순서대로 낸다.

### Orca 정상 경로

1. renderer는 preload의 `worktrees.create`를 통해 main의 `worktrees:create` IPC를 호출한다.
2. main은 repo를 찾고 folder repo면 metadata-only workspace, SSH repo면 provider adapter, 그 외는 local/WSL adapter로 분기한다.
3. 이름·경로·base ref를 검증하고 Git worktree를 만든 뒤 다시 list하여 canonical path를 얻는다.
4. `repoId::canonicalPath`와 새 `instanceId`, base/push target, 생성 출처를 저장하고 lineage/runtime 후속 작업을 연결한다.
5. 삭제는 ID를 파싱하고 동일 host owner의 repo를 고른 뒤 Git 목록에서 canonical row를 재확인한다.
6. lock/force/archive/PTY/watcher 조건을 통과한 뒤 Git·디스크·metadata·cache를 정리하고 lifecycle event를 낸다.

## 실패·종료·복구 경로

| 경로 | Herdr | Orca |
|---|---|---|
| 중복 작업 | 동일 canonical checkout의 create/remove를 `worktree_operation_in_progress`로 거절 | 동일 host/worktree/options 삭제는 promise 공유, 다른 options면 거절 |
| 생성 실패 | Git 실패를 `worktree_create_failed`; checkout 생성 후 workspace open 실패를 별도 보고 | base ref 미해결·provider 부재·Git/FS 실패를 throw; SSH sparse setup 실패는 생성 worktree/branch rollback |
| dirty 삭제 | 일반 삭제 실패 문구를 분류해 force 확인으로 전환 | `force`와 PTY stop 검증 우회 권한(`allowUnverifiedPtyStop`)을 분리 |
| lock/권한 | 관리형 linked checkout만 삭제 가능 | Git lock은 force보다 먼저 거절; host owner가 모호하면 repo를 선택하지 않음 |
| orphan | force이고 Git 목록에 없으며 `.git`이 같은 repo를 가리킬 때만 recursive delete | 등록 누락/이미 삭제/Windows 부분 실패를 각각 분류하고 안전성이 증명된 디렉터리만 cleanup |
| shutdown | worktree 삭제 전 runtime shutdown; 성공 후 detached runtime drain | destructive delete 전 runtime/provider/registry PTY physical stop, watcher removal gate finish |
| session recovery | snapshot의 workspace/tab/pane을 복원하며 각 pane에 saved cwd의 새 shell 생성 | sleeping agent record는 renderer hydration 후 background mount/resume; worktree path 재사용은 instance ID 회전 |

## 검증된 사실 (Evidence Cards)

```yaml
fact: "Herdr Workspace는 안정적 id, 이름/CWD/Git cache, worktree membership, tabs와 active_tab을 소유한다."
source: herdr
sha: eacea2daf0b72973173b728936b27478374f2cd2
path: "src/workspace.rs:170"
symbol: Workspace
tool: 'codegraph explore --path ../../references/herdr "src/workspace.rs::Workspace"'
verified_on: 2026-08-04
```

### H2 — worktree 생성 dedupe

```yaml
fact: "Herdr worktree 생성은 canonical checkout별 create/remove 중복을 차단하고 background thread에서 run_worktree_add_command를 실행한다."
source: herdr
sha: eacea2daf0b72973173b728936b27478374f2cd2
path: "src/app/api/worktrees/deferred.rs:140"
symbol: start_api_worktree_create
tool: 'codegraph explore --path ../../references/herdr "ApiWorktreeAddRequest direct handlers"'
verified_on: 2026-08-04
```

### H3 — worktree add branch 선택

```yaml
fact: "Herdr는 기존 local branch면 checkout하고, 아니면 base에서 -b로 새 branch를 만드는 git worktree add 명령을 선택한다."
source: herdr
sha: eacea2daf0b72973173b728936b27478374f2cd2
path: "src/worktree.rs:294"
symbol: run_worktree_add_command
tool: 'codegraph explore --path ../../references/herdr "run_worktree_add_command exact source"'
verified_on: 2026-08-04
```

```yaml
fact: "Herdr 삭제는 관리형 linked worktree만 허용하고 동일 workspace/path의 중복 작업을 차단한다."
source: herdr
sha: eacea2daf0b72973173b728936b27478374f2cd2
path: "src/app/api/worktrees/deferred.rs:214"
symbol: start_api_worktree_remove
tool: 'codegraph explore --path ../../references/herdr "ApiWorktreeRemoveRequest direct handlers"'
verified_on: 2026-08-04
```

```yaml
fact: "Herdr 강제 삭제 복구는 Git이 더 이상 worktree로 보지 않고, 경로의 .git이 같은 repo 귀속일 때만 leftover directory를 재귀 삭제한다."
source: herdr
sha: eacea2daf0b72973173b728936b27478374f2cd2
path: "src/worktree.rs:328"
symbol: run_worktree_remove_command_with_recovery
tool: 'codegraph explore --path ../../references/herdr "run_worktree_remove_command_with_recovery exact source"'
verified_on: 2026-08-04
```

```yaml
fact: "Herdr 삭제 성공 후 현재 membership이 일치하면 workspace를 닫고 runtime을 drain한 뒤 WorkspaceClosed와 WorktreeRemoved를 발행한다."
source: herdr
sha: eacea2daf0b72973173b728936b27478374f2cd2
path: "src/app/api/worktrees/deferred.rs:527"
symbol: handle_api_worktree_remove_finished
tool: 'codegraph explore --path ../../references/herdr "handle_api_worktree_remove_finished"'
verified_on: 2026-08-04
```

```yaml
fact: "Herdr session save는 dirty를 debounce하고 background save thread가 바쁘면 재예약하며, 즉시 저장은 기존 thread join 후 수행한다."
source: herdr
sha: eacea2daf0b72973173b728936b27478374f2cd2
path: "src/app/session.rs:13"
symbol: App::start_background_session_save
tool: 'codegraph explore --path ../../references/herdr "SessionSaveJob session shutdown save restore"'
verified_on: 2026-08-04
```

```yaml
fact: "Herdr restore는 workspace/terminal state/runtime를 재구성하고 각 pane에 저장된 cwd의 새 shell을 만든다."
source: herdr
sha: eacea2daf0b72973173b728936b27478374f2cd2
path: "src/persist/restore.rs:46"
symbol: restore
tool: 'codegraph explore --path ../../references/herdr "SessionInfo session shutdown save restore exact source"'
verified_on: 2026-08-04
```

```yaml
fact: "Orca main registerWorktreeHandlers는 worktrees:create를 folder, SSH remote, local/WSL 세 경로로 분기한다."
source: orca
sha: e08eba674c195596228834bf3c1ef4f94e6b118e
path: "src/main/ipc/worktrees.ts:2088"
symbol: registerWorktreeHandlers
tool: 'codegraph explore --path ../../references/orca "registerWorktreeHandlers create remove wake sleep IPC handlers"'
verified_on: 2026-08-04
```

```yaml
fact: "Orca 이름 정규화는 Unicode 문자/숫자를 보존하면서 Git ref·filesystem 금지 문자를 제거하고, 경로는 local/WSL/SSH 규칙으로 계산한다."
source: orca
sha: e08eba674c195596228834bf3c1ef4f94e6b118e
path: "src/main/ipc/worktree-logic.ts:24"
symbol: sanitizeWorktreeName
tool: 'codegraph explore --path ../../references/orca "computeWorktreePath parseWorktreeId sanitizeWorktreeName exact source"'
verified_on: 2026-08-04
notes: "computeWorktreePath:100, computeRemoteWorktreePath:130, parseWorktreeId:228"
```

```yaml
fact: "Orca SSH 생성은 SSH Git provider/FS provider를 사용하고 authorized roots를 등록한 뒤 provider.addWorktree를 호출하며 sparse setup 실패 시 rollback한다."
source: orca
sha: e08eba674c195596228834bf3c1ef4f94e6b118e
path: "src/main/ipc/worktree-remote.ts:1484"
symbol: createRemoteWorktree
tool: 'codegraph explore --path ../../references/orca "createRemoteWorktree exact source"'
verified_on: 2026-08-04
notes: "add:1707, rollback:1731"
```

```yaml
fact: "Orca local/WSL 생성은 runtime별 Git options로 base를 검증하고 생성된 Git row를 재조회해 canonical worktree ID와 새 instanceId를 저장한다."
source: orca
sha: e08eba674c195596228834bf3c1ef4f94e6b118e
path: "src/main/ipc/worktree-remote.ts:1894"
symbol: createLocalWorktree
tool: 'codegraph explore --path ../../references/orca "createLocalWorktree exact source"'
verified_on: 2026-08-04
notes: "canonical re-list/meta:2368"
```

```yaml
fact: "Orca lineage 조회는 host ownership이 child와 parent 모두 동일할 때만 해당 host snapshot에 포함하고 모호·상충·cross-host lineage는 거절한다."
source: orca
sha: e08eba674c195596228834bf3c1ef4f94e6b118e
path: "src/main/ipc/worktrees.ts:1542"
symbol: filterLineageForHost
tool: 'codegraph explore --path ../../references/orca "worktree lineage host ownership exact source"'
verified_on: 2026-08-04
```

```yaml
fact: "Orca는 Git 목록에서 사라진 child lineage를 제거하고 missing parent의 instanceId를 회전시켜 같은 path의 새 occupant가 stale lineage를 상속하지 않게 한다."
source: orca
sha: e08eba674c195596228834bf3c1ef4f94e6b118e
path: "src/main/ipc/worktrees.ts:719"
symbol: pruneLineageForMissingRepoWorktrees
tool: 'codegraph explore --path ../../references/orca "pruneLineageForMissingRepoWorktrees"'
verified_on: 2026-08-04
```

```yaml
fact: "Orca destructive removal은 host-scoped repo를 확정하고 동일 삭제를 dedupe한 뒤 canonical Git row, lock, PTY physical stop과 watcher gate를 검증한다."
source: orca
sha: e08eba674c195596228834bf3c1ef4f94e6b118e
path: "src/main/ipc/worktrees.ts:2261"
symbol: registerWorktreeHandlers(worktrees:remove)
tool: 'codegraph explore --path ../../references/orca "registerWorktreeHandlers remove exact source"'
verified_on: 2026-08-04
notes: "PTY authority:160, local destructive gate:2391, lock:2499"
```

```yaml
fact: "Orca의 wake는 persisted sleeping agent record를 renderer hydration까지 buffer한 뒤 background mount/resume하며 desktop navigation을 바꾸지 않는다."
source: orca
sha: e08eba674c195596228834bf3c1ef4f94e6b118e
path: "src/renderer/src/lib/wake-sleeping-agents-in-background.ts:27"
symbol: createBackgroundSleepingAgentWakeDispatcher
tool: 'codegraph explore --path ../../references/orca "worktree sleep wake hibernated agents"'
verified_on: 2026-08-04
notes: "wakeSleepingAgentsForWorktreeInBackground:165; checkout sleep가 아니라 agent terminal session wake"
```

## Herdr vs Orca

| 관점 | Herdr | Orca |
|---|---|---|
| 사용자 단위 | session → workspace → tab/pane | repo/folder → worktree workspace → renderer tab/pane |
| 생성 | 로컬 Git add + 즉시 workspace open | folder metadata 또는 local/WSL/SSH adapter + setup/default tabs |
| identity | stable workspace id + membership | composite path ID + immutable-per-instance UUID |
| lineage | 같은 repo group membership 중심 | parent/child, folder/worktree, host-scoped ownership |
| sleep/wake | session restore가 새 shell을 생성 | agent terminal hibernation/resume; checkout은 삭제하지 않음 |
| 삭제 권한 | managed linked checkout, dirty force | Electron main의 host/Git/PTY/watcher/lock gate |
| 복구 강도 | 보수적 leftover `.git` 귀속 확인 | missing/orphan/Windows partial removal/remote를 분리 처리 |

## 사실과 추론

### 사실

- 위 Evidence Cards의 현재 동작과 심볼은 두 pinned SHA에서 live CodeGraph로 확인했다.
- tracked/staged diff는 양쪽 모두 없고, 각 reference repo에는 인덱스용 `.codegraph/`만 untracked다.
- Orca main/preload/renderer 경계와 Herdr Rust TUI 모델은 서로 다른 프로세스/상태 모델이다.

### 추론

- ADE에서 worktree identity를 path 하나로만 두면 외부 삭제 후 path 재사용 시 lineage 오결합 위험이 있다.
- ADE의 삭제 UX는 `force dirty`와 `unverified process stop`을 별도 권한으로 나누는 편이 안전하다.
- Herdr의 간결한 operation ID 패턴과 Orca의 host-scoped destructive gate를 조합하면 로컬 우선 ADE에 적합하다.

## ADE 결정

| 결정 | 항목 | 이유 |
|---|---|---|
| Adopt | canonical checkout key + operation ID/in-flight dedupe | stale completion과 double-click 경쟁 차단 |
| Adopt | path ID와 별도 instance identity | path 재사용 시 lineage 안전성 |
| Adopt | 삭제 전 host owner, canonical Git registration 재조회, lock 거절, PTY physical stop, watcher gate 검증 | 파괴 작업 권한을 main/domain service에 집중 |
| Adopt | orphan cleanup은 명시적 force + Git 목록 등록 부재 + `.git` 동일 repo 귀속을 모두 증명할 때만 허용 | 임의 디렉터리 recursive delete와 등록된 worktree 우회 방지 |
| Adapt | Herdr membership + Orca lineage | ADE 데이터 모델에 repo/worktree/folder parent를 명시하되 host는 adapter capability로 표현 |
| Adapt | sleep/wake | checkout 상태가 아니라 terminal/agent runtime 상태로 모델링 |
| Reject | renderer가 경로를 믿고 직접 삭제 | 권한·Git·runtime 검증 우회 위험 |
| Reject | `force` 하나로 dirty files와 PTY stop 검증을 모두 우회 | 사용자 의도가 서로 다른 파괴 권한 |
| Defer | SSH relay authorization/root registration 세부 프로토콜 | ADE 원격 실행 모델 확정 뒤 검증 |
| Defer | 전체 UI session persistence schema | persistence dossier에서 별도 검증 |

## 라이브 검증 트리거

- worktree 생성/삭제 함수 시그니처, IPC 채널, payload field 또는 enum을 인용할 때.
- 경로 정규화, Windows long path/WSL UNC, SSH absolute workspace root 규칙을 구현할 때.
- force/delete/archive hook/PTY stop 순서나 orphan recovery 조건을 바꿀 때.
- lineage parent 선택, folder parent, host ownership, instance ID semantics를 구현할 때.
- sleep/wake를 checkout lifecycle과 agent runtime lifecycle 중 어디에 둘지 결정할 때.
- `sources.lock.yaml`의 SHA 또는 reference repo tracked diff가 달라질 때.

## 알려진 갭

- 단일 registry의 [G-003](../known-gaps.md#g-003-원격호스트-수명주기-상세)과
  [G-006](../known-gaps.md#g-006-종료-중-in-flight-파괴-작업)을 따른다.

## 재사용 CodeGraph 질의

```text
codegraph explore --path ../../references/herdr "Workspace ApiWorktreeAddRequest ApiWorktreeRemoveRequest lifecycle create remove restore shutdown"
codegraph explore --path ../../references/herdr "run_worktree_remove_command_with_recovery leftover_worktree_checkout_matches_repo"
codegraph explore --path ../../references/herdr "SessionSaveJob restore saved cwd terminal runtime"
codegraph explore --path ../../references/orca "registerWorktreeHandlers createLocalWorktree createRemoteWorktree folder workspace lifecycle"
codegraph explore --path ../../references/orca "parseWorktreeId computeWorktreePath computeRemoteWorktreePath sanitizeWorktreeName"
codegraph explore --path ../../references/orca "worktree lineage instanceId host ownership missing parent path reuse"
codegraph explore --path ../../references/orca "worktrees remove PTY physical stop lock orphan Windows recovery"
codegraph explore --path ../../references/orca "sleeping agent hibernation wake background mount resume worktree"
```
