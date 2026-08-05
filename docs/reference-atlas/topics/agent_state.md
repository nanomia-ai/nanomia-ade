---
id: agent_state
topics: [agent_state, hooks, detection, authority, dashboard, resume]
sources: [herdr, orca]
source_sha:
  herdr: "../sources.lock.yaml#sources.herdr.sha"
  orca: "../sources.lock.yaml#sources.orca.sha"
verified_on: 2026-08-04
status: verified
---

# Agent state dossier

## 실행 요약

- Herdr의 canonical agent state는 `TerminalState`; hook·screen·foreground process evidence를 한 terminal 안에서 중재한다.
- Herdr는 `Idle/Working/Blocked/Unknown`을 사용하고 full-lifecycle hook 권위를 agent/source allowlist로 제한한다.
- Orca main의 `AgentHookServer`가 hook 상태·authority·재생 snapshot을 소유하고 renderer store/dashboard는 투영한다.
- Orca wire state는 `working/blocked/waiting/done`; Herdr enum과 이름만으로 일대일 대응하면 안 된다.
- pane 이동은 두 제품 모두 physical runtime과 UI address의 분리를 요구하며 stale alias/sequence를 방어한다.
- unseen은 runtime state가 아니라 renderer의 acknowledgement timestamp projection이다.

## 도메인 소유권과 권위 경계

| 영역 | Herdr | Orca |
|---|---|---|
| canonical state owner | `src/terminal/state.rs:119::TerminalState` | `src/main/agent-hooks/server.ts::AgentHookServer`의 pane별 status/authority map |
| hook ingest | `set_hook_authority*`, metadata report + seq | shared listener가 payload를 정규화, main server가 ingest/persist/push |
| screen/process evidence | Rust detector가 foreground agent + live screen signal을 결합 | process recognition은 PTY 연결/foreground guard의 evidence; hook status와 동일 store owner가 아님 |
| UI projection | tab/workspace aggregate와 pane `seen` | renderer `agentStatusByPaneKey`, retained rows, dashboard snapshot, acknowledgement map |
| address/authority | durable `TerminalId`; session source/agent/ref | `paneKey=tabId:leafId`, live `ptyId`/runtime handle ownership 검증, bounded alias |

핵심 원칙은 **runtime owner와 UI projection을 분리**하는 것이다. dashboard card, dot, unseen, retained row가 원본 hook 상태를 소유하지 않으며, UI가 row를 dismiss해도 살아 있는 pane의 prompt/tool cache는 유지된다(E-O3).

## 사용자 가시 흐름

### Herdr: hook + screen + process 중재

1. foreground process 인식이 agent identity를 제시하고 screen scan이 visible idle/blocker/working evidence를 만든다.
2. `TerminalState`가 detected fallback과 hook authority를 합쳐 effective state/presentation을 계산한다.
3. full-lifecycle hook은 명시된 source/agent 조합만 authority가 되며 session ref와 sequence로 stale/owner conflict를 차단한다.
4. screen의 강한 live blocker는 단순 scrollback text와 구분되고, Working→plain Idle은 최대 700ms/3 confirmations 동안 흔들림을 억제한다.
5. effective transition은 pane/tab/workspace aggregate와 unseen 표시로 투영된다.

### Herdr: resume

1. persistence가 검증된 `AgentSessionRef`를 agent별 argv `AgentResumePlan`으로 만든다.
2. visible/derived pane geometry와 theme가 준비된 terminal만 candidate가 된다.
3. 같은 `TerminalId` runtime이 이미 있으면 중복 resume를 건너뛴다.
4. 새 shell spawn 후 argv를 shell command로 안전하게 encode하여 전송하고 성공한 runtime만 registry에 등록한다.
5. spawn 실패는 runtime identity를 지우고, input 실패는 runtime을 shutdown하며 pending plan은 성공 때만 제거한다.

### Orca: hook → renderer/dashboard

