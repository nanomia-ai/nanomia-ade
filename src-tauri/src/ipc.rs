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
