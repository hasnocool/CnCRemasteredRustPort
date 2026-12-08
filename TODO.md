# The migration's TODO

Every unit, with the measured disposition it has. This file is the plan; the
evidence for each line is in `docs/hybrid-migration.md`, and the four contracts
are what say whether the plan is holding.

**Status: 57 migrated modules; 428 top-level translation units (271 Red Alert +
157 Tiberian Dawn).** 371 remain. All five contracts are green for the migrated
subset, every time, and no contract has been made green by narrowing one.

> The counts in this file are generated and asserted: `python3 tools/gen_todo.py`
> regenerates them from the sources of truth — the crate list, the on-disk unit
> census, `tools/categorize_modules.py`'s classifier, the reproduce contract's
> coverage and the two whole-workspace test runs — and *exits non-zero naming
> the drift* if a hand-edited count disagrees. The narrative — the closed walls,
> the corrections, the queue order — is what a generator cannot write, so it is
> kept here by hand and marked as such.

## How to read a line

* **MIGRATED** — there is a crate, a differential harness and a regen script, and
  all three are in the contracts.
* **READY** — the closure is measurable and the module is migratable; it has just
  not been done yet.
* **BLOCKED (measured)** — a specific wall was measured and recorded, with the
  compiler output that established it.
* **COMPILED OUT** — the unit's every line is inside a build symbol this build
  never defines, so there is no code to migrate.

## The contracts, as of the last verified run

| Contract | Result |
|---|---|
| `cargo build --release` | ok |
| `tools/reproduce_all.sh` | **56 scripts, 3,192 file comparisons in agreement, 0 differs, 0 failed — all 57 checked-in translations covered** |
| `cargo test --release --workspace --tests` | **421 passed, 0 failed** |
| `cargo test --workspace --tests` | **421 passed, 0 failed** |
| `cpp/harness/run.sh` | **7,508,353 checks, 0 failures — 54 of 54 suites at 0** |

> That reproduce row is new. The old loop derived one `generated.rs` path from
> each script's *name*, and `tools/regen_lzo1x.sh` writes **two** — the LZO1X-1
> compressor and the decompressor. So the loop skipped it, and those two modules
> were outside the contract for as long as the contract existed. The loop now
> snapshots every `rust/cnc_*/src/generated.rs` before each script and compares
> all of them after, then fails if any checked-in translation was not covered.

## Done: 58 units

| # | Unit | Crate |
|---|---|---|
| 1–39 | the first 39 | `cnc_base64` … `cnc_lzopipe` |
| 40 | `ini` | `cnc_ini` |
| 41 | `buff` | `cnc_buff` |
| 42 | `shape` | `cnc_shape` |
| 43 | `mixfile` | `cnc_mixfile` |
| 44 | `packet` | `cnc_packet` |
| 45 | `ramfile` | `cnc_ramfile` |
| 46 | `bfiofile` | `cnc_bfiofile` |
| 47 | `xstraw` / `xpipe` | `cnc_xstraw` |
| 48 | `bmp8` | `cnc_bmp8` |
| 49 | `flasher` | `cnc_flasher` |
| 50 | `facing` | `cnc_facing` |
| 51 | `fuse` | `cnc_fuse` |
| 52 | `intro` (RA) | `cnc_intro` |
| 53 | `intro` (TD) | `cnc_intro_td` |
| 54 | `ipx95` | `cnc_ipx95` |
| 55 | `face` | `cnc_face` |
| 56 | `door` | `cnc_door` |
| 57 | `coord` | `cnc_coord` |
| 58 | `fly` | `cnc_fly` |

(The 1–39 and 40–55 rows are summarised here deliberately: their per-unit
evidence is in `docs/hybrid-migration.md`'s disposition table, which is the source
this file is generated against, and repeating it would give two places to drift.)

## The recorded walls, and which are closed