1. agent hook listener가 provider event를 bounded/normalized payload로 만들고 stable `paneKey`, launch token, connection metadata를 붙인다.
2. main `AgentHookServer`가 pane authority와 최신 status를 소유하고 live push와 startup snapshot을 같은 IPC shape로 내보낸다.
3. renderer는 live PTY/layout ownership을 검증한 뒤 pane-key 상태를 tab/sidebar/dashboard row로 투영한다.
4. dashboard는 sidebar와 같은 row builder를 사용하며 `stateStartedAt`보다 acknowledgement가 오래됐을 때만 unseen이다.
5. pane/tab가 사라져도 같은 run의 done row는 제한적으로 retain할 수 있지만 새 run timestamp가 오면 교체한다.

## 정상·실패·종료·복구 경로

| 경로 | Herdr | Orca |
|---|---|---|
| 정상 | process identity + screen evidence + 허용된 hook authority → effective transition | hook parse → main status/authority → IPC snapshot/push → renderer projection |
| 흔들림/중복 | hook seq, session owner/ref, suppressed replacement report; screen idle confirmation | launch/connection authority, pane alias, timestamp watermark, exact live PTY/layout routing |
| 실패 | invalid session ref/plan 거부; resume spawn/input 실패 시 identity clear 또는 shutdown | malformed paneKey/payload 무시; hook status 조회 오류는 IPC `state:'error'`; disconnected route 차단 |
| 종료 | process-exit가 matching hook authority를 clear한 뒤 state 재계산 | PTY teardown은 `clearPaneState`; 사용자 row dismiss는 `dropStatusEntry`로 cache 유지 |
| 복구 | pending resume plan은 runtime 부재와 geometry/theme 준비 후 재시도 | hydration 뒤 `getSnapshot`; SSH disconnect watermark가 이전 callback 재유입을 막고 reconnect 후 live routing 재확인 |

## 검증된 사실 (Evidence Cards)

### E-H1 — Herdr 상태 모델

```yaml
fact: "Herdr agent state enum은 Idle, Working, Blocked, Unknown이며 TerminalState가 detected state, hook authority, presentation을 함께 소유한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/detect/mod.rs:9"
symbol: "AgentState"
tool: 'codegraph explore --path ../../references/herdr "TerminalState HookAuthority EffectiveStateChange AgentMetadata"'
verified_on: 2026-08-04
notes: "TerminalState anchor는 src/terminal/state.rs:119."
```

### E-H2 — Herdr hook authority 범위

```yaml
fact: "full-lifecycle hook authority는 source/agent allowlist에 포함된 조합만 허용되고 HookAuthority는 source, label, state, timestamp, optional session ref를 보존한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/detect/mod.rs:283"
symbol: "full_lifecycle_hook_authority"
tool: 'codegraph explore --path ../../references/herdr "TerminalState HookAuthority hook screen process arbitration"'
verified_on: 2026-08-04
notes: "HookAuthority 정의는 src/terminal/state.rs:18."
```

### E-H3 — Herdr screen 안정화

```yaml
fact: "screen detection은 visible signal과 process-exit/agent-change를 별도 입력으로 두고 Working→plain Idle을 최대 700ms 또는 3 confirmation까지 보류한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/pane/agent_detection.rs:5"
symbol: "PendingIdleConfirmation::should_hold_working_to_idle"
tool: 'codegraph explore --path ../../references/herdr "screen detection process detection idle confirmation race protection"'
verified_on: 2026-08-04
notes: "visible blocker는 current screen의 강한 live signal로 취급된다."
```

### E-H4 — Herdr resume 중복/실패 보호

```yaml
fact: "pending resume는 같은 TerminalId runtime이 없을 때만 실행하고, spawn/input 성공 뒤에만 registry 등록과 pending-plan 제거를 수행한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/app/agent_resume.rs:43"
symbol: "App::start_pending_agent_resumes"
tool: 'codegraph explore --path ../../references/herdr "start_pending_agent_resumes start_pending_agent_resume exact source"'
verified_on: 2026-08-04
notes: "spawn 실패 identity clear :250-261, input 실패 shutdown :267-276, commit :279-283."
```

### E-H5 — Herdr resume ref 검증

```yaml
fact: "AgentSessionRef는 Id 또는 Path이며 공식 source/agent만 report에서 resume ref를 만들고 agent별 plan은 argv vector로 유지된다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/agent_resume.rs:8"
symbol: "AgentSessionRef"
tool: 'codegraph explore --path ../../references/herdr "AgentSessionRef AgentResumePlan plan validation"'
verified_on: 2026-08-04
notes: "shell text가 아니라 argv data로 plan을 만든다; plan 정의 :22."
```

