# 020 — MHP3rd armor descriptions + cross-game N/A pins + icon audit — SHIPPED

> Phase 4 of the 100%-with-no-gaps plan. Implemented: generated P3rd
> armor descriptions (seed + upgrade patch + tests). Verified N/A with
> new pins: coatings MHW-only, no skill-bearing weapons outside mhw /
> mhwilds, full icon-URL audit (24,744/24,744 resolve after 3 stand-in
> files + 1 sidebar/hub icon fix).

## Context

- Problem: 0/1106 MHP3rd armor rows had descriptions; coatings table is
  MHW-only with no reachable upstream elsewhere; `weapon_skill_points`
  is empty for games 2/4/5; icon references were unaudited.
- Current state: P3rd armor fully described (MHW-template summaries);
  coatings pinned MHW-only (1428 rows, verified no skill/coating fields
  in other games' JSONs); skill-less weapons pinned for games 2/4/5
  (0 skill strings → 0 junction rows vs mhw 638 / mhwilds 1543);
  `scripts/audit_icons.py` reports 0 dangling references (3 Grey
  stand-ins under `static/icons/mhfu/`, Endemic hub icon fixed to the
  existing Wilds file).
- Related docs: `spec/011-mhr-100` (011b/011c bank buddy/rampage counts),
  `scripts/generate_mhw_descriptions.py` (010 template),
  `spec/016-na-registry` (N/A matrix).

## User stories

- As a player, I want every P3rd armor piece to show a stat summary
  instead of a blank description.
- As a reviewer, I want coatings, weapon skill points, and icon
  references pinned so future upstream changes fail loudly instead of
  silently.

## Scope

### In scope (shipped)

- `scripts/generate_mhp3rd_descriptions.py` (offline, MHW template) →
  `mhp3rd_armor.json` 1106/1106 descriptions.
- Seed: fresh installs via existing INSERT; upgraded installs via new
  `patch_mhp3rd_phase4` (`mhp3rd_phase4_descriptions` record).
- Tests: `mh2g_mhp3rd_coatings_skills_icons_phase4` (coatings 1428-only,
  zero skill strings/rows for 2/4/5, mhw/mhwilds positives, P3rd armor
  1106/1106 + spot + warm-boot refill, already-complete gear/monster
  description regression pins, endemic/mystery holds) and
  `icon_urls_resolve_to_static_files` (every stored icon_url resolves
  under `static/`).
- Icon fixes: 3 Grey stand-in files (White-sibling copies, documented
  pending upstream re-fetch) + Endemic hub icon
  `mhw/monsters/Chatacabra.png` → `mhwilds/monsters/chatacabra.png` in
  sidebar + game hub.

### Out of scope (verified N/A)

- Coatings beyond mhw: no upstream fields in any other game's JSON;
  Kiranico scrape needs network. N/A stands, pinned.
- `weapon_skill_points` beyond mhw/mhwilds: zero skill strings upstream;
  N/A stands, pinned both sides (0 strings, 0 rows).
- Buddy-gear / rampage-deco materials: Kiranico has no material tables
  (unchanged from 011); N/A stands (no new test — 011b/011c bank counts).
- Eve/Haze: unchanged from Phase 0/2 (no method dimension upstream).
- Wilds per-item rewards: Phase 1 stands.
- Offline icon _sets_ for mhr/mhwilds (monsters-only dirs) remain
  fallback-based by design; the contract pinned here is
  zero-dangling-references, not per-game art completeness.

## Acceptance criteria

- [x] `mh2g_mhp3rd_coatings_skills_icons_phase4` passes (incl. warm-boot).
- [x] `icon_urls_resolve_to_static_files` passes (24,744 refs resolve).
- [x] `cargo test --manifest-path src-tauri/Cargo.toml --locked` passes
      (56/56).
- [x] `npm run check` 0/0, eslint/prettier/rustfmt/clippy/version-sync
      clean, `npm audit` 0 vulnerabilities; `cargo build` clean.
- [x] Coverage regen shows only the new patch name (no count drift).
- [x] Root-doc gap lines updated (fidelity deferred gap,
      STATUS/bullet counts unchanged — no new rows).

## Data contracts

- Files: `mhp3rd_armor.json` (`description` filled in place, 1106/1106);
  3 new files under `static/icons/mhfu/` (Grey stand-ins).
- Tables: existing `armor` only; no migration. Seed UPDATE is
  COALESCE-guarded; patch self-guards via `data_patches`.
- Ordering: untouched.

## Constraints

- Idempotent non-destructive seed (never DELETE reference rows).
- Deterministic summaries only — no hallucinated flavor.
- Stand-in icons documented as pending upstream re-fetch (delete before
  re-running any icon download script).
