use std::fs;
use std::path::{Path, PathBuf};

use image::{ImageFormat, Rgba, RgbaImage};
use neo_gallery_lib::domain::{
    BatchOperationReport, ConflictStrategy, DeleteMode, FolderNode, ScanResult,
};
use neo_gallery_lib::protocol::handle_gallery_request_sync;
use neo_gallery_lib::state::WorkspaceState;
use neo_gallery_lib::{app_context, configure_builder};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tauri::Manager;
use tauri::http::{StatusCode, Uri};
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder};
use tauri::webview::InvokeRequest;
use tauri::{App, WebviewWindow, WebviewWindowBuilder};
use tempfile::tempdir;

fn test_origin_url() -> tauri::Url {
    let raw = if cfg!(any(windows, target_os = "android")) {
        "http://tauri.localhost"
    } else {
        "tauri://localhost"
    };
    raw.parse().expect("parse tauri origin url")
}

fn setup_mock_app(cache_dir: PathBuf) -> (App<MockRuntime>, WebviewWindow<MockRuntime>) {
    let app = configure_builder(mock_builder(), Some(cache_dir))
        .build(app_context())
        .expect("build mock tauri app");

    let webview = app.get_webview_window("main").unwrap_or_else(|| {
        WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .expect("build mock webview")
    });

    (app, webview)
}

