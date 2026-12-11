# CnC Remastered Rust Migration — Module Census

**Date:** 2026-12-10
**Method:** Script `/tmp/module_census.py` ran against inventory `/tmp/module_census.json`, summary `/tmp/module_census_summary.txt`. Numbers derived from per-crate flags in JSON; RA/TD splits from `_td` suffix rule (no `_td` => RA, `_td` => TD; `cnc_ipx95_ra` treated RA by no-`_td` rule).

## Headline table

|          | RA   | TD   | Total |
|----------|------|------|-------|
| **Universe** | 303  | 190  | 493   |
| **Complete** | 252  | 179  | 431   |
| **Pending**  | 51   | 11   | 62†   |
| **Missing**  | 0    | 0    | 0     |

† *Total pending = 62 raw; see footnote: `--help` and `TIBERIANDAWN` are non-module special dirs extracted/--help counted in RA universe/pending; adjustment would yield 60 (RA 49 + TD 11).*

## Definitions

- **complete_candidate**: registered in `rust/Cargo.toml` members AND on-disk crate AND `src/generated.rs` present and non-stub (>=500 bytes and >=20 lines) AND `src/lib.rs` AND `tests/*.rs` present AND `cpp/harness/<mod>_diff.cpp` present
- **pending**: in universe (original or extracted) but not complete and not missing; includes extracted-only, crate missing generated/lib/tests/harness, stub generated, unregistered
- **missing**: original `.CPP` exists, no extracted dir, no on-disk crate
- **stub_generated**: `generated.rs` size <500 bytes OR <20 lines (7 flagged separately)

## Registration table

|               | registered_and_on_disk | disk_but_unregistered | registered_but_missing_on_disk |
|---------------|------------------------|------------------------|---------------------------------|
| **RA**        | 302                    | 0                      | 0                               |
| **TD**        | 188                    | 0                      | 0                               |
| **Total**     | 490                    | 0                      | 0                               |

## Build-clean table

| Check | Result |
|-------|--------|
| `cargo check --workspace --all-targets` | 490 checking lines, **0 errors** |
| `cargo metadata` | 490 packages, 490 members, exit 0 |
| Warnings | 1592 lines / 212 crates — not failures |
| Tests / harness | NOT run in census lanes |

## Presence table

| Artifact | Total | RA | TD | Note |
|----------|-------|----|----|------|
| `src/generated.rs` | 450 | 269 | 181 | RA/TD split from per-crate flags |
| `src/lib.rs` | 490 | 302 | 188 | One per crate |
| `tests/*.rs` | 448 | 267 | 181 | `any_tests_rs` = 448 |
| `cpp/harness/*_diff.cpp` | 443 | — | — | 65 on-disk not in `run.sh` unique refs |
| **tools** | | | | |
| `tools/regen_*.sh` | 449 | — | — | |
| `tools/prepare_*.py` | 423 | — | — | |
| `tools/patch_*_output.py` | 410 | — | — | |

## Pending reasons (from cross-tab)

- **extracted_but_no_crate RA**: 5 dirs (`--help`, `diptabl_w32`, `dllinterface`, `drawmisc_w32`, `tiberiandawn`)
- **extracted_but_no_crate TD**: 3 dirs (`diptabl_w32`, `dllinterface`, `drawmisc_w32`)
- **original_but_no_extraction RA**: 34 modules (`bench`, `bigcheck`, `class`, `comqueue`, `crew`, `debug`, `dibfile`, `dibutil`, `dpmi`, `dynavec`, `egos`, `iconlist`, `inibin`, `mpmgrw`, `mpu`, `nullmgr`, `pkpipe`, `pkstraw`, `rawolapi`, `rotbmp`, `seditdlg`, `sendfile`, `seqconn`, `surface`, `tooltip`, `version`, `wol_cgam`, `wol_chat`, `wol_dnld`, `wol_logn`, `wol_main`, `wol_opt`, `wolapiob`, `woledit`)
- **original_but_no_extraction TD**: 7 modules (`alloc`, `comqueue`, `crew`, `dpmi`, `nullconn`, `nullmgr`, `seqconn`)
- **crate_but_no_extraction RA**: 38 modules (original_but_no_extraction RA plus `_diptabl_w32`, `lzo1xc`, `lzo1xd`, `support`)
- **crate_but_no_extraction TD**: 8 modules (`_diptabl_w32`, `alloc`, `comqueue`, `crew`, `dpmi`, `nullconn`, `nullmgr`, `seqconn`)
- **crate_but_no_original RA**: 31 modules (RA-only: `delay_w32`, `ipx95_ra`, `lzo1xc`, `lzo1xd`, `palette`, `shape`, `support`)
- **crate_but_no_original TD**: 31 modules (TD-only: `keyboard_w32`, `loadpal_w32`, `mem_w32`, `morphpal_w32`, `newdel_w32`, `regionsz_w32`, `wsa_w32`)

