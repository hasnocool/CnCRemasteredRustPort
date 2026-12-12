# CnCRemasteredRustMigration — Triple Review

Date: 2026-12-09 · Reviewer: omp `auditor` agent (muse-ember free tier) · 3 independent passes
Scope: HEAD workspace (348 members) + working tree (dirty, active wave). Read-only; no builds run except `cargo check` on sampled crates (pass 1).

## Overall verdict: REQUEST_CHANGES

Core is sound: workspace parses, harness links all resolve, sampled crates compile, **no secrets found** (4503 tracked files scanned), no confirmed exploitable UB in sampled hand-written code. The defects are (a) 86 untracked undeclared crates invisible to builds, (b) documentation stale by a whole wave (counts contradict HEAD everywhere), (c) systemic FFI unsoundness patterns, and (d) one invalid tracked `compile_commands.json`.

---

## Pass 1 — Correctness & build integrity

**Verified good:** `cargo metadata` exit 0 (348 members, 0 dupes/missing); `cargo check` passes for `cnc_factory`, `cnc_aircraft`, `cnc_techno` (and later `cnc_base`, `cnc_target_td`, `cnc_ipxgconn`, `cnc_profile`, `cnc_smudge_td`); all 262 harness-linked `libcnc_*.a` map to declared staticlib members; 0 unresolved `include!` (324 includes); sampled recent crates have `generated.rs` present + `tests/parity.rs`.

| Sev | Finding | Evidence |
|---|---|---|
| medium | 86 disk crates undeclared + untracked (invisible to `cargo build/test`, `scripts/ci-local.sh`, `cpp/harness/run.sh`) | disk Cargo.toml=434 vs members=348; list in pass-1 report (cnc_aadata … cnc_xpipe); `git ls-files` hits=0 |
| low | `docs/repro-lzw-inheritance/compile_commands.json` tracked 0-byte invalid JSON | `json.load` fails line 1 col 1; other 5 valid |
| low | 20 declared members have no `tests/` dir | cnc_bigcheck, cnc_comqueue, cnc_crew, cnc_debug, cnc_dpmi, cnc_dynavec, cnc_iconlist, cnc_inicode, cnc_mapeddlg, cnc_mapedit, cnc_mapedplc, cnc_mapedsel, cnc_mapedtm, cnc_nullconn_td, cnc_nullmgr, cnc_rotbmp, cnc_seqconn, cnc_seqconn_td, cnc_surface, cnc_tooltip |
| low | Root `Cargo.toml` trap: `cargo metadata` at root returns 1 package (untracked `cnc-aud`), not the workspace | root metadata exit 0 pkgs=1 vs rust/ pkgs=348; scripts unaffected (use `--manifest-path rust/Cargo.toml`) |
| low | 85 staticlib members never harness-linked (converse gap) | e.g. cnc_adata, cnc_audio, cnc_ccfile, cnc_debug, cnc_dpmi, cnc_dynavec |

## Pass 2 — Security & unsafe/memory safety

**Verified good:** secret scan over 4503 tracked files → 1 hit, confirmed false positive (`tools/normalize_cpp2rust.py:414` parser variable). No credential leak. Sampled transmutes target type aliases (`GameType = u32`, `HousesType = c_char`) — no invalid-enum UB. `cnc_support` has 0 unwrap/expect in non-test code.

| Sev | Finding | Evidence |
|---|---|---|
| medium | Safe `pub extern "C" fn` taking raw pointers (soundness hole by Rust definition) | 1797 non-generated safe extern fns, 458 taking `*mut`/`*const`; e.g. `cnc_display/src/lib.rs:765` `drop(Box::from_raw(d))` inside safe `cnc_display_free` |
| medium | FFI safety contracts missing at scale | extern blocks src=17, only 4 with `# Safety`; 4577/6756 `unsafe extern "C" fn` defs lack `# Safety` (worst: cnc_anim 199, cnc_bullet 166, cnc_team 157) |
| medium (suspicion) | Systemic `SyncCell` → `&'static mut` aliasing | 42577 occurrences, 214 src files; pattern `cnc_init/src/generated.rs:5931-5959` returns `&'static mut T` via raw cast; concurrent access would be UB; single-thread assumption undocumented |
| medium (suspicion) | Unchecked `Data.offset(index)` returned as reference | `cnc_display/src/generated.rs:1454-1459` `operator_index_6/7`, no bounds check; negative/≥Size index → OOB reference (mirrors C++ original) |
| medium (suspicion) | `cnc_init_file_snapshot` trusts `DataLen` vs `[u8; 8192]` | `cnc_init/src/abi.rs:126-131` copies `min(DataLen, len)` without 8192 clamp; trigger needs corrupted struct (internal paths clamp) |
| low | Unbounded padding width allocation in `libcshim` | `rust/cnc_support/src/libcshim.rs:701-725`: `width.parse().unwrap_or(0)` then `" ".repeat(...)` uncapped; `%999999999d` → ~1GB alloc → abort across FFI. New `(false,false)` arm widens exposure |
| low | Related `libcshim` items | `cnc_strcpy:280` lacks `# Safety` doc; `cnc_qsort:223` `n * size` unchecked overflow; `cnc_strcmp:133` returns equal(0) on null input, masking caller bugs |
| low | Crate-wide lint suppression | `#![allow(deref_nullptr)]` (cnc_display:27, cnc_map:23), `#![allow(static_mut_refs)]` in 30 files — suppresses the lint that would flag null derefs |
| low | `CString::new(...).unwrap()` on external strings | 151 unwrap/expect total (non-test/non-generated); real triggers: `cnc_startup/src/lib.rs:322,335-337,434,446,453,461`, `cnc_winstub/src/lib.rs:57` — interior NUL → panic (abort across FFI). Most others are lock-poison (benign) |

