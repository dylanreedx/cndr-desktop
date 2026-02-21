//! Integration tests for conductor-db query functions.
//!
//! Uses programmatically constructed fixture databases via the fixtures module.
//! Each test opens a ConnectionPool against the shared read-only fixture files.

mod fixtures;

use conductor_db::{
    query_activity_feed, query_commits, query_feature_errors, query_features, query_handoffs,
    query_memory_associations, query_memories, query_projects, query_quality_reflections,
    query_sessions, query_stats, search_global, search_memories,
};
use conductor_core::{
    ActivityFeedFilters, ActivityItem, CommitFilters, FeatureErrorFilters, FeatureFilters,
    FeatureStatus, GlobalSearchFilters, HandoffFilters, MemoryAssociationFilters, MemoryFilters,
    MemoryRelation, MemorySearchFilters, ProjectFilters, QualityFilters, ReflectionType,
    SessionFilters, SessionStatus, ENTITY_KIND_FEATURE, ENTITY_KIND_MEMORY, ENTITY_KIND_PROJECT,
};

// ============================================================
// QUERY PROJECTS
// ============================================================

#[test]
fn query_projects_returns_all_projects() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_projects(&pool, &ProjectFilters::default()).unwrap();
    assert_eq!(results.len(), 3, "expected 3 projects in V2 fixture");
}

#[test]
fn query_projects_names_are_correct() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let mut results = query_projects(&pool, &ProjectFilters::default()).unwrap();
    results.sort_by(|a, b| a.id.cmp(&b.id));
    let names: Vec<&str> = results.iter().map(|p| p.name.as_str()).collect();
    assert!(names.contains(&"Alpha Project"));
    assert!(names.contains(&"Beta Project"));
    assert!(names.contains(&"Gamma Project"));
}

#[test]
fn query_projects_filter_by_project_type() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = ProjectFilters {
        project_type: Some("rust".to_string()),
        ..Default::default()
    };
    let results = query_projects(&pool, &filters).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].name, "Alpha Project");
}

#[test]
fn query_projects_filter_by_search() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = ProjectFilters {
        search: Some("Beta".to_string()),
        ..Default::default()
    };
    let results = query_projects(&pool, &filters).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].name, "Beta Project");
}

#[test]
fn query_projects_meta_id_has_correct_format() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_projects(&pool, &ProjectFilters::default()).unwrap();
    for proj in &results {
        // meta_id should be "alias:local_id"
        assert!(proj.meta_id.contains(':'), "meta_id '{}' must contain ':'", proj.meta_id);
        let (alias, local_id) = proj.meta_id.split_once(':').unwrap();
        assert_eq!(alias, proj.source_alias);
        assert_eq!(local_id, proj.id);
    }
}

#[test]
fn query_projects_display_name_includes_alias() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_projects(&pool, &ProjectFilters::default()).unwrap();
    for proj in &results {
        assert!(
            proj.display_name.contains(&proj.source_alias),
            "display_name '{}' should include alias '{}'",
            proj.display_name,
            proj.source_alias
        );
    }
}

// ============================================================
// QUERY FEATURES
// ============================================================

#[test]
fn query_features_returns_non_archived_by_default() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_features(&pool, &FeatureFilters::default()).unwrap();
    // V2 fixture has 9 features, 1 archived (feat-c3), so 8 returned by default
    assert_eq!(results.len(), 8, "expected 8 non-archived features");
    let has_archived = results.iter().any(|f| f.id == "feat-c3");
    assert!(!has_archived, "archived feature should not be returned by default");
}

#[test]
fn query_features_include_archived() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = FeatureFilters {
        include_archived: Some(true),
        ..Default::default()
    };
    let results = query_features(&pool, &filters).unwrap();
    assert_eq!(results.len(), 9, "expected all 9 features including archived");
    let has_archived = results.iter().any(|f| f.id == "feat-c3");
    assert!(has_archived, "archived feature should be included");
}

#[test]
fn query_features_filter_by_status_pending() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = FeatureFilters {
        status: Some(FeatureStatus::Pending),
        ..Default::default()
    };
    let results = query_features(&pool, &filters).unwrap();
    // feat-a1 (pending), feat-b1 (pending), feat-c1 (pending) = 3
    assert_eq!(results.len(), 3, "expected 3 pending features");
    for f in &results {
        assert!(matches!(f.status, FeatureStatus::Pending));
    }
}

#[test]
fn query_features_filter_by_project_id() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    // Get the alias from the pool
    let all = query_projects(&pool, &ProjectFilters::default()).unwrap();
    let alpha = all.iter().find(|p| p.id == "proj-alpha").unwrap();
    let filters = FeatureFilters {
        project_id: Some(alpha.meta_id.clone()),
        include_archived: Some(true),
        ..Default::default()
    };
    let results = query_features(&pool, &filters).unwrap();
    assert_eq!(results.len(), 3, "expected 3 features for proj-alpha");
    for f in &results {
        assert_eq!(f.project_id, "proj-alpha");
    }
}

#[test]
fn query_features_filter_by_category() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = FeatureFilters {
        category: Some("backend".to_string()),
        ..Default::default()
    };
    let results = query_features(&pool, &filters).unwrap();
    assert_eq!(results.len(), 2, "expected 2 backend features");
    for f in &results {
        assert_eq!(f.category, "backend");
    }
}

