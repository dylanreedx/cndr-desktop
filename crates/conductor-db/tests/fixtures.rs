//! Test fixture builders for conductor-db integration tests.
//!
//! Provides programmatically constructed SQLite databases with deterministic
//! IDs and timestamps for predictable test assertions.

use rusqlite::Connection;
use std::sync::OnceLock;
use tempfile::NamedTempFile;

// ============================================================
// V2 FIXTURE
// ============================================================

static V2_FIXTURE: OnceLock<NamedTempFile> = OnceLock::new();

pub fn get_v2_fixture() -> &'static NamedTempFile {
    V2_FIXTURE.get_or_init(build_v2_fixture)
}

/// Build a rich V2 database with all tables populated.
///
/// Projects:  proj-alpha, proj-beta, proj-gamma
/// Features:  3 per project (feat-a1..a3, feat-b1..b3, feat-c1..c3)
/// Sessions:  2 per project
/// Memories:  3 per project + 2 global
/// Memory associations: 3 pairs
/// Handoffs:  2 total
/// Commits:   3 total
/// Feature errors: 2 total
/// Quality reflections: 3 total
pub fn build_v2_fixture() -> NamedTempFile {
    let f = NamedTempFile::new().expect("create tempfile");
    let conn = Connection::open(f.path()).expect("open db");

    conn.execute_batch(V2_DDL).expect("create V2 schema");

    // ---- Projects ----
    conn.execute_batch(
        "
        INSERT INTO projects VALUES ('proj-alpha','Alpha Project','rust','/workspace/alpha',NULL,2,1_000_000);
        INSERT INTO projects VALUES ('proj-beta', 'Beta Project', 'typescript','/workspace/beta',NULL,2,1_000_100);
        INSERT INTO projects VALUES ('proj-gamma','Gamma Project','python','/workspace/gamma',NULL,2,1_000_200);
        ",
    ).expect("insert projects");

    // ---- Sessions ----
    conn.execute_batch(
        "
        INSERT INTO sessions VALUES ('sess-a1','proj-alpha',1,'active',0,1_001_000,NULL,'Working on alpha');
        INSERT INTO sessions VALUES ('sess-a2','proj-alpha',2,'completed',0,1_002_000,1_002_500,'Alpha done');
        INSERT INTO sessions VALUES ('sess-b1','proj-beta', 1,'active',1,1_003_000,NULL,'Working on beta');
        INSERT INTO sessions VALUES ('sess-b2','proj-beta', 2,'completed',0,1_004_000,1_004_500,'Beta done');
        INSERT INTO sessions VALUES ('sess-c1','proj-gamma',1,'pending',0,NULL,NULL,NULL);
        INSERT INTO sessions VALUES ('sess-c2','proj-gamma',2,'active',0,1_005_000,NULL,'Working on gamma');
        ",
    ).expect("insert sessions");

    // ---- Features ----
    conn.execute_batch(
        "
        INSERT INTO features VALUES ('feat-a1','proj-alpha','backend',1,'Implement auth','[\"step1\"]',NULL,'pending',0,0,NULL,1_010_000,NULL,NULL,NULL);
        INSERT INTO features VALUES ('feat-a2','proj-alpha','backend',2,'Add database layer',NULL,NULL,'in_progress',1,1,'last err',1_010_100,'sess-a1',NULL,NULL);
        INSERT INTO features VALUES ('feat-a3','proj-alpha','frontend',1,'Build UI components',NULL,NULL,'passed',2,0,NULL,1_010_200,'sess-a2','abc123',NULL);
        INSERT INTO features VALUES ('feat-b1','proj-beta','api',1,'REST endpoints',NULL,NULL,'pending',0,0,NULL,1_020_000,NULL,NULL,NULL);
        INSERT INTO features VALUES ('feat-b2','proj-beta','api',2,'GraphQL schema',NULL,NULL,'failed',1,2,'compile error',1_020_100,'sess-b1',NULL,NULL);
        INSERT INTO features VALUES ('feat-b3','proj-beta','testing',1,'Write integration tests',NULL,NULL,'blocked',3,0,NULL,1_020_200,NULL,NULL,NULL);
        INSERT INTO features VALUES ('feat-c1','proj-gamma','ml',1,'Train model','[\"train\",\"eval\"]',NULL,'pending',0,0,NULL,1_030_000,NULL,NULL,NULL);
        INSERT INTO features VALUES ('feat-c2','proj-gamma','ml',2,'Optimize inference',NULL,NULL,'passed',1,0,NULL,1_030_100,'sess-c2','def456',NULL);
        INSERT INTO features VALUES ('feat-c3','proj-gamma','ml',1,'Deploy model',NULL,NULL,'archived',0,0,NULL,1_030_200,NULL,NULL,'Descoped');
        ",
    ).expect("insert features");

    // ---- Memories ----
    conn.execute_batch(
        "
        INSERT INTO memories VALUES ('mem-a1','proj-alpha','rust-patterns','Use Arc for shared state','[\"rust\",\"patterns\"]','pattern',0.9,5,1_040_000,1_041_000);
        INSERT INTO memories VALUES ('mem-a2','proj-alpha','db-decisions','Use SQLite for storage',NULL,'decision',0.8,2,1_040_100,NULL);
        INSERT INTO memories VALUES ('mem-b1','proj-beta','ts-gotcha','Always handle promise rejections','[\"typescript\",\"async\"]','gotcha',0.7,3,1_050_000,NULL);
        INSERT INTO memories VALUES ('mem-b2','proj-beta','api-design','REST over GraphQL for this project',NULL,'decision',0.6,1,1_050_100,NULL);
        INSERT INTO memories VALUES ('mem-c1','proj-gamma','ml-convention','Use PyTorch for training','[\"python\",\"ml\"]','convention',0.85,4,1_060_000,NULL);
        INSERT INTO memories VALUES ('mem-g1',NULL,'global-pattern','Cross-project: always write tests','[\"testing\",\"quality\"]','pattern',0.95,10,1_070_000,1_071_000);
        INSERT INTO memories VALUES ('mem-g2',NULL,'global-decision','Use semantic versioning',NULL,'decision',0.75,6,1_070_100,NULL);
        ",
    ).expect("insert memories");

    // ---- Memory associations ----
    conn.execute_batch(
        "
        INSERT INTO memory_associations VALUES ('assoc-1','mem-a1','mem-g1','related_to',1_080_000);
        INSERT INTO memory_associations VALUES ('assoc-2','mem-b1','mem-b2','updates',1_080_100);
        INSERT INTO memory_associations VALUES ('assoc-3','mem-g1','mem-c1','related_to',1_080_200);
        ",
    ).expect("insert memory_associations");

    // ---- Handoffs ----
    conn.execute_batch(
        "
        INSERT INTO handoffs VALUES ('hoff-1','proj-alpha','sess-a1','Implement auth module','[\"add tests\",\"review PR\"]',NULL,'[\"src/auth.rs\"]','aaa111',1_090_000);
        INSERT INTO handoffs VALUES ('hoff-2','proj-beta','sess-b1','Review REST endpoints','[\"run CI\"]','[\"CI is broken\"]','[\"api.ts\"]',NULL,1_090_100);
        ",
    ).expect("insert handoffs");

    // ---- Commits ----
    conn.execute_batch(
        "
        INSERT INTO commits VALUES ('commit-1','feat-a3','sess-a2','abc123','Add UI components','[\"ui.rs\",\"main.rs\"]',1_100_000);
        INSERT INTO commits VALUES ('commit-2','feat-c2','sess-c2','def456','Optimize inference loop','[\"model.py\"]',1_100_100);
        INSERT INTO commits VALUES ('commit-3','feat-a2','sess-a1','ghi789','WIP: database layer',NULL,1_100_200);
        ",
    ).expect("insert commits");

    // ---- Feature errors ----
    conn.execute_batch(
        "
        INSERT INTO feature_errors VALUES ('err-1','feat-b2','sess-b1','Compilation failed','build_error',NULL,1,1_110_000);
        INSERT INTO feature_errors VALUES ('err-2','feat-b2','sess-b1','Type mismatch in schema','test_failure','stack trace here',2,1_110_100);
        ",
    ).expect("insert feature_errors");

    // ---- Quality reflections ----
    conn.execute_batch(
        "
        INSERT INTO quality_reflections VALUES ('qr-1','proj-alpha','feat-a3','sess-a2',NULL,'feature_complete','[\"skipped edge case\"]',NULL,NULL,NULL,NULL,'[\"needs cleanup\"]',0,NULL,NULL,1_120_000);
        INSERT INTO quality_reflections VALUES ('qr-2','proj-beta',NULL,'sess-b1','hoff-2','handoff',NULL,'[\"no unit tests\"]',NULL,NULL,NULL,NULL,0,NULL,NULL,1_120_100);
        INSERT INTO quality_reflections VALUES ('qr-3','proj-alpha',NULL,'sess-a2',NULL,'session_complete',NULL,NULL,NULL,'[\"auth coverage incomplete\"]',NULL,NULL,1,1_121_000,'Fixed in next session',1_120_200);
        ",
    ).expect("insert quality_reflections");

    f
}

