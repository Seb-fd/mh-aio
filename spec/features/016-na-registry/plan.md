# 016 — Plan — N/A registry + docs count sync (shipped)

## Approach

Two independent halves, no seed or schema changes. First, a single
`na_registry_by_design` test that pins every verified by-design zero in the
coverage matrix (with `> 0` positive controls for the home games), leaving
pending-investigation cells unpinned for plan Phases 1–4. Second, a
mechanical re-sync of every stale count in `README.md`, `STATUS.md`,
`roadmap.md`, `AGENTS.md`, `docs/fidelity-report.md` and
`spec/constitution/*` to the regenerated `docs/data-coverage.md`, plus
pointing the constitution 012–014 rows at their backfilled folders.

## Files to touch

- Backend (`src-tauri/src/...`): `db/queries.rs` (new test only — no query
  changes).
- Docs (`...`): `README.md`, `STATUS.md`, `roadmap.md`, `AGENTS.md`,
  `docs/fidelity-report.md`, `spec/constitution/mission.md`,
  `spec/constitution/roadmap.md`, this spec folder.
- Data (`src-tauri/data/...`): none.
- Frontend (`src/...`): none (N/A empty-states shipped in PR #2).

## Data / migrations

- `schema.rs`: none (no new tables).
- `seed.rs`: none (no seed changes).
- Ordering: not applicable (no list changes).

## Verification

```bash
npm run check
cargo test --manifest-path src-tauri/Cargo.toml --locked
cargo build --manifest-path src-tauri/Cargo.toml
node scripts/check-version.js
npm audit --audit-level=moderate
```

- Queries / UI steps to confirm acceptance criteria:
  - `cargo test --manifest-path src-tauri/Cargo.toml --lib -- db::queries::tests::na_registry_by_design` → ok.
  - Grep each superseded number across root docs → no stale hits
    (historical spec folders excluded).
  - `npm run format:check` clean (all edited `*.md` files formatted).
