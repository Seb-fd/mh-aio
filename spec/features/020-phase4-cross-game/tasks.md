# 020 — Tasks — MHP3rd armor descriptions + cross-game pins + icon audit (shipped)

- [x] T1 — Probe coatings beyond mhw (no fields in any other game's JSON;
      only `mhw_bow_coatings.json` upstream) → N/A stands, pin 1428-only.
- [x] T2 — Probe weapon skill points beyond mhw/mhwilds (zero skill
      strings in games 2/4/5 JSON; mhw 638 / mhwilds 1090 with skills) → N/A
      stands, pin both sides.
- [x] T3 — Generate P3rd armor descriptions
      (`generate_mhp3rd_descriptions.py`, MHW template) → 1106/1106.
- [x] T4 — Seed: `patch_mhp3rd_phase4` (`mhp3rd_phase4_descriptions`
      record); fresh installs via existing INSERT.
- [x] T5 — Icon audit (`audit_icons.py` vs seeded DB): 24,744 refs, 7
      dangling MH2G + 1 wrong hub icon → 3 Grey stand-ins + 2 icon-path
      fixes; Rust test `icon_urls_resolve_to_static_files` banks 0-missing.
- [x] T6 — Tests: `mh2g_mhp3rd_coatings_skills_icons_phase4` (incl.
      warm-boot refill) + icon test green.
- [x] T7 — Docs: fidelity deferred gap, STATUS counts, 016 pointer
      refresh; stale-count grep clean; coverage regen (patch name only).
- [x] T8 — Full gate (`check`, eslint, `format:check`, `cargo fmt
--check`, `clippy -D warnings`, `cargo test --locked` 56/56,
      `check-version.js`, `npm audit`, `cargo build`).
- [x] T9 — Verify against `spec.md` acceptance criteria.
