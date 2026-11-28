# 021 — Plan — SvelteKit 3 `#lib` subpath imports (shipped)

## Approach

Replace the deprecated `config.alias` `$lib` shim with the blessed
dual mechanism: `package.json` `imports` (Vite runtime — the Kit plugin
auto-registers `#`-prefixed keys as Vite aliases) + `tsconfig.json`
`paths` (tsc/svelte-check/eslint — verified by isolated repro that
`imports` alone does NOT typecheck under TS 6.0.3 bundler/node16).
Bulk-rename all 343 import specifiers mechanically (same length,
CRLF preserved), delete the shim, then prove it with the standard gate
plus a production build.

## Files to touch

- Config: `package.json` (`imports`), `tsconfig.json` (`paths`),
  `vite.config.ts` (drop `alias`), `components.json` (alias docs).
- Frontend (`src/...`): 53 files, import specifiers only.
- Docs: this spec folder (+ `AGENTS.md` alias line).
- Backend / data / schema: none.

## Data / migrations

- None. No coverage impact.

## Verification

```bash
npm run check
npm run lint:eslint
npm run format:check
npm run build
node scripts/check-version.js
npm audit --audit-level=moderate
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
```

- Queries / UI steps to confirm acceptance criteria:
  - `npm run check` output contains no `config_option_deprecated_alias`
    and no `tsconfig_invalid` lines.
  - `grep -r "from '$lib" src/` → 0 hits; `grep -r '#lib/' src | wc -l`
    → 343.
  - `npm run build` writes `build/` (breaks if any `#lib` fails to
    resolve at runtime).
