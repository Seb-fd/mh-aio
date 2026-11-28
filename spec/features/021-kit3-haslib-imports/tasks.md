# 021 — Tasks — SvelteKit 3 `#lib` subpath imports (shipped)

- [x] T1 — Prove `imports`-only is insufficient (isolated tsc repro on
      TS 6.0.3: mapping found, "does not exist in package.json scope") →
      dual mechanism (`imports` + tsconfig `paths`) decided.
- [x] T2 — Add `package.json` `imports` + `tsconfig.json` `paths`.
- [x] T3 — Bulk-rename 343 `$lib/` specifiers → `#lib/` (53 files,
      import statements only — verified no other occurrence kinds).
- [x] T4 — Delete the deprecated `alias` block from `vite.config.ts`;
      sync `components.json` + `AGENTS.md` alias docs.
- [x] T5 — Gate: `check` 0/0 with zero warnings, eslint, `format:check`,
      `vite build` writes site, `check-version.js`, `npm audit` 0 vulns,
      `cargo fmt --check`, `clippy -D warnings`.
- [x] T6 — Verify acceptance criteria (warning-free output, 0 `$lib`
      hits, build artifact present).