## Stub list (7)

`cnc_ccmpath`, `cnc_ending`, `cnc_nulldlg`, `cnc_regionsz_w32_td`, `cnc_stub`, `cnc_udpaddr`, `cnc_w95trace`

## Edge cases (from census edge_cases)

- `cnc_ipx95_ra`: `_ra` suffix, classified RA by no-`_td` rule
- `cnc_lzo1xc`: no underscore variant of `lzo1x_c/d`
- `cnc_lzo1xd`: no underscore variant of `lzo1x_c/d`
- `data_tables_diff.cpp`: multi-module harness, no single crate
- `lzo_diff.cpp`: multi-module harness, no single crate
- `straw_pipe_diff.cpp`: multi-module harness, no single crate
- `extracted/--help`: non-module/special dir
- `extracted/TIBERIANDAWN`: non-module/special dir
- `extracted/_wsproto`: non-module/special dir

## Evidence file paths + exact commands

- Inventory: `/tmp/module_census.json` (script: `/tmp/module_census.py`)
- Summary: `/tmp/module_census_summary.txt`
- Cargo check (verified): `cargo check --manifest-path rust/Cargo.toml --workspace --all-targets` — exit 0, 0 errors
- Cargo metadata (verified): `cargo metadata` — exit 0, 490 packages/490 members
- Warnings log: `/tmp/cargo_check_workspace.log`, `/tmp/cargo_check_workspace_fresh.log`

## Caveat

**Complete = structural candidate, NOT parity-verified in this census.** This census counts structural completeness (files present) only; it does not differential-test against the original C++ binaries. Parity verification is a separate lane.
## Variant policy

- RA/TD/_w32 crates are kept separate where original source differs; merging would break 1:1 parity.
- Correctness and 1:1 parity verification take priority over consolidation.
- This census made no merges, renamings, or removals of crates.
- Pair-audit/consolidation (recommendations 2‑5) is NOT done in this census; it is pending user scope decision.

## Post-creation recount — 2026-12-10

**Method:** Disk-truth recount of all 490 registered crates in `rust/` (491 `rust/cnc_*` dirs incl. empty `cnc_tcpip_td_td` without `Cargo.toml`): `src/generated.rs` present, `src/lib.rs` present, `tests/*.rs` present, harness present under actual `cpp/harness/run.sh` name (RA `<mod>_diff.cpp`, TD `<mod>_td_diff.cpp`, special cases `diptabl_w32[_td]_diff.cpp`, `lzo1x_c_diff.cpp`/`lzo1x_d_diff.cpp`/`lzo_diff.cpp` for `cnc_lzo1xc`/`cnc_lzo1xd`). Genuine-tiny `generated.rs` (43-byte init-only etc.) counts as present; stub heuristic (<500 bytes or <20 lines) alone does not classify pending. Original census section above preserved unchanged.

### Counts before → after

| | Before (original census) | After (this recount) |
|---|---|---|
| Universe | 493 | 496 (495 excl. `cnc_support`; see note) |
| Complete | 431 | 489 crates |
| Pending | 62 raw (60 adjusted for bogus dirs) | 6 extracted-only/non-module + 1 crate (see below) |
| Crates on disk / registered | 490 / 490 | 491 dirs / 490 registered (`cargo metadata`: 490 packages, 490 members, exit 0; extra dir is empty `cnc_tcpip_td_td` without `Cargo.toml`) |

