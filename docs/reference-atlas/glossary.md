# Glossary — Reference Atlas

두 저장소에서 뜻이 갈리거나 아틀라스에서 고정 의미로 쓰는 용어만 적는다. 일반 용어는 적지 않는다.

## 아틀라스 용어

| 용어 | 뜻 |
|---|---|
| atlas (Layer 1) | `docs/reference-atlas/`의 얇은 인덱스. 어디를 볼지만 정한다. |
| dossier (Layer 2) | `topics/<topic>.md`. 검증된 사실의 캐시. |
| live verification (Layer 3) | CodeGraph/소스로 현재 동작을 직접 확인하는 단계. |
| anchor | 토픽 진입에 쓰는 검증된 경로/심볼. `query-router.yaml`의 `anchors`. |
| evidence card | 사실 1건 + 출처(source/sha/path:line/tool/verified_on). `docs/templates/evidence-card.md`. |
| pinned SHA | `sources.lock.yaml`에 고정된 참조 저장소 커밋. 유일한 SHA 출처. |
| drift | 저장소 HEAD가 pinned SHA와 달라진 상태. Layer 3 강제. |
| verified_on | 검증한 날짜. 신선도 SHA 비교에는 사용하지 않는다. |

## 저장소별로 뜻이 갈리는 용어

| 용어 | herdr (Rust TUI) | orca (Electron) |
|---|---|---|
| pane | 분할 트리의 리프. `src/layout.rs::PaneId`, `src/pane.rs::PaneRuntime`. | 터미널 표시 단위이자 권한 소유 주체. `src/main/ipc/agent-pane-authority-ipc.ts`. |
| workspace | 탭·페인을 담는 상위 컨테이너. `src/workspace.rs::Workspace`. | 워크트리가 놓이는 디스크 루트. `src/main/ipc/worktree-logic.ts::computeWorkspaceRoot`. |
| session | 프로세스 수명 + 복원 단위. `src/session.rs::SessionInfo`. | 브라우저/터미널 등 문맥마다 다르게 쓰임. 문맥 확인 필요. |
| terminal | 에뮬레이터 상태 그 자체. `src/terminal/state.rs::TerminalState`. | PTY + 렌더러 표면의 조합. main/renderer 양쪽에 조각이 있음. |
| snapshot | 디스크 영속 스냅샷. `src/persist/snapshot.rs`. | 스크롤백 스냅샷 등 좁은 의미. `src/main/terminal-scrollback-snapshots.ts`. |
| worktree | git worktree + herdr 워크스페이스 멤버십. | git worktree + Orca 메타데이터(표시명/이슈/부모 계보). |

## 아키텍처 사실 (혼동 방지)

- **herdr = Rust TUI.** ratatui + crossterm + portable-pty. **Tauri 아님, 웹뷰 없음.**
- **orca = Electron + TypeScript.** `src/main`(Node) / `src/preload`(contextBridge) / `src/renderer`(React).
- 두 저장소의 "IPC"는 다른 것이다. herdr는 자체 API 서버/와이어 프로토콜(`src/api/`, `src/protocol/wire.rs`), orca는 Electron IPC(`src/main/ipc/`, `src/preload/index.ts`).

