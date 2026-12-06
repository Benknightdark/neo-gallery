use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use walkdir::WalkDir;

use crate::domain::{FolderNode, ImageEntry, ScanResult};
use crate::error::GalleryError;

const SUPPORTED_EXTENSIONS: &[&str] = &[
    "jpg", "jpeg", "png", "gif", "webp", "bmp", "svg", "avif", "ico", "tif", "tiff", "heic", "heif",
];

const IGNORED_DIR_NAMES: &[&str] = &["node_modules", "@eaDir"];

/// 判斷檔案是否為支援的圖片格式（排除 macOS AppleDouble 暫存檔）
pub fn is_supported_image(path: &Path) -> bool {
    let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    if file_name.starts_with("._") {
        return false;
    }

    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    let lower = ext.to_ascii_lowercase();
    SUPPORTED_EXTENSIONS.contains(&lower.as_str())
}

fn should_descend(entry: &walkdir::DirEntry, include_hidden: bool) -> bool {
    if entry.depth() == 0 {
        return true;
    }

    let name = entry.file_name().to_string_lossy();
    if name.starts_with("._") {
        return false;
    }

    if !include_hidden && name.starts_with('.') {
        return false;
    }

    if entry.file_type().is_dir() && IGNORED_DIR_NAMES.contains(&name.as_ref()) {
        return false;
    }

    true
}

fn to_posix_relative(root: &Path, target: &Path) -> String {
    match target.strip_prefix(root) {
        Ok(rel) => rel
            .components()
            .filter_map(|c| match c {
                std::path::Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("/"),
        Err(_) => String::new(),
    }
}

/// 遞迴掃描指定根目錄下的所有子目錄與支援圖片，建立完整目錄子樹
pub fn scan_directory(root_path: &Path, include_hidden: bool) -> Result<ScanResult, GalleryError> {
    let canonical_root = fs::canonicalize(root_path)
        .map_err(|_| GalleryError::NotFound(root_path.display().to_string()))?;
    if !canonical_root.is_dir() {
        return Err(GalleryError::TargetNotDirectory(
            canonical_root.display().to_string(),
        ));
    }

    let root_name = canonical_root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| canonical_root.display().to_string());

    let mut dir_children: HashMap<PathBuf, Vec<PathBuf>> = HashMap::new();
    let mut direct_counts: HashMap<PathBuf, usize> = HashMap::new();
    dir_children.insert(canonical_root.clone(), Vec::new());
    direct_counts.insert(canonical_root.clone(), 0);

    let mut images: Vec<ImageEntry> = Vec::new();
    let mut skipped_entries: usize = 0;

    let walker = WalkDir::new(&canonical_root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| should_descend(entry, include_hidden));

    for entry_res in walker {
        let entry = match entry_res {
            Ok(e) => e,
            Err(_) => {
                skipped_entries += 1;
                continue;
            }
        };

        let path = entry.path().to_path_buf();
        if entry.file_type().is_dir() {
            dir_children.entry(path.clone()).or_default();
            direct_counts.entry(path.clone()).or_insert(0);

            if entry.depth() > 0
                && let Some(parent) = path.parent()
            {
                dir_children
                    .entry(parent.to_path_buf())
                    .or_default()
                    .push(path);
            }
            continue;
        }

        if !entry.file_type().is_file() || !is_supported_image(&path) {
            continue;
        }

        let Ok(metadata) = entry.metadata() else {
            skipped_entries += 1;
            continue;
        };

        let modified_ms = metadata
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
            .unwrap_or(0);

        let parent_path = path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| canonical_root.clone());

        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let extension = path
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        let (width, height) = match image::image_dimensions(&path) {
            Ok((w, h)) => (Some(w), Some(h)),
            Err(_) => (None, None),
        };

        let relative_dir = to_posix_relative(&canonical_root, &parent_path);

        *direct_counts.entry(parent_path.clone()).or_insert(0) += 1;

        images.push(ImageEntry {
            path: path.to_string_lossy().into_owned(),
            name,
            parent_dir: parent_path.to_string_lossy().into_owned(),
            relative_dir,
            extension,
            size_bytes: metadata.len(),
            modified_ms,
            width,
            height,
        });
    }

    images.sort_by(|a, b| {
        a.relative_dir
            .to_lowercase()
            .cmp(&b.relative_dir.to_lowercase())
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.name.cmp(&b.name))
    });

    let tree = build_folder_tree(
        &canonical_root,
        &canonical_root,
        &dir_children,
        &direct_counts,
    );

    Ok(ScanResult {
        root_path: canonical_root.to_string_lossy().into_owned(),
        root_name,
        tree,
        images,
        skipped_entries,
    })
}

