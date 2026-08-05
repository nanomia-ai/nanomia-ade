---
id: ipc_events
topics: [ipc_events, events, subscriptions, request_response]
sources: [herdr, orca]
source_sha:
  herdr: "../sources.lock.yaml#sources.herdr.sha"
  orca: "../sources.lock.yaml#sources.orca.sha"
verified_on: 2026-08-04
status: verified
---

# IPC and events dossier

## 실행 요약

- Herdr 외부 API는 local socket 위 newline-delimited JSON request/response다.
- Herdr `Request`는 id와 tagged `Method`를 가지며 UI 변경 요청은 app channel로 전달된다.
- 초기 요청은 1 MiB/5초, app 응답과 stream write는 각각 5초로 제한된다.
- Herdr `EventHub`는 단조 sequence와 최근 512개 event를 보관하는 polling log다.
- subscribe는 연결 수명 동안 event를 쓰고, wait는 timeout·disconnect·server shutdown을 관찰한다.
- Herdr의 별도 render wire protocol은 version 19와 기본 2 MiB frame 상한을 가진다.
- Orca는 Electron main의 `ipcMain.handle`, preload의 typed facade, renderer consumer를 분리한다.
- preload callback API는 listener를 감싸고 unsubscribe에서 정확한 listener를 제거한다.
- Orca streaming IPC는 구독 id, 단일 dispatcher, bounded queue, ack/resync로 backpressure를 다룬다.
- 사용자 제공 프로젝트 문맥의 ADE(Tauri + Rust core)는 Electron 채널을 모방하지 말고 typed command/event envelope와 명시적 취소·ack를 설계해야 한다. 이는 reference-source 사실이 아니라 ADE 권고다.

## 범위와 도메인 소유권

| 경계 | Herdr | Orca | ADE 프로젝트 권고 |
|---|---|---|---|
| 외부 request/response | Rust server thread + app channel | Electron main `ipcMain.handle` | Rust command registry |
| 클라이언트 facade | Rust `ApiClient` | isolated preload `PreloadApi` | generated TypeScript client |
| UI consumer | TUI app state | React renderer | WebView store는 projection |
| event retention | `EventHub` 512개 | 기능별 main emitter/stream queue | topic별 bounded ring + cursor |
| subscription lifetime | socket 연결/서버 running | unsubscribe closure, WebContents/dispatcher lifetime | abort handle + owner window id |
| live PTY output | 별도 binary render wire | main/daemon → preload → renderer, ack/resync | bounded binary stream + credits |

## 사용자에게 보이는 흐름

| 경로 | 정상 | 실패/종료/복구 |
|---|---|---|
| Herdr 요청 | client connect → JSON line → method dispatch → app 응답 → JSON line | 초과/timeout/parse 오류는 error/connection 종료; server handle drop은 running false와 socket 정리 |
| Herdr subscribe | subscriptions 등록 → sequence 이후 event 필터 → socket stream | client disconnect/server stop 시 loop 종료; 512개보다 뒤처진 event는 이미 탈락 가능 |
| Herdr wait | 현재 sequence 이후 match를 polling → 첫 일치 응답 | timeout은 timeout 결과, disconnect/shutdown은 대기 중단 |
| Orca invoke | renderer → `window.api.*` → preload invoke → main handler → Promise | handler throw/reject가 Promise 오류로 귀환; relaunch cleanup 실패는 이름만 로그 후 계속 |
| Orca event | main `webContents.send` → preload listener → renderer callback | unsubscribe가 listener 제거; destroyed contents는 stream dispose |
| Orca stream | batch → in-flight credit → renderer ack | pending 초과 시 drop+authoritative resync; reconnect 시 queue 폐기 후 snapshot |

## 검증된 사실 (Evidence Cards)

### Herdr

```yaml
fact: "Herdr ApiClient는 local socket에 Request JSON과 newline을 쓰고 한 줄 JSON response를 읽는다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/api/client.rs:31"
symbol: "ApiClient.request_value, write_request, read_json_line"
tool: 'codegraph explore --path ../../references/herdr "src/api/client.rs ApiClient request_value write_request read_json_line"'
verified_on: 2026-08-04
notes: "timeout variant는 send/recv timeout을 best-effort로 설정한다; 빈 응답은 EmptyResponse다."
```

```yaml
fact: "Herdr API 요청은 Request{id, method}이며 UI 변경 요청은 unbounded app request channel로 전달된다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/api/mod.rs:82"
symbol: "request_changes_ui, ApiRequestMessage, ApiRequestSender"
tool: 'codegraph explore --path ../../references/herdr "src/api/schema.rs Request Method src/api/mod.rs ApiRequestMessage"'
verified_on: 2026-08-04
notes: "ApiRequestSender는 tokio mpsc::UnboundedSender이므로 app-request backpressure는 별도 상한이 없다."
```

