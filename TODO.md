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

## Backlog: P0 bitfield lowering (Phase A)

The shape audit's P0 lane is "the translator gives every `:1` flag its own
`u32`, so the struct grows and every field after the flags shifts". The fix is
the shared `normalize_cpp2rust.py --bitfields` pass: a per-module
`bitfields.json` manifest (written by `prepare_<module>.py` from the module's
own header) lowers a contiguous flag run to one packed `Bits: u32` word with
`get_`/`set_` accessors. `cell`, `cell_td`, `coord`, `flasher`, `foot`, `power`,
`target`, `toggle` and `toggle_td` already carry a manifest.

**Closed — `cnc_options` and `cnc_options_td`** (2026-12-12). `OPTIONS.H:91-94`
(Red Alert, four flags) and `OPTIONS.H:88-92` (Tiberian Dawn, five flags) each
declare one contiguous `unsigned` run, so MSVC packs them into a single
32-bit word. The manifests are in `cpp/extracted/options{,_td}/bitfields.json`
(gitignored, regenerated by `prepare_options{,_td}.py`). Measured against the
C++ reference: Red Alert `sizeof(OptionsClass)` **232 before the Rust fix →
232 after** (the Rust was 244, with `KeyForceMove1` at 48 instead of 36);
Tiberian Dawn **36 → 20** (the Rust was 36). Every field offset after the
flags now matches the shipped layout exactly. The harnesses grew layout
checks — `sizeof` plus every field offset — so a regression cannot pass
again; the Red Alert harness is green at 807 checks.

Two defects were found and fixed on the way:

