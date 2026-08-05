---
id: git_integration
topics: [git_integration, status, diff, branch, remote]
sources: [herdr, orca]
source_sha:
  herdr: "../sources.lock.yaml#sources.herdr.sha"
  orca: "../sources.lock.yaml#sources.orca.sha"
verified_on: 2026-08-04
status: verified
---

# Git 통합

## 실행 요약

- Herdr의 검증된 Git UI 범위는 workspace label, branch, upstream ahead/behind와 worktree 생성/삭제다.
- Herdr는 sidebar token demand에 따라 branch와 ahead/behind 조회를 생략하고 repo root cache key로 중복 refresh를 합친다.
- Herdr Git discovery 실패는 30초 retry backoff snapshot으로 흡수하며 UI render path 밖에서 갱신한다.
- Herdr에서 file status 목록, staged/unstaged diff, commit/push UI는 pinned SHA 기준 확인되지 않았다.
- Orca는 Electron main의 `registerFilesystemHandlers`가 `git:status`, `git:diff` 등 IPC authority를 소유한다.
- Orca preload는 typed façade를 제공하고 renderer는 직접 Git subprocess나 SSH provider를 호출하지 않는다.
- Orca main은 connection ID로 SSH provider와 local/WSL adapter를 선택하고 local path는 registered worktree로 재검증한다.
- Orca status는 porcelain v2를 entry limit까지 streaming parse하고 동시 동일 read를 lease로 합친다.
- Orca diff/status cache는 mutation 전후 무효화되어 진행 중 stale read가 결과를 재오염시키지 못한다.
- Orca remote URL adapter는 GitHub/GitLab/Bitbucket만 browser link로 해석하며 미지원 host는 null이다.
- ADE는 bounded read, cancellation, host adapter, mutation-boundary invalidation을 채택하고 Git CLI 문구 의존은 최소화해야 한다.

## 도메인 소유권과 경계

| 영역 | Herdr | Orca |
|---|---|---|
| 상태 소유자 | `Workspace`의 cached branch/ahead-behind/space | Electron main Git modules; renderer는 결과 표시 |
| 호출 진입점 | `App::start_git_status_refresh_if_due` | preload `git.*` → main `registerFilesystemHandlers` |
| 로컬 실행 | Rust noninteractive process + ref/config 직접 읽기 | `gitExecFileAsync` + registered path/WSL options |
| SSH 실행 | 해당 없음(검증된 범위) | `getSshGitProvider(connectionId)` adapter |
| status | branch + ahead/behind snapshot | structured file entries, conflicts, branch/upstream, bounded result |
| diff | 확인되지 않음 | `git:diff`, staged/HEAD 비교, local/SSH routing |
| remote | upstream config/fetch refspec를 ahead/behind 계산에 사용 | push/pull/fetch + hosted remote URL adapters |
| 동시성 | single refresh in-flight + repo cache-key dedupe | sender cancellation + identical read lease + in-flight diff dedupe |

## 사용자에게 보이는 흐름

### Herdr branch/status

1. sidebar metadata token이 branch/ahead-behind 중 필요한 demand를 만든다.
2. deadline에 도달하고 refresh가 진행 중이 아니면 workspace CWD들을 repo cache key로 묶는다.
3. background thread가 repo/worktree identity, symbolic head, branch config와 upstream ref를 읽는다.
4. 동일 fingerprint면 cached ahead/behind를 재사용하고, 아니면 필요한 ref OID와 rev-list 결과를 계산한다.
5. `GitStatusRefreshed` 이벤트가 workspace별 cached label/branch/ahead-behind/space를 갱신한다.
6. Git repo를 찾지 못하면 fallback label과 30초 retry snapshot을 보여주고 UI는 계속 동작한다.

### Orca status/diff/remote

1. renderer가 preload API로 `git:status` 또는 `git:diff`를 요청한다.
2. main은 request token을 cancellation owner에 등록한다.
3. SSH면 provider method로 위임하고, local/WSL이면 registered worktree path와 runtime Git options를 해석한다.
4. status는 동일 key의 동시 요청을 한 process/read에 lease하고 porcelain v2를 entry limit까지 streaming parse한다.
5. diff는 worktree-relative path를 검증한 뒤 staged/unstaged/HEAD 비교를 수행한다.
6. stage/commit/pull/rebase 같은 mutation은 read caches를 앞뒤로 invalidate하여 stale 결과를 막는다.
7. push는 명시 push target 또는 configured upstream을 사용하고, 최초 publish는 `origin HEAD`를 upstream으로 설정한다.