Note on arithmetic: expected 487 complete / 6 pending assumed `cnc_lzo1xc`/`cnc_lzo1xd` pending for lack of `<mod>_diff.cpp`. Disk truth differs: their harnesses exist as `lzo1x_c_diff.cpp`, `lzo1x_d_diff.cpp`, and multi-module `lzo_diff.cpp`, all wired in `run.sh`, so both count complete. Actual crate-level result: **489 complete, 1 pending crate** (`cnc_support`, RA by `_td` rule: 301 RA + 188 TD complete of 302 RA + 188 TD crates). Registered crates 490 = complete 489 + support 1. `cnc_support` is a hand-written runtime crate (`src/lib.rs` + `src/libcshim.rs`, postfix/`goto` helpers, reference tests in `tests/parity.rs`) with no `generated.rs` and no harness by design — pending only under the strict generated+harness definition. Universe-level pending beyond crates: blocked extracted-only 4 (`dllinterface` RA, `dllinterface_td`, `drawmisc_w32` RA, `drawmisc_w32_td`) + bogus 2 (`cpp/extracted/--help`, `cpp/extracted/TIBERIANDAWN`) = 6. `cpp/extracted/_wsproto` is NOT bogus: it holds `_wsproto.cpp`/`_wsproto.h`, its crate `cnc__wsproto` is registered and was `complete_candidate` in the baseline RA classification (separate `cnc_wsproto` also exists), despite the original census `edge_cases` label. Post universe (per-side/per-crate counting): 490 crates + 4 blocked + 2 bogus = **496**; excluding `cnc_support` as a non-module runtime gives 495. Baseline 493 reconciliation (from `/tmp/module_census.json` `classification.details` keys): RA 303 + TD 190 = 493 = 485 keys with a crate + 8 no-crate keys (RA 5: `--help`, `tiberiandawn`, `dllinterface`, `drawmisc_w32`, `diptabl_w32`; TD 3: `dllinterface`, `drawmisc_w32`, `diptabl_w32`). Delta 493 → 496 = +3: +5 crates present in baseline `per_crate` (490) but not referenced by any baseline detail key (`cnc__diptabl_w32`, `cnc__diptabl_w32_td`, `cnc_lzo1xc`, `cnc_lzo1xd`, `cnc_support`; the `lzo1xc`/`xd` alias crates are distinct from baseline-referenced `cnc_lzo1x_c`/`cnc_lzo1x_d`) − 2 `diptabl_w32` no-crate keys (RA+TD, now represented by the two `cnc__diptabl_w32[_td]` crates counted in the +5). No crates were added or removed in these batches (no `rust/Cargo.toml` changes); the delta is counting-method only.

### Presence after

| Artifact | Count |
|---|---|
| `src/generated.rs` | 489 (all crates except `cnc_support`) |
| `src/lib.rs` | 490 |
| `tests/*.rs` | 490 |
| `cpp/harness/*_diff.cpp` | 490 files on disk |

### Creation batches (60 actionable pending addressed)

- **Batch 1 (16):** harness created for `aadata`, `building`, `cell`, `dtable`, `itable`, `object`, `pipe`, `straw`; genuine-tiny verified for `ccmpath`, `ending`, `nulldlg`, `stub`, `udpaddr`, `w95trace`, `regionsz_w32_td` (regen byte-identical, tiny shipped units); `bench` full pipeline (0 live lines).
- **Batch 2 (16, RA):** `bigcheck`, `class`, `comqueue`, `crew`, `debug`, `dibfile`, `dibutil`, `dpmi`, `dynavec`, `egos`, `iconlist`, `inibin`, `mpmgrw`, `mpu`, `nullmgr`, `rawolapi` — genuine empty units (0 live lines, `#if(0)`/guard), tools + extracted + generated (43-byte init) + lib + tests + harness created.
- **Batch 3 (16):** RA empty units `rotbmp`, `seditdlg`, `sendfile`, `seqconn`, `surface`, `tooltip`, `version`, `wol_cgam`, `wol_chat`, `wol_dnld`, `wol_logn`, `wol_main`, `wol_opt`, `wolapiob`, `woledit`, plus TD `alloc_td`.
- **Batch 4 (12):** TD `comqueue`, `crew`, `dpmi`, `nullconn`, `nullmgr`, `seqconn` created; `diptabl` RA/TD verified complete in place (`cnc__diptabl_w32[_td]`, harness `diptabl_w32[_td]_diff.cpp` wired); 4 blocked (below), no fake crates created for blocked units.

