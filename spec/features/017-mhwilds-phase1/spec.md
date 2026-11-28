# 017 — MHWilds Phase-1 top-ups — SHIPPED

> **Superseded (R1/R2 follow-up):** the "Out of scope" probes below later
> landed — Wilds part-break HP (324 rows from `wilds.mhdb.io`
> `parts[].health`, `mhwilds_monster_part_break.json` +
> `patch_mhwilds_partbreak`) and gather locations (101 rows from Fextra
> item pages, `mhwilds_item_sources_gather.json` +
> `patch_mhwilds_gather`). Buddy gear stays N/A (MHDB 404s, Fextra
> gallery-only, no stats). Counts in this spec are historical; see
> `docs/data-coverage.md` for current truth.

> Phase 1 of the 100%-with-no-gaps plan: Wilds item taxonomy +
> quest-reward text linking implemented, tested (fresh + warm-boot), and
> synced to docs. Probes that need network (part-break, gather sources,
> buddy gear) were attempted from reachable evidence only — see Out of
> scope for the documented outcome.

## Context

- Problem: Wilds had 773 all-`Material` items (no taxonomy) and 0
  `quest_rewards` rows; MHDB (the pinned upstream) exposes neither
  categories nor per-item rewards.
- Current state (`docs/data-coverage.md`, regenerated post-patch):
  - `items` mhwilds: Consumable 97 / Ammo 27 / Misc 20 / Material 629
    (taxonomy JSON `mhwilds_item_taxonomy.json`, 212 rows, applied by
    guarded UPDATE in `apply_mhwilds_taxonomy`, wired into the fresh seed
    and the `mhwilds_phase1_topup` patch).
  - `quest_rewards` mhwilds: 1341 rows / 109 quests, all with NULL
    quantity/probability and condition `'reward text'`
    (`mhwilds_quest_rewards.json`, greedy longest-match on Fextra
    `possible_rewards_text`; 65 quests have TBD/prose/star-only text with
    nothing linkable and correctly stay empty).
- Related docs: `spec/004-mhwilds-data-import` (core import),
  `spec/016-na-registry` (N/A matrix), `docs/data-coverage.md`.

## User stories

- As a player, I want Wilds items grouped by Consumable/Ammo (not one
  undifferentiated Material blob) so the Items browser is navigable.
- As a player, I want to see which items a Wilds quest can reward (with
  honest unknown rates) instead of an empty rewards section.

## Scope

### In scope (shipped)

- `curate_mhwilds_taxonomy.py` (offline, gitignored): Tier 1 MHW-verbatim
  copy (193 rows, incl. EZ-strip 13) + Tier 2 explicit/suffix rules (19
  rows) + Tier 3 Material default (561 rows). No invented data: every
  non-Material row cites an MHW precedent or a same-franchise convention.
- `parse_mhwilds_quest_rewards.py` (offline, gitignored): greedy
  longest-match tokenization, `+`-separator and rank-marker handling,
  plus-fallback and `?`/`★` normalization, per-quest dedupe, unmatched
  tokens logged never orphaned. 1341 rows, ids 960001+.
- Seed: `apply_mhwilds_taxonomy` (fresh seed + patch), `seed_mhwilds_quest_rewards`
  (fresh seed + patch), `patch_mhwilds_phase1` (`mhwilds_phase1_topup`
  patch record) for upgraded installs.
- Tests: `mhwilds_phase1_topup` (banked counts, semantic spots,
  orphan-freedom, warm-boot re-patch convergence),
  `quest_gaps_wilds_rewards_text_linked_and_mhr_category` (1341/109 totals,
  NULL-rates honesty triple, MHR category + hub guards), updated
  `na_registry_by_design` honesty pins.
- Docs: regenerated coverage + re-synced Wilds lines (STATUS, AGENTS,
  roadmap, fidelity-report, constitution mission).

### Out of scope (documented, network-blocked probes)

- Wilds `monster_part_break`: MHDB `parts[]` carry only hitzone
  multipliers (verified in `generate_mhwilds_from_mhdb.py:136-151`), so no
  upstream break-HP exists in any reachable source. Kiranico Wilds probe
  deferred (no network in this environment); N/A stands, test pin retained
  (`na_registry_by_design` does not pin part-break rows).
- Wilds gather `item_sources`: MHDB consumed files expose no gathering
  nodes (generator comment, `generate_mhwilds_from_mhdb.py:20`); Fextra
  How-to-Obtain scrape deferred (no network); drop-derived 1537 rows
  stand.
- Wilds buddy/Palico gear: no buddy endpoint in the MHDB surface used by
  the 004 generator; Kiranico/Fextra probe deferred (no network).
- MHW stagger-proxy storage question stays Phase 3.

## Acceptance criteria

- [x] `mhwilds_phase1_topup` passes, incl. warm-boot re-patch convergence.
- [x] `quest_gaps_wilds_rewards_text_linked_and_mhr_category` passes.
- [x] `na_registry_by_design` passes with updated honesty pins.
- [x] `cargo test --manifest-path src-tauri/Cargo.toml --locked` passes.
- [x] `npm run check` 0/0, eslint/prettier/rustfmt/clippy/version-sync clean,
      `npm audit --audit-level=moderate` 0 vulnerabilities.
- [x] Coverage regen shows mhwilds `quest_rewards` 1341,
      `items.category` Consumable 97 / Ammo 27 / Misc 20 / Material 629;
      root Wilds lines re-synced; stale-count grep clean.

## Data contracts

- Files: `src-tauri/data/mhwilds_item_taxonomy.json` (212 rows),
  `src-tauri/data/mhwilds_quest_rewards.json` (1341 rows, ids 960001+).
- Tables: existing `items` (UPDATE) + `quest_rewards` (INSERT OR IGNORE on
  `uq_quest_rewards2`); no new tables, no migration.
- Seed idempotency: guarded UPDATE (`category IS NOT ?1 OR subcategory IS
NOT ?2`) + INSERT OR IGNORE; patch `mhwilds_phase1_topup` self-guards
  via `data_patches`; fresh seed wires both fns directly.
- Ordering: taxonomy JSON sorted by id; rewards sorted by (quest_id, id).

## Constraints

- Idempotent non-destructive seed (never DELETE reference rows in seed
  code; test-only resets use fresh in-memory DBs).
- FK order: items/quests (parents) before rewards; taxonomy update needs
  only the items rows themselves.
- No fabricated numbers: NULL qty/probability, honest `condition` marker.
- English-primary UI.