```yaml
fact: "Herdr API server는 초기 요청 1 MiB, 초기 read 5초, app 응답 5초, stream write 5초 제한을 둔다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/api/server.rs:28"
symbol: "MAX_INITIAL_REQUEST_BYTES, INITIAL_REQUEST_TIMEOUT, APP_RESPONSE_TIMEOUT, STREAM_WRITE_TIMEOUT"
tool: 'codegraph explore --path ../../references/herdr "src/api/server.rs ServerHandle accept loop request response shutdown socket permissions connection bounds"'
verified_on: 2026-08-04
notes: "Unix socket permission은 0600이며 connection마다 thread를 만든다."
```

```yaml
fact: "Herdr ServerHandle drop은 running을 false로 바꾸고 자신이 만든 socket identity가 맞을 때만 socket 파일을 제거한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/api/server.rs:35"
symbol: "ServerHandle, Drop"
tool: 'codegraph explore --path ../../references/herdr "src/api/server.rs ServerHandle accept loop request response shutdown socket permissions connection bounds"'
verified_on: 2026-08-04
notes: "accept된 연결은 cloned running flag를 관찰한다."
```

```yaml
fact: "Herdr EventHub는 sequence를 증가시키며 최근 512개 event만 보관하고, lock 실패 시 push/read를 조용히 포기한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/api/event_hub.rs:1"
symbol: "EventHub.push, EventHub.events_after"
tool: 'codegraph explore --path ../../references/herdr "EventHub subscribe publish wait bounds broadcast lagged src/api/event_hub.rs"'
verified_on: 2026-08-04
notes: "cursor gap 오류를 명시적으로 반환하지 않으므로 512개 이상 뒤처짐은 소비자가 직접 감지할 정보가 없다."
```

```yaml
fact: "Herdr subscription schema는 dot-name tagged variants를 사용하고 pane output/status/scroll 조건을 포함한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/api/schema/events.rs:11"
symbol: "EventsSubscribeParams, Subscription, EventEnvelope"
tool: 'codegraph explore --path ../../references/herdr "subscribe_response subscription_stream write_subscription_event EventSubscribeParams EventUnsubscribeParams"'
verified_on: 2026-08-04
notes: "EventEnvelope은 EventKind와 EventData를 담고 kind의 wire name은 snake_case다."
```

#### H7 — subscription stream

```yaml
fact: "Herdr events.subscribe는 모든 subscription을 먼저 구성하고 시작 응답을 보낸 뒤, 연결/서버가 살아 있는 동안 각 subscription을 polling해 JSON line으로 전송한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/api/server.rs:649"
symbol: "stream_subscriptions"
tool: 'codegraph explore --path ../../references/herdr "handle_events_subscribe ActiveSubscription::new subscription.poll"'
verified_on: 2026-08-04
notes: "연결 종료 오류는 정상 종료로 취급하고 각 loop는 CONNECTION_POLL_INTERVAL 뒤 반복한다."
```

```yaml
fact: "Herdr event wait는 요청 timeout으로 deadline을 만들고 EventHub sequence 이후의 일치 event를 기다리며 stream/running 상태를 함께 관찰한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/api/wait.rs:661"
symbol: "wait_for_event"
tool: 'codegraph explore --path ../../references/herdr "wait_for_event EventWaitParams EVENT_WAIT_POLL MAX_WAIT_TIMEOUT"'
verified_on: 2026-08-04
notes: "poll interval은 src/api/server.rs:29의 CONNECTION_POLL_INTERVAL을 공유한다."
```

```yaml
fact: "Herdr render wire protocol은 incompatible 변경 시 증가하는 version 19와 기본 frame payload 2 MiB 상한을 가진다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/protocol/wire.rs:15"
symbol: "PROTOCOL_VERSION, MAX_FRAME_SIZE"
tool: 'codegraph explore --path ../../references/herdr "src/protocol/wire.rs Frame encoder decoder bounds"'
verified_on: 2026-08-04
notes: "Kitty graphics에는 별도 더 큰 server-to-client cap이 있으므로 2 MiB를 모든 frame에 일반화하지 않는다."
```

### Orca

