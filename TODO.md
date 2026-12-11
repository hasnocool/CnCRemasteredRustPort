# The migration's TODO

Every unit, with the measured disposition it has. This file is the plan; the
evidence for each line is in `docs/hybrid-migration.md`, and the four contracts
are what say whether the plan is holding.

**Status: 389 migrated modules; 428 top-level translation units (271 Red Alert +
157 Tiberian Dawn).** 39 remain. Workspace: 494 crates including `cnc_support`.
subset, every time, and no contract has been made green by narrowing one.

> The counts in this file are generated and asserted: `python3 tools/gen_todo.py`
> regenerates them from the sources of truth — the crate list, the on-disk unit
> census, `tools/categorize_modules.py`'s classifier, the reproduce contract's
> coverage, the two whole-workspace test runs, and the differential harness run
> — and *exits non-zero naming the drift* if a hand-edited count disagrees.
> The narrative — the closed walls, the corrections, the queue order — is what
> a generator cannot write, so it is kept here by hand and marked as such.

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
| `tools/reproduce_all.sh` | **449 scripts, tracked — all 450 checked-in translations covered** |
| `cargo test --release --workspace --tests` | **3955 passed, 0 failed** |
| `cargo test --workspace --tests` | **3955 passed, 0 failed** |
| `cpp/harness/run.sh` | **14,899,009 checks, 0 failures — 388 of 388 suites at 0** |

> That reproduce row is new. The old loop derived one `generated.rs` path from
> each script's *name*, and `tools/regen_lzo1x.sh` writes **two** — the LZO1X-1
> compressor and the decompressor. So the loop skipped it, and those two modules
> were outside the contract for as long as the contract existed. The loop now
> snapshots every `rust/cnc_*/src/generated.rs` before each script and compares
> all of them after, then fails if any checked-in translation was not covered.

## Done: 122 units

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
| 59 | `profile` (RA) | `cnc_profile` |
| 60 | `stats` (RA) | `cnc_stats` |
| 61 | `msglist` | `cnc_msglist` |
| 62 | `rules` | `cnc_rules` |
| 63 | `lzw` | `cnc_lzw` |
| 64 | `event` | `cnc_event` |
| 65 | `debug` (TD) | `cnc_debug_td` |
| 66 | `vector` (TD) | `cnc_vector_td` |
| 67 | `trigger` (TD) | `cnc_trigger_td` |
| 68 | `event` (TD) | `cnc_event_td` |
| 69 | `monoc` | `cnc_monoc` |
| 70 | `target` | `cnc_target` |
| 71 | `goptions` | `cnc_goptions` |
| 72 | `goptions` (TD) | `cnc_goptions_td` |
| 73 | `list` | `cnc_list` |
| 74 | `list` (TD) | `cnc_list_td` |
| 75 | `rawfile` | `cnc_rawfile` |
| 76 | `special` | `cnc_special` |
| 77 | `special` (TD) | `cnc_special_td` |
| 78 | `expand` | `cnc_expand` |
| 79 | `expand` (TD) | `cnc_expand_td` |
| 80 | `globals` | `cnc_globals` |
| 81 | `globals` (TD) | `cnc_globals_td` |
| 82 | `_wsproto` | `cnc__wsproto` |
| 83 | `ipx95` (TD) | `cnc_ipx95_td` |
| 84 | `lzo1x_d` | `cnc_lzo1x_d` |
| 85 | `lzo1x_c` | `cnc_lzo1x_c` |
| 86 | `ipx` | `cnc_ipx` |
| 87 | `ipxmgr` | `cnc_ipxmgr` |
| 88 | `iomap` | `cnc_iomap` |
| 89 | `map` | `cnc_map` |
| 90 | `turret` (TD) | `cnc_turret_td` |
| 91 | `terrain` | `cnc_terrain` |
| 92 | `reinf` | `cnc_reinf` |
| 93 | `factory` (TD) | `cnc_factory_td` |
| 94 | `bullet` | `cnc_bullet` |
| 95 | `anim` | `cnc_anim` |
| 96 | `aadata` (TD) | `cnc_aadata_td` |
| 97 | `teamtype` (TD) | `cnc_teamtype_td` |
| 98 | `saveload` (TD) | `cnc_saveload_td` |
| 99 | `sidebarglyphx` | `cnc_sidebarglyphx` |
| 100 | `sidebar` | `cnc_sidebar` |
| 101 | `startup` | `cnc_startup` |
| 102 | `mplayer` | `cnc_mplayer` |
| 103 | `mapsel` (TD) | `cnc_mapsel_td` |
| 104 | `radar` | `cnc_radar` |
| 105 | `findpath` | `cnc_findpath` |
| 106 | `ini` (TD) | `cnc_ini_td` |
| 107 | `ioobj` | `cnc_ioobj` |
| 108 | `combuf` | `cnc_combuf` |
| 109 | `winstub` | `cnc_winstub` |
| 110 | `ccdde` | `cnc_ccdde` |
| 111 | `dde` | `cnc_dde` |
| 112 | `init` | `cnc_init` |
| 113 | `team` | `cnc_team` |
| 114 | `netdlg` | `cnc_netdlg` |
| 115 | `tcpip` | `cnc_tcpip` |
| 116 | `internet` | `cnc_internet` |
| 117 | `nulldlg` | `cnc_nulldlg` |
| 118 | `display` | `cnc_display` |
| 119 | `scenario` | `cnc_scenario` |
| 120 | `object` (TD) | `cnc_object_td` |
| 121 | `monoc` (TD) | `cnc_monoc_td` |
| 122 | `rawfile` (TD) | `cnc_rawfile_td` |

