# 016 — N/A registry (by-design zeros) + docs count sync — SHIPPED

> Backfill record. Shipped as the Phase 0 step of the 100%-with-no-gaps plan:
> every zero cell in `docs/data-coverage.md` is now either pinned by a test as
> by-design N/A (no upstream system exists) or tracked as a pending
> investigation in plan Phases 1–4. Root docs (`README.md`, `STATUS.md`,
> `roadmap.md`, `AGENTS.md`, `docs/fidelity-report.md`,
> `spec/constitution/*`) were re-synced to the regenerated coverage counts.
> Read-only history — do not add scope here.

## Context

- Problem: `docs/data-coverage.md` was regenerated from a fresh seed (31
  patches) and its counts moved (e.g. MHP3rd combines 398 → 263, drops 2200 →
  1957; MHW/MHR `quest_rewards` grew via `quest_reward_variants`; MHR
  categories backfilled; new tables `melder_recipes`, `weapon_coatings`,
  `hunter_charm_materials`, `monster_part_break` added to the matrix), but
  root docs still quoted pre-regen numbers and no test distinguished
  "zero because no upstream system" from "zero because seed bug".
- Current state: `db::queries::tests::na_registry_by_design` pins every
  verified N/A cell (zeros) plus the positive controls (`> 0`) for the home
  games; pending-investigation cells are deliberately NOT pinned (see Out of
  scope). Counts in root docs match the generated doc.
- Related docs: `docs/data-coverage.md` (generated truth),
  `spec/constitution/mission.md`, `spec/constitution/roadmap.md` (012–014
  rows now point at their backfilled folders).

## User stories

- As a reviewer, I want every zero in the coverage matrix classified (N/A vs
  gap) so that a future count change fails a test instead of silently
  regressing.
- As a reader, I want root-doc counts to match the generated doc so that no
  two pages disagree.

## Scope

### In scope (shipped)

- `na_registry_by_design` test: single-system tables (melder/rampage/
  hunter-charms/buddy/comrade), `charms` = 0 for mh2g + mhw (mhw uses
  `hunter_charms`), `charm_skills` = 0 for mh2g + mhw, `endemic_life` = 0 for
  mhr/mhp3rd/mh2g, `decoration_materials` = 0 for mhw + mhwilds, Wilds
  quest-reward honesty triple (rows exist, qty/prob NULL, condition
  'reward text'; totals pinned by
  `quest_gaps_wilds_rewards_text_linked_and_mhr_category`), quest `category
IS NULL` = all rows for mhp3rd/mh2g (hub is canonical), `combine_type =
'treasure'` only for mh2g, `'alchemy'` only for mhp3rd/mh2g, plus `> 0`
  positive controls. Phase 1 (spec `017-mhwilds-phase1`) resolved two former
  N/A rows — Wilds `quest_rewards` (1341 reward-text links, pinned by
  `quest_gaps_wilds_rewards_text_linked_and_mhr_category` for totals and by
  `na_registry_by_design` for the NULL-rates honesty triple) and Wilds item
  taxonomy (97 Consumable / 27 Ammo / 20 Misc, pinned by
  `mhwilds_phase1_topup` with fresh + warm-boot convergence).
- Count sync: mission/constitution-roadmap (012–014 folder pointers),
  `README.md`, `STATUS.md`, `roadmap.md`, `AGENTS.md`,
  `docs/fidelity-report.md` re-synced to regenerated coverage numbers
  (Phase 0 pass + Phase 1 Wilds deltas + Phase 2 MHR summaries + Phase 3 pins).

### Out of scope (tracked, not pinned)

- Pending-investigation cells stay unpinned until their phase resolves them:
  `weapon_coatings` beyond mhw (Phase 4: verified N/A — no upstream
  fields beyond `mhw_bow_coatings.json`; pinned 1428-only),
  `weapon_skill_points` beyond mhw/mhwilds (Phase 4: zero skill strings
  upstream; pinned 0), Wilds gather sources + buddy gear (Phase 1: N/A
  stands, probes deferred for lack of network), MH2G ISO struct parse
  (Phase 3: no DATA.BIN in checkout, mhfu-db audit stands), icon parity
  (Phase 4: `audit_icons.py` 24,744/24,744 resolve; 3 Grey stand-ins +
  Endemic hub icon fix; `icon_urls_resolve_to_static_files` banks it),
  description backfills (Phase 4: MHR resolved via 018, MHP3rd armor via
  020; MH2G + MHP3rd-weapons + Wilds already complete and banked in
  `mh2g_mhp3rd_coatings_skills_icons_phase4`). Resolved in Phase 3
  (spec 019): MHW stagger proxy = `weaknesses.stagger_hp` (317/788, not a
  `monster_part_break` gap); subspecies-High absence pinned to exactly 4
  monsters; event tickets verified present (378/378 quests, 8 ticket
  rows); MHR anomaly roster = 57 `mystery`-hub quests with qurious
  crafting N/A.

## Acceptance criteria

- [x] `db::queries::tests::na_registry_by_design` passes (all N/A zeros hold,
      all home-game controls `> 0`).
- [x] Grep for every superseded number (1065, 398-combines, 2200, 3675, 6426,
      4099, 8242, 4218, 1864, 345 sets, 972 weapons, 15671, 3353, 6403, 1399)
      returns no stale count references in root docs (historical spec folders
      excluded by rule).
- [x] `spec/constitution/roadmap.md` 012–014 rows point at their folders; the
      "no folder" note is corrected.
- [x] `npm run check` passes with 0 errors, 0 warnings.
- [x] `cargo test --manifest-path src-tauri/Cargo.toml --locked` passes.
- [x] `cargo build --manifest-path src-tauri/Cargo.toml` passes.
- [x] `node scripts/check-version.js` passes; `npm audit --audit-level=moderate`
      passes (0 vulnerabilities).

## Data contracts

- No schema or seed changes (test-only + docs). No new tables, no migration.
- The test reads the same seeded in-memory DB as all other `db::queries`
  tests (`conn()`), so it converges with fresh and upgraded installs alike.

## Constraints

- Idempotent non-destructive seed (never DELETE, no `clear_game`, no count
  early-return) — unchanged.
- Never hand-edit a count: copy from `docs/data-coverage.md`.
- Specs under `spec/features/` stay historical; root docs carry live counts.