// ============================================================
// V1 FIXTURE
// ============================================================

static V1_FIXTURE: OnceLock<NamedTempFile> = OnceLock::new();

pub fn get_v1_fixture() -> &'static NamedTempFile {
    V1_FIXTURE.get_or_init(build_v1_fixture)
}

/// Build a legacy V1 database.
///
/// V1 has: projects, sessions, features, memories (with integer importance),
/// handoffs, commits, feature_errors, quality_reflections.
/// Does NOT have: memory_associations (no memory_type column either).
pub fn build_v1_fixture() -> NamedTempFile {
    let f = NamedTempFile::new().expect("create tempfile");
    let conn = Connection::open(f.path()).expect("open db");

    conn.execute_batch(V1_DDL).expect("create V1 schema");

    // ---- Projects ----
    conn.execute_batch(
        "
        INSERT INTO projects VALUES ('proj-v1-a','Legacy Project A','node','/legacy/a',NULL,2,900_000);
        INSERT INTO projects VALUES ('proj-v1-b','Legacy Project B','rust','/legacy/b',NULL,2,900_100);
        ",
    ).expect("insert v1 projects");

    // ---- Sessions ----
    conn.execute_batch(
        "
        INSERT INTO sessions VALUES ('sess-v1-a1','proj-v1-a',1,'completed',0,901_000,901_500,'Legacy session');
        INSERT INTO sessions VALUES ('sess-v1-b1','proj-v1-b',1,'active',0,902_000,NULL,'Working');
        ",
    ).expect("insert v1 sessions");

    // ---- Features ----
    conn.execute_batch(
        "
        INSERT INTO features VALUES ('feat-v1-a1','proj-v1-a','general',1,'Legacy feature A',NULL,NULL,'passed',0,0,NULL,910_000,'sess-v1-a1','old-hash',NULL);
        INSERT INTO features VALUES ('feat-v1-a2','proj-v1-a','general',1,'Legacy feature B',NULL,NULL,'pending',0,0,NULL,910_100,NULL,NULL,NULL);
        INSERT INTO features VALUES ('feat-v1-b1','proj-v1-b','general',1,'Legacy feature C',NULL,NULL,'in_progress',1,1,'v1 error',910_200,'sess-v1-b1',NULL,NULL);
        INSERT INTO features VALUES ('feat-v1-b2','proj-v1-b','general',1,'Legacy feature D',NULL,NULL,'failed',2,2,'v1 bad error',910_300,NULL,NULL,NULL);
        ",
    ).expect("insert v1 features");

    // ---- Memories (V1: integer importance, no memory_type) ----
    conn.execute_batch(
        "
        INSERT INTO memories (id, project_id, name, content, importance) VALUES ('mem-v1-a1','proj-v1-a','v1-pattern','V1 memory with importance 8',8);
        INSERT INTO memories (id, project_id, name, content, importance) VALUES ('mem-v1-a2','proj-v1-a','v1-decision','V1 memory with importance 5',5);
        INSERT INTO memories (id, project_id, name, content, importance) VALUES ('mem-v1-b1','proj-v1-b','v1-note','V1 memory with NULL importance',NULL);
        INSERT INTO memories (id, project_id, name, content, importance) VALUES ('mem-v1-g1',NULL,'v1-global','V1 global memory',3);
        ",
    ).expect("insert v1 memories");

    // ---- Handoffs ----
    conn.execute_batch(
        "
        INSERT INTO handoffs VALUES ('hoff-v1-1','proj-v1-a','sess-v1-a1','Legacy handoff task','[\"next step\"]',NULL,NULL,'oldcommit',905_000);
        ",
    ).expect("insert v1 handoffs");

    // ---- Commits ----
    conn.execute_batch(
        "
        INSERT INTO commits VALUES ('commit-v1-1','feat-v1-a1','sess-v1-a1','old-hash','Legacy commit',NULL,906_000);
        ",
    ).expect("insert v1 commits");

    // ---- Feature errors ----
    conn.execute_batch(
        "
        INSERT INTO feature_errors VALUES ('err-v1-1','feat-v1-b1','sess-v1-b1','V1 error','runtime_error',NULL,1,907_000);
        INSERT INTO feature_errors VALUES ('err-v1-2','feat-v1-b2','sess-v1-b1','V1 bad error','build_error',NULL,2,907_100);
        ",
    ).expect("insert v1 feature_errors");

    // ---- Quality reflections ----
    conn.execute_batch(
        "
        INSERT INTO quality_reflections VALUES ('qr-v1-1','proj-v1-a','feat-v1-a1',NULL,NULL,'feature_complete',NULL,NULL,NULL,NULL,NULL,NULL,0,NULL,NULL,908_000);
        ",
    ).expect("insert v1 quality_reflections");

    f
}

