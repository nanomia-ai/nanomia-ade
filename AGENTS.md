# AGENTS.md — nanomia-ade

에이전트 필수 진입점. 전체 참조 워크플로의 단일 정본은
[`docs/reference-atlas/START-HERE.md`](docs/reference-atlas/START-HERE.md)다.

## 시작 전 (필수)

1. `docs/reference-atlas/START-HERE.md`를 먼저 읽는다.
2. `docs/reference-atlas/query-router.yaml`의 결정적 매칭 규칙으로 질문을 라우팅한다.
3. 선택된 토픽의 `dossier_status`가 `pending` 또는 `stale`이면 dossier를 사실 캐시로 쓰지 않고,
   라우터가 지정한 안전한 live CodeGraph fallback을 사용한다.

## 변하지 않는 안전 규칙

- 정확한 API·필드·enum·현재 동작은 Layer 3에서 라이브 검증하기 전에는 단정하지 않는다.
- CodeGraph 셸 호출은 nanomia-ade 저장소 루트에서 `--path`로 참조 저장소를 지정한다.
  MCP의 `projectPath` 지침과 셸 지침을 섞지 않는다.
- SHA·경로 기준·검증일은 `docs/reference-atlas/sources.lock.yaml`을 따른다.
- 재사용할 사실은 `docs/templates/evidence-card.md` 형식으로 한 곳에만 기록하고, 나머지는 링크한다.
- 확인하지 못한 사실은 `docs/reference-atlas/known-gaps.md`에 남긴다.
- 라이선스와 복제/파생 코드 정책은 `docs/reference-atlas/provenance.md`를 따른다.
- Herdr는 Rust TUI이며 Tauri가 아니다. Orca는 Electron + TypeScript이며
  main/preload/renderer 경계를 섞지 않는다.
- 커밋은 사용자가 요청할 때만 한다.
