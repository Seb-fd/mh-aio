# 021 — SvelteKit 3 `#lib` subpath imports — SHIPPED

> Phase 5 of the 100%-with-no-gaps plan: finishes the Kit 3 migration
> leftovers — the deprecated `config.alias` `$lib` shim is replaced with
> blessed `#lib` subpath imports, which also clears the `tsconfig_invalid`
> "paths was overwritten" warning. Zero behavior change; purely
> mechanical (343 identical-length renames).

## Context

- Problem: after the SvelteKit 2→3 upgrade, `$lib` only worked via the
  deprecated `config.alias` shim (`vite.config.ts`), and every
  `npm run check` printed `config_option_deprecated_alias` +
  `tsconfig_invalid` warnings. TS `imports` in package.json alone does
  NOT resolve `#…` specifiers (verified by isolated repro: TS 6.0.3
  finds the mapping but reports "does not exist in package.json
  scope"), so `tsconfig.json` `paths` carries type resolution while
  `package.json` `imports` carries Vite runtime resolution (Kit reads
  `#`-prefixed keys into Vite aliases automatically).
- Current state: 343 `from '$lib/…'` → `from '#lib/…'` across 53 files;
  `alias:` block deleted; `package.json` gains `"imports":
{"#lib/*": "./src/lib/*"}`; `tsconfig.json` gains matching `paths`;
  `components.json` + `AGENTS.md` alias docs updated. `npm run check`
  prints zero warnings; `vite build` resolves `#lib` at runtime
  (4848 modules transformed, site written).
- Related docs: `spec/016-na-registry` (no N/A impact — zero count or
  behavior change), Kit 3 migration notes in-repo
  (`node_modules/@sveltejs/kit/src/messages/*`).

## User stories

- As a maintainer, I want zero deprecated-config warnings so the next
  SvelteKit minor can't silently break the build by removing the shim.
- As a reviewer, I want the `#lib` convention pinned by the existing
  gates: any `$lib` reintroduction fails `svelte-check` + `vite build`.

## Scope

### In scope (shipped)

- `package.json` `imports` + `tsconfig.json `paths`` for `#lib/*`.
- Bulk rename of all 343 `$lib/` specifiers (import statements only —
  verified no other occurrence kinds exist).
- Deletion of the deprecated `alias` block (+ its comment) from
  `vite.config.ts`.
- `components.json` + `AGENTS.md` alias documentation sync.

### Out of scope

- `#lib` bare (directory) mapping: nothing imports bare `$lib` (verified
  — zero matches), so only `#lib/*` is mapped.
- `components.json` consumers: the shadcn CLI is never run in CI;
  updated strings keep it consistent regardless.

## Acceptance criteria

- [x] `npm run check` passes 0/0 **with zero warnings** (both Kit
      warnings gone from output).
- [x] `npm run lint:eslint` passes; `npm run format:check` passes.
- [x] `npm run build` writes the site (runtime `#lib` resolution proven).
- [x] `cargo test --manifest-path src-tauri/Cargo.toml --locked` passes
      (unchanged Rust code; suite state carried from Phase 4: 56/56).
- [x] `node scripts/check-version.js` passes; `npm audit --audit-level=moderate`
      passes (0 vulnerabilities).
- [x] `cargo fmt --check`, `cargo clippy -D warnings`, `cargo build` clean.

## Data contracts

- No data, schema, or seed changes. No coverage drift (no DB-affecting change).

## Constraints

- No behavior change: renames are token-identical (`$lib/` → `#lib/`,
  same length, CRLF preserved); no logic touched.
- Idempotent non-destructive seed — untouched.
