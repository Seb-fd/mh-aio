# 018 — Tasks — MHR Phase-2 top-ups (shipped)

- [x] T1 — Re-verify Eve/Haze (no method dimension in committed JSON;
      011d banks 11849 + documents gap), buddy/rampage mats (no material
      fields upstream), wirebug/dango (no source), anomaly (57 `mystery`-hub
      quests present) / qurious (procedural, unbounded) from reachable
      evidence.
- [x] T2 — Write `scripts/generate_mhr_descriptions.py` (MHW template
      minus MHW-only fields) → `mhr_weapons.json` 3953/3953 + `mhr_armor.json`
      1591/1591 descriptions.
- [x] T3 — Seed: extend weapon tree-rebuild backfill with description +
      new armor description backfill loop + `patch_mhr_phase2`
      (`mhr_phase2_descriptions` record) + registration.
- [x] T4 — Test `mhr_phase2_descriptions` (banked totals, template spots,
      orphan-free by construction, warm-boot refill).
- [x] T5 — Regen coverage (patch-name list only); re-sync MHR
      description-gap lines; stale-count grep clean.
- [x] T6 — Full gate (`check`, eslint, `format:check`, `cargo fmt --check`,
      `clippy -D warnings`, `cargo test --locked` 53/53, `check-version.js`,
      `npm audit`, `cargo build`).
- [x] T7 — Verify against `spec.md` acceptance criteria.
