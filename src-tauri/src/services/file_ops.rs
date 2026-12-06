use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use crate::domain::{
    BatchItemResult, BatchItemStatus, BatchOperationReport, ConflictStrategy, DeleteMode,
    FolderNode,
};
use crate::error::GalleryError;

/// 驗證單一檔名或資料夾名稱是否安全合法（拒絕路徑分隔符號與穿越字元）
pub fn validate_single_name(name: &str) -> Result<String, GalleryError> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(GalleryError::InvalidFileName("名稱不可為空".to_string()));
    }
    if trimmed == "." || trimmed == ".." || trimmed.contains('/') || trimmed.contains('\\') {
        return Err(GalleryError::InvalidPath(format!(
            "名稱不可包含路徑分隔符號或穿越字元：{name}"
        )));
    }
    if trimmed.contains('\0') {
        return Err(GalleryError::InvalidFileName(
            "名稱包含不合法的空字元".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

fn is_same_file_target(source: &Path, target: &Path) -> bool {
    let Ok(src_parent) = source
        .parent()
        .ok_or(())
        .and_then(|p| fs::canonicalize(p).map_err(|_| ()))
    else {
        return false;
    };
    let Ok(dst_parent) = target
        .parent()
        .ok_or(())
        .and_then(|p| fs::canonicalize(p).map_err(|_| ()))
    else {
        return false;
    };
    src_parent == dst_parent && source.file_name() == target.file_name()
}

/// 依衝突策略決定實際目標路徑；若應略過則回傳 `Ok(None)`
pub fn resolve_conflict_path(
    source: &Path,
    target_dir: &Path,
    file_name: &str,
    strategy: ConflictStrategy,
) -> Result<Option<PathBuf>, GalleryError> {
    let candidate = target_dir.join(file_name);
    let same_target = is_same_file_target(source, &candidate);

    if same_target {
        return match strategy {
            ConflictStrategy::AutoRename => Ok(Some(next_available_name(target_dir, file_name)?)),
            ConflictStrategy::Skip | ConflictStrategy::Overwrite => Ok(None),
        };
    }

    if !candidate.exists() {
        return Ok(Some(candidate));
    }

    match strategy {
        ConflictStrategy::Skip => Ok(None),
        ConflictStrategy::Overwrite => Ok(Some(candidate)),
        ConflictStrategy::AutoRename => Ok(Some(next_available_name(target_dir, file_name)?)),
    }
}

fn next_available_name(target_dir: &Path, file_name: &str) -> Result<PathBuf, GalleryError> {
    let file_path = Path::new(file_name);
    let stem = file_path
        .file_stem()
        .and_then(OsStr::to_str)
        .unwrap_or(file_name);
    let ext = file_path.extension().and_then(OsStr::to_str);

    for idx in 1_u32..=10_000 {
        let next_name = match ext {
            Some(e) if !e.is_empty() => format!("{stem} ({idx}).{e}"),
            _ => format!("{stem} ({idx})"),
        };
        let candidate = target_dir.join(next_name);
        if !candidate.exists() {
            return Ok(candidate);
        }
    }

    Err(GalleryError::AlreadyExists(format!(
        "無法為 {file_name} 產生不重複的檔案名稱"
    )))
}

fn ensure_target_directory(target_dir: &Path) -> Result<PathBuf, GalleryError> {
    let canonical = fs::canonicalize(target_dir)
        .map_err(|_| GalleryError::NotFound(target_dir.display().to_string()))?;
    if !canonical.is_dir() {
        return Err(GalleryError::TargetNotDirectory(
            canonical.display().to_string(),
        ));
    }
    Ok(canonical)
}

fn finalize_report(items: Vec<BatchItemResult>) -> BatchOperationReport {
    let mut succeeded = 0_usize;
    let mut skipped = 0_usize;
    let mut failed = 0_usize;

    for item in &items {
        match item.status {
            BatchItemStatus::Succeeded => succeeded += 1,
            BatchItemStatus::Skipped => skipped += 1,
            BatchItemStatus::Failed => failed += 1,
        }
    }

    BatchOperationReport {
        succeeded,
        skipped,
        failed,
        items,
    }
}

/// 批次複製圖片至目標資料夾
pub fn copy_images(
    sources: &[PathBuf],
    target_dir: &Path,
    strategy: ConflictStrategy,
) -> Result<BatchOperationReport, GalleryError> {
    let canonical_target = ensure_target_directory(target_dir)?;
    let mut results = Vec::with_capacity(sources.len());

    for source in sources {
        let source_str = source.to_string_lossy().into_owned();
        if !source.is_file() {
            results.push(BatchItemResult {
                source_path: source_str,
                target_path: None,
                status: BatchItemStatus::Failed,
                error: Some("來源圖片不存在或不是檔案".to_string()),
            });
            continue;
        }

        let Some(file_name) = source.file_name().and_then(OsStr::to_str) else {
            results.push(BatchItemResult {
                source_path: source_str,
                target_path: None,
                status: BatchItemStatus::Failed,
                error: Some("無法讀取來源檔案名稱".to_string()),
            });
            continue;
        };

        match resolve_conflict_path(source, &canonical_target, file_name, strategy) {
            Ok(Some(dest)) => match fs::copy(source, &dest) {
                Ok(_) => results.push(BatchItemResult {
                    source_path: source_str,
                    target_path: Some(dest.to_string_lossy().into_owned()),
                    status: BatchItemStatus::Succeeded,
                    error: None,
                }),
                Err(err) => results.push(BatchItemResult {
                    source_path: source_str,
                    target_path: None,
                    status: BatchItemStatus::Failed,
                    error: Some(err.to_string()),
                }),
            },
            Ok(None) => results.push(BatchItemResult {
                source_path: source_str,
                target_path: None,
                status: BatchItemStatus::Skipped,
                error: None,
            }),
            Err(err) => results.push(BatchItemResult {
                source_path: source_str,
                target_path: None,
                status: BatchItemStatus::Failed,
                error: Some(err.to_string()),
            }),
        }
    }

    Ok(finalize_report(results))
}

/// 批次搬移圖片至目標資料夾（跨磁碟掛載點自動降級為複製後刪除原檔）
pub fn move_images(
    sources: &[PathBuf],
    target_dir: &Path,
    strategy: ConflictStrategy,
) -> Result<BatchOperationReport, GalleryError> {
    let canonical_target = ensure_target_directory(target_dir)?;
    let mut results = Vec::with_capacity(sources.len());

    for source in sources {
        let source_str = source.to_string_lossy().into_owned();
        if !source.is_file() {
            results.push(BatchItemResult {
                source_path: source_str,
                target_path: None,
                status: BatchItemStatus::Failed,
                error: Some("來源圖片不存在或不是檔案".to_string()),
            });
            continue;
        }

        let Some(file_name) = source.file_name().and_then(OsStr::to_str) else {
            results.push(BatchItemResult {
                source_path: source_str,
                target_path: None,
                status: BatchItemStatus::Failed,
                error: Some("無法讀取來源檔案名稱".to_string()),
            });
            continue;
        };

        match resolve_conflict_path(source, &canonical_target, file_name, strategy) {
            Ok(Some(dest)) => {
                let moved = match fs::rename(source, &dest) {
                    Ok(()) => Ok(()),
                    Err(_) => fs::copy(source, &dest).and_then(|_| fs::remove_file(source)),
                };
                match moved {
                    Ok(()) => results.push(BatchItemResult {
                        source_path: source_str,
                        target_path: Some(dest.to_string_lossy().into_owned()),
                        status: BatchItemStatus::Succeeded,
                        error: None,
                    }),
                    Err(err) => results.push(BatchItemResult {
                        source_path: source_str,
                        target_path: None,
                        status: BatchItemStatus::Failed,
                        error: Some(err.to_string()),
                    }),
                }
            }
            Ok(None) => results.push(BatchItemResult {
                source_path: source_str,
                target_path: None,
                status: BatchItemStatus::Skipped,
                error: None,
            }),
            Err(err) => results.push(BatchItemResult {
                source_path: source_str,
                target_path: None,
                status: BatchItemStatus::Failed,
                error: Some(err.to_string()),
            }),
        }
    }

    Ok(finalize_report(results))
}

/// 批次刪除圖片（移至系統垃圾桶或永久刪除）
pub fn delete_images(paths: &[PathBuf], mode: DeleteMode) -> BatchOperationReport {
    let mut results = Vec::with_capacity(paths.len());

    for path in paths {
        let source_str = path.to_string_lossy().into_owned();
        if !path.is_file() {
            results.push(BatchItemResult {
                source_path: source_str,
                target_path: None,
                status: BatchItemStatus::Failed,
                error: Some("找不到目標圖片檔案".to_string()),
            });
            continue;
        }

        let op_res: Result<(), String> = match mode {
            DeleteMode::Trash => trash::delete(path).map_err(|e| e.to_string()),
            DeleteMode::Permanent => fs::remove_file(path).map_err(|e| e.to_string()),
        };

        match op_res {
            Ok(()) => results.push(BatchItemResult {
                source_path: source_str,
                target_path: None,
                status: BatchItemStatus::Succeeded,
                error: None,
            }),
            Err(err) => results.push(BatchItemResult {
                source_path: source_str,
                target_path: None,
                status: BatchItemStatus::Failed,
                error: Some(err),
            }),
        }
    }

    finalize_report(results)
}

/// 重新命名單張圖片，回傳正規化後的新路徑
pub fn rename_image(source: &Path, new_name: &str) -> Result<PathBuf, GalleryError> {
    if !source.is_file() {
        return Err(GalleryError::NotFound(source.display().to_string()));
    }
    let clean_name = validate_single_name(new_name)?;
    let Some(parent) = source.parent() else {
        return Err(GalleryError::InvalidPath(source.display().to_string()));
    };

    let dest = parent.join(&clean_name);
    if source.file_name() == Some(OsStr::new(&clean_name)) {
        return Ok(source.to_path_buf());
    }

    if dest.exists() {
        let src_canon = fs::canonicalize(source).ok();
        let dst_canon = fs::canonicalize(&dest).ok();
        // 若在大小寫不敏感的檔案系統上僅變更檔名大小寫，兩者正規化 inode 相同則允許改名
        if src_canon != dst_canon {
            return Err(GalleryError::AlreadyExists(dest.display().to_string()));
        }
    }

    fs::rename(source, &dest)?;
    Ok(dest)
}

/// 在指定父資料夾底下建立新的子資料夾
pub fn create_subfolder(parent_dir: &Path, folder_name: &str) -> Result<FolderNode, GalleryError> {
    let canonical_parent = ensure_target_directory(parent_dir)?;
    let clean_name = validate_single_name(folder_name)?;
    let target = canonical_parent.join(&clean_name);

    if target.exists() {
        return Err(GalleryError::AlreadyExists(target.display().to_string()));
    }

    fs::create_dir(&target)?;
    let canonical_target = fs::canonicalize(&target)?;

    Ok(FolderNode {
        path: canonical_target.to_string_lossy().into_owned(),
        name: clean_name.clone(),
        relative_path: clean_name,
        direct_image_count: 0,
        total_image_count: 0,
        children: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::tempdir;

    use crate::domain::{BatchItemStatus, ConflictStrategy, DeleteMode};
    use crate::error::GalleryError;

    use super::{copy_images, create_subfolder, delete_images, move_images, rename_image};

    #[test]
    fn copy_handles_auto_rename_skip_overwrite_and_self_copy() {
        let base = tempdir().expect("tempdir");
        let src_dir = base.path().join("src");
        let dst_dir = base.path().join("dst");
        fs::create_dir_all(&src_dir).expect("mkdir src");
        fs::create_dir_all(&dst_dir).expect("mkdir dst");

        let src_file = src_dir.join("photo.jpg");
        fs::write(&src_file, b"new-content").expect("write src");
        let existing_dst = dst_dir.join("photo.jpg");
        fs::write(&existing_dst, b"old-content").expect("write dst");

        // AutoRename 應產生 photo (1).jpg
        let rep_rename = copy_images(
            std::slice::from_ref(&src_file),
            &dst_dir,
            ConflictStrategy::AutoRename,
        )
        .expect("copy autorename");
        assert_eq!(rep_rename.succeeded, 1);
        assert!(dst_dir.join("photo (1).jpg").is_file());
        assert_eq!(
            fs::read(&existing_dst).expect("read existing"),
            b"old-content"
        );

        // Skip 應略過不覆寫
        let rep_skip = copy_images(
            std::slice::from_ref(&src_file),
            &dst_dir,
            ConflictStrategy::Skip,
        )
        .expect("copy skip");
        assert_eq!(rep_skip.skipped, 1);
        assert_eq!(rep_skip.items[0].status, BatchItemStatus::Skipped);

        // Overwrite 應覆寫目標
        let rep_over = copy_images(
            std::slice::from_ref(&src_file),
            &dst_dir,
            ConflictStrategy::Overwrite,
        )
        .expect("copy overwrite");
        assert_eq!(rep_over.succeeded, 1);
        assert_eq!(
            fs::read(&existing_dst).expect("read overwritten"),
            b"new-content"
        );

        // 覆寫自身應保護並略過（不截斷原檔）
        let rep_self = copy_images(
            std::slice::from_ref(&src_file),
            &src_dir,
            ConflictStrategy::Overwrite,
        )
        .expect("self copy overwrite");
        assert_eq!(rep_self.skipped, 1);
        assert_eq!(fs::read(&src_file).expect("read self"), b"new-content");
    }

    #[test]
    fn move_rename_create_subfolder_and_permanent_delete_work() {
        let base = tempdir().expect("tempdir");
        let src_dir = base.path().join("src");
        fs::create_dir_all(&src_dir).expect("mkdir src");

        let sub = create_subfolder(&src_dir, "2026-Trip").expect("create subfolder");
        assert_eq!(sub.name, "2026-Trip");
        let sub_path = std::path::PathBuf::from(&sub.path);

        let pic = src_dir.join("shot.png");
        fs::write(&pic, b"img-bytes").expect("write pic");

        // 搬移到新建子資料夾
        let move_rep = move_images(
            std::slice::from_ref(&pic),
            &sub_path,
            ConflictStrategy::AutoRename,
        )
        .expect("move");
        assert_eq!(move_rep.succeeded, 1);
        assert!(!pic.exists());
        let moved_pic = sub_path.join("shot.png");
        assert!(moved_pic.is_file());

        // 非法改名（路徑穿越）應被拒絕
        let err = rename_image(&moved_pic, "../escape.png").expect_err("reject traversal");
        assert!(matches!(err, GalleryError::InvalidPath(_)));

        // 合法改名
        let renamed = rename_image(&moved_pic, "sunset.png").expect("rename");
        assert!(!moved_pic.exists());
        assert!(renamed.is_file());

        // 永久刪除
        let del_rep = delete_images(std::slice::from_ref(&renamed), DeleteMode::Permanent);
        assert_eq!(del_rep.succeeded, 1);
        assert!(!renamed.exists());
    }
}