#[test]
fn query_features_filter_by_phase() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = FeatureFilters {
        phase: Some(2),
        include_archived: Some(true),
        ..Default::default()
    };
    let results = query_features(&pool, &filters).unwrap();
    // feat-a2 (phase 2), feat-b2 (phase 2), feat-c2 (phase 2) = 3
    assert_eq!(results.len(), 3, "expected 3 phase-2 features");
    for f in &results {
        assert_eq!(f.phase, 2);
    }
}

#[test]
fn query_features_search_by_description() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = FeatureFilters {
        search: Some("auth".to_string()),
        ..Default::default()
    };
    let results = query_features(&pool, &filters).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].id, "feat-a1");
}

#[test]
fn query_features_with_limit() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = FeatureFilters {
        limit: Some(3),
        ..Default::default()
    };
    let results = query_features(&pool, &filters).unwrap();
    assert!(results.len() <= 3, "expected at most 3 results with limit=3");
}

#[test]
fn query_features_agg_project_id_is_composite() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_features(&pool, &FeatureFilters::default()).unwrap();
    for f in &results {
        assert!(
            f.agg_project_id.contains(':'),
            "agg_project_id '{}' must be composite",
            f.agg_project_id
        );
    }
}

// ============================================================
// QUERY SESSIONS
// ============================================================

#[test]
fn query_sessions_returns_all_sessions() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_sessions(&pool, &SessionFilters::default()).unwrap();
    // 6 sessions total: sess-a1 (active), sess-a2 (completed), sess-b1 (active),
    //                   sess-b2 (completed), sess-c1 (pending), sess-c2 (active)
    assert_eq!(results.len(), 6);
}

#[test]
fn query_sessions_filter_by_status_completed() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = SessionFilters {
        status: Some(SessionStatus::Completed),
        ..Default::default()
    };
    let results = query_sessions(&pool, &filters).unwrap();
    // sess-a2 (completed), sess-b2 (completed) are explicitly completed.
    // All "active" sessions with old timestamps (1_001_000 etc.) are effectively
    // completed due to the SESSION_COMPLETE_AFTER_SECS (2 days) staleness logic.
    // So all sessions except sess-c1 (pending, no started_at) are completed.
    assert!(results.len() >= 2, "expected at least 2 completed sessions");
    // All returned sessions should be effectively completed
    for s in &results {
        // Either explicitly completed or stale active
        let is_ok = matches!(s.status, SessionStatus::Completed)
            || s.display_status.as_ref().map(|ds| matches!(ds, SessionStatus::Completed)).unwrap_or(false);
        assert!(is_ok, "session {:?} should be completed or stale-completed", s.id);
    }
}

#[test]
fn query_sessions_filter_by_project_id() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let projs = query_projects(&pool, &ProjectFilters::default()).unwrap();
    let beta = projs.iter().find(|p| p.id == "proj-beta").unwrap();
    let filters = SessionFilters {
        project_id: Some(beta.meta_id.clone()),
        ..Default::default()
    };
    let results = query_sessions(&pool, &filters).unwrap();
    assert_eq!(results.len(), 2, "expected 2 sessions for proj-beta");
    for s in &results {
        assert_eq!(s.project_id, "proj-beta");
    }
}

#[test]
fn query_sessions_pending_session_has_no_started_at() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_sessions(&pool, &SessionFilters::default()).unwrap();
    let pending = results.iter().find(|s| s.id == "sess-c1").unwrap();
    assert!(pending.started_at.is_none());
}

#[test]
fn query_sessions_completed_session_has_completed_at() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_sessions(&pool, &SessionFilters::default()).unwrap();
    let completed = results.iter().find(|s| s.id == "sess-a2").unwrap();
    assert!(completed.completed_at.is_some());
}

#[test]
fn query_sessions_with_limit() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = SessionFilters {
        limit: Some(2),
        ..Default::default()
    };
    let results = query_sessions(&pool, &filters).unwrap();
    assert!(results.len() <= 2);
}

// ============================================================
// QUERY MEMORIES
// ============================================================

#[test]
fn query_memories_v2_returns_all() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_memories(&pool, &MemoryFilters::default()).unwrap();
    // 7 memories: mem-a1, mem-a2, mem-b1, mem-b2, mem-c1, mem-g1, mem-g2
    assert_eq!(results.len(), 7);
}

#[test]
fn query_memories_v2_fields_set_correctly() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_memories(&pool, &MemoryFilters::default()).unwrap();
    let m = results.iter().find(|m| m.id == "mem-a1").unwrap();
    assert_eq!(m.memory_type, "pattern");
    assert!((m.importance - 0.9).abs() < 1e-9);
    assert_eq!(m.access_count, 5);
    assert!(!m.is_legacy);
    assert_eq!(m.created_at, 1_040_000);
    assert_eq!(m.last_accessed_at, Some(1_041_000));
}

#[test]
fn query_memories_v2_parsed_tags_for_tagged_memory() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_memories(&pool, &MemoryFilters::default()).unwrap();
    let m = results.iter().find(|m| m.id == "mem-a1").unwrap();
    assert_eq!(m.parsed_tags, vec!["rust", "patterns"]);
}

#[test]
fn query_memories_v2_global_memory_has_no_project() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_memories(&pool, &MemoryFilters::default()).unwrap();
    let m = results.iter().find(|m| m.id == "mem-g1").unwrap();
    assert!(m.project_id.is_none());
    assert!(m.agg_project_id.is_none());
}

