use std::path::PathBuf;

use percent_encoding::percent_decode_str;
use tauri::Manager;
use tauri::http::{Response, StatusCode, Uri};

use crate::error::GalleryError;
use crate::services::thumbnail::{self, ImageServeMode};
use crate::state::WorkspaceState;

fn build_text_response(status: StatusCode, body: &str) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header("Content-Type", "text/plain; charset=utf-8")
        .body(body.as_bytes().to_vec())
        .unwrap_or_else(|_| Response::new(Vec::new()))
}

fn decode_request_path(uri: &Uri) -> PathBuf {
    let raw_path = uri.path();
    let without_leading = raw_path.strip_prefix('/').unwrap_or(raw_path);
    let decoded = percent_decode_str(without_leading)
        .decode_utf8_lossy()
        .into_owned();

    #[cfg(unix)]
    {
        if decoded.starts_with('/') {
            PathBuf::from(decoded)
        } else {
            PathBuf::from(format!("/{decoded}"))
        }
    }

    #[cfg(not(unix))]
    {
        PathBuf::from(decoded)
    }
}

fn parse_serve_mode(uri: &Uri) -> ImageServeMode {
    let Some(query) = uri.query() else {
        return ImageServeMode::Thumb { max_edge: 400 };
    };

    let mut is_full = false;
    let mut max_edge = 400_u32;

    for pair in query.split('&') {
        let Some((key, val)) = pair.split_once('=') else {
            continue;
        };
        match key {
            "mode" if val == "full" => is_full = true,
            "w" => {
                if let Ok(parsed) = val.parse::<u32>() {
                    max_edge = parsed.clamp(64, 1024);
                }
            }
            _ => {}
        }
    }

    if is_full {
        ImageServeMode::Full
    } else {
        ImageServeMode::Thumb { max_edge }
    }
}

/// 同步處理 `gallery://` 協定請求（同時供非同步協定與後端整合測試呼叫）
pub fn handle_gallery_request_sync(uri: &Uri, state: &WorkspaceState) -> Response<Vec<u8>> {
    let file_path = decode_request_path(uri);
    if !state.is_path_authorized(&file_path) {
        return build_text_response(StatusCode::FORBIDDEN, "未經授權的圖片路徑");
    }

    if !file_path.is_file() {
        return build_text_response(StatusCode::NOT_FOUND, "找不到指定的圖片檔案");
    }

    let mode = parse_serve_mode(uri);
    match thumbnail::serve_image_bytes(&file_path, mode, state.thumb_cache_dir()) {
        Ok((bytes, mime)) => Response::builder()
            .status(StatusCode::OK)
            .header("Content-Type", mime)
            .header("Cache-Control", "public, max-age=31536000, immutable")
            .body(bytes)
            .unwrap_or_else(|_| {
                build_text_response(StatusCode::INTERNAL_SERVER_ERROR, "回應建構失敗")
            }),
        Err(GalleryError::NotFound(msg)) => build_text_response(StatusCode::NOT_FOUND, &msg),
        Err(err) => build_text_response(StatusCode::INTERNAL_SERVER_ERROR, &err.to_string()),
    }
}

/// 處理 Tauri 非同步 `gallery://` 請求，使用信號量限制並行解碼數並於 blocking 執行緒執行
pub fn handle_gallery_protocol<R: tauri::Runtime>(
    ctx: tauri::UriSchemeContext<'_, R>,
    request: tauri::http::Request<Vec<u8>>,
    responder: tauri::UriSchemeResponder,
) {
    let app_handle = ctx.app_handle().clone();
    let uri = request.uri().clone();

    tauri::async_runtime::spawn(async move {
        let state = app_handle.state::<WorkspaceState>();
        let semaphore = state.thumb_semaphore();
        let Ok(_permit) = semaphore.acquire_owned().await else {
            responder.respond(build_text_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "縮圖服務已關閉",
            ));
            return;
        };

        let app_for_blocking = app_handle.clone();
        let response = tauri::async_runtime::spawn_blocking(move || {
            let state = app_for_blocking.state::<WorkspaceState>();
            handle_gallery_request_sync(&uri, state.inner())
        })
        .await
        .unwrap_or_else(|err| {
            build_text_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                &format!("縮圖處理任務失敗：{err}"),
            )
        });

        responder.respond(response);
    });
}
