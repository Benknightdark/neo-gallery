use std::path::PathBuf;

use tauri::State;

use crate::domain::{BatchOperationReport, ConflictStrategy, DeleteMode, FolderNode, ScanResult};
use crate::error::GalleryError;
use crate::services::{file_ops, scanner, thumbnail};
use crate::state::WorkspaceState;

/// 開啟並遞迴掃描指定目錄的所有圖片與子樹結構
#[tauri::command]
pub async fn scan_directory(
    root_path: String,
    include_hidden: Option<bool>,
    state: State<'_, WorkspaceState>,
) -> Result<ScanResult, GalleryError> {
    let canonical_root = state.authorize_root(std::path::Path::new(&root_path))?;
    let show_hidden = include_hidden.unwrap_or(false);

    tauri::async_runtime::spawn_blocking(move || {
        scanner::scan_directory(&canonical_root, show_hidden)
    })
    .await
    .map_err(|err| GalleryError::Internal(err.to_string()))?
}

/// 批次複製圖片至目標資料夾（來源須位於已授權根目錄內）
#[tauri::command]
pub async fn copy_images(
    source_paths: Vec<String>,
    target_dir: String,
    conflict_strategy: ConflictStrategy,
    state: State<'_, WorkspaceState>,
) -> Result<BatchOperationReport, GalleryError> {
    let mut authorized_sources = Vec::with_capacity(source_paths.len());
    for raw in source_paths {
        authorized_sources.push(state.ensure_authorized_path(std::path::Path::new(&raw))?);
    }
    let target = PathBuf::from(target_dir);

    tauri::async_runtime::spawn_blocking(move || {
        file_ops::copy_images(&authorized_sources, &target, conflict_strategy)
    })
    .await
    .map_err(|err| GalleryError::Internal(err.to_string()))?
}

/// 批次搬移圖片至目標資料夾（來源須位於已授權根目錄內）
#[tauri::command]
pub async fn move_images(
    source_paths: Vec<String>,
    target_dir: String,
    conflict_strategy: ConflictStrategy,
    state: State<'_, WorkspaceState>,
) -> Result<BatchOperationReport, GalleryError> {
    let mut authorized_sources = Vec::with_capacity(source_paths.len());
    for raw in source_paths {
        authorized_sources.push(state.ensure_authorized_path(std::path::Path::new(&raw))?);
    }
    let target = PathBuf::from(target_dir);

    tauri::async_runtime::spawn_blocking(move || {
        file_ops::move_images(&authorized_sources, &target, conflict_strategy)
    })
    .await
    .map_err(|err| GalleryError::Internal(err.to_string()))?
}

/// 批次刪除圖片（移至系統垃圾桶或永久刪除）
#[tauri::command]
pub async fn delete_images(
    paths: Vec<String>,
    mode: DeleteMode,
    state: State<'_, WorkspaceState>,
) -> Result<BatchOperationReport, GalleryError> {
    let mut authorized_paths = Vec::with_capacity(paths.len());
    for raw in paths {
        authorized_paths.push(state.ensure_authorized_path(std::path::Path::new(&raw))?);
    }

    tauri::async_runtime::spawn_blocking(move || file_ops::delete_images(&authorized_paths, mode))
        .await
        .map_err(|err| GalleryError::Internal(err.to_string()))
}

/// 重新命名單張圖片並回傳新路徑
#[tauri::command]
pub async fn rename_image(
    source_path: String,
    new_name: String,
    state: State<'_, WorkspaceState>,
) -> Result<String, GalleryError> {
    let authorized_source = state.ensure_authorized_path(std::path::Path::new(&source_path))?;

    let new_path = tauri::async_runtime::spawn_blocking(move || {
        file_ops::rename_image(&authorized_source, &new_name)
    })
    .await
    .map_err(|err| GalleryError::Internal(err.to_string()))??;

    Ok(new_path.to_string_lossy().into_owned())
}

/// 在已授權的父目錄下建立子資料夾
#[tauri::command]
pub async fn create_subfolder(
    parent_dir: String,
    folder_name: String,
    state: State<'_, WorkspaceState>,
) -> Result<FolderNode, GalleryError> {
    let authorized_parent = state.ensure_authorized_path(std::path::Path::new(&parent_dir))?;

    tauri::async_runtime::spawn_blocking(move || {
        file_ops::create_subfolder(&authorized_parent, &folder_name)
    })
    .await
    .map_err(|err| GalleryError::Internal(err.to_string()))?
}

/// 清除磁碟縮圖快取並回傳清除的檔案數
#[tauri::command]
pub async fn clear_thumbnail_cache(
    state: State<'_, WorkspaceState>,
) -> Result<usize, GalleryError> {
    let cache_dir = state.thumb_cache_dir().to_path_buf();

    tauri::async_runtime::spawn_blocking(move || thumbnail::clear_cache(&cache_dir))
        .await
        .map_err(|err| GalleryError::Internal(err.to_string()))?
}