### E-O1 — Orca hook wire state와 main owner

```yaml
fact: "Orca hook wire state는 working, blocked, waiting, done이며 main AgentHookServer가 pane별 latest status와 authority evidence를 소유한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/shared/agent-status-types.ts:16"
symbol: "AgentStatusState"
tool: 'codegraph explore --path ../../references/orca "AgentHookServer ingest getStatusSnapshot state ownership"'
verified_on: 2026-08-04
notes: "renderer는 이 wire 상태의 consumer/projection이다."
```

### E-O2 — Orca startup snapshot/live parity

```yaml
fact: "renderer는 hydration 후 main snapshot을 pull하고 main은 live push와 같은 enrichment/IPC payload shape를 사용해 startup status 손실을 막는다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/main/ipc/agent-hooks.ts:112"
symbol: "registerAgentHookHandlers"
tool: 'codegraph explore --path ../../references/orca "registerAgentHookHandlers dashboard projection authority"'
verified_on: 2026-08-04
notes: "re-registration 전에 handlers/listeners를 제거한다(:49-79)."
```

### E-O3 — Orca dismiss와 teardown 구분

```yaml
fact: "dropStatusEntry는 status row만 삭제하고 authority/prompt/tool cache는 보존하지만 clearPaneState는 PTY teardown용으로 cache와 authority를 함께 정리한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/main/agent-hooks/server.ts:2105"
symbol: "AgentHookServer::dropStatusEntry"
tool: 'codegraph explore --path ../../references/orca "AgentHookServer dropStatusEntry clearPaneState"'
verified_on: 2026-08-04
notes: "clearPaneState anchor :2270."
```

### E-O4 — Orca pane authority 이동

```yaml
fact: "renderer pane authority alias는 physical pane에서 current owner로 한 hop에 재지정되고 512개로 제한되며 teardown/tab purge에서 retire된다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/renderer/src/store/slices/agent-pane-authority.ts:8"
symbol: "transferAgentPaneAuthorityAlias"
tool: 'codegraph explore --path ../../references/orca "agent pane authority IPC ownership alias transfer"'
verified_on: 2026-08-04
notes: "main transfer는 live ptyId 또는 remote runtime handle ownership을 별도 확인한다."
```

### E-O5 — Orca process recognition의 역할

```yaml
fact: "process recognition은 executable normalization과 interpreter entrypoint 검사를 수행하고 기본적으로 headless one-shot agent command를 TUI recognition에서 제외한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/shared/agent-process-recognition.ts:278"
symbol: "recognizeAgentProcessFromCommandLine"
tool: 'codegraph explore --path ../../references/orca "recognizeAgentProcess recognizeAgentProcessFromCommandLine"'
verified_on: 2026-08-04
notes: "generic interpreter 이름만으로 agent를 단정하지 않고 exact package/script marker를 검사한다."
```

### E-O6 — Orca dashboard/unseen projection

```yaml
fact: "dashboard는 sidebar와 같은 worktree row machinery를 사용하며 unseen은 acknowledgement timestamp가 stateStartedAt보다 이전일 때 계산된다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/renderer/src/components/dashboard/build-dashboard-snapshot.ts:119"
symbol: "buildDashboardSnapshot"
tool: 'codegraph explore --path ../../references/orca "buildDashboardSnapshot retained unseen acknowledgement"'
verified_on: 2026-08-04
notes: "title-derived synthetic row는 unseen/대화 내용에서 제외하고 live ptyId만 preview에 노출한다(:252-269, :316-320)."
```

### E-O7 — Orca 연결 경쟁 보호

```yaml
fact: "agent status routing은 paneKey layout과 live ptyId의 exact binding을 요구하고, 끊긴 SSH 또는 transient-clear된 connection의 old callback을 거부한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/renderer/src/lib/agent-status-connection-ownership.ts:66"
symbol: "resolveLiveAgentStatusConnectionRouting"
tool: 'codegraph explore --path ../../references/orca "AgentHookServer stale connection authority routing"'
verified_on: 2026-08-04
notes: "main disconnect는 timestamp watermark를 cutoff보다 높여 batch clear 후 stale event 재진입을 막는다."
```