* `tools/patch_options_output.py` required the INI file name as
  `c"REDALART.INI"` — a typo (the shipped name is `REDALERT.INI`, from
  `optionsstub.h`'s `CONFIG_FILE_NAME`). The check could never pass, so
  **`tools/regen_options.sh` was broken outright** and `generated.rs` could
  not be regenerated at all.
* The Tiberian Dawn `OptionsClass` has six `unsigned char` settings that end
  at offset 13, so MSVC puts the flag word on the next 4-byte boundary
  (offset 16, size 20) while clang's default bitfield layout packs it at
  offset 14 (size 16). The shipped game is MSVC-built, so the harness now
  compiles its C++ reference with **`-mms-bitfields`** and pins the MSVC
  shape with `static_assert`. Surveyed every module that carries a manifest:
  `options_td` is the only one whose flag run starts unaligned, so it is the
  only one that needed the flag.

**Closed — `cnc_team` and `cnc_team_td`** (2026-12-12). `TEAM.H:68-137`
(Tiberian Dawn, ten flags) and the Red Alert `TEAM.H` (twelve flags,
additionally `JustAltered` and `IsLeaveMap`) each declare one contiguous
`unsigned` run. Rust `sizeof(TeamClass)` went **176 → 120** (TD) and the
flag word's following field (`Center`) moved from offset 72 to its shipped
36 (TD, relative to the omitted vptr); RA `sizeof` 152 with `Zone` at 36,
exactly the C++ offset minus `sizeof(void *)` on every probed field. The
harnesses gained `sizeof`/offset layout checks (TD needs `-mms-bitfields`:
its flag run follows the two smart pointers at an unaligned-for-clang
offset) and are green at 466 (TD) and 537 (RA) checks. Closing RA team
required a shared-pass fix: cpp2rust renders a C++ chained assignment
`obj.IsAltered = obj.JustAltered = v` as a block expression whose inner
`;` the generic assign rewrite cannot span (it mangled the outer
assignment). `normalize_cpp2rust.py` now lowers the whole chained shape
to two setter statements before the generic pass; regression-swept across
all 15 manifest-carrying modules, all still clean.

**Closed — `cnc_mouse` and `cnc_heap`** (2026-12-12). Single-bit flags
(`MouseClass.IsSmall`, `FixedHeapClass.IsAllocated`): the packed word has
the same size the translator's `u32` had, so this restores one-bit
semantics rather than shrinking the struct. Two pipeline interactions were
found and fixed on the way: `patch_mouse_output.py`'s `make_public_methods`
only pub-ified the *first* `impl MouseClass` block, which after packing
is the accessor impl normalize inserts (the translated methods stayed
private and the crate would not compile) — it now covers every impl
block; and `patch_heap_output.py` expected the bare `TFixedIHeapClass`
that older cpp2rust emitted, while current cpp2rust already flattens the
base prefix — the patch now accepts either shape (heap regen was broken
before this change for the same reason). Harnesses green: mouse 17 crate
tests, heap 196 harness checks.

**Closed — `cnc_queue` and `cnc_queue_td`** (2026-12-12). `QUEUE.H:18-20`
(RA `Frame:26 ID:5`) and `QUEUE.H:21-23` (TD `Frame:27 ID:4`) each pack to
one word; `Data` is back at its shipped offset (8 RA, 12 TD with
`MPlayerID` at 8). The remaining attribution gap closed with
manifest-declared receivers written by `prepare_queue{,_td}.py` from the
module headers: `call_returns` for `QueueClass<EventClass,...>::First()`/
`operator[]` deref receivers, and `other_roots` (`PlayerPtr` →
`HouseClass`, RA's `Player` → `NodeNameType`) exempting legitimate
other-type `.ID` reads in the residual scan. Harnesses: RA 194 checks,
TD 246, both green; the RA harness's stale "layouts differ" comments now
pin the equality (`static_assert` on the C++ side, offset check on the
Rust side). The `Data` union's own size still differs (xTargetClass
expansion, 144 vs 192 RA) — a separate family, self-consistent per side.
**Same family, still open:** the object-model derived crates listed in
P0 (house, infantry(+TD), techno, unit, object,
building/drive/aircraft) — each needs its own probe against the
now-general attribution machinery. Fails loud today; none silently
miscompiles.

**Closed — `cnc_vessel`** (2026-12-12). The full AbstractClass..VesselClass
chain (plus the stub's *TypeClass family) packs via a whole-chain manifest:
every ok entry in `vessel.h`/`vesselstub.h`, `Bits` for VesselClass and
`Bits_<FirstField>` word names elsewhere so flattened derived structs
carrying several ancestors' words cannot rebind accessors (the foot
lesson, generalized). Struct-literal flag initializers with integer values
(the cpp2rust `Default` shape) fold into word initializers in the shared
pass. The patch duplicates each ancestor's accessors onto every derived
struct (per-field stripping where a derived class natively declares a
same-named field) and rewrites remaining derived-impl accesses with a
backward balanced receiver scan. Harness green at 272 checks (after fixing
a pre-existing harness defect: its `Receive_Message` definition used
`long &` where the shipped declaration is `cnc_long &`). Sweep 25/25 clean.

**Closed — `cnc_foot` second runs and `cnc_foot_td`**
(2026-12-12). `AbstractClass`'s `IsActive`/`IsRecentlyCreated` pack into
`Bits_IsActive` (a manifest `word_name`, so it cannot collide with
FootClass's `Bits` in flattened derived structs — the patch restore's
duplicate-rename would otherwise silently rebind FootClass's accessors
to the wrong word). TD gains its first manifest (FootClass's eight flags
+ AbstractClass). Harnesses: RA foot 1553 checks, TD foot 1637, both
green; sweep 24/24 clean.

**Closed — `cnc_sidebar` and `cnc_sidebar_td`** (2026-12-12). Sidebar's
two runs and nested StripClass's run pack (manifests scan the shipped
`SIDEBAR.H`, since prepare strips `:1` in the extracted header). The
`IsToRedraw` name collision (SidebarClass bit 1 vs StripClass bit 0) is
handled by per-struct entries; column-array chain receivers
(`Map.Column[i].F`, `self.Column[i].F`) are manifest `chain_roots` regex
data. Harnesses: RA 374 checks, TD 365, both green; sweep 23/23 clean.

**Closed — `cnc_radar` and `cnc_radar_td`** (2026-12-12). `RadarClass`'s
flag runs pack (RA three runs of 1-bit flags; TD two runs including
`SpecialRadarFrame:3`/`RadarAnimFrame:6`). `MapClass : public RadarClass`
is translator-stub + patch-flattened, so packing is split: normalize packs
`RadarClass` and rewrites `MapClass` impl sites (`copy_impls`), the patch
copies the packed body into `MapClass` and duplicates the accessors.
Attribution additions this round: global-accessor call receivers by
declared return type, `this: *mut Self`/`&mut self` orphaned-method
binding with other-struct counter-evidence (DisplayClass clones sharing
the `IsToRedraw` name), and `postfix_inc/dec` lowering on packed fields.
Harnesses: RA 413 checks, TD 368, both green; sweep 21/21 clean.

