use thiserror::Error;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("database not found: {path}")]
    NotFound { path: String },

    #[error("not a valid Conductor database: {path}")]
    InvalidDatabase { path: String },

    #[error("no connection for: {key}")]
    ConnectionNotFound { key: String },

    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

pub type DbResult<T> = Result<T, DbError>;
