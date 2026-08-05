---
id: shortcuts
topics: [shortcuts, input, keybinding, keyboard-protocol]
sources: [herdr, orca]
source_sha:
  herdr: "../sources.lock.yaml#sources.herdr.sha"
  orca: "../sources.lock.yaml#sources.orca.sha"
verified_on: 2026-08-04
status: verified
---

# Shortcuts / 키 입력

## 실행 요약

- Herdr는 Rust TUI의 호스트 바이트를 프레이밍한 뒤 Kitty → modifyOtherKeys → legacy 순으로 `TerminalKey`로 해석한다.
- Herdr의 키 정체성은 Windows 물리 키가 있으면 physical, 그 밖에는 semantic이며, PTY 출력은 pane별 협상 프로토콜을 따른다.
- Herdr 키맵은 설정을 파싱·정규화하고 direct/prefix 충돌을 별도 registry에서 검사한 뒤 탐색 액션으로 디스패치한다.
- Orca는 shared TypeScript registry가 기본값·override·플랫폼 치환·terminal 정책·충돌 정체성을 소유한다.
- Orca main은 파일 변경 IPC를 소유하고, renderer는 현재 override를 사용해 같은 registry로 매칭과 표시를 수행한다.
- 두 제품 모두 “키 표현 → 컨텍스트 매칭 → 명령 실행”은 공유하지만, TUI 바이트 프로토콜과 Electron/DOM 이벤트는 직접 대응하지 않는다.

## 범위와 도메인 소유권

| 개념 | Herdr (Rust TUI) | Orca (Electron + TypeScript) |
|---|---|---|
| 원시 입력/정체성 | `raw_input.rs`, `input/model.rs` | renderer `KeyboardEvent`/합성 double-tap 입력 |
| 규약/매칭 | `input/parse.rs`, `input/encode.rs`, `config/keybinds.rs` | `shared/keybindings.ts` |
| 설정 저장/변경 | `Config::validated_keybinds` | main `KeybindingService` + `ipc/keybindings.ts` |
| 실행 | `app/input/navigate.rs` | renderer `App.tsx::dispatchShortcutInput` |
| 사용자 표시 | TUI 액션/도움말 label | renderer `useShortcutLabel` |

Electron 고유의 main IPC와 React hook은 Orca 구현 경계다. `TerminalKey`, Kitty/modifyOtherKeys, raw escape framing은 Herdr 상호작용 계층이며 Tauri API가 아니다.

## 사용자 가시 흐름

| 경로 | Herdr | Orca |
|---|---|---|
| 정상 | bytes → `RawInputFramer` → `TerminalKey` → direct/prefix binding → `NavigateAction` 또는 PTY 인코딩 | `keydown`/double-tap → context 판별 → shared matcher → renderer command/store action |
| 실패 | 미지원 escape는 `Unsupported`; 잘못된 설정은 fallback/diagnostic; PTY encoder 오류는 `Result::Err` | 알 수 없는 action/잘못된 binding은 불일치 또는 제거; 파일 open 오류는 IPC rejection |
| 종료 | 불완전 입력은 timeout 정책으로 flush/discard되고 terminal runtime 종료가 이후 쓰기를 차단한다 | effect cleanup이 keydown/keyup/blur listener와 command dispatcher를 해제한다 |
| 복구 | split된 escape/host reply를 buffer에 유지하고, lone Escape는 timeout 뒤 키로 방출한다 | blur 시 double-tap detector를 reset하고, reload/change broadcast로 renderer snapshot을 재동기화한다 |

## 검증된 사실 (Evidence Cards)

### S-H1 — raw framing과 파서 우선순위

```yaml
fact: "Herdr는 raw chunk를 이벤트로 프레이밍하고, 키 시퀀스를 Kitty, modifyOtherKeys, legacy 순으로 파싱하며 완성됐지만 지원하지 않는 escape 시퀀스를 Unsupported로 소비한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/raw_input.rs:127; src/raw_input.rs:152; src/raw_input.rs:188; src/raw_input.rs:825; src/input/parse.rs:6"
symbol: "RawInputEvent; RawInputFramer; parse_terminal_key_sequence"
tool: 'codegraph explore --path ../../references/herdr "src/input/parse.rs parse raw terminal input exact source and call paths"'
verified_on: 2026-08-04
notes: "불완전 control string은 보존되고, orphaned tail은 제한 후 폐기된다(src/raw_input.rs:290)."
```

### S-H2 — 키 정체성과 이벤트 보존