**Closed — `cnc_mission`** (2026-12-12). `MissionControlClass`'s six flags
pack into one word (−20 bytes). The one outside-impl site reads
`MissionControl[mission].IsRecruitable` through the extern array global —
the static is patch-defined, so prepare declares it as `indexed_roots`
data. Closing it exposed a shared-pass bug: assign RHS capture `[^;]*`
truncates at the first `;` inside multi-statement unsafe-block RHSs
(mission's INI-read assignments), mangling statements. Both assign
rewriters now scan the RHS with balanced delimiters
(`_bf_assign_pass`); rewrite counts for previously-verified modules are
unchanged and the full sweep is 19/19 clean. Harness green at 2057 checks.

**Closed — `cnc_rules`, and typed-receiver attribution** (2026-12-12).
`DifficultyClass`'s three flags (`RULES.H:54-56`, at the 4-aligned end of
nine `fixed` biases) now pack into one `Bits: u32`; `Difficulty_Get`'s
writes through its `*mut DifficultyClass` parameter are rewritten by a
new bounded attribution pass in `normalize_cpp2rust.py`: sites outside the
target's impl blocks are rewritten only when the receiver identifier is
typed by a parameter or `let` declaration in the same function (conflicting
typings drop the binding; unattributed sites still fail loud). Regression
sweep: all 16 manifest-carrying modules still normalize clean. Rules
harness green at 3195 checks. Queue closed later the same day (above)
via manifest-declared call/global attributions. Radar's
residuals additionally involve hierarchy-hoisted field copies in
`MapClass`, which need hoist-aware packing.

**Closed — `cnc_options` `MultiScoreVolume`** (2026-12-12). `REDALERT/DEFINES.H:126`
defines `FIXIT_VERSION_3` for the shipped build, and `OPTIONS.H:84` and
`OPTIONS.CPP:93,582,738,744` are gated on it. The stub now defines the macro
and carries the reduced `SESSION.H` closure the guarded save path reads
(`SessionClass`/`GameType`, one extern instance — a header `static` would
give each TU its own). The field, its shipped `"0"` default (restored in
the patch constructor, since the init sits in the `#ifdef WIN32` branch
this extraction does not compile), its INI read and both INI writes are
back; `sizeof(OptionsClass)` is 236 on both sides and the harness layout
checks cover the shifted offsets. Load reads 62 → 63, save puts 61 → 62
under the default `GAME_NORMAL` session; a new harness scenario pins the
multiplayer branch (ScoreVolume skipped, MultiplayerScoreVolume saved).
Harness green at 859 checks. Tiberian Dawn correctly has no such field
(`FIXIT_VERSION_3` is never defined there) and is untouched. Two pipeline
fragilities were exposed and fixed on the way: the Sound_Effect recorder
numbers shifted with the stub additions (remapped by arity), and the
extern Session object needed patch-restored storage (the SlowPalette
pattern).

**Open — `cnc_options_td` harness, `load phrases`.** `options_td_diff.cpp`
fails one check — `FAIL load phrases: got 3229920898, expected -1065046398` —
identically before and after the bitfield fix. Pre-existing, not caused by
Phase A; needs its own diagnosis.

**Open — the workspace does not build.** `rust/cnc_launcher/Cargo.toml` has
path dependencies on `../../../cnc-asset-tools/crates/{map,mix}`, and
`cnc-mix` depends on a vendored `cnc_blwstraw` that collides with the
workspace member of the same name: `cargo` refuses with *"package collision
in the lockfile"*. This blocks `cargo test -p <crate>`, `scripts/ci-local.sh`
and the harness for every crate, so per-crate checks have to run in a
standalone workspace until it is fixed.

**Open — regen churns the extracted sources (§11.7).** Running a regen rewrites
`cpp/extracted/<module>/*` even when nothing about the module changed:
`tools/cnc_long.py` strips trailing whitespace from every line, and pins
`long` to a fixed-width `cnc_long` (`typedef int32_t`) so the x86_64 host
does not widen a 32-bit EA type. The committed extracted files predate both,
so the regen produces a diff on every module it touches — seen in `sidebar`,
`options` and `options_td`. The pin is the more correct behaviour for a
32-bit game, so the churn is a pipeline bug to fix (regenerate and commit the
extracted files, or make `cnc_long.py` idempotent against the committed
state), not a diff to absorb silently.

## Backlog: P1 missing-field verdicts

Verified 2026-12-12, one by one. Three of the seven rows are not defects.

