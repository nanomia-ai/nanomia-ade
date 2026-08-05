# Known Gaps

아래 목록이 atlas의 미검증·미결정 사항 단일 registry다. dossier에는 설명을 복제하지 않고
관련 `G-0NN` 링크만 둔다. **추측으로 답하지 않는다.** 해결된 reference 사실은 해당 dossier의
evidence card 한 곳에만 기록하고, ADE 결정은 ADR과 dossier 결정 표를 갱신한다.

## G-001 UI 런타임·접근성 검증

- 상태: open
- 영향: Orca sidebar/drawer/focus/shortcut label과 Herdr TUI navigation의 코드상 의도는 확인했지만 pinned build의 스크린샷, accessibility tree, keyboard-only 체감, Kanban drag 상태기계와 plugin panel fallback은 검증하지 않았다.
- 해소 조건: pinned build에서 좁은 창/플랫폼별 입력/focus return/drawer 상호 배제를 캡처하고 [navigation](topics/navigation.md) 또는 [shortcuts](topics/shortcuts.md)에 기록.

## G-002 플랫폼별 terminal/input deep edge

- 상태: open
- 영향: Herdr Windows PTY actor shutdown/handoff 대칭성, Windows console reader 종료, Kitty negotiation 전체 전이, Orca renderer serializer readiness 전체 호출 순서와 browser guest/plugin shortcut 우선순위는 펼치지 않았다.
- 해소 조건: 구현 대상 플랫폼이 정해질 때 [terminal](topics/terminal.md)과 [shortcuts](topics/shortcuts.md)의 재사용 CodeGraph 질의로 live verify.

## G-003 원격·호스트 수명주기 상세

- 상태: open
- 영향: Orca SSH/folder/local create 후 setup/default-tab 전체 순서, hibernate 시작 전체 경로,
  branch rename 및 porcelain-v1 caller, provider별 credential/retry/authorization 프로토콜은
  핵심 경계까지만 확인했다. Herdr UI 직접 생성과 API 생성의 완전한 동등성도 미검증이다.
- 해소 조건: ADE 원격 실행 모델 확정 후 [project/worktree](topics/project_worktree.md)와 [Git integration](topics/git_integration.md)에서 해당 adapter deep edge 검증.

## G-004 persistence와 event 세부 전이

- 상태: open
- 영향: Orca 모든 schema migration/backup interval/secret store, daemon cold-restore 전체 프로토콜,
  Herdr missing-cwd 복원 UX와 모든 subscription 초기 snapshot/edge trigger, cursor-gap 상위 감지,
  Orca `PreloadApi` payload runtime validation은 전수 검증하지 않았다.
- 해소 조건: 공개 schema·migration·reconnect 정책을 고정하기 전 [persistence](topics/persistence.md)와 [IPC/events](topics/ipc_events.md)에서 live verify.

## G-005 ADE 제품 결정 미정

- 상태: open
- 영향: terminal 메모리 예산, hidden parking/BSP 채택, canonical agent vocabulary, retained row 정책, commit/push/PR 범위, credential store가 아직 요구사항으로 확정되지 않았다.
- 해소 조건: 제품 ADR에서 결정을 내리고 [concept map](concept-map.md)과 [feature catalog](feature-catalog.md)의 recommendation을 갱신.

## G-006 종료 중 in-flight 파괴 작업

- 상태: open
- 영향: quit 중 `git worktree add/remove`를 완료 대기, 취소 후 reconcile, rollback 중 어디로 수렴시킬지 정해지지 않았다. 종료가 먼저 PTY/provider를 내리거나 부분 checkout을 방치하면 orphan·metadata drift가 생길 수 있다.
- 해소 조건: operation별 cancellation 가능 지점, durable operation record, startup reconcile, 종료 timeout/사용자 메시지를 ADR과 실패 주입 테스트로 고정.

## G-007 inbound command queue 예산

- 상태: open
- 영향: Herdr의 app request channel은 관찰상 unbounded다. ADE는 bounded admission을 채택하지만 queue 크기, per-window/per-method quota, overload error와 retry 정책은 아직 수치로 정하지 않았다.
- 해소 조건: command 비용·burst를 측정하고 queue/동시성 예산, 취소, `busy`/`rate_limited` 계약을 ADR과 부하 테스트로 고정.

## G-008 agent state 세부 전이

- 상태: open
- 영향: provider별 hook event→state 전체 전표, Herdr stale-session/suppression replacement 모든 branch, Orca retained row의 시간·개수·영속 범위는 전수 검증하지 않았다.
- 해소 조건: canonical agent vocabulary와 retention 요구를 정한 뒤 [agent state](topics/agent_state.md)에서 live verify.

## 기록 규칙

- 새 갭은 `G-0NN` 번호로 추가하고 상태·영향·해소 조건을 함께 적는다.
- 해소되면 항목을 삭제하고 사실은 dossier evidence card로 옮긴다.
- exact API/필드/enum과 위 deep edge는 [`query-router.yaml`](query-router.yaml)의 live fallback을 유지한다.
