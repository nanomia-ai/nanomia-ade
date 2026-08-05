# START HERE — Reference Atlas

nanomia-ade가 참조하는 외부 저장소(herdr, orca)를 **적게 읽고 정확하게 답하기** 위한
정본 워크플로다. 에이전트는 이 문서를 먼저 읽고 `query-router.yaml`로 이동한다.

## 30초 사용법

1. 질문을 한 문장으로 정리한다.
2. `query-router.yaml`의 `policy.alias_matching` 순서로 토픽을 결정한다.
3. 선택된 토픽의 `dossier_status`를 확인한다.
4. 상태가 `ready`이면 먼저 프로젝트/개념 지도에서 경계를 잡고 필요한 `target_docs` 한 개만 읽는다.
5. 정확한 API·현재 동작이나 dossier가 답하지 않는 deep edge는 `anchors`를 Layer 3에서 확인한다.
6. `pending` 또는 `stale` 토픽은 dossier를 사실 캐시로 쓰지 말고 `missing_dossier_fallback`을 쓴다.
7. 새로 확인한 재사용 가능 사실은 evidence card 형식으로 해당 토픽 dossier에 기록한다.

## 3계층 워크플로

| Layer | 대상 | 목적 | 비용 |
|---|---|---|---|
| 1 compact atlas | `docs/reference-atlas/*` | 어디를 볼지 결정 | 최소 |
| 2 topic dossier | `docs/reference-atlas/topics/<topic>.md` | 검증된 사실 재사용 | 낮음 |
| 3 live verify | CodeGraph → 실제 소스 | 정확한 API·현재 동작 확인 | 필요할 때만 |

Layer 1·2는 캐시다. 다음 경우에는 반드시 Layer 3로 내려간다.

- 함수/타입 시그니처, 필드명, enum variant를 그대로 쓸 때
- 현재 동작, 순서, 타이밍, 오류 처리를 단정할 때
- evidence의 `sha`가 해당 source의 `sources.lock.yaml` `sha`와 다를 때
- 토픽의 `dossier_status`가 `pending`일 때
- 토픽의 `dossier_status`가 `stale`일 때

`verified_on`은 검증한 날짜일 뿐 SHA가 아니다. 신선도는 `sha`끼리만 비교한다.

## ADE 프로젝트 문맥

사용자가 제공한 프로젝트 문맥에서 ADE의 애플리케이션 스택은 **Tauri + Rust core**다. 이는
Herdr/Orca에서 검증한 reference-source 사실이 아니며 evidence card의 출처로 쓰지 않는다.
여기서 `Rust core`는 Tauri 프로세스 안의 권위 계층을 뜻한다. 별도 외부 실행 파일인 sidecar는
현재 전제가 아니며, 필요해지면 별도 ADR과 gap으로 결정한다.

## 경로 기준과 참조 저장소

모든 `sources.lock.yaml` 경로와 이 문서의 셸 명령은 **nanomia-ade 저장소 루트 기준**이다.

| id | 종류 | 저장소 루트 기준 경로 | 인덱스 |
|---|---|---|---|
| herdr | Rust TUI 터미널 워크스페이스 매니저 | `../../references/herdr` | `.codegraph/` 있음 |
| orca | Electron + TypeScript 데스크톱 앱 | `../../references/orca` | `.codegraph/` 있음 |

고정 SHA와 라이선스 메타데이터는 `sources.lock.yaml`이 단일 출처다.
사용·복제 정책은 [`provenance.md`](provenance.md)를 따른다.

## 조회 순서

nanomia-ade 저장소 루트에서 실행한다.

```bash
codegraph explore --path ../../references/herdr "TerminalState"
codegraph explore --path ../../references/orca "registerTerminalPreviewHandlers"
```

MCP를 사용할 때는 셸의 `--path`가 아니라 `codegraph_explore`의 `projectPath`에 대상 참조
저장소 경로를 지정한다. CodeGraph가 찾지 못할 때만 실제 소스 검색/읽기로 내려간다.

## drift 확인

nanomia-ade 저장소 루트에서 실행하고, 각 출력은 `sources.lock.yaml`의 해당 source `sha`와
비교한다.

```bash
git -C ../../references/herdr rev-parse HEAD
git -C ../../references/orca rev-parse HEAD
```

불일치하면 캐시된 evidence의 `sha`가 현재 lock SHA와 일치하더라도 체크아웃이 잠금과
다르므로 Layer 3 라이브 검증을 강제한다.

reference checkout이 없거나 읽을 수 없으면 사실을 추측하지 말고 `known-gaps.md`에 검증
blocker를 기록한다. lock을 새 SHA로 갱신할 때는 [`topics/README.md`](topics/README.md)의
stale/refresh 절차를 먼저 수행한다.

## 파일 지도

| 파일 | 용도 |
|---|---|
| `query-router.yaml` | 질문 → 토픽 → 문서/앵커 라우팅 |
| `herdr-map.md` / `orca-map.md` | 저장소별 소유권·흐름·고가치 진입점 |
| `concept-map.md` | Herdr/Orca 대응과 ADE 권고(관찰 사실과 분리) |
| `feature-catalog.md` | Adopt/Adapt/Reject/Defer 후보와 우선순위 |
| `sources.lock.yaml` | 참조 저장소 SHA·경로 기준·라이선스·검증일 |
| `provenance.md` | 아이디어와 복제/파생 코드의 라이선스 정책 |
| `glossary.md` | 두 저장소에서 뜻이 갈리는 용어 |
| `known-gaps.md` | 아직 검증 안 된 것 |
| `topics/` | 토픽 도시에 (Layer 2). 규칙은 `topics/README.md` |
| `../templates/` | evidence-card, flow-analysis, feature-comparison, adr |

## 기록 규칙

- 출처(`source`, `sha`, `path`, `tool`, `verified_on`) 없는 사실은 기록하지 않는다.
- 같은 사실은 한 곳에만 쓰고 나머지는 링크한다.
- 확인 못 한 것은 `known-gaps.md`로 보낸다.
- 라이선스/출처 검토 없이 참조 저장소의 코드를 그대로 복사하지 않는다.

## 토큰 효율 조회 순서

1. `query-router.yaml`로 토픽을 하나 고른다.
2. 저장소 경계 질문은 `herdr-map.md` 또는 `orca-map.md`, 대응/제품 결정 질문은 `concept-map.md` 또는 `feature-catalog.md`를 읽는다.
3. 근거가 필요할 때만 선택된 dossier 한 개를 읽는다.
4. 정확한 이름·현재 동작·미정 deep edge만 CodeGraph로 live verify한다.

현재 상태는 `query-router.yaml`의 각 `dossier_status`가 정본이다. 문서는 pinned SHA의 검증
캐시이므로 reference HEAD drift가 있으면 즉시 Layer 3를 강제하며, lock을 자동으로 새 HEAD에
맞추지 않는다.