## 정상·실패·종료·복구

| 조건 | 처리 | 사용자 영향 |
|---|---|---|
| Herdr 동일 repo 여러 workspace | cache key로 한 job에 묶고 snapshot을 fan-out | 중복 Git 조회 감소 |
| Herdr non-repo/discovery 실패 | fallback label + 30초 retry_after | terminal/workspace 사용 지속 |
| Herdr refresh 중 재요청 | `git_refresh_due_after_in_flight` 표시 후 다음 refresh | 최신 요구를 잃지 않음 |
| Orca status 취소 | sender-scoped token 취소; 마지막 lease가 취소되면 shared operation abort | 떠난 화면의 작업 중단 |
| Orca 너무 많은 변경 | configured entry limit에서 child를 멈추고 `didHitLimit/statusLength` 반환 | UI가 "too many changes" 상태 표시 가능 |
| Orca SSH provider 없음 | 명시적 unavailable error | reconnect/retry 유도 |
| Orca 잘못된 relative diff path | main boundary validation에서 거절 | worktree 밖 파일 접근 차단 |
| Orca mutation/read race | mutation 전후 status/diff/line-stat caches invalidate | pre/mid-mutation stale result 폐기 |
| Orca push/pull error | normalized Git error로 재throw | adapter별 raw 오류 편차 감소 |
| hosted remote 미지원/손상 | URL builder가 null | 잘못된 browser link를 만들지 않음 |

## 검증된 사실 (Evidence Cards)

```yaml
fact: "Herdr WorkspaceGitStatus는 workspace id, resolved cwd, repo cache key, demand, label, branch, ahead/behind와 Git space를 운반한다."
source: herdr
sha: eacea2daf0b72973173b728936b27478374f2cd2
path: "src/workspace.rs:43"
symbol: WorkspaceGitStatus
tool: 'codegraph explore --path ../../references/herdr "WorkspaceGitStatus WorkspaceGitStatusSnapshot exact source"'
verified_on: 2026-08-04
```

```yaml
fact: "Herdr Git refresh는 sidebar token에서 branch/ahead-behind demand를 만들고 별도 thread에서 상태를 읽어 AppEvent::GitStatusRefreshed로 돌려준다."
source: herdr
sha: eacea2daf0b72973173b728936b27478374f2cd2
path: "src/app/git_refresh.rs:35"
symbol: App::start_git_status_refresh_if_due
tool: 'codegraph explore --path ../../references/herdr "WorkspaceGitStatus refresh scheduling exact source"'
verified_on: 2026-08-04
```

```yaml
fact: "Herdr는 같은 repo root cache key의 여러 workspace를 한 refresh job으로 dedupe하고 snapshot을 각 workspace result로 복제한다."
source: herdr
sha: eacea2daf0b72973173b728936b27478374f2cd2
path: "src/app/git_refresh.rs:136"
symbol: deduplicate_git_refresh_items
tool: 'codegraph explore --path ../../references/herdr "WorkspaceGitRefreshJob deduplicate exact source"'
verified_on: 2026-08-04
```

```yaml
fact: "Herdr status snapshot은 Git worktree discovery 실패 시 branch/ahead-behind 없는 fallback snapshot을 30초 retry backoff와 함께 cache한다."
source: herdr
sha: eacea2daf0b72973173b728936b27478374f2cd2
path: "src/workspace/git/status.rs:84"
symbol: git_status_snapshot_for_cwd_with_demand
tool: 'codegraph explore --path ../../references/herdr "GitStatusRefreshDemand status snapshot retry_after exact source"'
verified_on: 2026-08-04
```

```yaml
fact: "Herdr ahead/behind는 git rev-list --left-right --count <head>...<upstream> 실패 시 None으로 남긴다."
source: herdr
sha: eacea2daf0b72973173b728936b27478374f2cd2
path: "src/workspace/git/status.rs:306"
symbol: git_ahead_behind_between
tool: 'codegraph explore --path ../../references/herdr "git_ahead_behind_between exact source"'
verified_on: 2026-08-04
```

```yaml
fact: "Orca preload는 worktree create/remove와 git status/cancelStatus/diff를 ipcRenderer.invoke façade로 main에 전달한다."
source: orca
sha: e08eba674c195596228834bf3c1ef4f94e6b118e
path: "src/preload/index.ts:758"
symbol: api.worktrees / api.git
tool: 'codegraph explore --path ../../references/orca "preload worktrees:create git:status git:diff boundary"'
verified_on: 2026-08-04
notes: "remove:777, status:3204, cancel:3206, diff:3237"
```

