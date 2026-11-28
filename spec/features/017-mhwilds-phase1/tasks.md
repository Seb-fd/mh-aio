# 017 — Tasks — MHWilds Phase-1 top-ups (shipped)

- [x] T1 — Probe reachable upstreams: MHDB parts (multipliers only, no
      break HP), MHDB items (no categories), Fextra reward text (present for
      172/174 quests), network unavailable for live Kiranico/Fextra probes.
- [x] T2 — Write `curate_mhwilds_taxonomy.py` (MHW-verbatim + EZ-strip +
      suffix rules) → `mhwilds_item_taxonomy.json` (212 rows).
- [x] T3 — Write `parse_mhwilds_quest_rewards.py` (greedy longest-match,
      plus/rank/cert normalization, NULL rates) → `mhwilds_quest_rewards.json`
      (1341 rows / 109 quests, ids 960001+).
- [x] T4 — Seed: `apply_mhwilds_taxonomy` + `seed_mhwilds_quest_rewards` +
      `patch_mhwilds_phase1` + registration + fresh-seed wiring.
- [x] T5 — Tests: `mhwilds_phase1_topup` (banked counts, spots,
      orphan-freedom, warm-boot convergence), renamed quest-gaps test,
      updated `na_registry_by_design`.
- [x] T6 — Regen coverage; re-sync Wilds lines in root docs; stale-count
      grep clean.
- [x] T7 — Full gate (`check`, eslint, `format:check`, `cargo fmt --check`,
      `clippy -D warnings`, `cargo test --locked` 52/52, `check-version.js`,
      `npm audit`), plus `cargo build`.
- [x] T8 — Verify against `spec.md` acceptance criteria; document deferred
      probes (part-break, gather, buddy) with reachable-evidence rationale.
