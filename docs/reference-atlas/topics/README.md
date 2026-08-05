# topics/ — Topic Dossier (Layer 2)

토픽별로 **검증된 사실만** 모으는 캐시. 파일명은 `query-router.yaml`의 `target_docs`와 정확히 일치해야 한다.

각 dossier의 현재 상태는 `query-router.yaml`의 `dossier_status`가 정본이다. 먼저 Layer 1의
프로젝트/개념 지도에서 범위를 좁힌 뒤 `ready`인 dossier 한 개만 읽는다. exact API나 dossier가
답하지 않는 deep edge는 `missing_dossier_fallback`과 anchor를 이용해 live CodeGraph로 검증한다.

## 사용 가능한 파일

| 파일 | 토픽 |
|---|---|
| `terminal.md` | terminal |
| `project_worktree.md` | project_worktree |
| `agent_state.md` | agent_state |
| `shortcuts.md` | shortcuts |
| `persistence.md` | persistence |
| `ipc_events.md` | ipc_events |
| `git_integration.md` | git_integration |
| `navigation.md` | navigation |

## 작성 규칙

- 문서를 만들 때 source별 `sha: <pinned SHA>`와 별도 `verified_on: YYYY-MM-DD`를 기록한다.
  SHA는 `../sources.lock.yaml`에서 가져오고 날짜와 혼용하지 않는다.
- 문서가 실제로 생기고 검토된 뒤에만 라우터의 `dossier_status`를 `ready`로 바꾼다.
- 사실 1건 = evidence card 1개. 형식은 `../../templates/evidence-card.md`.
- 출처(source/sha/path:line/tool/verified_on) 없는 문장은 넣지 않는다.
- 같은 사실을 다른 문서에 복사하지 않는다. 링크한다.
- 흐름 설명은 `../../templates/flow-analysis.md`, 저장소 비교는 `../../templates/feature-comparison.md`를 쓴다.
- 확인 못 한 것은 여기 쓰지 말고 `../known-gaps.md`로 보낸다.
- 복제/파생 코드 판단은 `../provenance.md`를 따른다.

모든 dossier는 최소한 `실행 요약`, `검증된 사실 (Evidence Cards)`, `사실과 추론`, `ADE 결정`,
`라이브 검증 트리거`, `알려진 갭`, `재사용 CodeGraph 질의` 제목을 사용한다. 다른 문서에서
교차 링크할 evidence card에는 토픽 안에서 안정적인 `H1`/`O1` 형태의 ID를 붙인다. `알려진 갭`
절은 설명을 복제하지 않고 `../known-gaps.md`의 관련 ID만 링크한다.

## stale/refresh 수명주기

`dossier_status` 허용값은 `ready | pending | stale`이다. `pending`은 dossier가 아직 없는 상태,
`stale`은 dossier가 있지만 현재 lock에 대해 재검증되지 않은 상태다.

1. source lock SHA를 바꾸기 전에 영향을 받는 모든 topic을 `stale`로 내린다.
2. 새 pinned SHA에서 router anchor와 각 card의 사실·경로·symbol을 검증한다.
3. 검증한 card만 `sha`와 `verified_on`을 갱신하고, dossier 전체 검토가 끝난 topic만 `ready`로 올린다.
4. reference HEAD만 lock과 다르면 lock을 자동 변경하지 않고 `force_live_verification`을 유지한다.
5. reference checkout이 없으면 refresh를 완료로 표시하지 않고 `known-gaps.md`에 blocker를 기록한다.

`source_sha`는 설명 편의를 위한 lock 참조이고 SHA의 단일 정본은 `../sources.lock.yaml`이다.
reference checkout HEAD가 lock과 다르면 dossier를 최신 사실로 간주하지 않고 Layer 3를 강제한다.