```yaml
fact: "Orca main git:status는 request cancellation을 등록하고 connectionId가 있으면 SSH provider, 아니면 authorized registered path와 local/WSL options로 getStatus를 호출한다."
source: orca
sha: e08eba674c195596228834bf3c1ef4f94e6b118e
path: "src/main/ipc/filesystem.ts:1090"
symbol: registerFilesystemHandlers(git:status)
tool: 'codegraph explore --path ../../references/orca "registerFilesystemHandlers git status host adapter SSH"'
verified_on: 2026-08-04
```

```yaml
fact: "Orca main git:diff는 SSH provider.getDiff 또는 registered local path + validated relative file path의 getDiff로 분기한다."
source: orca
sha: e08eba674c195596228834bf3c1ef4f94e6b118e
path: "src/main/ipc/filesystem.ts:1306"
symbol: registerFilesystemHandlers(git:diff)
tool: 'codegraph explore --path ../../references/orca "registerFilesystemHandlers git diff local SSH exact source"'
verified_on: 2026-08-04
```

```yaml
fact: "Orca getStatus는 output-affecting options로 key를 만들고 동시에 들어온 동일 status read를 GitStatusReadLeaseOwner로 공유한다."
source: orca
sha: e08eba674c195596228834bf3c1ef4f94e6b118e
path: "src/main/git/status.ts:215"
symbol: getStatus
tool: 'codegraph explore --path ../../references/orca "getStatus GitStatusReadLeaseOwner exact source"'
verified_on: 2026-08-04
```

```yaml
fact: "Orca status lease는 각 consumer abort를 분리하고 live lease가 0이며 shared read가 미완료일 때만 shared AbortController를 중단한다."
source: orca
sha: e08eba674c195596228834bf3c1ef4f94e6b118e
path: "src/main/git/git-status-read-lease-owner.ts:17"
symbol: GitStatusReadLeaseOwner
tool: 'codegraph explore --path ../../references/orca "GitStatusReadLeaseOwner exact source"'
verified_on: 2026-08-04
```

```yaml
fact: "Orca Git read invalidation은 status lease, diff dedupe, line stats, submodule와 upstream caches를 mutation 전후 모두 비운다."
source: orca
sha: e08eba674c195596228834bf3c1ef4f94e6b118e
path: "src/main/git/status.ts:98"
symbol: invalidateGitReadCaches / runWithGitReadCacheInvalidation
tool: 'codegraph explore --path ../../references/orca "invalidateGitReadCaches mutation exact source"'
verified_on: 2026-08-04
```

```yaml
fact: "Orca GitStatusResult는 structured entries, conflict operation, head/branch/upstream과 entry-cap metadata(didHitLimit/statusLength)를 제공한다."
source: orca
sha: e08eba674c195596228834bf3c1ef4f94e6b118e
path: "src/shared/git-status-types.ts:55"
symbol: GitStatusResult
tool: 'codegraph explore --path ../../references/orca "GitStatusResult entry limit exact source"'
verified_on: 2026-08-04
```

```yaml
fact: "Orca push는 명시 push target 또는 configured target을 사용하고 없으면 origin HEAD를 --set-upstream하며 force는 --force-with-lease만 노출한다."
source: orca
sha: e08eba674c195596228834bf3c1ef4f94e6b118e
path: "src/main/git/remote.ts:179"
symbol: gitPush
tool: 'codegraph explore --path ../../references/orca "gitPush gitPull gitFetch exact source"'
verified_on: 2026-08-04
```

```yaml
fact: "Orca hosted remote parser는 GitHub/GitLab/Bitbucket의 shorthand, SCP-like, git/http/https/ssh URL만 인식하고 file/commit URL을 provider별로 만든다."
source: orca
sha: e08eba674c195596228834bf3c1ef4f94e6b118e
path: "src/main/git/hosted-remote-url.ts:17"
symbol: parseHostedRemote
tool: 'codegraph explore --path ../../references/orca "hosted-remote-url exact source"'
verified_on: 2026-08-04
notes: "file URL:104, commit URL:130"
```

## Herdr vs Orca 비교

| 관점 | Herdr | Orca |
|---|---|---|
| 핵심 목적 | workspace 문맥·sidebar 요약 | source-control 전체 UI/RPC |
| branch | symbolic HEAD, detached는 None | status branch + rename/base/compare flows |
| status | branch와 upstream ahead/behind | staged/unstaged/untracked/conflict/submodule/line stats |
| diff | 검증된 entrypoint 없음 | per-file staged/unstaged/HEAD + local/SSH |
| remote | upstream config 해석 | push/pull/fetch, push target, hosted links |
| 병렬 제어 | app refresh 1개 + repo job dedupe | request cancellation + lease/dedupe + bounded entries/caches |
| 실패 전략 | None/fallback snapshot/backoff | explicit provider/path errors + normalized Git error + abort |

