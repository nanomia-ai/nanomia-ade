mod ipc;

// 역량 모듈. 이름은 devflow/project/glossary.md가 고정한 것과 같다.
mod project_vault;
mod session_watch;
mod terminal_workspace;
mod workspace_restore;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = ipc::builder();

    // 개발 빌드에서만 생성한다. 릴리스에 생성기를 싣지 않는다.
    // 낡은 bindings.ts를 자동으로 잡는 검사는 **없다** — 구멍과 재시도 조건은
    // ipc.rs의 ponytail 주석에 있다.
    #[cfg(debug_assertions)]
    ipc::export_bindings();

    tauri::Builder::default()
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            builder.mount_events(app);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