(The 1–39 and 40–55 rows are summarised here deliberately: their per-unit
evidence is in `docs/hybrid-migration.md`'s disposition table, which is the source
this file is generated against, and repeating it would give two places to drift.
Table-supported count here is 122 named units; the workspace total is 389 migrated
denominator modules (494 crates including `cnc_support`), remainder not itemised above.)

## The recorded walls, and which are closed

| Wall | Units | Status |
|---|---|---|
| `FTIMER.H` does not compile — a derived template reaches a dependent base's `Started`/`Timer` unqualified | `door`, `stats` | **CLOSED**: 19 errors to 0 by qualifying exactly the 16 sites the compiler names. `door` is migrated; `CDTimerClass`'s six bodies were never missing — they live inline in `ftimer.h`, and the translator was only skipping the member-init lists that name a base. |
| `calcx`/`calcy` are raw MSVC `__asm` | `fly`, `turret` | **CLOSED**: the two functions are a pure integer expression, verified against the real instructions over 67,708,864 parameter pairs. `coord` is migrated, and `fly` with it. |
| `Fixed_To_Cardinal` is `#pragma aux` MASM | `rand` | **CLOSED**: migrated as `cnc_rand`/`cnc_rand_td`; the six MASM instructions are a pure 32-bit integer expression. |
| `lzwotraw`'s shipped defects | `lzwotraw` | **CLOSED**: migrated as `cnc_lzwotraw`; the shipped defects are corrected in the extraction and asserted absent by the pre-pass. |
| getcpu's symbols are MASM-only | `getcpu` | **CLOSED**: migrated as `cnc_getcpu`; its CPUID closure is ported from the `CPUID.ASM` leaves. |
| vendor libraries, Windows, DOS DPMI, COM, Winsock | `sprite`, `key`, `keyboard`, `w95trace`, `mplib`, `mpmgrd`, `dde`, `ccdde`, `wolapiob`, `wolstrng`, `wol_gsup`, `wspipx`, `wsproto`, `wspudp` | open — each needs a platform the tree does not have (`cominit` is **CLOSED**: migrated as `cnc_cominit`) |

## Corrections already made

Each of these was a recorded blocker whose *cause* turned out, on measurement, to
be wrong. The correction is the point — a wall diagnosed wrongly is a wall nobody
solves.

| Was recorded as | Turned out to be | Units freed |
|---|---|---|
| "`FTIMER.H` does not compile; `CDTimerClass`'s bodies are in no translation unit" | one mechanical C++ defect, and the bodies were inline in `ftimer.h` all along — the translator was skipping the base-member initialisers | `door` |
| "raw MSVC `__asm`, no route that does not reach the assembler" | a pure integer expression: every step a 16-bit operation with a 16-bit truncation, and `cwd` writes DX only so the answer is zero-extended | `coord`, `fly` |

## The queue, in the order it will be worked

**(0) WIN32 and the denominator** — the preprocessor verdict that gates five Red Alert units (`ccdde`, `dde`, `internet`, `tcpip`, `stats`) and the defined denominator sentence (todo 5) that every count in this file refers to.

**(1) The nine TD twins** — units whose recipe already exists from the Red Alert migration, differing only in constants or the game-specific half of a closure:
- `coord` / `door` / `facing` / `flasher` / `fly` / `fuse` / `ini` / `mixfile` (Red Alert → Tiberian Dawn)
- `ipx95` (Tiberian Dawn → Red Alert)

