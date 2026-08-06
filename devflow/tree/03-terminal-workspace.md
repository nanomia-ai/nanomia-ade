# 03 터미널 작업면 (terminal-workspace)

아직 열지 않은 역량. 착수 직전에 split이 이 파일을 같은 번호·이름의 폴더로 승격하고
자식 카드를 만든다. **01.3의 답이 이 역량의 완료 신호를 확정한다.**

Destination: 프리셋(셸 / Claude Code / Codex)을 골라 프로젝트 경로에서 터미널을 만들고,
             중앙 영역에서 좌우·상하로 한 단계 분할하고, 키보드만으로 인접 분할로 포커스를
             옮기고, 터미널을 종료할 수 있다. 그리고 그 터미널이 `product.md`의 체감 기준을
             만족한다.
Why:         이 제품이 기존 도구와 갈리는 지점. 터미널이 진짜 터미널이 아니면 나머지는 의미가 없다.

포함 예정: PTY 생성·종료, 흐름 제어 바이트 경로, xterm.js 바인딩, 프리셋, 좌우·상하 분할,
           키보드 포커스 이동, 리사이즈, 한글 IME × 단축키.

## 물려받는 것 (01.3에서 확정, 근거는 `01-foundation.done/01.3-*.done.md`)

1. 흐름 제어: **flush 8ms / 프레임 상한 64 KiB, credit/ack 없음.** 넣을 신호는 arch.md 참조
2. **`term.onData`를 반드시 PTY로 돌려줄 것.** 사용자 키 입력만이 아니라 DSR 등 터미널
   응답이 같은 경로로 나온다. 빠뜨리면 ConPTY가 4바이트 뒤로 영원히 멈춘다
3. 리더 스레드에 **별도 종료 신호** 필요 — Windows에서 자식 kill + master drop으로도
   `read()`가 EOF로 안 풀린다
4. **ConPTY가 띄운 셸은 앱의 자식이 아니라 `conhost.exe` 아래**에 붙는다. `taskkill /PID <app> /T`로
   안 잡히므로 앱이 스스로 회수해야 한다
5. `Result<T,E>` → `{status}` 객체, specta `u64` 금지 (02의 물려받는 것과 동일)
6. **단축키 카드 완료 신호에 "한글 입력 상태에서 단축키가 동작한다"를 넣을 것.**
   herdr는 Windows `ImmSetOpenStatus`, macOS 입력 소스 전환으로 해결했다 (arch.md Risk 2)
7. 검증 대상 TUI: **vim · less · claude · codex.** htop·tmux는 Windows에 없다
8. 검증용 화면은 접근성 트리에 잡히게 쓴다 (`devflow/verify-channel.md`)
9. 의존성 정확한 버전: `@xterm/xterm` 6.1.0-beta.292 + `addon-fit` 0.12.0-beta.292 +
   `addon-webgl` 0.20.0-beta.291 + `addon-unicode11` 0.10.0-beta.292 (캐럿 없이 고정),
   `portable-pty = "0.9.0"`