#[test]
fn query_memories_filter_by_project_id() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let projs = query_projects(&pool, &ProjectFilters::default()).unwrap();
    let alpha = projs.iter().find(|p| p.id == "proj-alpha").unwrap();
    let filters = MemoryFilters {
        project_id: Some(alpha.meta_id.clone()),
        ..Default::default()
    };
    let results = query_memories(&pool, &filters).unwrap();
    assert_eq!(results.len(), 2, "expected 2 memories for proj-alpha");
    for m in &results {
        assert_eq!(m.project_id.as_deref(), Some("proj-alpha"));
    }
}

#[test]
fn query_memories_filter_by_memory_type() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = MemoryFilters {
        memory_type: Some("decision".to_string()),
        ..Default::default()
    };
    let results = query_memories(&pool, &filters).unwrap();
    // mem-a2, mem-b2, mem-g2 are decisions
    assert_eq!(results.len(), 3);
    for m in &results {
        assert_eq!(m.memory_type, "decision");
    }
}

#[test]
fn query_memories_filter_by_min_importance() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = MemoryFilters {
        min_importance: Some(0.85),
        ..Default::default()
    };
    let results = query_memories(&pool, &filters).unwrap();
    // mem-a1 (0.9), mem-c1 (0.85), mem-g1 (0.95) >= 0.85
    assert_eq!(results.len(), 3);
    for m in &results {
        assert!(
            m.importance >= 0.85 - 1e-9,
            "importance {} should be >= 0.85",
            m.importance
        );
    }
}

#[test]
fn query_memories_filter_by_tag() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = MemoryFilters {
        tags: Some(vec!["rust".to_string()]),
        ..Default::default()
    };
    let results = query_memories(&pool, &filters).unwrap();
    // mem-a1 has ["rust","patterns"], mem-g1 has tags but not "rust"
    // Only mem-a1 has "rust" in tags
    assert!(results.iter().any(|m| m.id == "mem-a1"));
}

#[test]
fn query_memories_v1_normalizes_integer_importance() {
    let pool = fixtures::open_pool(fixtures::get_v1_fixture());
    let results = query_memories(&pool, &MemoryFilters::default()).unwrap();
    // mem-v1-a1 has importance=8, normalized = 0.8
    let m = results.iter().find(|m| m.id == "mem-v1-a1").unwrap();
    assert!((m.importance - 0.8).abs() < 1e-9, "expected 0.8, got {}", m.importance);
    assert_eq!(m.memory_type, "general");
    assert_eq!(m.access_count, 0);
}

#[test]
fn query_memories_v1_null_importance_is_legacy() {
    let pool = fixtures::open_pool(fixtures::get_v1_fixture());
    let results = query_memories(&pool, &MemoryFilters::default()).unwrap();
    // mem-v1-b1 has NULL importance -> is_legacy = true, importance = 0.5
    let m = results.iter().find(|m| m.id == "mem-v1-b1").unwrap();
    assert!(m.is_legacy, "NULL importance should be marked legacy");
    assert!((m.importance - 0.5).abs() < 1e-9);
}

#[test]
fn query_memories_v1_integer_importance_not_legacy() {
    let pool = fixtures::open_pool(fixtures::get_v1_fixture());
    let results = query_memories(&pool, &MemoryFilters::default()).unwrap();
    let m = results.iter().find(|m| m.id == "mem-v1-a1").unwrap();
    assert!(!m.is_legacy, "integer importance should not be marked legacy");
}

// ============================================================
// QUERY MEMORY ASSOCIATIONS
// ============================================================

#[test]
fn query_memory_associations_returns_all() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_memory_associations(&pool, &MemoryAssociationFilters::default()).unwrap();
    assert_eq!(results.len(), 3);
}

#[test]
fn query_memory_associations_v1_returns_empty() {
    let pool = fixtures::open_pool(fixtures::get_v1_fixture());
    let results = query_memory_associations(&pool, &MemoryAssociationFilters::default()).unwrap();
    assert_eq!(results.len(), 0, "V1 has no memory_associations table");
}

#[test]
fn query_memory_associations_filter_by_memory_id() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    // Get the alias for the V2 fixture
    let projs = query_projects(&pool, &ProjectFilters::default()).unwrap();
    let alias = &projs[0].source_alias;
    let memory_id = format!("{}:{}", alias, "mem-a1");
    let filters = MemoryAssociationFilters {
        memory_id: Some(memory_id),
        ..Default::default()
    };
    let results = query_memory_associations(&pool, &filters).unwrap();
    // assoc-1: source=mem-a1, target=mem-g1
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].id, "assoc-1");
}

#[test]
fn query_memory_associations_filter_by_relation() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = MemoryAssociationFilters {
        relation: Some(MemoryRelation::RelatedTo),
        ..Default::default()
    };
    let results = query_memory_associations(&pool, &filters).unwrap();
    // assoc-1 and assoc-3 are related_to
    assert_eq!(results.len(), 2);
    for a in &results {
        assert!(matches!(a.relation, MemoryRelation::RelatedTo));
    }
}

#[test]
fn query_memory_associations_source_and_target_ids_are_composite() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_memory_associations(&pool, &MemoryAssociationFilters::default()).unwrap();
    for a in &results {
        assert!(a.source_memory_id.contains(':'), "source_memory_id should be composite");
        assert!(a.target_memory_id.contains(':'), "target_memory_id should be composite");
    }
}

