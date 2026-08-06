//! 경계 계약.
//!
//! 웹뷰가 부를 수 있는 것은 여기 등록된 것뿐이고, TypeScript 쪽 대응물은
//! `src/lib/bindings.ts`로 생성된다. 채널 문자열을 손으로 쓰지 않는다.

use serde::Serialize;
use specta::Type;
use tauri_specta::{collect_commands, Builder};

/// 앱이 살아 있고 경계가 통한다는 것을 보여주는 최소 정보.
#[derive(Debug, Serialize, Type)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub platform: String,
}

#[tauri::command]
#[specta::specta]
pub fn app_info() -> AppInfo {
    AppInfo {
        name: env!("CARGO_PKG_NAME").to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        platform: std::env::consts::OS.to_string(),
    }
}

pub fn builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new().commands(collect_commands![app_info])
}

/// `bindings.ts`를 내보낸다. `run()`과 아래 테스트가 **같은 정의**를 부른다 —
/// 두 곳에서 각자 내보내면 조용히 어긋난다.
///
/// 경로는 컴파일 시점의 manifest 기준이다. 프로세스 CWD에 기대면 `tauri dev` 밖에서
/// 실행할 때(IDE 디버그, 저장소 루트에서 cargo run) 엉뚱한 곳에 쓴다.
#[cfg(debug_assertions)]
pub fn export_bindings() {
    builder()
        .export(
            specta_typescript::Typescript::default(),
            concat!(env!("CARGO_MANIFEST_DIR"), "/../src/lib/bindings.ts"),
        )
        .expect("bindings.ts 생성 실패");
}

// ponytail: 낡은 bindings.ts를 자동으로 잡는 검사가 없다. 릴리스 빌드는 이 파일을
// 재생성하지 않으므로(위 cfg), Rust command를 바꾸고 bindings 커밋을 잊으면 CI는 초록인데
// 런타임이 깨진다. 지금은 "모든 태스크 카드의 완료 신호가 앱 실행을 요구한다"는 프로세스가
// 이 구멍을 덮는다 — 앱을 돌리면 파일이 갱신된다.
// 자동 검사를 시도했으나 Windows에서 tauri를 링크한 테스트 하니스가
// STATUS_ENTRYPOINT_NOT_FOUND로 뜨지 않아 접었다 (crate-type, WebView2Loader.dll 둘 다 원인 아님).
// 업그레이드 경로: 이 구멍으로 한 번이라도 깨지거나, 카드 프로세스를 따르지 않는 기여자가
// 생기면 그때 CI에서 `cargo test` + `git diff --exit-code`로 강제한다.