fn build_folder_tree(
    root: &Path,
    current: &Path,
    dir_children: &HashMap<PathBuf, Vec<PathBuf>>,
    direct_counts: &HashMap<PathBuf, usize>,
) -> FolderNode {
    let mut children: Vec<FolderNode> = dir_children
        .get(current)
        .map(|list| {
            list.iter()
                .map(|child| build_folder_tree(root, child, dir_children, direct_counts))
                .collect()
        })
        .unwrap_or_default();

    children.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.name.cmp(&b.name))
    });

    let direct_image_count = direct_counts.get(current).copied().unwrap_or(0);
    let children_total: usize = children.iter().map(|c| c.total_image_count).sum();
    let total_image_count = direct_image_count + children_total;

    let name = current
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| current.display().to_string());

    FolderNode {
        path: current.to_string_lossy().into_owned(),
        name,
        relative_path: to_posix_relative(root, current),
        direct_image_count,
        total_image_count,
        children,
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use image::{ImageFormat, Rgba, RgbaImage};
    use tempfile::tempdir;

    use super::{is_supported_image, scan_directory};

    fn write_test_png(path: &Path, width: u32, height: u32) {
        let img = RgbaImage::from_pixel(width, height, Rgba([64, 128, 255, 255]));
        img.save_with_format(path, ImageFormat::Png)
            .expect("save test png");
    }

    #[test]
    fn scans_recursively_filters_non_images_and_rolls_up_counts() {
        let dir = tempdir().expect("create tempdir");
        let root = dir.path().join("gallery");
        let level1 = root.join("2026");
        let level2 = level1.join("Tokyo");
        let empty_sub = root.join("EmptyFolder");
        let hidden_dir = root.join(".git");

        fs::create_dir_all(&level2).expect("create level2");
        fs::create_dir_all(&empty_sub).expect("create empty");
        fs::create_dir_all(&hidden_dir).expect("create hidden");

        write_test_png(&root.join("cover.PNG"), 120, 80);
        write_test_png(&level1.join("a.png"), 64, 64);
        write_test_png(&level2.join("b.png"), 200, 100);
        fs::write(
            level2.join("vector.svg"),
            b"<svg xmlns='http://www.w3.org/2000/svg'/>",
        )
        .expect("write svg");
        fs::write(root.join("notes.txt"), b"not an image").expect("write txt");
        fs::write(root.join("._cover.png"), b"appledouble").expect("write appledouble");
        write_test_png(&hidden_dir.join("ignored.png"), 10, 10);

        let result = scan_directory(&root, false).expect("scan_directory succeeds");

        assert_eq!(result.root_name, "gallery");
        assert_eq!(result.images.len(), 4);
        assert_eq!(result.tree.direct_image_count, 1);
        assert_eq!(result.tree.total_image_count, 4);

        // 驗證子樹結構與順序（2026, EmptyFolder，不應含 .git）
        assert_eq!(result.tree.children.len(), 2);
        let child_2026 = &result.tree.children[0];
        assert_eq!(child_2026.name, "2026");
        assert_eq!(child_2026.direct_image_count, 1);
        assert_eq!(child_2026.total_image_count, 3);
        assert_eq!(child_2026.children.len(), 1);

        let child_tokyo = &child_2026.children[0];
        assert_eq!(child_tokyo.name, "Tokyo");
        assert_eq!(child_tokyo.relative_path, "2026/Tokyo");
        assert_eq!(child_tokyo.direct_image_count, 2);
        assert_eq!(child_tokyo.total_image_count, 2);

        let child_empty = &result.tree.children[1];
        assert_eq!(child_empty.name, "EmptyFolder");
        assert_eq!(child_empty.total_image_count, 0);

        let cover = result
            .images
            .iter()
            .find(|img| img.name == "cover.PNG")
            .expect("cover found");
        assert_eq!(cover.extension, "png");
        assert_eq!(cover.width, Some(120));
        assert_eq!(cover.height, Some(80));
        assert_eq!(cover.relative_dir, "");
    }

    #[test]
    fn supported_image_checks_extensions_and_excludes_appledouble() {
        assert!(is_supported_image(Path::new("/tmp/photo.JPG")));
        assert!(is_supported_image(Path::new("/tmp/icon.webp")));
        assert!(is_supported_image(Path::new("/tmp/art.heic")));
        assert!(!is_supported_image(Path::new("/tmp/._photo.jpg")));
        assert!(!is_supported_image(Path::new("/tmp/readme.md")));
    }
}
