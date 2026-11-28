# 017 — Plan — MHWilds Phase-1 top-ups (shipped)

## Approach

Two offline generators (committed JSON out, gitignored scripts in):
taxonomy by MHW-verbatim copy with EZ-strip + MHW-suffix heuristics,
defaulting everything else to Material; rewards by greedy longest-match
on Fextra reward text with plus-separator/rank-marker/cert-symbol
normalization, NULL qty/probability, condition `'reward text'`, ids from 960001. Seed via a shared taxonomy UPDATE helper (fresh seed + upgrade
patch, same mhr-category pattern) and an INSERT OR IGNORE rewards seeder
behind a new `patch_mhwilds_phase1` (`mhwilds_phase1_topup` record).
Network probes (part-break, gather, buddy) evaluated from reachable
evidence only — MHDB parts carry multipliers, not break HP — and deferred
with N/A standing.

## Files to touch

- Backend (`src-tauri/src/...`): `db/seed.rs` (`apply_mhwilds_taxonomy`,
  `seed_mhwilds_quest_rewards`, `patch_mhwilds_phase1`, registration +
  fresh-seed wiring), `db/queries.rs` (`mhwilds_phase1_topup`,
  renamed `quest_gaps_*`, updated `na_registry_by_design`).
- Data (`src-tauri/data/...`): `mhwilds_item_taxonomy.json` (new, 212),
  `mhwilds_quest_rewards.json` (new, 1341).
- Docs: regenerated `docs/data-coverage.md`; re-synced Wilds lines in
  `STATUS.md`, `AGENTS.md`, `roadmap.md`, `docs/fidelity-report.md`,
  `spec/constitution/mission.md`; this spec folder (+016 pointer).
- Frontend (`src/...`): none (rewards list + taxonomy badges render from
  existing queries).

## Data / migrations

- `schema.rs`: none (existing tables; `uq_quest_rewards2` already keeps
  quantity/probability variants).
- `seed.rs`: taxonomy UPDATE is WHERE-guarded (converges on re-run);
  rewards INSERT OR IGNORE on explicit PKs.
- Ordering: taxonomy by id; rewards by (quest_id, id) — display order is
  the Fextra text order per quest.

## Verification

```bash
npm run check
cargo test --manifest-path src-tauri/Cargo.toml --locked
cargo build --manifest-path src-tauri/Cargo.toml
node scripts/check-version.js
npm audit --audit-level=moderate
```

- Queries / UI steps to confirm acceptance criteria:
  - `cargo test -- --lib -- mhwilds_phase1_topup` → ok (incl. warm-boot
    re-patch block); full suite 52/52.
  - `SELECT category, COUNT(*) FROM items WHERE game_id = 3 GROUP BY 1`
    → Consumable 97 / Ammo 27 / Misc 20 / Material 629.
  - `SELECT COUNT(*) FROM quest_rewards WHERE quest_id IN (SELECT id FROM quests WHERE game_id = 3)` → 1341, all NULL/NULL/'reward text'.
  - Open `/mhwilds/items` (category filter shows Consumable/Ammo),
    `/mhwilds/quests/[id]` (reward names render with — rates).