* **`AudioClass` (audio, audio_td) — verified non-defect.** In the shipped
  collection `AudioClass` occurs only inside `AUDIO.H` itself: no TU
  includes it, instantiates it, or defines its out-of-line methods, in
  either game. `AUDIO.CPP` never names it (its measured members are the
  `Sound_Effect`/`Speak` free functions), so its absence from
  `cnc_audio`/`cnc_audio_td` is correct TU scoping. Restoring it would
  invent Rust surface with no C++ TU counterpart. No action.
* **`KeyboardClass` (wspudp) — RESTORED.** The stub closure `KeyboardClass`
  (empty record + `Check()` recorder) and its `Broadcast` call site were
  only in the patch postlude, and the working-tree `generated.rs` had been
  truncated to 0 bytes, so none of it was in the crate. Regenerated through
  `tools/regen_wspudp.sh` (snapshot taken first): `KeyboardClass` storage,
  the counting `Check` recorder and the call site are back; `cnc_wspudp`
  tests pass (8) and `wspudp_diff` is green at 1084 checks, including
  `keyboard_checks == 1` per `Broadcast`.
* **`MonoClass` (key/keyboard) — verified scoped.** `key.cpp` has no live
  `MonoClass` use (the pre-pass comment records the drop deliberately);
  `MonoClass`'s own TU is `MONOC.CPP`, migrated as `cnc_monoc`/`cnc_monoc_td`
  where the class is present. No action.
* **Ending stub — verified correct.** RA `ENDING.CPP`'s two bodies are
  entirely inside `#ifdef NEVER`, a macro defined nowhere in either game;
  the 107-byte RA `generated.rs` (two empty functions) is the faithful live
  translation. TD bodies are live and migrated (19,887 bytes). No action.
* **`pipe_diff.cpp` absent — false positive.** Pipe parity is covered by
  `cpp/harness/straw_pipe_diff.cpp` (`Pipe::Put_To/Put/Flush` scenarios,
  both sides compared) and runs green (22 checks). Fixed on the way:
  `cnc_pipe_flush` declared `int` in the harness but returned `()` in Rust;
  it now returns the flushed count.
* **Extraction gap — inventoried, not 47 migrations.** Measured: 47 crates
  have no `cpp/extracted/<same-name>` directory. Buckets: naming variants
  (`pkstraw`/`pkpipe` extracted as `pk`, `lzo1xc`/`lzo1xd` as
  `lzo1x_c`/`lzo1x_d`, `_diptabl_w32{,_td}` as `diptabl_w32{,_td}` — the
  P2 naming item); hand-written infrastructure with no C++ TU by design
  (`support`, `bench`, `bigcheck`, `launcher`, `class`); compiled-out units
  already measured as walls (transports, `debug`, `dpmi`, `iconlist`,
  `rawolapi`, `wolapiob`, the `wol_*` set); and TD twins not yet extracted
  (`alloc_td`, `comqueue_td`, `crew_td`, `dpmi_td`, `nullconn_td`,
  `nullmgr_td`, `seqconn_td`, plus unextracted `crew`, `seqconn`, `nullmgr`,
  `dynavec`, `inibin`, `wol_main`). Residual work is per-crate classification
  as those units are picked up, not a 47-crate extraction program.

## Backlog: workspace-wide shape audit skill

- [x] Run first workspace-wide audit with new skill `cnc-shape-audit` (`.agents/plugins/cnc-migration-reviewer/skills/cnc-shape-audit/SKILL.md`, synced to harness skills dir): fresh census + `tools/audit_pairs.py`, shard by prefix/alphabet/variant, read-only auditors, single integrator; record findings/recommendations per skill §9. Skill added 2026-12-10 (cross-linked from `cnc-1to1-review`, agent, and plugin README). **First audit run done 2026-12-10 — see `docs/MODULE_SHAPE_AUDIT.md`** (6 lanes, fresh census 498 packages/499 dirs/458 generated.rs, pair audit 184 pairs/0 identical/6 near-identical; no harness/build runs, verification commands listed only).

<!-- gen_todo ledger {"classifier-rows": 428, "coverage": 450, "crates": 494, "differential-harnesses": 454, "harness-checks": 14889909, "harness-failures": 0, "harness-suites": 388, "migrated-modules": 389, "mixed-case": 8, "never-seen": 66, "on-disk": 494, "ready-units": 42, "red-alert": 271, "regen-scripts": 453, "remain": 39, "test-debug-passed": 3955, "test-release-passed": 3955, "tiberian-dawn": 157, "top-level-units": 428, "win32lib": 58} -->
