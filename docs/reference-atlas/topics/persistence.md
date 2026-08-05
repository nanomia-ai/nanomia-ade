---
id: persistence
topics: [persistence, session_restore, snapshots, terminal_history]
sources: [herdr, orca]
source_sha:
  herdr: "../sources.lock.yaml#sources.herdr.sha"
  orca: "../sources.lock.yaml#sources.orca.sha"
verified_on: 2026-08-04
status: verified
---

# Persistence dossier

## 실행 요약

- Herdr는 Rust TUI 프로세스가 구조 스냅샷과 선택적 화면 이력을 직접 소유한다.
- Herdr 스냅샷 형식은 버전 3이며, 새 버전 파일은 경고 후 무시한다.
- 변경은 5초 디바운스 뒤 백그라운드 저장되고 종료 경로는 진행 중 저장을 합류한 뒤 동기 저장한다.
- Herdr 저장은 임시 파일 후 rename이지만 명시적 fsync는 없다.
- 복원은 저장된 cwd에 새 셸/PTY를 만들며, 재개 가능한 에이전트 세션은 한 복원 패스에서 중복 실행하지 않는다.
- Orca는 Electron main의 `Store`가 UI·워크스페이스·런타임 메타데이터를 한 프로필 상태로 소유한다.
- Orca 상태 파일은 64 MiB, JSON 구조 4,000,000 토큰/깊이 256 한계를 적용한다.
- Orca 저장은 1초 디바운스·최대 5초 대기, durable rename, 롤링 백업 및 종료 flush를 갖는다.
- Orca 스크롤백과 셸 이력은 주 상태 파일과 분리되고 파일별 크기·권한·식별 규칙이 다르다.
- 사용자 제공 프로젝트 문맥의 ADE(Tauri + Rust core)는 Herdr/Orca 코드를 옮기지 않고 Rust 소유의 스키마·원자 저장·복구 프로토콜로 재설계한다. 이는 reference-source 사실이 아니라 ADE 권고다.

## 범위와 도메인 소유권

| 도메인 | Herdr (Rust TUI) | Orca (Electron + TypeScript) | ADE 프로젝트 경계 |
|---|---|---|---|
| 구조 상태 | `App`가 `SessionSnapshot`을 캡처 | main `Store`의 `PersistedState` | Rust core가 정본, 프런트엔드는 projection |
| 화면 이력 | `session-history.json` 선택 저장 | main의 프로필별 binary scrollback 파일 | 별도 bounded blob store |
| 셸 명령 이력 | pane 화면 이력에 포함되지만 셸 HISTFILE 분리는 확인되지 않음 | main이 worktree hash별 zsh/bash HISTFILE 주입 | OS별 shell adapter |
| 라이브 PTY | `TerminalRuntimeRegistry`가 서버/앱 계층에서 소유 | daemon/main이 소유하고 renderer는 재연결 | in-process Rust core가 소유, WebView 비소유; 외부 sidecar는 별도 결정 없이는 가정하지 않음 |
| 비밀 | 이 스냅샷 표면에 별도 secret store 증거 없음 | 일반 상태 64 MiB와 별도로 secret 4 MiB 상한; 실제 secret 저장소는 별도 검증 필요 | OS keychain/credential plugin으로 분리 |

## 사용자에게 보이는 흐름

