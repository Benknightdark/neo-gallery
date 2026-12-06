use std::collections::HashSet;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, RwLock};

use tokio::sync::Semaphore;

use crate::error::GalleryError;

const DEFAULT_THUMB_CONCURRENCY: usize = 8;

/// 應用程式執行期狀態：管理授權根目錄白名單與縮圖快取環境
pub struct WorkspaceState {
    authorized_roots: RwLock<HashSet<PathBuf>>,
    thumb_cache_dir: PathBuf,
    thumb_semaphore: Arc<Semaphore>,
}

impl WorkspaceState {
    pub fn new(thumb_cache_dir: PathBuf) -> Self {
        Self {
            authorized_roots: RwLock::new(HashSet::new()),
            thumb_cache_dir,
            thumb_semaphore: Arc::new(Semaphore::new(DEFAULT_THUMB_CONCURRENCY)),
        }
    }

    /// 授權並正規化使用者主動開啟的根目錄
    pub fn authorize_root(&self, root: &Path) -> Result<PathBuf, GalleryError> {
        let canonical = fs::canonicalize(root)
            .map_err(|_| GalleryError::NotFound(root.display().to_string()))?;
        if !canonical.is_dir() {
            return Err(GalleryError::TargetNotDirectory(
                canonical.display().to_string(),
            ));
        }

        let mut roots = self
            .authorized_roots
            .write()
            .map_err(|_| GalleryError::Internal("授權狀態鎖定失敗".to_string()))?;
        roots.insert(canonical.clone());
        Ok(canonical)
    }

    /// 檢查路徑是否位於任何已授權根目錄之內（防範兄弟前綴與 `..` 穿越）
    pub fn is_path_authorized(&self, path: &Path) -> bool {
        let Some(resolved) = resolve_canonical_without_traversal(path) else {
            return false;
        };
        let Ok(roots) = self.authorized_roots.read() else {
            return false;
        };
        roots.iter().any(|root| resolved.starts_with(root))
    }

    /// 驗證來源路徑是否在授權範圍內並回傳正規化路徑
    pub fn ensure_authorized_path(&self, path: &Path) -> Result<PathBuf, GalleryError> {
        if !self.is_path_authorized(path) {
            return Err(GalleryError::UnauthorizedPath(path.display().to_string()));
        }
        resolve_canonical_without_traversal(path)
            .ok_or_else(|| GalleryError::InvalidPath(path.display().to_string()))
    }

    pub fn thumb_cache_dir(&self) -> &Path {
        &self.thumb_cache_dir
    }

    pub fn thumb_semaphore(&self) -> Arc<Semaphore> {
        Arc::clone(&self.thumb_semaphore)
    }
}

/// 解析實體路徑；若最後幾層尚未存在，尋找最深既有祖先正規化並拒絕任何 `..` 元件
fn resolve_canonical_without_traversal(path: &Path) -> Option<PathBuf> {
    if path.as_os_str().is_empty() {
        return None;
    }

    if let Ok(canonical) = fs::canonicalize(path) {
        return Some(canonical);
    }

    for ancestor in path.ancestors() {
        if ancestor.as_os_str().is_empty() {
            continue;
        }
        if let Ok(canonical_ancestor) = fs::canonicalize(ancestor) {
            let suffix = path.strip_prefix(ancestor).ok()?;
            let mut combined = canonical_ancestor;
            for component in suffix.components() {
                match component {
                    Component::Normal(part) => combined.push(part),
                    Component::CurDir => {}
                    Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                        return None;
                    }
                }
            }
            return Some(combined);
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::tempdir;

    use super::WorkspaceState;

    #[test]
    fn authorizes_root_and_rejects_sibling_or_traversal_paths() {
        let base = tempdir().expect("create tempdir");
        let root = base.path().join("photos");
        let nested = root.join("2026").join("tokyo");
        let sibling = base.path().join("photos2");
        fs::create_dir_all(&nested).expect("create nested");
        fs::create_dir_all(&sibling).expect("create sibling");

        let img_inside = nested.join("pic.png");
        let img_sibling = sibling.join("secret.png");
        fs::write(&img_inside, b"png").expect("write inside");
        fs::write(&img_sibling, b"png").expect("write sibling");

        let state = WorkspaceState::new(base.path().join("cache"));
        let canonical_root = state.authorize_root(&root).expect("authorize root");

        assert!(state.is_path_authorized(&canonical_root));
        assert!(state.is_path_authorized(&img_inside));
        assert!(state.is_path_authorized(&nested.join("missing.png")));

        // 兄弟目錄前綴陷阱（/photos2 不應匹配 /photos）
        assert!(!state.is_path_authorized(&img_sibling));

        // 路徑穿越嘗試（即使目標存在於 root 外或不存在）
        assert!(!state.is_path_authorized(&root.join("..").join("photos2").join("secret.png")));
        assert!(!state.is_path_authorized(&root.join("..").join("missing_outside.png")));
    }
}
