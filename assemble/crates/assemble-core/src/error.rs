#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("configuration error: {0}")]
    Config(#[from] noyalib::Error),
    #[error("YAML error: {0}")]
    Yaml(#[from] noyalib::compat::serde_yaml::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("pack error: {0}")]
    Pack(String),
    #[error("backup error: {0}")]
    Backup(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("{0}")]
    User(String),
}

pub type Result<T> = std::result::Result<T, Error>;