| 경로 | Herdr | Orca |
|---|---|---|
| 정상 저장 | 상태 dirty → 5초 뒤 캡처 → 백그라운드 JSON 교체 | main mutation → 1초 디바운스(최대 5초) → durable temp/rename → 백업 회전 |
| 정상 복원 | `session.json`/선택적 history 로드 → workspace/tab/layout 재구성 → pane별 새 셸 | 주 상태 로드/정규화 → UI·세션 projection 복원 → scrollback ref 읽기 → daemon PTY 재연결/냉복원 |
| 저장 실패 | 로그 후 현재 프로세스는 계속 실행 | 오류 로그, temp 정리; 이후 mutation이 다시 저장을 예약할 수 있음 |
| 손상/상위 버전 | 파일을 무시하고 빈/기본 흐름으로 계속 | primary 실패 시 최대 5개 백업을 검사, 전부 실패하면 기본 상태 |
| 종료 | 진행 중 writer join → 최종 동기 저장 | quit flush 시작 뒤 신규 debounce 차단 → 현재 상태 flush |
| crash/restart | 마지막 성공 rename 기준; fsync 보장은 없음 | durable write와 백업, 분리된 scrollback으로 복구 범위를 제한 |

## 검증된 사실 (Evidence Cards)

### Herdr

```yaml
fact: "Herdr 구조 스냅샷은 SNAPSHOT_VERSION 3이며 workspace, active/selected, sidebar 상태를 직렬화한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/persist/snapshot.rs:11"
symbol: "SNAPSHOT_VERSION, SessionSnapshot, WorkspaceSnapshot"
tool: 'codegraph explore --path ../../references/herdr "SessionSnapshot WorkspaceSnapshot PaneSnapshot LayoutSnapshot version schema debounce atomic write restore SessionInfo session paths"'
verified_on: 2026-08-04
notes: "PaneSnapshot은 cwd, label, agent/session ref, launch argv를 포함하고 LayoutSnapshot은 pane/split BSP를 표현한다."
```

```yaml
fact: "Herdr는 구조 상태를 session.json, 선택적 화면 이력을 session-history.json에 분리해 저장한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/persist/io.rs:10"
symbol: "session_path, session_history_path, save_to_paths"
tool: 'codegraph explore --path ../../references/herdr "save_json_to_path save_to_paths load_from_path load_history_from_path"'
verified_on: 2026-08-04
notes: "active session data_dir 아래의 두 파일이며 history 비활성화 시 기존 history 파일을 제거한다."
```

```yaml
fact: "Herdr 상태 변경은 5초 디바운스 후 백그라운드 writer로 저장되고 writer가 바쁘면 250ms 뒤 재예약된다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/app/session.rs:13"
symbol: "schedule_session_save, start_background_session_save"
tool: 'codegraph explore --path ../../references/herdr "SESSION_SAVE_DEBOUNCE schedule_session_save maybe_save_session save_session_now src/app/session.rs shutdown"'
verified_on: 2026-08-04
notes: "SESSION_SAVE_DEBOUNCE는 src/app/mod.rs:42에서 5초다."
```

```yaml
fact: "Herdr 최종 저장은 진행 중 writer를 join한 뒤 현재 상태를 다시 캡처해 동기 저장한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/app/session.rs:86"
symbol: "save_session_now"
tool: 'codegraph explore --path ../../references/herdr "SESSION_SAVE_DEBOUNCE schedule_session_save maybe_save_session save_session_now src/app/session.rs shutdown"'
verified_on: 2026-08-04
notes: "호출 앵커는 src/app/mod.rs:1148 및 src/server/headless.rs:844다."
```

```yaml
fact: "Herdr JSON 저장은 같은 디렉터리의 .json.tmp 파일을 쓴 뒤 rename하며 실패 시 temp를 제거하지만 fsync 호출은 없다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/persist/io.rs:48"
symbol: "save_json_to_path"
tool: 'codegraph explore --path ../../references/herdr "save_json_to_path save_to_paths load_from_path load_history_from_path"'
verified_on: 2026-08-04
notes: "따라서 원자 교체 의도는 확인되지만 전원 손실 내구성까지 단정할 수 없다."
```

```yaml
fact: "Herdr는 읽기/파싱 실패 또는 지원 버전보다 새 스냅샷을 경고 후 무시하고 None으로 복구한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/persist/io.rs:113"
symbol: "load, load_history"
tool: 'codegraph explore --path ../../references/herdr "src/persist/io.rs load load_history snapshot_file_version backup incompatible corrupt"'
verified_on: 2026-08-04
notes: "백업 파일로의 자동 fallback은 이 경로에서 확인되지 않았다."
```

