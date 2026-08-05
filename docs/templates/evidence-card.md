# Evidence Card

검증된 사실 한 건을 아래 형식으로 기록한다. `sha`는
`../reference-atlas/sources.lock.yaml`에서 같은 `source`의 `sha`와 일치해야 한다.
`verified_on`은 검증일이며 신선도 비교에 SHA 대신 사용하지 않는다.

다른 문서에서 교차 링크할 카드는 dossier 구조에 맞는 heading level에서 안정적인
`H1 — ...` 또는 `O1 — ...` ID를 사용한다.

```yaml
fact: "<검증된 사실 한 문장>"
source: herdr | orca
sha: "<40자 고정 SHA>"
path: "src/...:<line>"
symbol: "<선택: 타입/함수/상수>"
tool: 'codegraph explore --path <source.path> "<질문 또는 심볼>" | read'
verified_on: YYYY-MM-DD
notes: "<선택: 범위, 예외, 호출 경로>"
```

규칙:

- 사실과 해석을 분리한다. 확인하지 못한 내용은 `../reference-atlas/known-gaps.md`로 보낸다.
- 정확한 API·현재 동작은 라이브 소스에서 확인한다.
- 같은 사실은 한 토픽에만 두고 다른 문서에서는 링크한다.
- `<source.path>`는 nanomia-ade 저장소 루트 기준 `sources.lock.yaml` 경로다.
- MCP를 사용했다면 `tool`에 `codegraph_explore (projectPath: <source.path>)`로 셸 호출과 구분한다.
- 복제/파생 구현에 쓰는 evidence는 `../reference-atlas/provenance.md`의 추가 검토를 거친다.
