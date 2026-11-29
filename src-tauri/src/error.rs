/// One error type for every command. It reaches the frontend as a plain string.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Roblox isn't installed")]
    NotInstalled,
    #[allow(dead_code)] // only built on Linux
    #[error("This operating system isn't supported yet")]
    Unsupported,
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Http(#[from] reqwest::Error),
    #[error(transparent)]
    Tauri(#[from] tauri::Error),
    #[error("Couldn't read a Roblox package: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[allow(dead_code)]
    #[error("{0}")]
    Other(String),
}

impl serde::Serialize for Error {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

pub type Result<T, E = Error> = std::result::Result<T, E>;