### Genuine-tiny note

46 crates have tiny `generated.rs` (<500 bytes or <20 lines): 39 at exactly 43 bytes (init-only, 0 live lines per lane evidence) plus the 7 original stub-list crates (`cnc_ccmpath` 289B/12L, `cnc_ending` 107B/3L, `cnc_nulldlg` 582B/14L, `cnc_regionsz_w32_td` 158B/4L, `cnc_stub` 151B/5L, `cnc_udpaddr` 115B/4L, `cnc_w95trace` 397B/12L). Stub heuristic alone produces false positives for genuine empty units; lane reports state regen is byte-identical (md5-stable) for the verified genuine-tiny units. Sizes/line counts above verified by disk recount in this pass; regen md5 stability is lane-reported, not re-run here.

### Blocked (4, extracted-only, no crate)

| Unit | Live lines | Reason | Evidence |
|---|---|---|---|
| `dllinterface` RA | 5264 | cpp2rust abort exit 134, game-core stub wall (Lane H2) | `.omo/evidence/lane-h2-dllinterface.md` |
| `dllinterface_td` TD | 4543 | cpp2rust abort exit 134, same wall | `.omo/evidence/lane-h2-dllinterface.md` |
| `drawmisc_w32` RA | 2926 | 21 MSVC `__asm` blocks (Lane H4) | `.omo/evidence/lane-h4-drawmisc.md` |
| `drawmisc_w32_td` TD | 3090 | same `__asm` wall | `.omo/evidence/lane-h4-drawmisc.md` |

Bogus/non-module extracted dirs remain (2): `cpp/extracted/--help`, `cpp/extracted/TIBERIANDAWN`. `cpp/extracted/_wsproto` is not bogus (see arithmetic note: `_wsproto.cpp`/`_wsproto.h` present, registered crate `cnc__wsproto` complete in baseline RA classification).

### Harness wiring

47 new harness entries in `cpp/harness/run.sh` (`git diff --stat`: +188 lines, 430 `defer_run` lines total); lanes reported all batch harness runs pass with 0 failures (41 + 6). Not re-run in this recount.

### Workspace check (this pass)

| Check | Result |
|---|---|
| `cargo metadata --manifest-path rust/Cargo.toml --no-deps` | 490 packages, 490 members, exit 0 |
| `cargo check --manifest-path rust/Cargo.toml --workspace --all-targets` | exit 0, 0 errors |
| `cargo fmt --manifest-path rust/Cargo.toml --all -- --check` | exit 0 (pass, no files listed) |

### Git status at recount

At recount time (before this MD edit): 440 files (`git status --porcelain --untracked-files=all`): 48 modified (including `cpp/harness/run.sh`), 392 untracked; this MD edit itself adds +1 modified thereafter (441 files / 49 modified). Untracked by type (sums to 392): 47 `cpp/harness/*_diff.cpp`, 117 `tools/*`, 111 `cpp/extracted/*` files, 39 `src/generated.rs`, 39 `tests/parity.rs`, 39 `generated/*.raw.rs`; untracked `src/lib.rs` = 0 (43 `src/lib.rs` are modified, among the 48 modified at recount time).

### Caveat

Per-module tests and harness runs were executed by the creation lanes, not re-run as a full suite in this recount. This pass ran only the workspace checks above (metadata, `cargo check`, `cargo fmt --check`) plus disk recount. Complete here remains structural (files present under actual harness names), not a fresh parity verification.
