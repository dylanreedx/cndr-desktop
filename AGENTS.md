<!-- conductor-start -->
# Conductor MCP - Autonomous Coding Workflow

This project uses **Conductor MCP** for structured feature implementation and progress tracking.

## Available MCP Tools

All tools are provided by the `conductor` MCP server:

| Tool | Purpose |
|-|-|
| `begin_work` | Start session, get next feature + coding prompt |
| `complete_work` | Mark feature done, get next feature |
| `end_work` | Save session handoff for next conversation |
| `save_memory` | Persist patterns/decisions across sessions |
| `record_feature_error` | Log errors for future learning |
| `record_commit` | Link git commits to features |
| `get_project_status` | Check overall progress |
| `search_memories` | Find relevant past patterns |

## Classic Workflow

Use this for straightforward feature-by-feature implementation:

```
1. begin_work(projectName)           → session + first feature + prompt
2. Implement the feature
3. Run tests
4. Commit changes
5. complete_work(featureId)          → marks done + next feature + prompt
6. Repeat steps 2-5 for each feature
7. end_work(projectName, sessionId)  → save handoff for next session
```

### Error Handling
- If tests fail: `record_feature_error(featureId, error, errorType)`
- Fix and retry, or move on with `complete_work`
- Errors are tracked so future attempts can learn from them

## Maestro Workflow (Multi-Agent)

For complex features, maestro orchestrates 5 phases with specialized agents:

```
1. begin_maestro_work(projectName)   → session + feature + first phase prompt
2. Dispatch phase agent:
   /agent conductor-analyzer         → analyze phase
   /agent conductor-designer         → design phase
   /agent conductor-coder            → implement phase
   /agent conductor-tester           → test phase
   /agent conductor-reviewer         → review phase
3. Read agent output
4. advance_feature_phase(featureId, output, status)
5. If review says REWORK:
   request_rework(featureId, targetPhase, reason)
   Re-dispatch to target phase agent
6. If review says APPROVE:
   Feature auto-completes, get next feature
7. end_work(projectName, sessionId)
```

### Phase Agents

| Agent | Phase | Sandbox | Purpose |
|-|-|-|-|
| `conductor-analyzer` | analyze | read-only | Analyze codebase, identify files/risks |
| `conductor-designer` | design | read-only | Architecture decisions, implementation plan |
| `conductor-coder` | implement | full | Write code, commit changes |
| `conductor-tester` | test | full | Write and run tests |
| `conductor-reviewer` | review | read-only | Approve or request rework |

### Orchestrator Responsibilities
- Read each phase agent's output
- Call `advance_feature_phase` with the output
- Parse reviewer's `DECISION: APPROVE` or `DECISION: REWORK <phase> <reason>`
- On REWORK: call `request_rework` and re-dispatch to the target phase
- On failure: retry same phase, then escalate, then block

## Memory & Learning

Save reusable insights across sessions:

```
save_memory(name, content, memoryType, tags)
```

Memory types: `pattern`, `decision`, `gotcha`, `convention`, `architecture`, `preference`, `general`

Search before implementing to leverage past experience:
```
search_memories(query)
```

## Session Continuity

At session end, `end_work` saves:
- Current task and next steps
- Files modified
- Blockers and incomplete work
- Technical debt introduced

Next session starts with `resume_from_handoff` (called automatically by `begin_work`).

<!-- conductor-end -->
