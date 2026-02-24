# UX Verification Checklist

## Scope
- Feature: `852a17fe-3661-45ec-9be5-fc4a7eb36d57`
- Goal: Verify graph visibility, project detail behavior, timeline mode behavior, and dashboard activity layout.
- Dataset profiles to exercise: `empty`, `sparse`, `dense`, `error`.

## Verification Matrix
| Area | Contract/Expectation | Dataset(s) | Evidence | Status |
| --- | --- | --- | --- | --- |
| Graph route | `loading` branch renders loading UI | empty/sparse/dense | contract test + manual screenshot/note | ☐ |
| Graph route | `query_error` branch renders error message | error | contract test + manual note | ☐ |
| Graph route | `empty_dataset` branch renders empty-dataset UI | empty | contract test + manual note | ☐ |
| Graph route | `empty_filtered` branch renders empty-filtered UI | sparse/dense | contract test + manual note | ☐ |
| Graph route | `pipeline_error` branch renders pipeline warning hint | error | contract test + manual note | ☐ |
| Graph route | `ready` branch renders `SvelteFlow` canvas + legend | sparse/dense | contract test + manual screenshot | ☐ |
| Project detail route | Page-level `loading/error/not_found/ready` branches are present | all | contract test + manual note | ☐ |
| Project detail route | Features section handles pending/error/empty/data | empty/sparse/error | contract test + manual note | ☐ |
| Project detail route | Sessions section handles pending/error/empty/data | empty/sparse/error | contract test + manual note | ☐ |
| Project detail route | Activity section handles pending/error/empty/data/load-more | sparse/dense/error | contract test + manual note | ☐ |
| Timeline route | Default mode is `timeline` | all | contract test + manual note | ☐ |
| Timeline route | Board mode requires explicit toggle | sparse/dense | contract test + manual note | ☐ |
| Timeline route | Loading/error/empty timeline/board/list branches are present | all | contract test + manual note | ☐ |
| Dashboard layout | Desktop activity panel is bounded and non-stretched | sparse/dense | contract test + manual screenshot | ☐ |
| Activity feed layout | Internal scroll container with fixed header/footer | sparse/dense | contract test + manual screenshot | ☐ |

## Automated Check Outcomes (Current Run)
| Date (UTC) | Command | Expected | Actual | Pass/Fail |
| --- | --- | --- | --- | --- |
| 2026-02-23 | `pnpm --filter @conductor/desktop test -- src/routes/graph/graph-route-contract.test.ts src/routes/timeline/timeline-route-contract.test.ts src/routes/projects/project-detail-route-contract.test.ts src/routes/dashboard-activity-layout.contract.test.ts src/lib/components/activity-feed-layout.contract.test.ts` | Focused verification contracts pass | Passed (`23` test files, `944` tests) | ✅ |
| 2026-02-23 | `pnpm --filter @conductor/desktop test` | Desktop test suite passes | Passed (`23` test files, `944` tests) | ✅ |
| 2026-02-23 | `pnpm --filter @conductor/desktop check` | Svelte/TS checks pass | Failed: `Cannot find name 'GlobalSearchResult'` in `src/lib/components/CommandPalette.svelte:47` | ❌ |

## Automated Check Outcomes (Template)
| Date (UTC) | Command | Expected | Actual | Pass/Fail |
| --- | --- | --- | --- | --- |
| YYYY-MM-DD | `pnpm --filter @conductor/desktop test -- <focused contract tests>` | Focused contract tests pass | _fill in_ | ☐ |
| YYYY-MM-DD | `pnpm --filter @conductor/desktop test` | Desktop test suite passes | _fill in_ | ☐ |
| YYYY-MM-DD | `pnpm --filter @conductor/desktop check` | Svelte/TS checks pass | _fill in_ | ☐ |

## Manual Runtime Outcomes (Template)
| Date (UTC) | Environment | Dataset profile(s) | Steps executed | Result | Evidence |
| --- | --- | --- | --- | --- | --- |
| YYYY-MM-DD | local tauri runtime | empty/sparse/dense/error | launch app, navigate graph/projects/timeline/dashboard, verify branches | _fill in_ | _fill in_ |

## Tauri Runtime Limitation + Residual Risk (Required)
- Limitation encountered:
  - Command: `pnpm --filter @conductor/desktop tauri dev`
  - Failure: `Error: listen EPERM: operation not permitted ::1:1420` (raised by Vite in Tauri `beforeDevCommand`).
  - Impact: local Tauri app window/session could not be launched in this environment.
- Residual risk:
  - End-to-end manual UX verification is incomplete for actual runtime interactions (graph pan/zoom feel, timeline toggling interaction flow, desktop layout behavior under real window sizing, and project-detail pagination click-through behavior).
  - Contract tests protect branch/rendering invariants, but runtime-only integration issues may still exist.