## Herdr 대 Orca

- 공통: hook은 무조건 최상위 권위가 아니다. 현재 foreground/runtime owner와 session/launch identity가 맞아야 한다.
- 공통: UI 주소가 이동할 수 있으므로 physical runtime identity와 pane/tab projection 사이에 명시적 alias/binding 검증이 있다.
- 차이: Herdr는 screen signal을 canonical terminal state arbitration 안에 직접 포함한다. Orca는 hook server가 canonical status를 소유하고 process recognition은 연결·fallback guard에 더 가깝다.
- 차이: `Blocked`와 `blocked`는 유사하지만 Herdr `Idle/Unknown`과 Orca `waiting/done`은 의미·전이 조건이 다르다.
- 차이: Herdr `seen` aggregate와 Orca acknowledgement timestamp는 모두 attention projection이지만 동일 schema가 아니다.

## 사실과 추론

- **사실:** 위 cards의 enum, owner, alias bounds, transition guards, dashboard unseen 산식은 잠금 SHA에서 확인됐다.
- **추론:** ADE는 canonical runtime state와 `unseen/retained/bucket` 같은 view state를 별도 저장소/selector로 분리해야 한다.
- **추론:** ADE가 screen detection을 채택하더라도 hook state를 단순 override하지 말고 evidence freshness·foreground ownership·visible blocker 강도를 함께 중재해야 한다.

## ADE 결정

| 결정 | 항목 | 이유 |
|---|---|---|
| Adopt | canonical agent runtime owner와 UI projection 분리 | dashboard/side effects가 원본 상태를 오염시키지 않는다. |
| Adopt | stable pane identity + live PTY/terminal binding check | detach/split/reconnect stale event를 막는다. |
| Adopt | hook sequence/launch/session authority와 bounded alias | late report 및 pane 이동 race를 제한한다. |
| Adapt | state vocabulary | ADE product semantics에 맞춰 canonical states와 provider mapping table을 별도 정의한다. |
| Adapt | screen/process fallback | 강한 visible signal과 foreground evidence만 쓰고 debounce/freshness를 측정한다. |
| Adapt | resume plan | argv-data, dedupe key, success-after-commit을 유지하되 지원 provider를 좁게 시작한다. |
| Reject | process name만으로 busy/idle 단정 | wrapper/interpreter/headless command 오탐이 크다. |
| Reject | unseen을 canonical agent state에 저장 | acknowledgement는 사용자/UI별 projection이다. |
| Defer | retained done rows와 subagent dashboard | ADE dashboard/retention 요구가 확정되지 않았다. |

## 라이브 검증 트리거

- state enum, hook event 이름, payload field, IPC channel을 코드/API에 그대로 인용할 때.
- hook vs screen/process 우선순위나 TTL/sequence 규칙을 구현할 때.
- pane detach/reattach, remote runtime, SSH reconnect authority를 변경할 때.
- resume 지원 agent의 argv, session id/path validation, dedupe semantics를 추가할 때.
- `sources.lock.yaml` SHA 변경 또는 reference tracked diff 발생 시.

## 알려진 갭

- 단일 registry의 [G-008](../known-gaps.md#g-008-agent-state-세부-전이)을 따른다.

## 재사용 CodeGraph 질의

```text
codegraph explore --path ../../references/herdr "TerminalState HookAuthority set_hook_authority_at EffectiveStateChange"
codegraph explore --path ../../references/herdr "screen detection process detection PendingIdleConfirmation visible blocker"
codegraph explore --path ../../references/herdr "AgentSessionRef AgentResumePlan start_pending_agent_resumes failure shutdown"
codegraph explore --path ../../references/orca "AgentHookServer ingest clearPaneState dropStatusEntry authority launchToken"
codegraph explore --path ../../references/orca "recognizeAgentProcessFromCommandLine interpreter headless one-shot"
codegraph explore --path ../../references/orca "buildDashboardSnapshot retained unseen acknowledgement pane authority"
```