```yaml
fact: "Orca preload는 contextBridge로 `api` facade를 노출하고 각 namespace를 PreloadApi 타입으로 검사한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/preload/index.ts:470"
symbol: "api, contextBridge.exposeInMainWorld"
tool: 'codegraph explore --path ../../references/orca "contextBridge.exposeInMainWorld window.api src/preload/index.ts PreloadApi"'
verified_on: 2026-08-04
notes: "실제 expose는 src/preload/index.ts:4816-4820이다. renderer에 ipcRenderer 자체를 노출하지 않는다."
```

```yaml
fact: "Orca PreloadApi는 renderer가 사용하는 invoke와 event callback의 TypeScript 계약을 한 타입에 모은다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/preload/api-types.ts:1139"
symbol: "PreloadApi"
tool: 'codegraph explore --path ../../references/orca "src/preload/api-types.ts PreloadApi typed invoke events subscriptions cleanup"'
verified_on: 2026-08-04
notes: "예: repos.onChanged, agentStatus snapshot/events, runtime APIs가 facade에 포함된다."
```

```yaml
fact: "Orca preload event API는 내부 listener를 등록하고 반환한 closure에서 동일 listener를 removeListener한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/preload/index.ts:608"
symbol: "plugins.onChanged (대표 패턴)"
tool: 'codegraph explore --path ../../references/orca "src/preload/index.ts contextBridge exposeInMainWorld ipcRenderer invoke on removeListener API contract"'
verified_on: 2026-08-04
notes: "동일 패턴은 repos/worktrees/pty/agentStatus 등 다수 namespace에 반복된다."
```

```yaml
fact: "Orca registerAppHandlers는 main에서 app 채널을 등록하고 renderer shutdown checkpoint handler를 먼저 등록한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/main/ipc/app.ts:243"
symbol: "registerAppHandlers"
tool: 'codegraph explore --path ../../references/orca "registerAppHandlers"'
verified_on: 2026-08-04
notes: "app:restart는 정상 quit pipeline, app:relaunch는 exit 경로를 쓰며 둘 다 pre-relaunch cleanup을 시도한다."
```

```yaml
fact: "Orca runtime environment subscription은 ipc instance당 listener 하나와 subscriptionId별 callback map을 사용한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/preload/runtime-environment-subscriptions.ts:41"
symbol: "getOrCreateDispatcher, subscribeRuntimeEnvironmentFromPreload"
tool: 'codegraph explore --path ../../references/orca "src/preload/index.ts contextBridge exposeInMainWorld ipcRenderer invoke on removeListener API contract"'
verified_on: 2026-08-04
notes: "close는 callback 전에 map에서 제거, error는 reconnect를 위해 non-terminal, unsubscribe는 main에 명시 invoke한다."
```

```yaml
fact: "Orca terminal preview stream은 64 KiB batch, 512 KiB in-flight, 256 KiB pending/initial 상한과 ack 기반 drain을 사용한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/main/ipc/terminal-preview-output-stream.ts:5"
symbol: "TerminalPreviewOutputStream"
tool: 'codegraph explore --path ../../references/orca "TerminalPreviewOutputStream ack resync pending inFlight bounds"'
verified_on: 2026-08-04
notes: "pending 초과는 queue를 버리고 resync를 예약하며 destroyed WebContents/send 예외는 stream dispose로 수렴한다."
```

```yaml
fact: "Orca agent-status IPC enrichment은 main runtime에서 paneKey의 terminal handle/orchestration context를 조회하고 drop tab id를 길이 160과 terminal id 규칙으로 검증한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/main/ipc/agent-status-ipc-boundary.ts:10"
symbol: "enrichAgentStatusIpcPayload, isValidAgentStatusDropTabId"
tool: 'codegraph explore --path ../../references/orca "AgentStatusIpcBoundary agent-status-ipc-boundary"'
verified_on: 2026-08-04
notes: "runtime enrichment은 main 소유이고 renderer 입력을 그대로 신뢰하지 않는다."
```

## Herdr와 Orca 비교

| 관점 | Herdr | Orca |
|---|---|---|
| transport | local socket NDJSON + 별도 binary wire | Electron IPC + daemon/runtime transports |
| 계약 | serde/schemars `Request/Method` | `PreloadApi` TS facade + main handlers |
| event model | 512-entry cursor log | feature별 push/listener/stream dispatcher |
| backpressure | initial request/frame cap, timeout; app channel은 unbounded | stream별 byte credits, queue cap, ack/resync |
| lifecycle | socket/ServerHandle running flag | WebContents, unsubscribe closure, dispatcher map |
| shutdown | server handle drop/socket ownership check | renderer checkpoint + normal quit/relaunch cleanup |
| recovery | 재접속 후 새 cursor/query | close/error/reconnect 구분, authoritative resync |