#[test]
fn query_memory_associations_with_limit() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = MemoryAssociationFilters {
        limit: Some(1),
        ..Default::default()
    };
    let results = query_memory_associations(&pool, &filters).unwrap();
    assert_eq!(results.len(), 1);
}

// ============================================================
// QUERY HANDOFFS
// ============================================================

#[test]
fn query_handoffs_returns_all() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_handoffs(&pool, &HandoffFilters::default()).unwrap();
    assert_eq!(results.len(), 2);
}

#[test]
fn query_handoffs_filter_by_project_id() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let projs = query_projects(&pool, &ProjectFilters::default()).unwrap();
    let alpha = projs.iter().find(|p| p.id == "proj-alpha").unwrap();
    let filters = HandoffFilters {
        project_id: Some(alpha.meta_id.clone()),
        ..Default::default()
    };
    let results = query_handoffs(&pool, &filters).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].project_id, "proj-alpha");
}

#[test]
fn query_handoffs_agg_ids_are_composite() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_handoffs(&pool, &HandoffFilters::default()).unwrap();
    for h in &results {
        assert!(h.agg_project_id.contains(':'));
        assert!(h.agg_session_id.contains(':'));
    }
}

#[test]
fn query_handoffs_with_current_task_set() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_handoffs(&pool, &HandoffFilters::default()).unwrap();
    let hoff1 = results.iter().find(|h| h.id == "hoff-1").unwrap();
    assert_eq!(hoff1.current_task.as_deref(), Some("Implement auth module"));
    assert_eq!(hoff1.git_commit.as_deref(), Some("aaa111"));
}

// ============================================================
// QUERY COMMITS
// ============================================================

#[test]
fn query_commits_returns_all() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_commits(&pool, &CommitFilters::default()).unwrap();
    assert_eq!(results.len(), 3);
}

#[test]
fn query_commits_filter_by_feature_id() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let feats = query_features(&pool, &FeatureFilters { include_archived: Some(true), ..Default::default() }).unwrap();
    let feat_a3 = feats.iter().find(|f| f.id == "feat-a3").unwrap();
    let filters = CommitFilters {
        feature_id: Some(feat_a3.meta_id.clone()),
        ..Default::default()
    };
    let results = query_commits(&pool, &filters).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].commit_hash, "abc123");
}

#[test]
fn query_commits_agg_ids_are_composite() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_commits(&pool, &CommitFilters::default()).unwrap();
    for c in &results {
        assert!(c.agg_feature_id.contains(':'));
        assert!(c.agg_session_id.contains(':'));
    }
}

#[test]
fn query_commits_with_limit() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = CommitFilters {
        limit: Some(1),
        ..Default::default()
    };
    let results = query_commits(&pool, &filters).unwrap();
    assert_eq!(results.len(), 1);
}

// ============================================================
// QUERY FEATURE ERRORS
// ============================================================

#[test]
fn query_feature_errors_returns_all() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_feature_errors(&pool, &FeatureErrorFilters::default()).unwrap();
    assert_eq!(results.len(), 2);
}

#[test]
fn query_feature_errors_filter_by_feature_id() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let feats = query_features(&pool, &FeatureFilters::default()).unwrap();
    let feat_b2 = feats.iter().find(|f| f.id == "feat-b2").unwrap();
    let filters = FeatureErrorFilters {
        feature_id: Some(feat_b2.meta_id.clone()),
        ..Default::default()
    };
    let results = query_feature_errors(&pool, &filters).unwrap();
    assert_eq!(results.len(), 2, "both errors belong to feat-b2");
}

#[test]
fn query_feature_errors_stack_trace_present() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_feature_errors(&pool, &FeatureErrorFilters::default()).unwrap();
    let err2 = results.iter().find(|e| e.id == "err-2").unwrap();
    assert_eq!(err2.stack_trace.as_deref(), Some("stack trace here"));
}

#[test]
fn query_feature_errors_attempt_number() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_feature_errors(&pool, &FeatureErrorFilters::default()).unwrap();
    let err1 = results.iter().find(|e| e.id == "err-1").unwrap();
    let err2 = results.iter().find(|e| e.id == "err-2").unwrap();
    assert_eq!(err1.attempt_number, 1);
    assert_eq!(err2.attempt_number, 2);
}

// ============================================================
// QUERY QUALITY REFLECTIONS
// ============================================================

#[test]
fn query_quality_reflections_unresolved_only_by_default() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let results = query_quality_reflections(&pool, &QualityFilters::default()).unwrap();
    // qr-1 (resolved=0), qr-2 (resolved=0) — qr-3 is resolved
    assert_eq!(results.len(), 2, "expected 2 unresolved reflections by default");
    for r in &results {
        assert_eq!(r.resolved, 0);
    }
}

#[test]
fn query_quality_reflections_include_resolved() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = QualityFilters {
        include_resolved: Some(true),
        ..Default::default()
    };
    let results = query_quality_reflections(&pool, &filters).unwrap();
    assert_eq!(results.len(), 3, "expected all 3 reflections");
}

#[test]
fn query_quality_reflections_filter_by_type() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = QualityFilters {
        reflection_type: Some(ReflectionType::Handoff),
        ..Default::default()
    };
    let results = query_quality_reflections(&pool, &filters).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].id, "qr-2");
    assert!(matches!(results[0].reflection_type, ReflectionType::Handoff));
}

