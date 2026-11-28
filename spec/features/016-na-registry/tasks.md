# 016 — Tasks — N/A registry + docs count sync (shipped)

- [x] T1 — Add `db::queries::tests::na_registry_by_design` (N/A zeros +
      home-game `> 0` controls; pending cells deliberately unpinned).
- [x] T2 — Run the new test green.
- [x] T3 — Sync stale counts to regenerated `docs/data-coverage.md` in
      `README.md`, `STATUS.md`, `roadmap.md`, `AGENTS.md`,
      `docs/fidelity-report.md`, `spec/constitution/mission.md`.
- [x] T4 — Point `spec/constitution/roadmap.md` 012–014 rows at their
      backfilled folders; correct the "no folder" note.
- [x] T5 — Run `npm run format` (edited `*.md` files) + full gate
      (`check`, `eslint`, `format:check`, `cargo fmt --check`, `clippy -D
warnings`, `cargo test --locked`, `check-version.js`, `npm audit`).
- [x] T6 — Verify against `spec.md` acceptance criteria (grep for
      superseded numbers returns no stale root-doc hits).
