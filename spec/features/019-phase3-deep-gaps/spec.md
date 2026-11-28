# 019 — MHP3rd/MH2G deep gaps + MHW stagger proxy — SHIPPED

> Phase 3 of the 100%-with-no-gaps plan. Every item investigated from
> reachable evidence; what cannot be filled without network/ISO access is
> pinned as documented N/A with the evidence cited. No seed, schema, or
> JSON changes — test pins + doc updates only.

## Context

- Problem: four deep gaps with no obvious source — MHP3rd
  subspecies-High drops (login walls), MHP3rd event-ticket mapping,
  MH2G ISO struct parse + numeric weapon audit, MHW stagger-proxy
  storage location.
- Current state: subspecies gap narrowed to exactly 4 monsters
  (10026/10032/10046/10053); ticket mapping verified present for all 378
  quests (8 ticket rows); MH2G ISO absent from this checkout and
  GameFAQs bot-blocked (no network) while the game-extracted mhfu-db
  audit already banks 100% weapon/armor fidelity; MHW proxy located at
  `monster_weaknesses.stagger_hp` (317/788, not `monster_part_break`).
- Related docs: `docs/fidelity-report.md` (MHP3rd deferred list, MH2G
  hunt reference, MHW 010 proxy), `spec/016-na-registry` (N/A matrix).

## User stories

- As a reviewer, I want every deep gap either filled or pinned with the
  blocking evidence, so nothing silently stays "unknown".
- As a player, I want the hunts I can see (anomaly roster, ticket
  rewards, stagger values) to keep rendering from verified rows.

## Scope

### In scope (shipped)

- `mh2g_mhp3rd_mhw_phase3_gaps` test: exact 4-monster no-High set,
  378/378 quests with rewards, ticket rows present, stagger_hp 317/0
  split, `mystery`-hub anomaly roster 57.
- Doc updates: fidelity deferred/event-ticket lines, STATUS N/A bullet,
  016 out-of-scope refresh.

### Out of scope (verified N/A, with evidence)

- Subspecies High rows for Sand Barioth / Black Diablos / Silver
  Rathalos / Ukanlos: mhp3wiki login walls; Fandom same-game
  `Monster Item List` carries item/rarity/description/value only (no
  method/rank/rate — verified in `tmp_mhp3_upstream/` cache: cells are
  `JP-name<br />EN-name`); no ISO/network in this environment.
- Per-quest ticket completeness mapping: needs JS-rendered wiki quest
  pages (Playwright + network); current 8 ticket rows + 378/378 quest
  coverage stand.
- MH2G `DATA.BIN` struct parse + numeric audit: no DATA.BIN in this
  checkout (gitignored caches absent), GameFAQs bot-blocked, no
  network; game-extracted mhfu-db audit already banks 100%
  (`fidelity-report.md` weapons/armor tables).
- Buddy/deco per-recipe costs, MHR Eve/Haze, Wilds per-item rewards:
  unchanged from plan (separate phases / documented N/A).

## Acceptance criteria

- [x] `mh2g_mhp3rd_mhw_phase3_gaps` passes (exact sets/counts above).
- [x] `cargo test --manifest-path src-tauri/Cargo.toml --locked` passes
      (54/54).
- [x] `npm run check` 0/0, eslint/prettier/rustfmt/clippy/version-sync
      clean, `npm audit` 0 vulnerabilities; `cargo build` clean.
- [x] Coverage regen shows no drift (no seed changes in this phase).
- [x] Root-doc gap lines state the verified outcome, not the open
      question.

## Data contracts

- No JSON changes, no seed changes, no migration. Test-only code delta
  plus docs.

## Constraints

- Never invent numbers: pins assert exact observed sets (the 4-monster
  list), never fabricated rows.
- English-primary UI (no UI changes in this phase).
