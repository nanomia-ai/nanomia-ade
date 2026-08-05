# Feature Comparison

## 비교 범위

- 기능: `<기능명>`
- 사용자 관점의 동일성: `<같은 문제를 푸는지>`
- 비교하지 않는 것: `<범위 밖>`

## 대응표

| 관점 | herdr (Rust TUI) | orca (Electron + TypeScript) |
|---|---|---|
| 진입점 | `<path::symbol>` | `<path::symbol>` |
| 상태 소유자 | `<근거 필요>` | `<main/preload/renderer 경계 명시>` |
| 핵심 흐름 | `<요약 + evidence 링크>` | `<요약 + evidence 링크>` |
| 실패/복구 | `<요약 + evidence 링크>` | `<요약 + evidence 링크>` |

## 결론

- 공통점: `<검증된 사실>`
- 차이점: `<검증된 사실>`
- 직접 대응하지 않는 부분: `<없으면 없음>`
- 미확인 사항: `<known-gaps.md 항목 링크 또는 없음>`

각 셀의 정확한 API·현재 동작은 양쪽 고정 SHA에서 별도로 라이브 검증한다. 이름이 비슷하다는 이유로 동등성을 추정하지 않는다.

## Provenance 검토 기록 (copied/derived일 때만)

| 항목 | herdr | orca |
|---|---|---|
| source/sha | `<herdr / sources.lock.yaml sha>` | `<orca / sources.lock.yaml sha>` |
| source path | `<원본 path:line>` | `<원본 path:line>` |
| tool | `codegraph explore --path ../../references/herdr "<질문>"` | `codegraph explore --path ../../references/orca "<질문>"` |
| verified_on | `YYYY-MM-DD` | `YYYY-MM-DD` |
| license | `Apache-2.0` | `MIT` |
| usage | `copied | derived` | `copied | derived` |
| license/provenance review | `<not-needed 또는 검토 기록>` | `<not-needed 또는 검토 기록>` |

셸 명령은 nanomia-ade 저장소 루트에서 실행한다. MCP를 사용했다면 tool을
`codegraph_explore (projectPath: <source.path>)`로 구분한다. `copied` 또는 `derived`이면
`idea` 비교는 각 dossier evidence card를 링크하고 이 표를 만들지 않는다. `copied` 또는
`derived`이면 `../reference-atlas/provenance.md`에 따른 검토 없이는 구현에 사용하지 않는다.
