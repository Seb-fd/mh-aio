# 019 — Plan — MHP3rd/MH2G deep gaps (shipped)

## Approach

Investigate each gap against reachable evidence first (committed JSONs,
local upstream caches, seed code, DB behavior), implement only what the
evidence supports — here, precise test pins + doc updates, zero seed
changes. Where a fill is blocked (login walls, absent ISO, no network),
record the blocking evidence in the spec and pin the current verified
state so any future source immediately shows up as a test failure.

## Files to touch

- Backend (`src-tauri/src/...`): `db/queries.rs`
  (`mh2g_mhp3rd_mhw_phase3_gaps` only).
- Docs: `docs/fidelity-report.md` (deferred + event-ticket lines),
  `STATUS.md` (N/A bullet), `spec/016-na-registry` (out-of-scope
  refresh), this spec folder.
- Data / schema / frontend: none.

## Data / migrations

- `schema.rs`: none. `seed.rs`: none (no new patches; coverage regen
  must show zero drift).

## Verification

```bash
npm run check
cargo test --manifest-path src-tauri/Cargo.toml --locked
cargo build --manifest-path src-tauri/Cargo.toml
node scripts/check-version.js
npm audit --audit-level=moderate
```

- Queries / UI steps to confirm acceptance criteria:
  - `cargo test -- --lib -- mh2g_mhp3rd_mhw_phase3_gaps` → ok.
  - Full suite 54/54.
  - `py scripts/gen_data_coverage.py --check` logic holds (regen shows
    only the committed doc; no count drift — verified by diff).