#[test]
fn query_quality_reflections_agg_ids_are_composite_when_set() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = QualityFilters {
        include_resolved: Some(true),
        ..Default::default()
    };
    let results = query_quality_reflections(&pool, &filters).unwrap();
    let qr1 = results.iter().find(|r| r.id == "qr-1").unwrap();
    assert!(qr1.agg_project_id.contains(':'));
    assert!(qr1.agg_feature_id.as_ref().map(|s| s.contains(':')).unwrap_or(false));
    assert!(qr1.agg_session_id.as_ref().map(|s| s.contains(':')).unwrap_or(false));
}

// ============================================================
// QUERY STATS
// ============================================================

#[test]
fn query_stats_v2_total_projects() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let stats = query_stats(&pool).unwrap();
    assert_eq!(stats.total_projects, 3);
}

#[test]
fn query_stats_v2_total_features() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let stats = query_stats(&pool).unwrap();
    assert_eq!(stats.total_features, 9, "all 9 features including archived");
}

#[test]
fn query_stats_v2_features_by_status() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let stats = query_stats(&pool).unwrap();
    // feat-a1 (pending), feat-b1 (pending), feat-c1 (pending) = 3
    assert_eq!(*stats.features_by_status.get("pending").unwrap_or(&0), 3);
    assert_eq!(*stats.features_by_status.get("in_progress").unwrap_or(&0), 1);
    assert_eq!(*stats.features_by_status.get("passed").unwrap_or(&0), 2);
    assert_eq!(*stats.features_by_status.get("failed").unwrap_or(&0), 1);
    assert_eq!(*stats.features_by_status.get("blocked").unwrap_or(&0), 1);
    assert_eq!(*stats.features_by_status.get("archived").unwrap_or(&0), 1);
}

#[test]
fn query_stats_v2_total_sessions() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let stats = query_stats(&pool).unwrap();
    assert_eq!(stats.total_sessions, 6);
}

#[test]
fn query_stats_v2_active_sessions() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let stats = query_stats(&pool).unwrap();
    // sess-a1 (active), sess-b1 (active), sess-c2 (active) = 3
    assert_eq!(stats.active_sessions, 3);
}

#[test]
fn query_stats_v2_total_memories() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let stats = query_stats(&pool).unwrap();
    assert_eq!(stats.total_memories, 7);
}

#[test]
fn query_stats_v2_memories_by_type() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let stats = query_stats(&pool).unwrap();
    // pattern: mem-a1, mem-g1, mem-c1 = 3; decision: mem-a2, mem-b2, mem-g2 = 3; gotcha: mem-b1 = 1; convention: ...
    // wait: mem-c1 is 'convention', not 'pattern'
    // pattern: mem-a1, mem-g1 = 2; convention: mem-c1 = 1
    assert_eq!(*stats.memories_by_type.get("pattern").unwrap_or(&0), 2);
    assert_eq!(*stats.memories_by_type.get("decision").unwrap_or(&0), 3);
    assert_eq!(*stats.memories_by_type.get("gotcha").unwrap_or(&0), 1);
    assert_eq!(*stats.memories_by_type.get("convention").unwrap_or(&0), 1);
}

#[test]
fn query_stats_v2_total_associations() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let stats = query_stats(&pool).unwrap();
    assert_eq!(stats.total_associations, 3);
}

#[test]
fn query_stats_v2_unresolved_issues() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let stats = query_stats(&pool).unwrap();
    // qr-1 (resolved=0), qr-2 (resolved=0) = 2 unresolved
    assert_eq!(stats.unresolved_issues, 2);
}

#[test]
fn query_stats_v2_database_count() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let stats = query_stats(&pool).unwrap();
    assert_eq!(stats.database_count, 1);
}

#[test]
fn query_stats_v1_avg_importance_normalized() {
    let pool = fixtures::open_pool(fixtures::get_v1_fixture());
    let stats = query_stats(&pool).unwrap();
    // V1: 4 memories: importance 8, 5, NULL, 3
    // Count with importance: 3 (sum = 8+5+3=16, /10 = 1.6)
    // NULL count: 1 (contributes 0.5)
    // total_count = 4, sum = 1.6 + 0.5 = 2.1, avg = 2.1/4 = 0.525
    assert!(
        (stats.avg_importance - 0.525).abs() < 0.01,
        "expected ~0.525, got {}",
        stats.avg_importance
    );
}

#[test]
fn query_stats_dual_pool_aggregates_both_dbs() {
    let pool = fixtures::open_dual_pool(fixtures::get_v2_fixture(), fixtures::get_v1_fixture());
    let stats = query_stats(&pool).unwrap();
    // V2: 3 projects, V1: 2 projects
    assert_eq!(stats.total_projects, 5);
    assert_eq!(stats.database_count, 2);
    // V2: 7 memories, V1: 4 memories
    assert_eq!(stats.total_memories, 11);
}

// ============================================================
// SEARCH MEMORIES (LIKE fallback - no FTS5 in fixture)
// ============================================================

#[test]
fn search_memories_basic_like_match() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = MemorySearchFilters {
        query: "rust".to_string(),
        source_alias: None,
        project_id: None,
        limit: None,
    };
    let results = search_memories(&pool, &filters).unwrap();
    // mem-a1 has "rust-patterns" name, so at least 1 match
    assert!(!results.is_empty(), "expected at least one match for 'rust'");
    let ids: Vec<&str> = results.iter().map(|r| r.memory.id.as_str()).collect();
    assert!(ids.contains(&"mem-a1"), "expected mem-a1 to match 'rust'");
}