// ============================================================
// FTS5 FIXTURE (V2 + memory_fts virtual table)
// ============================================================

static FTS5_FIXTURE: OnceLock<NamedTempFile> = OnceLock::new();

pub fn get_fts5_fixture() -> &'static NamedTempFile {
    FTS5_FIXTURE.get_or_init(build_fts5_fixture)
}

pub fn build_fts5_fixture() -> NamedTempFile {
    let f = NamedTempFile::new().expect("create tempfile");
    let conn = Connection::open(f.path()).expect("open db");

    conn.execute_batch(V2_DDL).expect("create V2 schema");

    // Try to create the FTS5 virtual table; panic clearly if FTS5 is unavailable.
    conn.execute_batch(
        "CREATE VIRTUAL TABLE IF NOT EXISTS memory_fts USING fts5(name, content, content='memories', content_rowid='rowid');",
    ).expect("FTS5 must be available for this test fixture");

    // Insert a project + memories
    conn.execute_batch(
        "
        INSERT INTO projects VALUES ('proj-fts','FTS Project','rust','/fts/project',NULL,2,2_000_000);
        INSERT INTO memories VALUES ('mem-fts-1','proj-fts','rust-ownership','Rust ownership prevents data races by compile-time checks','[\"rust\",\"safety\"]','pattern',0.9,3,2_001_000,NULL);
        INSERT INTO memories VALUES ('mem-fts-2','proj-fts','async-runtime','Tokio is the standard async runtime for Rust','[\"rust\",\"async\"]','decision',0.8,2,2_001_100,NULL);
        INSERT INTO memories VALUES ('mem-fts-3','proj-fts','error-handling','Use anyhow for application errors, thiserror for library errors',NULL,'gotcha',0.7,1,2_001_200,NULL);
        INSERT INTO memories VALUES ('mem-fts-4',NULL,'global-safety','Safety first: always validate input','[\"security\"]','pattern',0.95,5,2_001_300,NULL);
        ",
    ).expect("insert fts project + memories");

    // Populate FTS5 index
    conn.execute_batch(
        "INSERT INTO memory_fts(rowid, name, content) SELECT rowid, name, content FROM memories;",
    ).expect("populate FTS5 index");

    f
}

