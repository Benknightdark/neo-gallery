use serde::{Serialize, Serializer};
use thiserror::Error;

/// Neo Gallery 後端統一結構化錯誤列舉
#[derive(Debug, Error)]
pub enum GalleryError {
    #[error("無效的路徑或名稱：{0}")]
    InvalidPath(String),

    #[error("存取被拒絕，路徑不在已授權目錄範圍內：{0}")]
    UnauthorizedPath(String),

    #[error("找不到目標檔案或目錄：{0}")]
    NotFound(String),

    #[error("目標路徑不是有效的資料夾：{0}")]
    TargetNotDirectory(String),

    #[error("目標檔案或資料夾已存在：{0}")]
    AlreadyExists(String),

    #[error("檔案或資料夾名稱不合法：{0}")]
    InvalidFileName(String),

    #[error("檔案系統 I/O 錯誤：{0}")]
    Io(#[from] std::io::Error),

    #[error("移至系統垃圾桶失敗：{0}")]
    Trash(String),

    #[error("圖片解碼或編碼失敗：{0}")]
    ImageDecode(String),

    #[error("系統內部錯誤：{0}")]
    Internal(String),
}

impl GalleryError {
    /// 回傳穩定的機器可讀錯誤碼
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidPath(_) => "InvalidPath",
            Self::UnauthorizedPath(_) => "UnauthorizedPath",
            Self::NotFound(_) => "NotFound",
            Self::TargetNotDirectory(_) => "TargetNotDirectory",
            Self::AlreadyExists(_) => "AlreadyExists",
            Self::InvalidFileName(_) => "InvalidFileName",
            Self::Io(_) => "Io",
            Self::Trash(_) => "Trash",
            Self::ImageDecode(_) => "ImageDecode",
            Self::Internal(_) => "Internal",
        }
    }
}

#[derive(Serialize)]
struct SerializedError<'a> {
    code: &'static str,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<&'a str>,
}

impl Serialize for GalleryError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let payload = SerializedError {
            code: self.code(),
            message: self.to_string(),
            detail: None,
        };
        payload.serialize(serializer)
    }
}

#[cfg(test)]
mod tests {
    use super::GalleryError;

    #[test]
    fn serializes_error_with_code_and_message() {
        let err = GalleryError::UnauthorizedPath("/etc/passwd".to_string());
        let json = serde_json::to_value(&err).expect("serialize GalleryError");
        assert_eq!(json["code"], "UnauthorizedPath");
        assert!(
            json["message"]
                .as_str()
                .expect("message string")
                .contains("/etc/passwd")
        );
    }

    #[test]
    fn maps_all_error_codes_consistently() {
        assert_eq!(GalleryError::InvalidPath("x".into()).code(), "InvalidPath");
        assert_eq!(GalleryError::NotFound("x".into()).code(), "NotFound");
        assert_eq!(
            GalleryError::TargetNotDirectory("x".into()).code(),
            "TargetNotDirectory"
        );
        assert_eq!(
            GalleryError::AlreadyExists("x".into()).code(),
            "AlreadyExists"
        );
        assert_eq!(
            GalleryError::InvalidFileName("x".into()).code(),
            "InvalidFileName"
        );
        assert_eq!(GalleryError::Trash("x".into()).code(), "Trash");
    }
}
