# 018 — MHR Phase-2 top-ups — SHIPPED

> Phase 2 of the 100%-with-no-gaps plan: Rise weapon + armor stat
> summaries (the only implementable MHR gap from reachable sources).
> Eve/Haze, buddy/rampage-deco materials, wirebug/dango, and
> anomaly/qurious items are each re-verified below and stand as
> documented N/A with the evidence pinned.

## Context

- Problem: 0/3953 MHR weapons and 0/1591 MHR armors carried a
  description (Kiranico detail pages expose no Rise gear flavor text),
  while MHW solved the identical gap with deterministic stat summaries.
- Current state (`docs/data-coverage.md`, counts unchanged — no new
  rows): every game-2 weapon/armor row has a generated summary;
  `mhwilds`-style NULLs are gone for MHR gear. Fresh installs get them
  from the seed INSERTs; upgraded installs converge via the COALESCE
  backfills inside `seed_mhr_weapons` / `seed_mhr_armor`
  (`patch_mhr_phase2`, `mhr_phase2_descriptions` record).
- Related docs: `spec/011-mhr-100` (100% pass), `scripts/generate_mhw_descriptions.py`
  (010 template), `spec/016-na-registry` (N/A matrix).

## User stories

- As a player, I want every Rise weapon/armor detail header to show a
  stat summary instead of a blank description so gear is comparable at a
  glance.

## Scope

### In scope (shipped)

- `scripts/generate_mhr_descriptions.py` (offline, MHW template minus
  MHW-only fields): writes `description` into `mhr_weapons.json`
  (3953/3953) + `mhr_armor.json` (1591/1591).
- Seed: extended the existing Game8 tree-rebuild backfill with
  `description = COALESCE(NULLIF(description,''), …)` +
  `OR COALESCE(description,'') != …` guard; new armor description backfill
  loop (MHW 010 idiom); new `patch_mhr_phase2` (`mhr_phase2_descriptions`
  record) for upgraded installs.
- Test `mhr_phase2_descriptions`: banked totals (3953/1591, zero NULL/empty),
  template spot-checks, warm-boot convergence (blank sample → re-run
  patches → refilled).

### Out of scope (re-verified N/A, pinned)

- Eve/Haze talisman methods: the committed `mhr_talismans.json` generator
  input models no method dimension at all (skill pairs + slots only) and
  the 011d test already banks 11849 rows with the gap documented — no
  upstream rows exist to import.
- Buddy-gear / `rampage_decorations` materials: Kiranico list/detail
  views expose stats only (the committed JSONs carry no material
  fields); stats-only display stands, as documented in the 011 report.
- Wirebug widgets, dango/switch lists, JP motion values: no upstream
  source; UI stays inline-only (existing behavior, fidelity-report).
- Anomaly investigations: present as 57 `mystery`-hub quests (seeded,
  browsable); qurious crafting is per-weapon rolled augmentation
  (procedural, unbounded) — no table, by design.

## Acceptance criteria

- [x] `mhr_phase2_descriptions` passes (3953/1591 totals, 0 NULL/empty,
      template spots, warm-boot refill).
- [x] `cargo test --manifest-path src-tauri/Cargo.toml --locked` passes
      (53/53).
- [x] `npm run check` 0/0, eslint/prettier/rustfmt/clippy/version-sync
      clean, `npm audit` 0 vulnerabilities.
- [x] `cargo build --manifest-path src-tauri/Cargo.toml` passes.
- [x] Coverage regen shows no count drift (descriptions add no rows);
      `data_patches` 32 + `mhwilds_phase2_topup`... `mhr_phase2_descriptions`
      name registered; Wilds/MHR doc lines re-synced.

## Data contracts

- Files: `src-tauri/data/mhr_weapons.json` + `mhr_armor.json`
  (`description` filled in place, 3953 + 1591 rows).
- Tables: existing `weapons`/`armor` only; no migration, no new tables.
- Idempotency: JSON is pure function of other fields (re-run converges);
  seed UPDATEs are NULLIF/COALESCE-guarded; patch self-guards via
  `data_patches`.
- Ordering: untouched (Smith/Game8 order preserved).

## Constraints

- Idempotent non-destructive seed (never DELETE reference rows).
- Deterministic summaries only — no hallucinated flavor (MHW 010 rule).
- English-primary UI.