```yaml
fact: "Herdr 복원은 저장된 cwd마다 새 셸을 만들고, 동일한 native agent session dedupe key는 한 번만 재개한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/persist/restore.rs:64"
symbol: "restore, pane_restore_startup"
tool: 'codegraph explore --path ../../references/herdr "src/persist/restore.rs restore pane fresh shell cwd missing cwd failure agent resume history bounds"'
verified_on: 2026-08-04
notes: "중복 세션은 resume plan을 제거하며 spawn 실패 전 예약은 rollback 대상이다(src/persist/restore.rs:739)."
```

```yaml
fact: "Herdr 기본 세션은 config dir, 이름 있는 세션은 config_dir/sessions/<name>을 사용하며 API socket도 그 디렉터리에 둔다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/session.rs:157"
symbol: "data_dir_for, api_socket_path_for, session_info"
tool: 'codegraph explore --path ../../references/herdr "SessionInfo session_dir session_path history_path socket_path discover_sessions"'
verified_on: 2026-08-04
notes: "실행 중인 named session은 stop 전 delete가 거절된다(src/session.rs:299)."
```

### Orca

```yaml
fact: "Orca main Store의 PersistedState는 schemaVersion, repos/projects, UI, host별 workspace session, SSH/runtime 메타데이터를 함께 소유한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/shared/types.ts:3608"
symbol: "PersistedState"
tool: 'codegraph explore --path ../../references/orca "Store.load Store.writeToDiskAsync Store.flush Store.quitFlush writeDurableFile persisted state backup"'
verified_on: 2026-08-04
notes: "현재 기본 SCHEMA_VERSION은 src/shared/constants.ts:49의 1이다."
```

```yaml
fact: "Orca 주 상태 JSON은 64 MiB, secret 값은 4 MiB, JSON은 4,000,000 structural token과 깊이 256 상한을 적용한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/shared/persisted-state-file-bounds.ts:14"
symbol: "ORCA_PERSISTED_STATE_MAX_BYTES, ORCA_PERSISTED_STATE_SECRET_MAX_BYTES, ORCA_PERSISTED_STATE_JSON_LIMITS"
tool: 'codegraph explore --path ../../references/orca "src/shared/persisted-state-file-bounds.ts constants clamp validate file byte bounds"'
verified_on: 2026-08-04
notes: "한도 초과는 허용되지 않으며 JSON parse 전 구조 검사를 수행한다."
```

```yaml
fact: "Orca 저장 예약은 1초 디바운스와 첫 변경 후 최대 5초 대기를 결합하고 쓰기를 직렬화한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/main/persistence.ts:3819"
symbol: "Store.scheduleSave, Store.enqueueWrite"
tool: 'codegraph explore --path ../../references/orca "src/main/persistence.ts class Store constructor load scheduleSave saveNow writeState backup state version migrations"'
verified_on: 2026-08-04
notes: "quit flush 시작 뒤에는 새 예약을 받지 않는다."
```

```yaml
fact: "Orca 비동기 저장은 temp 파일을 fsync하고 generation을 재검사한 뒤 durable rename하며 성공 후 백업을 회전한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/main/persistence.ts:3936"
symbol: "Store.writeToDiskAsync"
tool: 'codegraph explore --path ../../references/orca "Store.load Store.writeToDiskAsync Store.flush Store.quitFlush writeDurableFile persisted state backup"'
verified_on: 2026-08-04
notes: "byte-identical state hash는 재기록하지 않고, 실패한 temp는 제거한다."
```

#### O5 — backup recovery

