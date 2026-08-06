# nanomia-ade

에이전트 진입점은 `AGENTS.md`다. 아래에서 그대로 불러온다 — 두 파일에 같은 내용을
적지 않는다. Codex는 `AGENTS.md`를 직접 읽고, Claude Code는 이 파일을 통해 읽는다.

@AGENTS.md

## devflow

이 프로젝트는 devflow로 관리한다. **진행 상태는 문서가 아니라 `devflow/tree/`의 파일명이
정본이며**, SessionStart 훅이 세션 시작 시 트리 상태와 정체성 문단을 주입한다.
여기에 진행률을 적지 않는다 — 적는 순간 낡는다.

이어서 작업하려면 `resume`부터 시작한다.

## 검증

화면을 눈으로 확인하는 절차와 **프로세스 안전 규칙**은 `devflow/verify-channel.md`에 있다.
터미널을 다루는 작업 전에 반드시 읽는다 — 이 기계에서는 사용자가 Orca와 Herdr로 다수의
터미널을 실제 업무에 쓰고 있고, 이름 기반 프로세스 종료는 그 작업을 파괴한다.