## 사실과 추론

### 검증된 사실

- 위 카드의 채널명, symbol, timeout/byte 상한, listener 해제 동작은 잠금 SHA에서 확인했다.
- Herdr의 API socket과 render wire는 서로 다른 프로토콜 표면이다.
- Orca renderer는 main API를 직접 소유하지 않고 preload facade를 통해 호출한다.

### 설계 추론

- Herdr EventHub의 512개 ring은 작은 제어 event에는 적합하지만 고빈도 terminal byte stream에는 부적합하다.
- Orca의 기능별 IPC는 강력하지만 채널 문자열과 타입 정의가 멀어질 수 있어 ADE는 schema generation이 유리하다.
- Tauri의 기본 event emit만으로 large stream을 구현하면 ack/credit 요구가 자동으로 충족되지 않으므로 별도 flow-control 계약이 필요하다.

## ADE 결정

| 결정 | 판정 | 이유 |
|---|---|---|
| request id + tagged method + typed result/error envelope | Adopt | 관찰성·상관관계·schema 검증이 쉽다. |
| generated Rust/TypeScript contract | Adopt | Electron의 수동 facade/handler drift를 줄인다. |
| event sequence + bounded retention | Adapt | cursor gap을 명시적 `resync_required`로 반환한다. |
| subscription handle에 unsubscribe/Abort 포함 | Adopt | renderer unmount와 window shutdown에서 누수를 막는다. |
| terminal stream byte credit/ack/resync | Adopt | large stream backpressure를 명시한다. |
| inbound command queue의 bounded admission + 명시적 overload error | Adapt | 관찰된 unbounded app channel을 복제하지 않는다. 정확한 예산은 G-007에서 결정한다. |
| 모든 event를 하나의 unbounded channel에 전송 | Reject | 느린 consumer가 전체 앱을 압박한다. |
| Electron channel 이름/Tauri API 일대일 복제 | Reject | process model과 권한 경계가 다르다. |
| plugin/remote 외부 RPC를 초기 core IPC와 통합 | Defer | auth/capability/versioning 요구가 별도다. |

## ADE 권고 (프로젝트 문맥)

1. Rust command handler는 `CommandEnvelope { id, version, method, payload }`를 검증하고 typed error를 반환한다.
2. WebView별 subscription registry를 Rust가 소유하고 창 종료 시 일괄 취소한다.
3. control event는 bounded sequence ring, terminal output은 별도 binary stream/credit protocol로 분리한다.
4. consumer가 retention cursor보다 뒤처지면 침묵 유실 대신 `resync_required { earliest, latest }`를 보낸다.
5. shutdown 순서의 단일 정본은 [`concept-map.md`](../concept-map.md)의 공통 설계 축을 따른다.
6. secret/capability는 payload가 아니라 main-owned opaque handle과 allowlist로 검사한다.

## 라이브 검증 트리거

- 채널/command/event 이름과 payload 필드를 공개 계약으로 인용할 때.
- timeout, frame, queue, retention 상한을 제품 값으로 채택할 때.
- subscription close/error/reconnect 순서를 구현할 때.
- renderer sender identity, window ownership, plugin/remote 권한을 설명할 때.
- app shutdown/relaunch 중 checkpoint와 PTY teardown의 정확한 순서를 변경할 때.

## 알려진 갭

- 단일 registry의 [G-004](../known-gaps.md#g-004-persistence와-event-세부-전이)와
  [G-007](../known-gaps.md#g-007-inbound-command-queue-예산)을 따른다.

## 재사용 CodeGraph 질의

```bash
codegraph explore --path ../../references/herdr "ApiClient Request Method handle_connection"
codegraph explore --path ../../references/herdr "EventHub events_after subscriptions wait_for_event"
codegraph explore --path ../../references/herdr "MAX_INITIAL_REQUEST_BYTES APP_RESPONSE_TIMEOUT STREAM_WRITE_TIMEOUT"
codegraph explore --path ../../references/herdr "PROTOCOL_VERSION MAX_FRAME_SIZE ClientMessage ServerMessage"
codegraph explore --path ../../references/orca "registerAppHandlers PreloadApi contextBridge.exposeInMainWorld"
codegraph explore --path ../../references/orca "subscribeRuntimeEnvironmentFromPreload releaseSubscription"
codegraph explore --path ../../references/orca "TerminalPreviewOutputStream acknowledge requestResync"
codegraph explore --path ../../references/orca "enrichAgentStatusIpcPayload isValidAgentStatusDropTabId"
```
