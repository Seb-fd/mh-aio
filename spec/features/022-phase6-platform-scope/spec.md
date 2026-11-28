# 022 — Phase-6 platform scope decision — SHIPPED (decision record)

> Phase 6 of the 100%-with-no-gaps plan: environment audit + per-item
> scope decisions for Android init, auto-updater, system tray, and
> signing. Outcome: every item is deferred pending explicit user input
> (SDK install / secrets / product decisions) — details below with the
> evidence gathered in-repo on 2026-11-21. No code, config, or
> dependency changes (nothing to break, nothing unverifiable shipped).

## Context

- Problem: roadmap Phase 6 lists Android init, auto-updater, tray, and
  release signing as open. The objective requires each phase verified
  with evidence — shipping untestable behavior changes (e.g. a tray
  that alters window-close handling with no runtime test possible here)
  would violate that bar.
- Current state (verified read-only this session):
  - Android: `ANDROID_HOME`, `ANDROID_SDK_ROOT`, `JAVA_HOME` all unset;
    no `java` on PATH; `src-tauri/gen/` holds only `schemas/` (no
    mobile targets initialized). `npx tauri android init/dev/build`
    cannot succeed here — SDK/NDK + JDK install is a manual,
    multi-GB step.
  - Auto-updater: Tauri updater plugin is **not** configured (AGENTS.md
    Signing status: "No auto-updater"); wiring it needs a signing
    keypair (`TAURI_SIGNING_PRIVATE_KEY` + password), a hosted
    `latest.json` manifest, and release-flow changes.
  - System tray: no tray code exists (only transitive `tray-icon` crate
    in `Cargo.lock`); Tauri v2 tray is code-only, but close-to-tray
    changes app behavior with no runtime test possible in this
    environment — a product decision, not a gap fix.
  - Signing: Windows unsigned (SmartScreen warns; EV no longer bypasses
    on first release per AGENTS.md), macOS ad-hoc (`signingIdentity =
"-"`). Real signing needs a paid Apple Developer account (Account
    Holder cert) or a Windows code-signing cert + secrets.
- Related docs: `spec/008-mobile-distribution` (scope + acceptance),
  `roadmap.md` Phase 6, `AGENTS.md` Mobile Support + Signing status.

## User stories

- As a maintainer, I want each platform item to state exactly what
  blocks it and what input unblocks it, so nothing silently rots.
- As a user, I want no behavior regressions shipped without verification
  (e.g. no untested tray takeover of window-close).

## Scope

### Decided (this spec — no code changes)

- **Android init: DEFERRED — needs manual SDK/NDK + JDK install.**
  Unblock: install Android Studio (SDK + NDK) and a JDK, set
  `ANDROID_HOME`, then run `npx tauri android init` followed by
  `npx tauri android dev -t x86_64` smoke (arch-matched emulator per
  AGENTS.md). Cannot be done or verified in this environment.
- **Auto-updater: DEFERRED — needs product decision + secrets + host.**
  Unblock: user approves updater UX, provides `TAURI_SIGNING_PRIVATE_KEY`
  (+ password), and a manifest host for `latest.json`; then add
  `tauri-plugin-updater`, wire `updater:` permissions, and extend
  `release.yml`.
- **System tray: DEFERRED — needs product decision.** Unblock: user
  approves tray UX (tray-only vs close-to-tray vs plain). Rejected
  shipping untested close-behavior changes from this environment.
- **Signing: DEFERRED — needs paid certs/secrets.** Unblock: Apple
  Developer account (Account Holder creates the cert) + secrets
  (`APPLE_ID`, `APPLE_PASSWORD`, `APPLE_CERTIFICATE`,
  `APPLE_CERTIFICATE_PASSWORD`, `KEYCHAIN_PASSWORD`); Windows cert
  (`WINDOWS_CERTIFICATE` + password) + workflow `certutil` step.
  Current ad-hoc macOS / unsigned Windows state documented in
  AGENTS.md and unchanged.

### Out of scope (unchanged)

- PWA (not planned). Store listings copy. iOS (requires macOS + Xcode;
  same decision-gated shape as Android).

## Acceptance criteria

- [x] Environment audit evidenced (env vars empty, no JDK, `gen/`
      schemas-only, no tray/updater code) — see Context.
- [x] Each item has an explicit unblock list naming user-provided
      inputs — see Scope.
- [x] Zero code/config/dependency changes in this phase (nothing to
      break; `git diff --stat` shows docs + specs only from prior phases).
- [x] `npm run format:check` passes (new spec files formatted).
- [x] No commit/push (STRICT workflow — awaiting explicit instruction).

## Data contracts

- None (no DB change; no coverage impact; no migration).

## Constraints

- STRICT git workflow: no commit/tag/push/PR without explicit user
  instruction — all Phase 0–5 work remains unstaged as requested.
- Do not ship unverifiable behavior changes (tray close-handling,
  updater restarts, unsigned mobile scaffolding).