```yaml
fact: "TerminalKey는 code/modifiers/kind/repeat/shifted/generated text와 입력 source를 보존하고, Windows physical id가 있을 때만 KeyIdentity::Physical을 사용하며 나머지는 Semantic(code)를 사용한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/input/model.rs:39; src/input/model.rs:69; src/input/model.rs:130; src/input/model.rs:135; src/input/model.rs:164"
symbol: "KeyIdentity; TerminalKey; TerminalKey::identity"
tool: 'codegraph explore --path ../../references/herdr "shortcuts dossier: trace raw input parsing through TerminalKey KeyIdentity KeyboardProtocol ModifyOtherKeysMode encode config keymaps actions"'
verified_on: 2026-08-04
notes: "physical/semantic 구분은 Windows console record 유무에 따른다."
```

### S-H3 — 자식 PTY 키보드 프로토콜

```yaml
fact: "Herdr는 Legacy 또는 Kitty(flags) 프로토콜을 표현하고, report-event-types가 없는 release는 빈 바이트로 억제하며 generated text, CSI-u, text, legacy 순서로 조건부 인코딩한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/input/model.rs:226; src/input/model.rs:240; src/input/model.rs:275; src/input/encode.rs:18"
symbol: "ModifyOtherKeysMode; host_modify_other_keys_mode; KeyboardProtocol; encode_terminal_key"
tool: 'codegraph explore --path ../../references/herdr "src/input/encode.rs encode TerminalKey KeyboardProtocol exact source failure handling"'
verified_on: 2026-08-04
notes: "host modifyOtherKeys 선택은 tmux/WezTerm/Alacritty 환경 검사이며 pane의 자식 프로토콜과 혼동하지 않는다."
```

### S-H4 — 키맵 검증과 액션 실행

```yaml
fact: "Herdr Config는 prefix 기본값 Ctrl+B를 포함해 binding을 정규화하고 direct/prefix registry로 충돌을 추적하며, prefix/navigate handler는 custom command·indexed action·NavigateAction을 순서대로 실행한다."
source: herdr
sha: "eacea2daf0b72973173b728936b27478374f2cd2"
path: "src/config/keybinds.rs:410; src/config/keybinds.rs:434; src/config/keybinds.rs:1201; src/app/input/navigate.rs:60; src/app/input/navigate.rs:127; src/app/input/navigate.rs:1333"
symbol: "Config::validated_keybinds; parse_key_combo; App::handle_prefix_key; App::handle_navigate_key; NavigateAction"
tool: 'codegraph explore --path ../../references/herdr "src/config/keybinds.rs Keybinds validated_keybinds parse_key_combo defaults conflicts exact source"'
verified_on: 2026-08-04
notes: "잘못된 prefix는 fallback+diagnostic, 잘못된 optional binding은 비활성화될 수 있다(src/config.rs:90)."
```

### S-O1 — shared registry, 플랫폼, terminal 정책

```yaml
fact: "Orca shared registry는 action 정의에서 플랫폼별 기본값 또는 정규화된 override를 선택하고, Mod를 macOS Meta/그 외 Control로 해석하며 terminal-first에서는 terminal 허용 action만 활성화한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/shared/keybindings.ts:202; src/shared/keybindings.ts:1815; src/shared/keybindings.ts:1861; src/shared/keybindings.ts:1875; src/shared/keybindings.ts:1889"
symbol: "KEYBINDING_DEFINITIONS; getEffectiveKeybindingsForAction; keybindingIsActiveInContext"
tool: 'codegraph explore --path ../../references/orca "src/shared/keybindings.ts KEYBINDING_ACTIONS matchKeybinding formatKeybinding exact source"'
verified_on: 2026-08-04
notes: "기본 terminal 정책은 orca-first다."
```

### S-O2 — 입력 매칭과 충돌 정체성

```yaml
fact: "Orca는 modifier 상태와 logical/physical key fallback 또는 synthetic double-tap을 매칭하고, 플랫폼 해석 뒤의 conflict identity로 action 충돌을 찾는다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/shared/keybindings.ts:1916; src/shared/keybindings.ts:2070; src/shared/keybindings.ts:2112; src/shared/keybindings.ts:2135; src/shared/keybindings.ts:2253"
symbol: "keybindingMatchesInput; getKeybindingConflictIdentity; keybindingMatchesAction; findKeybindingActionsForBinding"
tool: 'codegraph explore --path ../../references/orca "src/shared/keybindings.ts KEYBINDING_ACTIONS matchKeybinding formatKeybinding exact source"'
verified_on: 2026-08-04
notes: "macOS Option 조합은 logical key가 없을 때 physical code fallback을 쓴다."
```