#[test]
fn search_memories_content_match() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = MemorySearchFilters {
        query: "SQLite".to_string(),
        source_alias: None,
        project_id: None,
        limit: None,
    };
    let results = search_memories(&pool, &filters).unwrap();
    assert!(!results.is_empty());
    let ids: Vec<&str> = results.iter().map(|r| r.memory.id.as_str()).collect();
    assert!(ids.contains(&"mem-a2"), "mem-a2 content has 'SQLite'");
}

#[test]
fn search_memories_like_search_method_is_like() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = MemorySearchFilters {
        query: "pattern".to_string(),
        source_alias: None,
        project_id: None,
        limit: None,
    };
    let results = search_memories(&pool, &filters).unwrap();
    for r in &results {
        assert_eq!(r.search_method, "like", "without FTS5 table, method should be 'like'");
    }
}

#[test]
fn search_memories_no_match_returns_empty() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = MemorySearchFilters {
        query: "xyzzy_nonexistent_9999".to_string(),
        source_alias: None,
        project_id: None,
        limit: None,
    };
    let results = search_memories(&pool, &filters).unwrap();
    assert!(results.is_empty());
}

#[test]
fn search_memories_v1_like_fallback() {
    let pool = fixtures::open_pool(fixtures::get_v1_fixture());
    let filters = MemorySearchFilters {
        query: "V1 memory".to_string(),
        source_alias: None,
        project_id: None,
        limit: None,
    };
    let results = search_memories(&pool, &filters).unwrap();
    assert!(!results.is_empty(), "V1 should use LIKE fallback");
    for r in &results {
        assert!(r.memory.is_legacy || !r.memory.is_legacy); // just confirm it doesn't crash
        assert_eq!(r.search_method, "like");
    }
}

#[test]
fn search_memories_with_limit() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = MemorySearchFilters {
        query: "e".to_string(), // broad enough to match many
        source_alias: None,
        project_id: None,
        limit: Some(2),
    };
    let results = search_memories(&pool, &filters).unwrap();
    assert!(results.len() <= 2);
}

#[test]
fn search_memories_fts5_when_available() {
    // Use the FTS5 fixture which has a memory_fts virtual table
    let pool = fixtures::open_pool(fixtures::get_fts5_fixture());
    let filters = MemorySearchFilters {
        query: "ownership".to_string(),
        source_alias: None,
        project_id: None,
        limit: None,
    };
    let results = search_memories(&pool, &filters).unwrap();
    assert!(!results.is_empty(), "FTS5 should match 'ownership'");
    let found = results.iter().find(|r| r.memory.id == "mem-fts-1");
    assert!(found.is_some(), "mem-fts-1 contains 'ownership'");
    // FTS5 results should use fts5 method
    assert_eq!(found.unwrap().search_method, "fts5");
}

#[test]
fn search_memories_fts5_rank_is_positive() {
    let pool = fixtures::open_pool(fixtures::get_fts5_fixture());
    let filters = MemorySearchFilters {
        query: "rust".to_string(),
        source_alias: None,
        project_id: None,
        limit: None,
    };
    let results = search_memories(&pool, &filters).unwrap();
    let fts_results: Vec<_> = results.iter().filter(|r| r.search_method == "fts5").collect();
    for r in &fts_results {
        assert!(r.rank > 0.0, "FTS5 rank should be positive (bm25 negated), got {}", r.rank);
    }
}

// ============================================================
// SEARCH GLOBAL
// ============================================================

#[test]
fn search_global_empty_query_returns_empty() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = GlobalSearchFilters {
        query: "".to_string(),
        source_alias: None,
        entity_kinds: None,
        per_entity_limit: None,
    };
    let results = search_global(&pool, &filters).unwrap();
    assert!(results.is_empty(), "empty query should return no results");
}

#[test]
fn search_global_matches_project_name() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = GlobalSearchFilters {
        query: "Alpha".to_string(),
        source_alias: None,
        entity_kinds: None,
        per_entity_limit: None,
    };
    let results = search_global(&pool, &filters).unwrap();
    let project_results: Vec<_> = results.iter().filter(|r| r.entity_kind == ENTITY_KIND_PROJECT).collect();
    assert!(!project_results.is_empty(), "expected project match for 'Alpha'");
}

#[test]
fn search_global_matches_feature_description() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = GlobalSearchFilters {
        query: "auth".to_string(),
        source_alias: None,
        entity_kinds: None,
        per_entity_limit: None,
    };
    let results = search_global(&pool, &filters).unwrap();
    let feature_results: Vec<_> = results.iter().filter(|r| r.entity_kind == ENTITY_KIND_FEATURE).collect();
    assert!(!feature_results.is_empty(), "expected feature match for 'auth'");
}

#[test]
fn search_global_matches_memory_name() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = GlobalSearchFilters {
        query: "rust-patterns".to_string(),
        source_alias: None,
        entity_kinds: None,
        per_entity_limit: None,
    };
    let results = search_global(&pool, &filters).unwrap();
    let memory_results: Vec<_> = results.iter().filter(|r| r.entity_kind == ENTITY_KIND_MEMORY).collect();
    assert!(!memory_results.is_empty(), "expected memory match for 'rust-patterns'");
}

#[test]
fn search_global_filter_by_entity_kind_project_only() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = GlobalSearchFilters {
        query: "project".to_string(),
        source_alias: None,
        entity_kinds: Some(vec![ENTITY_KIND_PROJECT.to_string()]),
        per_entity_limit: None,
    };
    let results = search_global(&pool, &filters).unwrap();
    // All results should be projects
    for r in &results {
        assert_eq!(r.entity_kind, ENTITY_KIND_PROJECT, "expected only project results");
    }
}