// ============================================================
// DDL CONSTANTS
// ============================================================

pub const V2_DDL: &str = "
    CREATE TABLE projects (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        project_type TEXT NOT NULL DEFAULT 'rust',
        workspace_path TEXT,
        depends_on TEXT,
        ready_threshold INTEGER NOT NULL DEFAULT 2,
        created_at INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE sessions (
        id TEXT PRIMARY KEY,
        project_id TEXT NOT NULL,
        session_number INTEGER NOT NULL DEFAULT 1,
        status TEXT NOT NULL DEFAULT 'pending',
        is_initializer INTEGER NOT NULL DEFAULT 0,
        started_at INTEGER,
        completed_at INTEGER,
        progress_notes TEXT
    );
    CREATE TABLE features (
        id TEXT PRIMARY KEY,
        project_id TEXT NOT NULL,
        category TEXT NOT NULL DEFAULT 'general',
        phase INTEGER NOT NULL DEFAULT 1,
        description TEXT NOT NULL DEFAULT '',
        steps TEXT,
        depends_on TEXT,
        status TEXT NOT NULL DEFAULT 'pending',
        priority INTEGER NOT NULL DEFAULT 0,
        attempt_count INTEGER NOT NULL DEFAULT 0,
        last_error TEXT,
        updated_at INTEGER,
        session_id TEXT,
        commit_hash TEXT,
        archive_reason TEXT
    );
    CREATE TABLE memories (
        id TEXT PRIMARY KEY,
        project_id TEXT,
        name TEXT NOT NULL,
        content TEXT NOT NULL DEFAULT '',
        tags TEXT,
        memory_type TEXT NOT NULL DEFAULT 'general',
        importance REAL NOT NULL DEFAULT 0.5,
        access_count INTEGER NOT NULL DEFAULT 0,
        created_at INTEGER NOT NULL DEFAULT 0,
        last_accessed_at INTEGER
    );
    CREATE TABLE memory_associations (
        id TEXT PRIMARY KEY,
        source_id TEXT NOT NULL,
        target_id TEXT NOT NULL,
        relation TEXT NOT NULL DEFAULT 'related_to',
        created_at INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE handoffs (
        id TEXT PRIMARY KEY,
        project_id TEXT NOT NULL,
        session_id TEXT NOT NULL,
        current_task TEXT,
        next_steps TEXT,
        blockers TEXT,
        files_modified TEXT,
        git_commit TEXT,
        created_at INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE commits (
        id TEXT PRIMARY KEY,
        feature_id TEXT NOT NULL,
        session_id TEXT NOT NULL,
        commit_hash TEXT NOT NULL,
        message TEXT,
        files_changed TEXT,
        created_at INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE feature_errors (
        id TEXT PRIMARY KEY,
        feature_id TEXT NOT NULL,
        session_id TEXT NOT NULL,
        error TEXT NOT NULL DEFAULT '',
        error_type TEXT NOT NULL DEFAULT 'other',
        stack_trace TEXT,
        attempt_number INTEGER NOT NULL DEFAULT 1,
        created_at INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE quality_reflections (
        id TEXT PRIMARY KEY,
        project_id TEXT NOT NULL,
        feature_id TEXT,
        session_id TEXT,
        handoff_id TEXT,
        reflection_type TEXT NOT NULL DEFAULT 'feature_complete',
        shortcuts_taken TEXT,
        tests_skipped TEXT,
        tests_removed TEXT,
        known_limitations TEXT,
        deferred_work TEXT,
        technical_debt TEXT,
        resolved INTEGER NOT NULL DEFAULT 0,
        resolved_at INTEGER,
        resolved_notes TEXT,
        created_at INTEGER NOT NULL DEFAULT 0
    );
";

pub const V1_DDL: &str = "
    CREATE TABLE projects (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        project_type TEXT NOT NULL DEFAULT 'rust',
        workspace_path TEXT,
        depends_on TEXT,
        ready_threshold INTEGER NOT NULL DEFAULT 2,
        created_at INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE sessions (
        id TEXT PRIMARY KEY,
        project_id TEXT NOT NULL,
        session_number INTEGER NOT NULL DEFAULT 1,
        status TEXT NOT NULL DEFAULT 'pending',
        is_initializer INTEGER NOT NULL DEFAULT 0,
        started_at INTEGER,
        completed_at INTEGER,
        progress_notes TEXT
    );
    CREATE TABLE features (
        id TEXT PRIMARY KEY,
        project_id TEXT NOT NULL,
        category TEXT NOT NULL DEFAULT 'general',
        phase INTEGER NOT NULL DEFAULT 1,
        description TEXT NOT NULL DEFAULT '',
        steps TEXT,
        depends_on TEXT,
        status TEXT NOT NULL DEFAULT 'pending',
        priority INTEGER NOT NULL DEFAULT 0,
        attempt_count INTEGER NOT NULL DEFAULT 0,
        last_error TEXT,
        updated_at INTEGER,
        session_id TEXT,
        commit_hash TEXT,
        archive_reason TEXT
    );
    CREATE TABLE memories (
        id TEXT PRIMARY KEY,
        project_id TEXT,
        name TEXT NOT NULL,
        content TEXT NOT NULL DEFAULT '',
        importance INTEGER
    );
    CREATE TABLE handoffs (
        id TEXT PRIMARY KEY,
        project_id TEXT NOT NULL,
        session_id TEXT NOT NULL,
        current_task TEXT,
        next_steps TEXT,
        blockers TEXT,
        files_modified TEXT,
        git_commit TEXT,
        created_at INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE commits (
        id TEXT PRIMARY KEY,
        feature_id TEXT NOT NULL,
        session_id TEXT NOT NULL,
        commit_hash TEXT NOT NULL,
        message TEXT,
        files_changed TEXT,
        created_at INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE feature_errors (
        id TEXT PRIMARY KEY,
        feature_id TEXT NOT NULL,
        session_id TEXT NOT NULL,
        error TEXT NOT NULL DEFAULT '',
        error_type TEXT NOT NULL DEFAULT 'other',
        stack_trace TEXT,
        attempt_number INTEGER NOT NULL DEFAULT 1,
        created_at INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE quality_reflections (
        id TEXT PRIMARY KEY,
        project_id TEXT NOT NULL,
        feature_id TEXT,
        session_id TEXT,
        handoff_id TEXT,
        reflection_type TEXT NOT NULL DEFAULT 'feature_complete',
        shortcuts_taken TEXT,
        tests_skipped TEXT,
        tests_removed TEXT,
        known_limitations TEXT,
        deferred_work TEXT,
        technical_debt TEXT,
        resolved INTEGER NOT NULL DEFAULT 0,
        resolved_at INTEGER,
        resolved_notes TEXT,
        created_at INTEGER NOT NULL DEFAULT 0
    );
";

/// Open a single-database pool from a NamedTempFile.
pub fn open_pool(db_file: &NamedTempFile) -> conductor_db::ConnectionPool {
    let pool = conductor_db::ConnectionPool::new();
    pool.open_database(db_file.path()).expect("open database");
    pool
}

/// Open a two-database pool (V2 + V1).
pub fn open_dual_pool(v2_file: &NamedTempFile, v1_file: &NamedTempFile) -> conductor_db::ConnectionPool {
    let pool = conductor_db::ConnectionPool::new();
    pool.open_database(v2_file.path()).expect("open v2 database");
    pool.open_database(v1_file.path()).expect("open v1 database");
    pool
}
