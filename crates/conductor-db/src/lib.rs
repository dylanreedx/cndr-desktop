pub mod error;
pub mod schema;
pub mod connection;
pub mod discovery;

pub use error::{DbError, DbResult};
pub use schema::SchemaVersion;
pub use connection::{ConnectionPool, DbConnection, run_with_write_connection, derive_alias};
pub use discovery::{DiscoveredDb, scan_for_databases};