**(2) The measured new-kind units — all closed**: each was a distinct wall kind this repo had not yet solved, with its measurement recorded; all four are now migrated:
- `lzwotraw` — **CLOSED, migrated as `cnc_lzwotraw`**: K4, **three shipped defects** (line 162 `stageing_buffer` / line 163 `staging_buffer`, line 166 `lz01x_decompress` corrected to `lzo1x_decompress`, line 173 `lzo1x_1_compress` missing dictionary size arg); the shipped source does not compile, so the defects are corrected in the extraction and asserted absent by the pre-pass.
- `rand` (Red Alert + Tiberian Dawn) — **CLOSED, migrated as `cnc_rand`/`cnc_rand_td`**: K5, **six portable MASM instructions** in `JSHELL.H:297-306` (`mul edx`, `add eax,080h`, `test eax,0FF000000h`, `jz ok`, `mov eax,000FFFFFFh`, `shr eax,8`), re-spelled as a pure 32-bit integer expression, the same recipe as the `__asm` wall.
- `getcpu` — **CLOSED, migrated as `cnc_getcpu`**: a wall the classifier's buckets never counted: its closure was **four MASM symbols** (`Detect_MMX_Availability`, `CPUType`, `VendorID`, and the `Get_CPU_Clock` inline asm), all four defined in `CPUID.ASM`; the CPUID leaves are ported.
- `cominit` — **CLOSED, migrated as `cnc_cominit`**: COM, both paths; 9 live lines (`ComInit::ComInit` calling `OleInitialize`; `ComInit::~ComInit` calling `OleUninitialize`), through the win32shim stub spellings.

**(3) The nine unclaimed no-class units** — each gated by its own measurement todo that can reject it:
`2KEYFRAM` (RA), `KEYFRAME` (TD), `CONST`, `PROFILE` (TD), `WOL_GSUP`, `WOLSTRNG`, `ADPCM`, and both `IPX` copies (`WSPPIPX.CPP` / `WSPIPX.CPP` and `WSPUDP.CPP` / `WSPUDP.CPP` — the two shipped IPX transports).

**(4) The object-model boundary** — 322 units reach `function.h` (177 Red Alert + 145 Tiberian Dawn); the ones that reach a `*Class` need the vendor headers' behaviour, not just their spellings.

