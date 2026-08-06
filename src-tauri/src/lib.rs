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
    // 경로는 컴파일 시점의 manifest 기준이다 — 프로세스 CWD에 기대면
    // `tauri dev` 밖에서 실행할 때(IDE 디버그, 저장소 루트에서 cargo run) 엉뚱한 곳에 쓴다.
    #[cfg(debug_assertions)]
    builder
        .export(
            specta_typescript::Typescript::default(),
            concat!(env!("CARGO_MANIFEST_DIR"), "/../src/lib/bindings.ts"),
        )
        .expect("bindings.ts 생성 실패");

    tauri::Builder::default()
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            builder.mount_events(app);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
