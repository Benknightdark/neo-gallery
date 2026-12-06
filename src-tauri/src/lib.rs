pub mod commands;
pub mod domain;
pub mod error;
pub mod protocol;
pub mod services;
pub mod state;

use std::path::PathBuf;

use tauri::Manager;

use state::WorkspaceState;

/// 註冊共用的狀態、自訂 `gallery://` 協定與 IPC 指令（同時供正式執行與後端 E2E 測試使用）
pub fn configure_builder<R: tauri::Runtime>(
    builder: tauri::Builder<R>,
    cache_dir: Option<PathBuf>,
) -> tauri::Builder<R> {
    let builder = builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .register_asynchronous_uri_scheme_protocol("gallery", protocol::handle_gallery_protocol)
        .invoke_handler(tauri::generate_handler![
            commands::scan_directory,
            commands::copy_images,
            commands::move_images,
            commands::delete_images,
            commands::rename_image,
            commands::create_subfolder,
            commands::clear_thumbnail_cache,
        ]);

    if let Some(dir) = cache_dir {
        builder.manage(WorkspaceState::new(dir))
    } else {
        builder.setup(|app| {
            let resolved_cache = app
                .path()
                .app_cache_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("neo-gallery-cache"))
                .join("thumbnails");
            app.manage(WorkspaceState::new(resolved_cache));
            Ok(())
        })
    }
}

/// 載入 Tauri 應用程式設定與 ACL Context
pub fn app_context<R: tauri::Runtime>() -> tauri::Context<R> {
    tauri::generate_context!()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if let Err(err) =
        configure_builder(tauri::Builder::default(), None).run(app_context::<tauri::Wry>())
    {
        eprintln!("Neo Gallery 啟動失敗：{err}");
        std::process::exit(1);
    }
}