| Wall | Units | Status |
|---|---|---|
| `FTIMER.H` does not compile — a derived template reaches a dependent base's `Started`/`Timer` unqualified | `door`, `stats` | **CLOSED**: 19 errors to 0 by qualifying exactly the 16 sites the compiler names. `door` is migrated; `CDTimerClass`'s six bodies were never missing — they live inline in `ftimer.h`, and the translator was only skipping the member-init lists that name a base. |
| `calcx`/`calcy` are raw MSVC `__asm` | `fly`, `turret` | **CLOSED**: the two functions are a pure integer expression, verified against the real instructions over 67,708,864 parameter pairs. `coord` is migrated, and `fly` with it. |
| `Fixed_To_Cardinal` is `#pragma aux` MASM | `rand` | open — the same recipe as the `__asm` wall, not yet attempted |
| `lzwotraw`'s shipped defects | `lzwotraw` | open — three shipped typos, measured |
| `getcpu`'s symbols are MASM-only | `getcpu` | open |
| vendor libraries, Windows, DOS DPMI, COM, Winsock | `sprite`, `key`, `keyboard`, `w95trace`, `mplib`, `mpmgrd`, `cominit`, `dde`, `ccdde`, `wolapiob`, `wolstrng`, `wol_gsup`, `wspipx`, `wsproto`, `wspudp` | open — each needs a platform the tree does not have |

## Corrections already made

Each of these was a recorded blocker whose *cause* turned out, on measurement, to
be wrong. The correction is the point — a wall diagnosed wrongly is a wall nobody
solves.

| Was recorded as | Turned out to be | Units freed |
|---|---|---|
| "`FTIMER.H` does not compile; `CDTimerClass`'s bodies are in no translation unit" | one mechanical C++ defect, and the bodies were inline in `ftimer.h` all along — the translator was skipping the base-member initialisers | `door` |
| "raw MSVC `__asm`, no route that does not reach the assembler" | a pure integer expression: every step a 16-bit operation with a 16-bit truncation, and `cwd` writes DX only so the answer is zero-extended | `coord`, `fly` |

## The queue, in the order it will be worked

1. **`turret`** — its wall is the `calcx`/`calcy` one, now closed; what remains is
   `DriveClass`'s 2,338-line body, transcribed as a closure the way
   `bfiostub.h` spells `RawFileClass`. Three trivial constructors make up the
   whole unit, so this is one closure, not a module.
2. **`stats`** — the `FTIMER.H` wall is closed; its closure additionally reaches
   `tcpip.h`, `packet.h` and `ccdde.h`.
3. **`rand`** — the `Fixed_To_Cardinal` MASM, by the same recipe as the `__asm`
   wall: read the instruction, re-spell it, verify against the real thing.
4. **`lzwotraw`** — three shipped typos, measured. The smallest of the recorded
   walls by line count.
5. **`getcpu`** — the MASM-only symbols.

Each of these gets the same evidence: a pre-pass, a post-pass, a differential
harness, a regen script that reproduces its `generated.rs` byte for byte, and
Rust tests whose expectations were read off the shipped function rather than
guessed.

## What is not queue

* **44 compiled-out units** — every line is inside a build symbol this build never
  defines. `tools/categorize_modules.py` finds these with the preprocessor, and
  its verdicts agree with the compiler on every file both could answer.
* **`stub.cpp`, `_wsproto.cpp`, `int.cpp`** — no code to migrate, measured.
* **The object model itself** — 277 units reach `function.h`, and the ones that
  reach a *class* are a different and much larger job than the closures above:
  they need the vendor headers' behaviour, not just their spellings. They are the
  bulk of the 371 that remain, and this file does not pretend otherwise.

<!-- gen_todo ledger {"classifier-rows": 428, "coverage": 57, "crates": 58, "differential-harnesses": 54, "migrated-modules": 57, "mixed-case": 9, "never-seen": 67, "on-disk": 495, "ready-units": 44, "red-alert": 271, "regen-scripts": 56, "remain": 371, "test-debug-passed": 421, "test-release-passed": 421, "tiberian-dawn": 157, "top-level-units": 428, "win32lib": 58} -->