#[test]
fn search_global_filter_by_entity_kind_feature_only() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = GlobalSearchFilters {
        query: "feature".to_string(),
        source_alias: None,
        entity_kinds: Some(vec![ENTITY_KIND_FEATURE.to_string()]),
        per_entity_limit: None,
    };
    let results = search_global(&pool, &filters).unwrap();
    for r in &results {
        assert_eq!(r.entity_kind, ENTITY_KIND_FEATURE);
    }
}

#[test]
fn search_global_filter_by_entity_kind_memory_only() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = GlobalSearchFilters {
        query: "pattern".to_string(),
        source_alias: None,
        entity_kinds: Some(vec![ENTITY_KIND_MEMORY.to_string()]),
        per_entity_limit: None,
    };
    let results = search_global(&pool, &filters).unwrap();
    for r in &results {
        assert_eq!(r.entity_kind, ENTITY_KIND_MEMORY);
    }
}

#[test]
fn search_global_entity_has_valid_json() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = GlobalSearchFilters {
        query: "Alpha".to_string(),
        source_alias: None,
        entity_kinds: None,
        per_entity_limit: None,
    };
    let results = search_global(&pool, &filters).unwrap();
    for r in &results {
        assert!(r.entity.is_object() || r.entity.is_null(), "entity should be a JSON object");
    }
}

#[test]
fn search_global_no_match_returns_empty() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = GlobalSearchFilters {
        query: "xyzzy_nonexistent_9999".to_string(),
        source_alias: None,
        entity_kinds: None,
        per_entity_limit: None,
    };
    let results = search_global(&pool, &filters).unwrap();
    assert!(results.is_empty());
}

#[test]
fn search_global_per_entity_limit_respected() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = GlobalSearchFilters {
        query: "e".to_string(), // match many
        source_alias: None,
        entity_kinds: Some(vec![ENTITY_KIND_FEATURE.to_string()]),
        per_entity_limit: Some(1),
    };
    let results = search_global(&pool, &filters).unwrap();
    // per_entity_limit=1 means at most 1 feature result per DB
    let feature_count = results.iter().filter(|r| r.entity_kind == ENTITY_KIND_FEATURE).count();
    assert!(feature_count <= 1, "expected at most 1 feature result with per_entity_limit=1");
}

#[test]
fn search_global_result_id_is_composite() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = GlobalSearchFilters {
        query: "Alpha".to_string(),
        source_alias: None,
        entity_kinds: None,
        per_entity_limit: None,
    };
    let results = search_global(&pool, &filters).unwrap();
    for r in &results {
        assert!(r.id.contains(':'), "result id '{}' should be composite", r.id);
    }
}

// ============================================================
// QUERY ACTIVITY FEED
// ============================================================

#[test]
fn query_activity_feed_returns_items() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = ActivityFeedFilters::default();
    let page = query_activity_feed(&pool, &filters).unwrap();
    assert!(!page.items.is_empty(), "expected activity items");
}

#[test]
fn query_activity_feed_items_sorted_by_timestamp_desc() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = ActivityFeedFilters {
        limit: Some(100),
        ..Default::default()
    };
    let page = query_activity_feed(&pool, &filters).unwrap();
    let timestamps: Vec<i64> = page.items.iter().map(|i| i.activity_timestamp()).collect();
    for window in timestamps.windows(2) {
        assert!(
            window[0] >= window[1],
            "items not sorted descending: {} < {}",
            window[0],
            window[1]
        );
    }
}

#[test]
fn query_activity_feed_default_limit_is_applied() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = ActivityFeedFilters::default();
    let page = query_activity_feed(&pool, &filters).unwrap();
    // Default limit is 20; our fixture has 9 features + 5 sessions (with started_at) +
    // 3 commits + 2 handoffs + 2 errors + 3 reflections = 24 items > 20
    assert_eq!(page.items.len(), 20, "default limit should be 20");
    assert!(page.has_more, "fixture has more than 20 items");
    assert!(page.next_cursor.is_some());
}

#[test]
fn query_activity_feed_filter_by_entity_kind_commit() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = ActivityFeedFilters {
        entity_kinds: Some(vec!["commit".to_string()]),
        ..Default::default()
    };
    let page = query_activity_feed(&pool, &filters).unwrap();
    assert_eq!(page.items.len(), 3, "expected 3 commits from fixture");
    for item in &page.items {
        assert!(matches!(item, ActivityItem::Commit(_)));
    }
}

#[test]
fn query_activity_feed_filter_by_entity_kind_handoff() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = ActivityFeedFilters {
        entity_kinds: Some(vec!["handoff".to_string()]),
        ..Default::default()
    };
    let page = query_activity_feed(&pool, &filters).unwrap();
    assert_eq!(page.items.len(), 2, "expected 2 handoffs from fixture");
    for item in &page.items {
        assert!(matches!(item, ActivityItem::Handoff(_)));
    }
}

#[test]
fn query_activity_feed_filter_by_entity_kind_feature_error() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = ActivityFeedFilters {
        entity_kinds: Some(vec!["feature_error".to_string()]),
        ..Default::default()
    };
    let page = query_activity_feed(&pool, &filters).unwrap();
    assert_eq!(page.items.len(), 2, "expected 2 feature errors");
    for item in &page.items {
        assert!(matches!(item, ActivityItem::FeatureError(_)));
    }
}