```yaml
fact: "Orca는 primary load 실패 시 시간 간격을 둔 최대 5개 롤링 백업을 검사하고, 모두 실패하면 기본 상태를 사용한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/main/persistence.ts:3016"
symbol: "Store.restoreFromBackup, backupPath"
tool: 'codegraph explore --path ../../references/orca "Store.load Store.writeToDiskAsync Store.flush Store.quitFlush writeDurableFile persisted state backup"'
verified_on: 2026-08-04
notes: "BACKUP_COUNT 근거는 src/main/persistence.ts:547 정의다."
```

```yaml
fact: "Orca terminal scrollback ref는 v1-<32 hex> 형식이고 tabId/leafId의 SHA-256 축약으로 profile-local .bin 파일을 찾는다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/main/terminal-scrollback-snapshots.ts:21"
symbol: "makeTerminalScrollbackSnapshotRef, snapshotPath"
tool: 'codegraph explore --path ../../references/orca "writeTerminalScrollbackSnapshotSync readTerminalScrollbackSnapshot removeTerminalScrollbackSnapshot snapshot format max bytes"'
verified_on: 2026-08-04
notes: "저장은 마지막 5 MiB, 복원 replay는 마지막 512 KiB로 제한된다(src/shared/terminal-scrollback-limits.ts:2)."
```

```yaml
fact: "Orca scrollback 저장은 0700 디렉터리와 0600 temp 파일을 사용해 rename하며, 읽기 실패 시 legacy/global fallback을 시도한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/main/terminal-scrollback-snapshots.ts:99"
symbol: "writeTerminalScrollbackSnapshotSync, readTerminalScrollbackSnapshotSync"
tool: 'codegraph explore --path ../../references/orca "writeTerminalScrollbackSnapshotSync readTerminalScrollbackSnapshot removeTerminalScrollbackSnapshot snapshot format max bytes"'
verified_on: 2026-08-04
notes: "실패는 null/legacy fallback으로 축소되며 stale ref 삭제는 best-effort다."
```

```yaml
fact: "Orca 셸 명령 이력은 worktree hash별 0700 디렉터리에서 zsh/bash HISTFILE만 주입하고 기존 HISTFILE은 보존한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/main/terminal-history.ts:92"
symbol: "injectHistoryEnv"
tool: 'codegraph explore --path ../../references/orca "buildTerminalHistoryEnv migrateHistoryForShell detectShellKind hashWorktreeId historyFilename secrets mode permissions"'
verified_on: 2026-08-04
notes: "meta.json은 0600이며 생성 실패 시 공유 셸 이력으로 degrade한다. fish/PowerShell/cmd는 아직 주입하지 않는다."
```

## Herdr와 Orca 비교

| 관점 | Herdr | Orca |
|---|---|---|
| 형식 버전 | 구조/history 공통 v3 | 주 상태 schema v1, scrollback ref v1 |
| 쓰기 정책 | 5초 trailing debounce, 단일 background thread | 1초 debounce + 5초 max wait, generation 직렬화 |
| 원자성/내구성 | temp + rename, fsync 미확인 | temp fsync + durable rename + backup rotation |
| 복구 | 손상/새 버전 무시 | primary → 5 backup → defaults |
| PTY 복원 | 새 셸 생성, 선택적 native agent resume | daemon live PTY 재연결과 cold scrollback restore 분리 |
| history | 구조/history JSON 2개 | state JSON + scrollback bin + shell HISTFILE |
| process owner | 단일 Rust 앱/server | Electron main/daemon; renderer는 상태 projection |

## 사실과 추론

### 검증된 사실

- 위 evidence card의 버전, 시간, 크기, 경로, 실패/종료 동작은 잠금 SHA에서 확인했다.
- Herdr는 Tauri가 아니라 Rust TUI다.
- Orca는 main/preload/renderer 경계가 있으며 이 문서의 disk write 소유자는 main이다.

### 설계 추론

