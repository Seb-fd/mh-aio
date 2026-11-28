# 020 — Plan — MHP3rd armor descriptions + cross-game pins + icon audit (shipped)

## Approach

Implement the single implementable item (generated P3rd armor
descriptions, MHW-template, seed INSERT + upgrade patch), and convert
the other three items into pinned N/A with fresh reachable evidence:
zero skill/coating fields in other games' committed JSONs, full icon-URL
audit against `static/` (fixing the 4 dangling refs found), and a Rust
test that resolves every stored `icon_url` to a file so regressions fail
loudly.

## Files to touch

- Backend: `db/seed.rs` (`patch_mhp3rd_phase4` + registration),
  `db/queries.rs` (`mh2g_mhp3rd_coatings_skills_icons_phase4`,
  `icon_urls_resolve_to_static_files`).
- Data: `src-tauri/data/mhp3rd_armor.json` (descriptions in place);
  `static/icons/mhfu/` (3 Grey stand-ins).
- Frontend (`src/...`): sidebar + game-hub Endemic icon path fix only.
- Docs: fidelity deferred-gap line, this spec folder (+016 pointer
  refresh).

## Data / migrations

- `schema.rs`: none. `seed.rs`: COALESCE-guarded UPDATE in the new
  patch only; JSON truth for fresh installs.

## Verification

```bash
npm run check
cargo test --manifest-path src-tauri/Cargo.toml --locked
cargo build --manifest-path src-tauri/Cargo.toml
node scripts/check-version.js
npm audit --audit-level=moderate
python scripts/audit_icons.py <seeded-db>
```

- Queries / UI steps to confirm acceptance criteria:
  - `cargo test -- --lib -- mh2g_mhp3rd_coatings_skills_icons_phase4 icon_urls_resolve_to_static_files` → ok.
  - `SELECT COUNT(*) FROM armor WHERE game_id = 4 AND (description IS NULL OR description = '')` → 0.
  - `scripts/audit_icons.py` → `missing=0`.
  - Open one P3rd armor detail → stat summary renders.
