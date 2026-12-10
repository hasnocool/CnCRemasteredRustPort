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