#[test]
fn query_activity_feed_filter_by_entity_kind_quality_reflection() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = ActivityFeedFilters {
        entity_kinds: Some(vec!["quality_reflection".to_string()]),
        ..Default::default()
    };
    let page = query_activity_feed(&pool, &filters).unwrap();
    assert_eq!(page.items.len(), 3, "expected 3 quality reflections");
    for item in &page.items {
        assert!(matches!(item, ActivityItem::QualityReflection(_)));
    }
}

#[test]
fn query_activity_feed_filter_by_entity_kind_session() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = ActivityFeedFilters {
        entity_kinds: Some(vec!["session".to_string()]),
        ..Default::default()
    };
    let page = query_activity_feed(&pool, &filters).unwrap();
    // Only sessions with started_at IS NOT NULL: sess-a1, sess-a2, sess-b1, sess-b2, sess-c2 = 5
    assert_eq!(page.items.len(), 5, "expected 5 sessions with started_at set");
    for item in &page.items {
        assert!(matches!(item, ActivityItem::Session(_)));
    }
}

#[test]
fn query_activity_feed_filter_by_entity_kind_feature() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = ActivityFeedFilters {
        entity_kinds: Some(vec!["feature".to_string()]),
        ..Default::default()
    };
    let page = query_activity_feed(&pool, &filters).unwrap();
    // All 9 features have updated_at set
    assert_eq!(page.items.len(), 9, "expected 9 features with updated_at");
    for item in &page.items {
        assert!(matches!(item, ActivityItem::Feature(_)));
    }
}

#[test]
fn query_activity_feed_with_limit_and_has_more() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let filters = ActivityFeedFilters {
        limit: Some(2),
        ..Default::default()
    };
    let page = query_activity_feed(&pool, &filters).unwrap();
    assert_eq!(page.items.len(), 2);
    assert!(page.has_more, "should have more items");
    assert!(page.next_cursor.is_some(), "next_cursor should be set when has_more");
}

#[test]
fn query_activity_feed_cursor_pagination() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());

    // First page
    let filters = ActivityFeedFilters {
        limit: Some(3),
        ..Default::default()
    };
    let page1 = query_activity_feed(&pool, &filters).unwrap();
    assert_eq!(page1.items.len(), 3);
    assert!(page1.has_more);
    let cursor = page1.next_cursor.clone().unwrap();

    // Second page with cursor
    let filters2 = ActivityFeedFilters {
        limit: Some(3),
        cursor: Some(cursor),
        ..Default::default()
    };
    let page2 = query_activity_feed(&pool, &filters2).unwrap();
    assert!(!page2.items.is_empty(), "second page should have items");

    // Verify no overlap: timestamps on page2 should be <= last item on page1
    let page1_last_ts = page1.items.last().unwrap().activity_timestamp();
    let page2_first_ts = page2.items.first().unwrap().activity_timestamp();
    assert!(
        page2_first_ts <= page1_last_ts,
        "page2 first ts {} should be <= page1 last ts {}",
        page2_first_ts,
        page1_last_ts
    );
}

#[test]
fn query_activity_feed_filter_by_project_id() {
    let pool = fixtures::open_pool(fixtures::get_v2_fixture());
    let projs = query_projects(&pool, &ProjectFilters::default()).unwrap();
    let alpha = projs.iter().find(|p| p.id == "proj-alpha").unwrap();
    let filters = ActivityFeedFilters {
        project_id: Some(alpha.meta_id.clone()),
        entity_kinds: Some(vec!["commit".to_string()]),
        ..Default::default()
    };
    let page = query_activity_feed(&pool, &filters).unwrap();
    // commit-1 (feat-a3/sess-a2), commit-3 (feat-a2/sess-a1) belong to proj-alpha
    assert_eq!(page.items.len(), 2, "expected 2 commits for proj-alpha");
}

#[test]
fn query_activity_feed_dual_pool_includes_both_dbs() {
    let pool = fixtures::open_dual_pool(fixtures::get_v2_fixture(), fixtures::get_v1_fixture());
    let filters = ActivityFeedFilters {
        entity_kinds: Some(vec!["commit".to_string()]),
        limit: Some(100),
        ..Default::default()
    };
    let page = query_activity_feed(&pool, &filters).unwrap();
    // V2: 3 commits; V1: the activity feed collect_commits skips V1 DBs (schema check),
    // so only 3 commits total.
    assert_eq!(page.items.len(), 3, "expected 3 commits (V1 commits skipped in activity feed)");
}

#[test]
fn query_activity_feed_source_alias_filter() {
    let pool = fixtures::open_dual_pool(fixtures::get_v2_fixture(), fixtures::get_v1_fixture());
    let all_dbs = pool.get_databases_meta();
    // Find the alias for V2 DB (the one with 3 projects)
    let v2_meta = all_dbs.iter().find(|db| db.project_count == 3).unwrap();
    let alias = v2_meta.alias.clone();

    let filters = ActivityFeedFilters {
        source_alias: Some(alias),
        entity_kinds: Some(vec!["commit".to_string()]),
        limit: Some(100),
        ..Default::default()
    };
    let page = query_activity_feed(&pool, &filters).unwrap();
    // Should only get V2 commits (3)
    assert_eq!(page.items.len(), 3, "expected only V2 commits when filtered by alias");
}
