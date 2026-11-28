# 022 — Plan — Phase-6 platform scope decision (shipped)

## Approach

Audit, don't implement: verify each Phase-6 item's prerequisites
read-only (env vars, JDK presence, `src-tauri/gen/` contents, codebase
grep for tray/updater wiring, AGENTS.md signing/updater status), then
record per-item DEFER decisions with precise unblock conditions. No
code, config, or dependency changes — the only artifacts are this spec
folder, so verification is the standard doc gate.

## Files to touch

- Docs: this spec folder only.
- Code / config / deps: none (deliberate).

## Data / migrations

- None.

## Verification

```bash
npm run format
npm run format:check
```

- Queries / UI steps to confirm acceptance criteria:
  - Env audit commands reproduced in spec (empty `ANDROID_HOME` /
    `ANDROID_SDK_ROOT` / `JAVA_HOME`, no `java`, `gen/` schemas-only,
    no tray/updater wiring).
  - `git diff --name-only` shows no `.ts/.svelte/.rs/json/config`
    changes from this phase.