### S-O3 — main IPC와 renderer 표시/실행

```yaml
fact: "Orca main은 get/ensureFile/setAction/reload/openFile/revealFile IPC를 등록하고 변경 snapshot을 window에 broadcast하며, renderer hook과 App dispatcher는 같은 effective binding을 각각 label과 command 실행에 사용한다."
source: orca
sha: "e08eba674c195596228834bf3c1ef4f94e6b118e"
path: "src/main/ipc/keybindings.ts:7; src/main/ipc/keybindings.ts:16; src/renderer/src/hooks/useShortcutLabel.ts:39; src/renderer/src/App.tsx:1759; src/renderer/src/App.tsx:1982"
symbol: "registerKeybindingHandlers; useShortcutLabel; App::dispatchShortcutInput"
tool: 'codegraph explore --path ../../references/orca "src/main/ipc/keybindings.ts registerKeybindingHandlers exact source and preload bridge callers"'
verified_on: 2026-08-04
notes: "renderer는 recorder/editable/floating-terminal focus 예외를 먼저 검사하고 effect cleanup에서 listener를 제거한다."
```

## Herdr ↔ Orca 비교

| 관점 | Herdr | Orca |
|---|---|---|
| 공통 상호작용 개념 | 정규화된 key+modifier, 컨텍스트, 충돌, action | 정규화된 key+modifier, 컨텍스트, 충돌, action |
| 입력 경계 | terminal byte stream/Windows console record | DOM `KeyboardEvent` + synthetic gesture |
| 컨텍스트 | direct vs prefix/navigate mode | app vs terminal + terminal shortcut policy |
| 사용자 설정 | TOML `Config`, 진단과 fallback | config-dir JSON service, IPC snapshot |
| 표시 | binding label/도움말 | 플랫폼 glyph와 `useShortcutLabel` |
| 직접 대응 불가 | Kitty/modifyOtherKeys/PTY encode | Electron IPC/React hook/browser guest interception |

## 사실과 추론

- **사실:** 위 카드의 parser 순서, key identity, action dispatch, IPC channel, renderer cleanup은 잠금 SHA의 코드로 확인했다.
- **추론:** ADE가 shared action registry와 UI label formatter를 함께 쓰면 표시/실행 drift를 줄일 수 있다. 이는 권고이며 참조 코드의 동작 사실이 아니다.
- **추론:** Herdr의 physical/semantic identity 개념은 브라우저 `key`/`code` 분리에도 유용하지만 자료형을 그대로 이식할 이유는 없다.

## ADE 결정

| 결정 | 대상 | 이유 |
|---|---|---|
| Adopt | action id 중심 registry, 표시와 실행의 동일 effective-binding 계산 | 플랫폼 label과 실행 drift 방지 |
| Adapt | physical/semantic identity, terminal-first/orca-first 정책 | ADE 입력 표면과 focus model에 맞춰 독립 구현 |
| Reject | Herdr raw escape parser 또는 Orca Electron IPC의 직접 복제 | 런타임 경계가 다르고 provenance 검토 없는 파생 금지 |
| Defer | browser guest `before-input-event`, IME/국제 자판 상세 정책 | ADE 실제 UI/runtime 결정 뒤 검증 필요 |

## 라이브 검증 트리거

- 기본 binding, action id, IPC channel, enum/flag 값을 답하거나 구현할 때.
- Windows/macOS/Linux의 `key`/`code`, Alt/Option, IME, release/repeat 동작을 단정할 때.
- terminal 우선순위, recorder 예외, plugin 충돌 우선순위를 변경할 때.
- `sources.lock.yaml` SHA 또는 참조 HEAD가 달라졌을 때.

## 알려진 갭

- 단일 registry의 [G-001](../known-gaps.md#g-001-ui-런타임접근성-검증)과
  [G-002](../known-gaps.md#g-002-플랫폼별-terminalinput-deep-edge)를 따른다.

## 재사용 CodeGraph 질의

```text
codegraph explore --path ../../references/herdr "TerminalKey KeyIdentity RawInputFramer parse_terminal_key_sequence encode_terminal_key call paths"
codegraph explore --path ../../references/herdr "Config::validated_keybinds parse_key_combo NavigateAction handle_prefix_key handle_navigate_key"
codegraph explore --path ../../references/orca "KEYBINDING_DEFINITIONS getEffectiveKeybindingsForAction keybindingMatchesAction findKeybindingConflicts"
codegraph explore --path ../../references/orca "registerKeybindingHandlers useShortcutLabel dispatchShortcutInput main preload renderer boundaries"
```