Unsafe volume (context, mostly generated transliteration): 173,523 occurrences; worst crates cnc_cdata 3370, cnc_display 2936, cnc_init 2305.

## Pass 3 — Documentation accuracy & consistency

| Sev | Finding | Evidence |
|---|---|---|
| high | TODO.md stale by a whole wave | Claims 169 migrated / 170 crates / 168 regen / 167 suites / 1764 tests; HEAD reality: 348 members, 327 regen scripts, 324 harness suites. `gen_todo.py` drift check now guaranteed to fail (ledger TODO:218). Done table ends at row 122 vs header 169 (47-unit gap) |
| high | 86 undeclared crates absent from all docs | Same 86 as pass 1; README/hybrid lists omit them; `git status` shows `??` (109 untracked entries) |
| high | hybrid-migration.md three conflicting counts in one file | :12 "170 crates" vs :1387 "347 migrated" vs :1395-1399 "generator count 57" |
| medium | README.md stale/self-contradicting | L3 "five working slices" vs L30 348 crates; L33-36 cites "fifty-eight modules" under the 347 claim; L230 "All 56 of them" vs 327 regen scripts; L298 layout lists 58 names ending `cnc_fly`; commands block omits canonical `scripts/ci-local.sh` |
| medium | `docs/repro-lzw-inheritance/compile_commands.json` empty (pass 1 low → pass 3 medium) | 0 bytes tracked; other 5 valid but embed absolute `/home/hyperion/Projects/...` paths (non-portable); 2/6 untracked |
| medium | `.omo/` tracked trio vs ignore rule | `.gitignore` ignores `.omo/` yet 3 files tracked (plans/migrate-remaining-units.md, evidence/task-11…, start-work/ledger.jsonl); 239 ignored files silently frozen out |
| medium | AGENTS.md untracked yet normative | 1828 lines generic template, zero CnC content; references nonexistent `tasks.md`; tracked `scripts/ci-local.sh` cites "AGENTS.md section 4, 5.2, 14.3, 14.6" — fresh clone gets a CI gate referencing a missing doc |
| medium | artifact-inventory.md template, not a register | Cites nonexistent "AGENTS.md Section 8.5"; rows all placeholder Present/Needed; 10 recommended artifacts missing (FILE_TREE.md, TASKS.md, LICENSE, SECURITY.md…) |
| low | Doc path refs: README/hybrid pass, AGENTS/inventory fail | 14/14 sampled README/hybrid refs exist; failures concentrated in untracked AGENTS/inventory |

---

## Consolidated recommendations (priority order)

1. **Register or quarantine the 86 undeclared crates** — add to `rust/Cargo.toml` members + track, or remove. Until then `cargo build/test` and CI silently skip them. (Passes 1+3, high/medium)
2. **Regenerate TODO.md** via `tools/gen_todo.py`; fix hybrid-migration.md (348/347 everywhere, delete superseded parentheticals) and README counts/layout; add `scripts/ci-local.sh` as primary gate. (Pass 3, high/medium)
3. **Fix or delete** `docs/repro-lzw-inheritance/compile_commands.json`; make remaining five use relative paths; uniform tracked status. (Passes 1+3)
4. **Resolve `.omo/` tracking**: untrack the trio or add negation rules stating intent. (Pass 3, medium)
5. **Decide AGENTS.md / artifact-inventory.md**: adapt+track properly (TODO.md paths, real commands) or delete as scratch; remove dangling citations from `scripts/ci-local.sh` until then. (Pass 3, medium)
6. **FFI soundness pass**: mark pointer-taking `pub extern "C" fn` as `unsafe` with `# Safety` contracts (start with hand-written `lib.rs`/`abi.rs`/`libcshim`); narrow crate-wide lint allows to items. (Pass 2, medium)
7. **Cap padding width** in `libcshim` before `repeat` (sane max); add missing `# Safety` to `cnc_strcpy`; overflow-check `cnc_qsort` `n * size`; reconsider null→equal in `cnc_strcmp`. (Pass 2, low)
8. **Document SyncCell single-thread contract** (or replace `&'static mut` escapes); bounds-check `Data.offset` accessors or document preconditions; clamp `cnc_init_file_snapshot` to `Data.len()`. (Pass 2, medium suspicions)
9. **Replace `CString::new().unwrap()`** on external strings (cnc_startup, cnc_winstub) with fallbacks. (Pass 2, low)
10. **Tests**: add parity tests or explicit waivers for the 20 test-less members; harness differential per staticlib member or documented rationale. (Pass 1, low)

## Verification performed

- Pass 1: `cargo metadata` (root + rust/), `cargo check` on 3 sampled crates (+5 more in follow-up), python cross-checks (members vs disk vs harness links vs includes vs tests vs compile_commands).
- Pass 2: tracked-file secret-pattern scan (4503 files), unsafe/transmute/extern counts, targeted reads of worst crates + `libcshim.rs` full read, unwrap recount excluding generated/tests.
- Pass 3: README/hybrid/TODO/AGENTS/inventory reads, git log/status/ls-files counts, compile_commands parse checks, 14-path doc reference sample.
- Not run (read-only): full builds, test suites, harness execution, `gen_todo.py`. Test totals in TODO.md (1764 tests; 13,745,167 harness checks) remain unverified.