> **Historical queue (superseded by todo 6's measured reorder).** The previous queue led with `turret` and `stats` (both band 3), mis-stated `rand` as item 3, and placed `lzwotraw` and `getcpu` at items 4–5 without the measured context above. It is preserved here for audit trail:
> 1. `turret` — `DriveClass` 2,338-line closure, `calcx`/`calcy` wall closed
> 2. `stats` — `FTIMER.H` wall closed, reaches `tcpip.h`/`packet.h`/`ccdde.h`
> 3. `rand` — `Fixed_To_Cardinal` MASM
> 4. `lzwotraw` — three shipped typos
> 5. `getcpu` — MASM-only symbols

Each of these gets the same evidence: a pre-pass, a post-pass, a differential harness, a regen script that reproduces its `generated.rs` byte for byte, and Rust tests whose expectations were read off the shipped function rather than guessed.

## Band 3 — the object-model wall (measured, not queued)

These units are **not in the queue above** (`turret` and the `FootClass`/`DriveClass` closure are closed — migrated, see their rows). Their measurements establish the boundary the hybrid route cannot cross:

| Unit | Measured count | Why it is band 3 |
|---|---|---|
| `turret` (Tiberian Dawn) | 10 live statements; 3,541-line umbrella-stripped closure (3,549 under shipped defines); one base constructor (`DriveClass(classid, house)`); two undefined `virtual`s; `FOOT.H` 38 `virtual` declarations | **CLOSED — migrated** as `cnc_turret_td` (and `cnc_turret` for Red Alert); the `DriveClass`/`FootClass` closure is migrated as `cnc_drive`/`cnc_foot` and their TD twins. |
| `stats` (Red Alert) | 30 own live lines (shipped defines); reaches `Winsock`/`CPUType`; `FTIMER.H` defect same as `door` (19→0) | On the wrong side of the `WIN32` question — live only under shipped defines; reaches Windows APIs the tree does not have |
| `tracker` (Red Alert) | 55 live lines walking global collections `Houses`, `Teams`, `TeamTypes`, `Units`, `Vessels`, `Aircraft`, `Buildings`, `Bullets`, `Infantry`, `Animations` (provisional) | Every line walks the object model — the 322-file `function.h` blocker itself |
| `ABSTRACT.CPP` (Red Alert) | 27 live lines (30 own + 5 with umbrella); hand-manipulates vtable pointer in `Delete_This` | Direct vtable manipulation — impossible to translate faithfully |
| `FootClass` / `TechnoClass` core | The base hierarchy behind `turret`, `stats`, `tracker`, and 200+ other units | Concrete bases with data and inline virtuals; the whole `function.h` umbrella (**closed in part**: `FootClass` and `DriveClass` migrated as `cnc_foot`/`cnc_drive` and their TD twins) |

## What is not queue

* **44 compiled-out units** by the classifier's tally — 38 are scaffolds whose every line is inside a build symbol this build never defines (with Red Alert `debug`, they are the 39 that remain), and 6 carry real crates for the lines live under shipped defines (`ccdde`, `dde`, `internet`, `packet`, `stats`, `tcpip`). `tools/categorize_modules.py` finds these with the preprocessor, and its verdicts agree with the compiler on every file both could answer.
* **`stub.cpp`, `_wsproto.cpp`, `int.cpp`** — no code to migrate, measured.
* **The object model itself** — 322 units reach `function.h`, and the ones that reach a *class* were a different and much larger job: measured on disk, that reach no longer marks the remainder — 389 of the 428 denominator units now carry real crates, and the compiled-out scaffolds (38 units) plus Red Alert `debug` are the bulk of the 39 that remain, and this file does not pretend otherwise.
* **`goto` units** — 6 units / 22 live statements (17 at statement position and 5 as an `if` body: `ADPCM.CPP:47`, `LZO1X_C.CPP:138`, `LZO1X_D.CPP:88,106,173`; `LZO1X_C.CPP` 6, `LZO1X_D.CPP` 5, both `FINDPATH.CPP` 4 each, `CELL.CPP` 2, `ADPCM.CPP` 1; 18 of the 22 Red-Alert-only — four of the six units inside the `function.h` set). 17 further gotos sit in dead regions and are not counted: `DIBFILE.CPP`'s thirteen inside its whole-file `#if (0)` (`:45-702`), `CDFILE.CPP:289` inside `#if 0` (`:206-331`), `NULLDLG.CPP:4527` inside `#if (0)` (`:58`-EOF), and `INIT.CPP:3501,3505` inside `#ifdef NEVER` (`:3467-3507`, also under `#ifdef OBSOLETE`; `NEVER` is defined nowhere). `DRIVE.CPP` carries 21 member-function definitions plus 16 static tables, and `Track13` is defined twice (`:2167` and `:2210`) — a duplicate-symbol defect.

> The denominator, defined once (todo 5), rendered here from the census: **389
> migrated modules of 428 top-level translation units (271 Red Alert + 157
> Tiberian Dawn); a further 66 shipped units sit in `WIN32LIB/` (58) or carry
> mixed-case names (8): 52 of the WIN32LIB units now have `*_w32` crates, and of
> the mixed-case units `MiscAsm` and `DLLInterfaceEditor` (both games) are
> migrated, `DLLInterface` (both games) remains a wall, and `Shape` (both games)
> is carried by `cnc_shape`** (67 before todo 7 deleted the stray probe
> `REDALERT/ft.cpp`, one of the 9 mixed-case files). The classifier's
> `glob("*.CPP")` never sees those 66 -- they are the difference between the 494
> `.cpp` files on disk (any case, any depth) and the 428 top-level `.CPP` units --
> and no bucket in this file counts them in the denominator.

## Backlog: workspace-wide shape audit skill

- [ ] Run first workspace-wide audit with new skill `cnc-shape-audit` (`.agents/plugins/cnc-migration-reviewer/skills/cnc-shape-audit/SKILL.md`, synced to harness skills dir): fresh census + `tools/audit_pairs.py`, shard by prefix/alphabet/variant, read-only auditors, single integrator; record findings/recommendations per skill §9. Skill added 2026-12-10 (cross-linked from `cnc-1to1-review`, agent, and plugin README); audit run itself not yet done — implemented (skill written/synced), not built/tested/validated as an audit.

<!-- gen_todo ledger {"classifier-rows": 428, "coverage": 450, "crates": 494, "differential-harnesses": 454, "harness-checks": 14889909, "harness-failures": 0, "harness-suites": 388, "migrated-modules": 389, "mixed-case": 8, "never-seen": 66, "on-disk": 494, "ready-units": 42, "red-alert": 271, "regen-scripts": 453, "remain": 39, "test-debug-passed": 3955, "test-release-passed": 3955, "tiberian-dawn": 157, "top-level-units": 428, "win32lib": 58} -->