fn invoke_ok<T: DeserializeOwned>(
    webview: &WebviewWindow<MockRuntime>,
    cmd: &str,
    payload: Value,
) -> T {
    let req = InvokeRequest {
        cmd: cmd.to_string(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: test_origin_url(),
        body: InvokeBody::Json(payload),
        headers: Default::default(),
        invoke_key: INVOKE_KEY.to_string(),
    };

    get_ipc_response(webview, req)
        .expect("ipc command succeeded")
        .deserialize::<T>()
        .expect("deserialize ipc response")
}

fn invoke_err(webview: &WebviewWindow<MockRuntime>, cmd: &str, payload: Value) -> Value {
    let req = InvokeRequest {
        cmd: cmd.to_string(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: test_origin_url(),
        body: InvokeBody::Json(payload),
        headers: Default::default(),
        invoke_key: INVOKE_KEY.to_string(),
    };

    get_ipc_response(webview, req).expect_err("expected ipc error")
}

fn write_noisy_png(path: &Path, width: u32, height: u32) {
    let mut img = RgbaImage::new(width, height);
    for (x, y, pixel) in img.enumerate_pixels_mut() {
        let r = ((x.wrapping_mul(41) ^ y.wrapping_mul(19)) & 0xff) as u8;
        let g = ((x.wrapping_mul(17) + y.wrapping_mul(59)) & 0xff) as u8;
        let b = ((x ^ y).wrapping_mul(31) & 0xff) as u8;
        *pixel = Rgba([r, g, b, 255]);
    }
    img.save_with_format(path, ImageFormat::Png)
        .expect("save noisy png");
}

#[test]
fn e2e_full_lifecycle_scan_create_copy_move_rename_delete() {
    let temp = tempdir().expect("create tempdir");
    let root = temp.path().join("workspace");
    let trip = root.join("2026").join("Kyoto");
    let hidden = root.join(".git");
    fs::create_dir_all(&trip).expect("create trip dir");
    fs::create_dir_all(&hidden).expect("create hidden dir");

    let hero = root.join("hero.png");
    let temple = trip.join("temple.png");
    let icon_svg = trip.join("map.svg");
    write_noisy_png(&hero, 320, 240);
    write_noisy_png(&temple, 400, 300);
    fs::write(&icon_svg, b"<svg xmlns='http://www.w3.org/2000/svg'/>").expect("write svg");
    fs::write(root.join("readme.txt"), b"ignore").expect("write txt");
    write_noisy_png(&hidden.join("secret.png"), 64, 64);

    let (_app, webview) = setup_mock_app(temp.path().join("cache"));

    // 1. 掃描根目錄（驗證遞迴樹狀結構與尺寸）
    let scan1: ScanResult = invoke_ok(
        &webview,
        "scan_directory",
        json!({ "rootPath": root.to_string_lossy(), "includeHidden": false }),
    );
    assert_eq!(scan1.images.len(), 3);
    assert_eq!(scan1.tree.direct_image_count, 1);
    assert_eq!(scan1.tree.total_image_count, 3);
    assert_eq!(scan1.tree.children.len(), 1);
    assert_eq!(scan1.tree.children[0].children[0].name, "Kyoto");

    // 2. 建立新子資料夾 Favorites
    let fav_node: FolderNode = invoke_ok(
        &webview,
        "create_subfolder",
        json!({ "parentDir": scan1.root_path, "folderName": "Favorites" }),
    );
    assert_eq!(fav_node.name, "Favorites");

    // 3. 複製 hero.png 到 Favorites，再測試 AutoRename / Skip / Overwrite 衝突策略
    let copy1: BatchOperationReport = invoke_ok(
        &webview,
        "copy_images",
        json!({
            "sourcePaths": [hero.to_string_lossy()],
            "targetDir": fav_node.path,
            "conflictStrategy": ConflictStrategy::AutoRename
        }),
    );
    assert_eq!(copy1.succeeded, 1);

    let copy2: BatchOperationReport = invoke_ok(
        &webview,
        "copy_images",
        json!({
            "sourcePaths": [hero.to_string_lossy()],
            "targetDir": fav_node.path,
            "conflictStrategy": ConflictStrategy::AutoRename
        }),
    );
    assert_eq!(copy2.succeeded, 1);
    assert!(PathBuf::from(&fav_node.path).join("hero (1).png").is_file());

    let copy_skip: BatchOperationReport = invoke_ok(
        &webview,
        "copy_images",
        json!({
            "sourcePaths": [hero.to_string_lossy()],
            "targetDir": fav_node.path,
            "conflictStrategy": ConflictStrategy::Skip
        }),
    );
    assert_eq!(copy_skip.skipped, 1);

    let copy_over: BatchOperationReport = invoke_ok(
        &webview,
        "copy_images",
        json!({
            "sourcePaths": [hero.to_string_lossy()],
            "targetDir": fav_node.path,
            "conflictStrategy": ConflictStrategy::Overwrite
        }),
    );
    assert_eq!(copy_over.succeeded, 1);

    // 4. 搬移 map.svg 至 Favorites
    let move_rep: BatchOperationReport = invoke_ok(
        &webview,
        "move_images",
        json!({
            "sourcePaths": [icon_svg.to_string_lossy()],
            "targetDir": fav_node.path,
            "conflictStrategy": ConflictStrategy::AutoRename
        }),
    );
    assert_eq!(move_rep.succeeded, 1);
    assert!(!icon_svg.exists());
    let moved_svg = PathBuf::from(&fav_node.path).join("map.svg");
    assert!(moved_svg.is_file());

    // 5. 重新命名搬移後的圖檔
    let renamed_path: String = invoke_ok(
        &webview,
        "rename_image",
        json!({
            "sourcePath": moved_svg.to_string_lossy(),
            "newName": "kyoto-map.svg"
        }),
    );
    assert!(PathBuf::from(&renamed_path).is_file());
    assert!(!moved_svg.exists());

    // 6. 永久刪除測試副本 hero (1).png
    let dup_hero = PathBuf::from(&fav_node.path).join("hero (1).png");
    let del_rep: BatchOperationReport = invoke_ok(
        &webview,
        "delete_images",
        json!({
            "paths": [dup_hero.to_string_lossy()],
            "mode": DeleteMode::Permanent
        }),
    );
    assert_eq!(del_rep.succeeded, 1);
    assert!(!dup_hero.exists());

    // 7. 再次掃描驗證最終磁碟狀態與子樹計數一致
    let scan2: ScanResult = invoke_ok(
        &webview,
        "scan_directory",
        json!({ "rootPath": root.to_string_lossy() }),
    );
    assert_eq!(scan2.images.len(), 4);
    let fav_after = scan2
        .tree
        .children
        .iter()
        .find(|n| n.name == "Favorites")
        .expect("Favorites folder in tree");
    assert_eq!(fav_after.direct_image_count, 2);
}

#[test]
fn e2e_gallery_protocol_thumb_cache_full_and_auth_boundaries() {
    let temp = tempdir().expect("create tempdir");
    let root = temp.path().join("authorized");
    let outside = temp.path().join("outside");
    let cache_dir = temp.path().join("cache");
    fs::create_dir_all(&root).expect("create root");
    fs::create_dir_all(&outside).expect("create outside");

    let big_png = root.join("large photo.png");
    let outside_png = outside.join("secret.png");
    write_noisy_png(&big_png, 500, 350);
    write_noisy_png(&outside_png, 100, 100);

    let (app, webview) = setup_mock_app(cache_dir.clone());
    let scan: ScanResult = invoke_ok(
        &webview,
        "scan_directory",
        json!({ "rootPath": root.to_string_lossy() }),
    );
    assert_eq!(scan.images.len(), 1);

    let canonical_big = fs::canonicalize(&big_png).expect("canonical big");
    let canonical_outside = fs::canonicalize(&outside_png).expect("canonical outside");
    let encoded_big = percent_encoding::utf8_percent_encode(
        &canonical_big.to_string_lossy(),
        percent_encoding::NON_ALPHANUMERIC,
    )
    .to_string();
    let encoded_outside = percent_encoding::utf8_percent_encode(
        &canonical_outside.to_string_lossy(),
        percent_encoding::NON_ALPHANUMERIC,
    )
    .to_string();

    let state = app.state::<WorkspaceState>();

    // 1. Thumb 請求回傳 200 JPEG 並建立快取
    let thumb_uri: Uri = format!("gallery://localhost/{encoded_big}?mode=thumb&w=200")
        .parse()
        .expect("parse thumb uri");
    let thumb_resp = handle_gallery_request_sync(&thumb_uri, state.inner());
    assert_eq!(thumb_resp.status(), StatusCode::OK);
    assert_eq!(
        thumb_resp
            .headers()
            .get("Content-Type")
            .and_then(|v| v.to_str().ok()),
        Some("image/jpeg")
    );
    let thumb_img = image::load_from_memory(thumb_resp.body()).expect("decode thumb jpeg");
    assert!(thumb_img.width() <= 200 && thumb_img.height() <= 200);

    // 2. 第二次 Thumb 請求命中快取且位元組完全一致
    let thumb_resp2 = handle_gallery_request_sync(&thumb_uri, state.inner());
    assert_eq!(thumb_resp2.body(), thumb_resp.body());

    // 3. Full 請求回傳原始 PNG 位元組
    let full_uri: Uri = format!("gallery://localhost/{encoded_big}?mode=full")
        .parse()
        .expect("parse full uri");
    let full_resp = handle_gallery_request_sync(&full_uri, state.inner());
    assert_eq!(full_resp.status(), StatusCode::OK);
    assert_eq!(
        full_resp
            .headers()
            .get("Content-Type")
            .and_then(|v| v.to_str().ok()),
        Some("image/png")
    );
    assert_eq!(
        full_resp.body().len(),
        fs::read(&canonical_big).expect("read big").len()
    );

    // 4. 清除縮圖快取 IPC 回傳刪除數 >= 1
    let cleared: usize = invoke_ok(&webview, "clear_thumbnail_cache", json!({}));
    assert_eq!(cleared, 1);

    // 5. 未授權目錄回傳 403
    let unauth_uri: Uri = format!("gallery://localhost/{encoded_outside}?mode=full")
        .parse()
        .expect("parse unauth uri");
    let unauth_resp = handle_gallery_request_sync(&unauth_uri, state.inner());
    assert_eq!(unauth_resp.status(), StatusCode::FORBIDDEN);

    // 6. 授權目錄內不存在的檔案回傳 404
    let missing_path = PathBuf::from(&scan.root_path)
        .join("does-not-exist.png")
        .to_string_lossy()
        .into_owned();
    let encoded_missing =
        percent_encoding::utf8_percent_encode(&missing_path, percent_encoding::NON_ALPHANUMERIC)
            .to_string();
    let missing_uri: Uri = format!("gallery://localhost/{encoded_missing}?mode=full")
        .parse()
        .expect("parse missing uri");
    let missing_resp = handle_gallery_request_sync(&missing_uri, state.inner());
    assert_eq!(missing_resp.status(), StatusCode::NOT_FOUND);
}

#[test]
fn e2e_security_rejects_unauthorized_commands_and_path_traversal() {
    let temp = tempdir().expect("create tempdir");
    let authorized_root = temp.path().join("authorized");
    let outside_root = temp.path().join("outside");
    let target_dir = temp.path().join("dest");
    fs::create_dir_all(&authorized_root).expect("mkdir auth");
    fs::create_dir_all(&outside_root).expect("mkdir outside");
    fs::create_dir_all(&target_dir).expect("mkdir dest");

    let inside_file = authorized_root.join("ok.png");
    let outside_file = outside_root.join("forbidden.png");
    write_noisy_png(&inside_file, 32, 32);
    write_noisy_png(&outside_file, 32, 32);

    let (_app, webview) = setup_mock_app(temp.path().join("cache"));
    let _scan: ScanResult = invoke_ok(
        &webview,
        "scan_directory",
        json!({ "rootPath": authorized_root.to_string_lossy() }),
    );

    // 1. 未授權來源複製應回傳 UnauthorizedPath
    let err_copy = invoke_err(
        &webview,
        "copy_images",
        json!({
            "sourcePaths": [outside_file.to_string_lossy()],
            "targetDir": target_dir.to_string_lossy(),
            "conflictStrategy": ConflictStrategy::AutoRename
        }),
    );
    assert_eq!(err_copy["code"], "UnauthorizedPath");

    // 2. 未授權刪除應回傳 UnauthorizedPath
    let err_del = invoke_err(
        &webview,
        "delete_images",
        json!({
            "paths": [outside_file.to_string_lossy()],
            "mode": DeleteMode::Permanent
        }),
    );
    assert_eq!(err_del["code"], "UnauthorizedPath");

    // 3. 未授權改名應回傳 UnauthorizedPath
    let err_rename_unauth = invoke_err(
        &webview,
        "rename_image",
        json!({
            "sourcePath": outside_file.to_string_lossy(),
            "newName": "hacked.png"
        }),
    );
    assert_eq!(err_rename_unauth["code"], "UnauthorizedPath");

    // 4. 路徑穿越改名應回傳 InvalidPath
    let err_traversal = invoke_err(
        &webview,
        "rename_image",
        json!({
            "sourcePath": inside_file.to_string_lossy(),
            "newName": "../escape.png"
        }),
    );
    assert_eq!(err_traversal["code"], "InvalidPath");
}
