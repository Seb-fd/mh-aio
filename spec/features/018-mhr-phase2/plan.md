# 018 — Plan — MHR Phase-2 top-ups (shipped)

## Approach

Mirror the MHW 010 descriptions pass exactly: an offline generator bakes
deterministic stat summaries into the committed JSONs (MHW template minus
absent fields), the existing seed INSERTs persist them on fresh installs,
and COALESCE backfills (weapon tree-rebuild extension + new armor loop)
converge upgraded installs behind a new `patch_mhr_phase2` record.
Eve/Haze, buddy/rampage materials, wirebug/dango, anomaly/qurious are
re-verified from reachable evidence (committed JSON shapes, existing
011d test, `mystery`-hub quest counts) and documented N/A — no networked
probes possible in this environment.

## Files to touch

- Backend (`src-tauri/src/...`): `db/seed.rs` (weapon backfill extension,
  armor backfill loop, `patch_mhr_phase2` + registration),
  `db/queries.rs` (`mhr_phase2_descriptions` only).
- Data (`src-tauri/data/...`): `mhr_weapons.json`, `mhr_armor.json`
  (`description` filled in place).
- Docs: regen coverage (patch-name list only — no count drift);
  re-sync MHR description-gap lines in `docs/fidelity-report.md` +
  `STATUS.md` N/A bullet; this spec folder.
- Frontend (`src/...`): none (detail headers already render
  `description` when present).

## Data / migrations

- `schema.rs`: none (no new tables/columns).
- `seed.rs`: `UPDATE ... SET description = COALESCE(NULLIF(description,
''), ?)` guarded per-row; `INSERT OR IGNORE` untouched.
- Ordering: untouched.

## Verification

```bash
npm run check
cargo test --manifest-path src-tauri/Cargo.toml --locked
cargo build --manifest-path src-tauri/Cargo.toml
node scripts/check-version.js
npm audit --audit-level=moderate
```

- Queries / UI steps to confirm acceptance criteria:
  - `cargo test -- --lib -- mhr_phase2_descriptions` → ok (incl.
    warm-boot refill block); full suite 53/53.
  - `SELECT COUNT(*) FROM weapons WHERE game_id = 2 AND (description IS NULL OR description = '')` → 0 (same for armor).
  - Open `/mhr/weapons/[id]` + `/mhr/armor/[id]` → stat summary renders.
