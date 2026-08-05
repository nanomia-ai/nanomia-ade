# Flow Analysis

## 범위

- 질문: `<분석할 흐름>`
- 시작점: `<이벤트/함수/사용자 동작>`
- 종료점: `<관찰 가능한 결과>`
- 제외: `<분석하지 않은 경로>`

## 흐름

| 순서 | 저장소/경계 | 심볼 또는 파일 | 입력 → 출력 | 근거 |
|---:|---|---|---|---|
| 1 | `<herdr 또는 orca 경계>` | `<path::symbol>` | `<입력> → <출력>` | `<evidence card 링크>` |

## 분기·실패

| 조건 | 경로/결과 | 근거 |
|---|---|---|
| `<조건>` | `<처리 또는 오류>` | `<evidence card 링크>` |

## 검증 메타데이터

- source/sha: `<sources.lock.yaml의 source id와 해당 sha>`
- tool: `codegraph explore --path <source.path> "<질문>"` 또는 `read`
- verified_on: `YYYY-MM-DD`
- 미확인 사항: `<known-gaps.md 항목 링크 또는 없음>`

셸 명령과 `<source.path>`는 nanomia-ade 저장소 루트 기준이다. MCP 사용 시에는 별도로
`codegraph_explore (projectPath: <source.path>)`라고 기록한다.