## 사실과 추론

### 사실

- Herdr pinned SHA에서 file-level status/diff IPC 또는 commit/push surface는 이 조사 범위의 `src/workspace/git/`와 router anchors에 없다.
- Orca Git authority는 main process에 있고 preload는 IPC façade이며 renderer에 subprocess 권한이 없다.
- Orca의 status entry cap, read lease, cache invalidation은 서로 다른 방어층이다.

### 추론

- ADE 초기 범위가 workspace orchestration이면 Herdr 수준의 branch/ahead-behind부터 시작하고 full SCM은 단계적으로 추가할 수 있다.
- full SCM을 넣는다면 Orca처럼 host adapter 위의 동일 result schema가 로컬/SSH UI 분기를 줄인다.
- 동시성 제한은 단일 숫자 semaphore보다 "동일 read 공유 + cancel + entry cap + bounded cache"의 합성 정책이 적합하다.

## ADE 결정

| 결정 | 항목 | 이유 |
|---|---|---|
| Adopt | main/domain service가 Git authority 소유 | renderer 경로 신뢰·subprocess 실행 방지 |
| Adopt | local/WSL/SSH host adapter 공통 result schema | 원격 여부가 UI 의미론을 바꾸지 않게 함 |
| Adopt | identical status read lease + per-consumer cancellation | 중복 process 억제와 독립 취소 동시 달성 |
| Adopt | streamed status entry cap와 bounded cache | 대형 repo에서 memory/UI freeze 방지 |
| Adopt | mutation 전후 read cache invalidation | 진행 중 stale read의 재저장 차단 |
| Adapt | Herdr demand-driven branch/ahead-behind | ADE 화면이 요구하는 필드만 계산하는 query projection으로 일반화 |
| Adapt | hosted remote URL adapters | provider registry로 만들되 미지원 host는 null/fallback |
| Reject | Git stderr 문구만으로 destructive authority 결정 | locale/version 의존; Git 상태와 repo 귀속을 함께 검증해야 함 |
| Reject | renderer가 connectionId/path만으로 직접 provider 호출 | host ownership/authorized-root 검증 우회 |
| Defer | commit/push/PR 생성 UX | ADE product scope와 credential model 확정 후 |
| Defer | submodule 내부 mutation | parent worktree staging 권한과 별도 모델 필요 |

## 라이브 검증 트리거

- Git IPC channel, payload, status/conflict enum, provider method signature를 인용할 때.
- status entry limit, diff render limit, cache TTL/entry bound의 정확한 값을 사용할 때.
- porcelain v1/v2 parsing, quoted path, submodule, conflict semantics를 구현할 때.
- branch rename, remote selection, push target, force-with-lease 정책을 구현할 때.
- SSH relay capability/version fallback과 local/WSL command argv를 설명할 때.
- destructive discard/reset/clean 또는 commit/push를 ADE에 추가할 때.
- `sources.lock.yaml` SHA나 tracked reference diff가 변할 때.

## 알려진 갭

- 단일 registry의 [G-003](../known-gaps.md#g-003-원격호스트-수명주기-상세)을 따른다.

## 재사용 CodeGraph 질의

```text
codegraph explore --path ../../references/herdr "WorkspaceGitStatus WorkspaceGitStatusSnapshot GitStatusRefreshDemand refresh cache fingerprint"
codegraph explore --path ../../references/herdr "git_ahead_behind_between branch config upstream full ref retry_after"
codegraph explore --path ../../references/orca "registerFilesystemHandlers git:status git:diff local WSL SSH provider"
codegraph explore --path ../../references/orca "getStatus StatusPorcelainParser entry limit didHitLimit cancellation"
codegraph explore --path ../../references/orca "GitStatusReadLeaseOwner InFlightPromiseDedupe invalidateGitReadCaches"
codegraph explore --path ../../references/orca "gitPush gitPull gitFetch push target force-with-lease normalizeGitErrorMessage"
codegraph explore --path ../../references/orca "parseHostedRemote buildHostedRemoteFileUrl buildHostedRemoteCommitUrl"
codegraph explore --path ../../references/orca "branch rename probe upstream unique name failure recovery"
```