- Herdr의 단순 스냅샷은 ADE 초기 구현의 최소 구조에 적합하지만 fsync/backup 부재까지 채택할 이유는 없다.
- Orca의 multi-file 분리는 큰 scrollback 때문에 UI 메타데이터 저장 지연이 커지는 것을 피하는 패턴으로 해석된다.
- ADE에서 WebView localStorage를 정본으로 삼으면 Rust-owned PTY/runtime 복원과 원자적으로 조정하기 어렵다.

## ADE 결정

| 결정 | 판정 | 이유 |
|---|---|---|
| 명시적 `schema_version`과 forward-incompatible 거절 | Adopt | 두 참조 모두 버전 경계를 둔다. |
| 구조 상태와 대용량 scrollback 분리 | Adopt | 장애·크기·쓰기 빈도를 독립시킨다. |
| debounce + max-wait + 종료 flush | Adapt | Herdr의 단순성에 Orca의 starvation 방지를 결합한다. |
| temp → fsync → rename → dir fsync + 백업 | Adopt | Rust core 저장 계층에서 일관되게 제공한다. |
| pane별 새 셸 복원 | Adapt | live daemon 재연결 가능 여부를 먼저 판정하고 불가능할 때만 새 셸을 만든다. |
| renderer/WebView가 파일 직접 저장 | Reject | 소유권·권한·shutdown 순서가 분산된다. |
| 셸 이력 강제 재지정 | Adapt | 기존 HISTFILE을 존중하고 zsh/bash부터 제공한다. |
| secret을 일반 JSON에 포함 | Reject | OS credential store와 명시적 secret handle을 사용한다. |
| cross-device/session merge | Defer | 충돌 정책과 사용자 요구가 아직 없다. |

## ADE 권고 (프로젝트 문맥)

1. Rust core가 `PersistenceService`와 `RuntimeRegistry`를 소유하고 command는 typed DTO만 받는다.
2. `state.json`에는 UI/워크스페이스/terminal handle projection만 두고 scrollback은 content-addressed bounded blob으로 분리한다.
3. 저장 transaction은 generation을 포함하고, shutdown 순서는 [`concept-map.md`](../concept-map.md)의 단일 권고를 따른다.
4. crash 후에는 primary/backup 검증, schema migration, live runtime probe, cold restore 순서로 복구한다.
5. secret 값은 DTO와 로그에 넣지 않고 opaque credential id만 영속한다.

## 라이브 검증 트리거

- `schema_version`, 필드명, snapshot/ref 형식을 API 계약으로 고정할 때.
- byte/row/history 상한이나 debounce/timeout 값을 제품 기본값으로 옮길 때.
- shutdown, crash, daemon 재연결 순서를 구현하거나 테스트할 때.
- Windows rename/ACL, Unix fsync/permission을 동일 동작으로 설명할 때.
- secret store 또는 계정 토큰이 실제로 어떤 파일에 남는지 설명할 때.

## 알려진 갭

- 단일 registry의 [G-004](../known-gaps.md#g-004-persistence와-event-세부-전이)와
  [G-005](../known-gaps.md#g-005-ade-제품-결정-미정)를 따른다.

## 재사용 CodeGraph 질의

```bash
codegraph explore --path ../../references/herdr "SESSION_SAVE_DEBOUNCE schedule_session_save save_session_now"
codegraph explore --path ../../references/herdr "SessionSnapshot SNAPSHOT_VERSION parse_snapshot restore"
codegraph explore --path ../../references/herdr "save_json_to_path load load_history session_path"
codegraph explore --path ../../references/orca "Store.scheduleSave Store.writeToDiskAsync Store.load flush"
codegraph explore --path ../../references/orca "ORCA_PERSISTED_STATE_MAX_BYTES restorePersistedStateBackupSync"
codegraph explore --path ../../references/orca "writeTerminalScrollbackSnapshotSync readTerminalScrollbackSnapshotSync"
codegraph explore --path ../../references/orca "injectHistoryEnv historyFilename hashWorktreeId"
```
