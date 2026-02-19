pub mod error;
pub mod schema;
pub mod connection;
pub mod discovery;
pub mod queries;

pub use error::{DbError, DbResult};
pub use schema::SchemaVersion;
pub use connection::{ConnectionPool, DbConnection, run_with_write_connection, derive_alias};
pub use discovery::{DiscoveredDb, scan_for_databases};
pub use queries::{
    query_activity_feed,
    query_commits,
    query_feature_errors,
    query_features,
    query_handoffs,
    query_memory_associations,
    query_memories,
    query_projects,
    query_quality_reflections,
    query_sessions,
    query_stats,
    search_global,
    search_memories,
};
