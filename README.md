# CnC Remastered → Rust

Working notes for migrating the C&C Remastered Collection C++ source
to Rust (490-crate workspace; see "What works today").

## Read this first

- **[docs/translation-feasibility.md](docs/translation-feasibility.md)** — what
  was measured, and why a direct whole-codebase translation is not possible with
  current tools.
- **[docs/hybrid-migration.md](docs/hybrid-migration.md)** — the hybrid plan and
  the completed slices.

## Short version

- clang 23 parses **156/161** Tiberian Dawn translation units (96.9%) after a
  mechanical prep pass.
- cpp2rust is the best programmatic converter, but it only supports plain
  structs and inheritance from **pure-virtual** bases. CnC's hierarchy is
  concrete bases with data and inline virtual methods, so a whole-codebase
  translation is out.
- The working route is hybrid: keep the OO game core in C++, translate isolated
  inheritance-free modules, and link them across a C ABI (or `cxx` for richer
  types).
- Data for the tests comes from the actual Steam install (`CNC_STEAM_DATA`),
  never from copies checked in here.

## What works today

Four hundred and ninety crates — `cnc_support` plus 389 migrated modules of the 428 denominator (and 61 further migrated crates outside it) — are translated into
dependency-free Rust and checked against
the original C++ with differential harnesses — including on **real asset bytes
from the installed game** (`SETUP.MIX` plus the on-disk `.INI` files)
(count enforced by `tools/gen_todo.py` drift check):

| Module | Differential result |
|---|---|
| `rust/cnc_base64` | 872 checks, 0 failures |
| `rust/cnc_crc` | 7,269,993 checks, 0 failures |
| `rust/cnc_lcw` | 324 checks, 0 failures |
| `rust/cnc_random` | 1,414 checks, 0 failures |
| `rust/cnc_fixed` | 294 checks, 0 failures |
| `rust/cnc_sha` | 1,119 checks, 0 failures |
| `rust/cnc_rect` | 320 checks, 0 failures |
| `rust/cnc_blowfish` | 190 checks, 0 failures |
| `rust/cnc_lcwuncmp` | 1,496 checks, 0 failures |
| `rust/cnc_rgb` | 1,038 checks, 0 failures |
| `rust/cnc_hsv` | 165,720 checks, 0 failures |
| `rust/cnc_mp` | 1,188 checks, 0 failures (all 55 XMP entry points) |
| `rust/cnc_dtable` | 2,854 checks, 0 failures (both tables) |
| `rust/cnc_straw` / `cnc_pipe` | 22 checks, 0 failures (chain surgery) |
| `rust/cnc_crcstraw` | 83 checks, 0 failures |
| `rust/cnc_crcpipe` | 551 checks, 0 failures |
| `rust/cnc_b64straw` | 83 checks, 0 failures |
| `rust/cnc_b64pipe` | 938 checks, 0 failures |
| `rust/cnc_blwstraw` | 186 checks, 0 failures |
| `rust/cnc_blowpipe` | 337 checks, 0 failures |
| `rust/cnc_lcwstraw` | 36 checks, 0 failures |
| `rust/cnc_lcwpipe` | 32 checks, 0 failures |
| `rust/cnc_palette` | 38 checks, 0 failures |
| `rust/cnc_lzo1xc` / `cnc_lzo1xd` | 152 checks, 0 failures (against the original goto-based source) |
| `rust/cnc_lzopipe` | 18 checks, 0 failures (chain + block protocol) |
| `rust/cnc_lzostraw` | 18 checks, 0 failures (chain + block protocol) |
| `rust/cnc_lzwpipe` | 18 checks, 0 failures (chain + block protocol) |
| `rust/cnc_lzwstraw` | 18 checks, 0 failures (chain + block protocol) |
| `rust/cnc_rndstraw` | 9 checks, 0 failures (seed/feed/serve) |
| `rust/cnc_shastraw` | 63 checks, 0 failures (SHA through the chain) |
| `rust/cnc_shapipe` | 9 checks, 0 failures (SHA through the chain) |
| `rust/cnc_pkstraw` | 30 checks, 0 failures (RSA key exchange + blowfish payload) |
| `rust/cnc_pkpipe` | 27 checks, 0 failures (RSA key exchange through both directions) |
| `rust/cnc_cstraw` | 607 checks, 0 failures (request regulation, on 11.9 MB of real asset bytes) |
| `rust/cnc_field` | 38 checks, 0 failures (wire record, every data type) |
| `rust/cnc_ini` | 214 checks, 0 failures (every reader over the real `.INI` bytes) |
| `rust/cnc_buff` | 153 checks, 0 failures (allocation, ownership, copy, assignment) |
| `rust/cnc_shape` | 60 checks, 0 failures (the scratch buffer the game builds frames into) |
| `rust/cnc_mixfile` | 1,005 checks, 0 failures (both header formats, the index, the digest, and the real `SETUP.MIX` files) |
| `rust/cnc_packet` | 133 checks, 0 failures (every data type, the wire form byte for byte, the parse, the getters, real asset bytes) |
| `rust/cnc_ramfile` | 98 checks, 0 failures (read/write/seek/size, growth and overrun, the transient-open reset, the self-allocated buffer) |
| `rust/cnc_bfiofile` | 127 checks, 0 failures (reads and seeks through the cache, the write/commit path, the unbuffered raw path, create/delete, freeing the cache) |
| `rust/cnc_xstraw` | 35 checks, 0 failures (a straw and a pipe over a buffer, a straw over a file, a pipe into a file, a pipe over a file the caller opened) |
| `rust/cnc_bmp8` | 41 checks, 0 failures (the four reads and their counts, the DIB header field for field, all 256 palette entries with the shipped channel order, a missing file, a short file) |
| `rust/cnc_flasher` | 314 checks, 0 failures (the count walking down, per-player counts with and without a total, all twenty bits one at a time, the parity rule tick by tick) |
| `rust/cnc_facing` | 98 checks, 0 failures (the setters' reports, a turn one step at a time with the snap, the signed-char difference over every compass pair both ways, all 256 `Dir_To_32` values, a whole turn through the north boundary) |
| `rust/cnc_fuse` | 38 checks, 0 failures (the arming clamp, an unarmed fuse reporting true, frame-by-frame arming with the exhaustion rule, the closeness test's near and passed-by paths, the write/read round trip byte for byte) |
| `rust/cnc_intro` | 14 checks, 0 failures (both sides' `HOUSE_GOOD`/`HOUSE_COUNT`/`HOUSE_NONE`, `Whom`'s initial state, the assignment, its idempotence, every house round-tripping) |
| `rust/cnc_intro_td` | 21 checks, 0 failures (both sides' four constants — `HOUSE_GOOD` is **0** here, not the Red Alert 8 — both globals' initial state, both assignments, idempotence, every house and slot round-tripping) |
| `rust/cnc_ipx95` | 29 checks, 0 failures (all five `IPX_*` wrappers and all ten `extern "C"` stubs, constant for constant, plus every socket number through both halves) |
| `rust/cnc_face` | 68 checks, 0 failures (all ten `DirType` values, the four axes, the four diagonals, the ratio threshold at three sizes, the mirroring in all four quadrants, the coincident pair, and a 2401-pair grid sweep) |
| `rust/cnc_door` | 47,880 checks, 0 failures (every rate/stage pair through both open and close, frame by frame: the animation frame, the stage count, the rate, all four states and the redraw flag, plus the shipped quirks) |
| `rust/cnc_fly` | 336 checks, 0 failures — and the sweep behind it: `div` over every numerator, the throttle over every setting and ceiling, the accumulator over forty frames at every ceiling, the edge over three combinations, and every facing — **26,184 comparisons, 0 mismatches** |
| `rust/cnc_coord` | 7,554 checks, 0 failures — and the shipped `__asm` instruction sequence run through GNU inline assembly against the re-spelling over **67,708,864 parameter pairs, 0 mismatches**, plus the coordinate and cell grids, the lepton distance, both point movers over every facing, both spillage lists and the scatter |
| `rust/cnc_shapebtn_td` | 560 checks, 0 failures |
| `rust/cnc_toggle` | 335 checks, 0 failures |
| `rust/cnc_toggle_td` | 362 checks, 0 failures |
| `rust/cnc_shapebtn` | 310 checks, 0 failures |
| `rust/cnc_cheklist_td` | 395 checks, 0 failures |
| `rust/cnc_descdlg` | 2,793 checks, 0 failures |
| `rust/cnc_txtlabel` | 14,929 checks, 0 failures |
| `rust/cnc_rules_td` | 169 checks, 0 failures |
| `rust/cnc_control_td` | 301 checks, 0 failures |
| `rust/cnc_carry` | 114,720 checks, 0 failures |
| `rust/cnc_control` | 229 checks, 0 failures |
| `rust/cnc_credits_td` | 16,804 checks, 0 failures |
| `rust/cnc_confdlg` | 139,302 checks, 0 failures |
| `rust/cnc_bar` | 1,189,097 checks, 0 failures |
| `rust/cnc_checkbox` | 314 checks, 0 failures |
| `rust/cnc_descdlg_td` | 3,077 checks, 0 failures |

Each needed a different pre-pass, which is the real lesson of this migration:
translation is mechanical, but the Win32 assumptions underneath it are not.
HSV needed a definition from a *second* translation unit (`operator RGBClass()`
lives in `rgb.cpp`), which the multi-TU invocation solves. Rect took no pre-pass
at all and still caught two wrong assumptions in my own
wrapper — its `Intersect` *decrements* two out-parameters in place rather than
setting them, which only the differential harness made obvious. Base64 hid
bitfields that cpp2rust silently mistranslates; CRC pinned 32-bit
`long`, unaligned loads and wrapping arithmetic; LCW truncated a pointer to 32
bits and stored unaligned words; RandomClass pinned the seed that saved games
depend on; `fixed` spelled a 64-bit intermediate with MSVC's `__int64` and lost
its comparison traits; SHA-1's digest union silently changes size if `long` is
not pinned, and its `Init()` is a placement-new that cpp2rust drops entirely.
All recipes are in `docs/hybrid-migration.md`.

The deepest of those recipes is a shim one: `malloc_usable_size` must **not** be
re-exported from `cnc_support`, because a `#[no_mangle]` definition of that name
in a Rust staticlib wins the symbol resolution against libc's own, so the
shim's own `#[link_name = "malloc_usable_size"]` declaration binds *itself* and
the path recurses until the stack overflows. Every closure whose `delete[]`
lowering keeps that spelling was hanging rather than failing until the name was
renamed to `cnc_malloc_usable_size` and the checked-in generated files were
updated to match.

### What is left, and why

`tools/categorize_modules.py` and `tools/trial_batch.py` survey the tree. The
denominator, defined once and reused everywhere: **389 migrated modules of 428
top-level translation units (271 Red Alert + 157 Tiberian Dawn); a further 66
shipped units sit in `WIN32LIB/` (58) or carry mixed-case names (8): 52 of the
WIN32LIB units now have `*_w32` crates, and of the mixed-case units `MiscAsm`
and `DLLInterfaceEditor` (both games) are migrated, `DLLInterface` (both games)
remains a wall, and `Shape` (both games) is carried by `cnc_shape`** (67 before
`REDALERT/ft.cpp`, one of the 9 mixed-case files). Of those, **44 units (42 stems) are ready and
44 are compiled out entirely** (the 45 was
a stale hand-tally — superseded by `tools/gen_todo.py`'s `assert ready-units
(per-row ok-needs-header-closure): 42`; the classifier's `hybrid-ready` bucket
is a different, larger count — 57, REDALERT 52 + TIBERIANDAWN 5) — and
the second number is this turn's correction: the classifier only knew about
`#if (0)`, so twenty-two more units whose bodies sit inside a build symbol this
build never defines (`WOLAPI_INTEGRATION`, which is defined nowhere in the tree,
and `WIN32`, defined only inside `WIN32LIB/` headers no game `.CPP` includes) were
being counted as candidates. `iconlist.cpp`, `rawolapi.cpp` and `wolapiob.cpp` —
907, 2,099 and 3,433 lines — each preprocess to zero non-blank lines under the
game's own flags, and the classifier now asks the preprocessor rather than
guessing which symbols are dead (see `docs/hybrid-migration.md` for the
measurement and the two host artefacts it had to get past). The rest are not
ready: 177 Red Alert and 145 Tiberian Dawn files include `function.h`, the header
that pulls in the whole object model (the 168 was a stale tally — superseded by
`tools/gen_todo.py`'s `assert verdict blocked: includes function.h: 322
(REDALERT 177 + TIBERIANDAWN 145)`), and the remainder are blocked by bitfields, `goto`,
inheritance or virtuals — except the ones the new recipe reaches: `flasher`, `facing` and `fuse` are the
first three `function.h` units migrated, because after the preprocessor each needed
a handful of symbols from the umbrella rather than the object model — and `fuse`
is the one that had to leave `COORD.CPP`'s assembler half behind. And the bucket itself is surveyed rather than sampled: the measurement runs
across every `function.h` file in both games and lists the classes each unit's
surviving code references. It found five units in Tiberian Dawn referencing no
class — `intro` (migrated, a *twin* of the Red Alert one with different
constants), `ipx95` (migrated, the first whose closure carries no behaviour at
all), `rand` and `stats` (blocked on the MASM wall and on `FTIMER.H`), and `debug`.
And in Red Alert it found `face` — the first unit where the umbrella contributes
*nothing*, so the whole pre-pass is dropping it. It also named `door` as blocked by
that header not compiling — and the verdict was right about the walls and wrong
about their cause. The 19 errors were one mechanical C++ defect (a derived
template reaching a dependent base's members unqualified, repaired by qualifying
the 16 sites the compiler names), and `CDTimerClass`'s six bodies were never
missing: they live inline in `ftimer.h`, and the translator was only skipping
every member-init list that names a base. `cnc_door` is migrated, and `stats` —
recorded against the same wall — is re-measured rather than assumed. And `fly`/`turret` were recorded as blocked by
"MSVC `__asm`, no route that does not reach the assembler" — which was wrong about
the cause: `calcx`/`calcy` are a **pure integer expression**, every step a 16-bit
integer operation with a 16-bit truncation, verified against the real instructions
over 67,708,864 parameter pairs. `COORD.CPP` is migrated, and what remains for
those two is their own classes. `fly` is migrated with them. The rest are blocked by the object model itself.

Nothing differential-testable is left in that bucket: the last of it, the MIX
archive reader (`MixFileClass`), the COMMS wire packet (`PacketClass`) and the
RAM file object (`RAMFileClass`, the last one that needed only a pre-pass) are
migrated too — see `docs/hybrid-migration.md` for the MIX reader's five Win32
width pins, the packet's list-order surprise, and the four case studies:
`ramfile` corrects the data-less-base prediction, `bfiofile` closes the
concrete-inheritance bucket, `xstraw` reopens E0038 itself, and `bmp8` slices a
GDI module the way `mixfile` sliced a file module — and records that its shipped
destructor does not compile. What remains needs either the `function.h` closure
(the whole object model), a vendor library that is not in the tree, DOS DPMI,
assembly, or a fixed shipped-source bug; the section "What is left of the
hybrid-ready bucket" there accounts for every one of the survey's ready unit.

Two blockers stood in front of the hybrids, and both were worked on directly:

- **Header closure — solved.** `cpp/win32shim/` supplies the three Win32 headers
  the closures actually need (`<io.h>`, `<new.h>`, `<windows.h>`), backed by a
  POSIX implementation so the shim is usable, not just parseable.
  `tools/extract_module.py` copies a module *and its header closure*. Two
  MSVC-isms became pre-passes: a default argument on a `friend` declaration, and
  a missing `typename` on a dependent type. Effect measured: modules producing
  substantive Rust went from 24 to 39 of 73.
- **Inheritance — solved, per class.** A base with no data flattens and works.
  A base *with data* does not, and `LZW.CPP` shows it happening on a module that
  looked clean: `BufferStraw : Straw` silently drops `Straw`'s two chain
  pointers, so the translated code has no `Get`. The fix is a flatten-the-base
  step — hoist the base's fields back into the derived struct and initialise
  them — and it is now a patch step with a differential test behind it
  (`tools/patch_mixfile_output.py` does it for `Node<MixFileClass>`).

The remaining 14 failures are diagnosed individually by `tools/trial_batch.py`:
each is either a real Win32 API call the translation could not link against, a
missing vendor header, or a genuine typo in the shipped source.

## Commands

```bash
scripts/ci-local.sh                # primary local CI gate (fmt/clippy/test + harness)
cd rust && cargo test              # Rust unit tests (debug and release)
cd rust && cargo test --release
cd .. && cpp/harness/run.sh        # original C++ vs translated Rust
tools/reproduce_all.sh             # every regen_*.sh must reproduce its checked-in
                                   # generated.rs byte for byte
```

`tools/reproduce_all.sh` is the contract that keeps the two halves honest: a
re-translation that silently changed shape, or a patch whose post-steps no
longer match, fails there rather than in a reviewer's diff. All 449 regen scripts write the 450 checked-in
translations (coverage asserted by `tools/gen_todo.py`; byte-for-byte reproduction is `tools/reproduce_all.sh`'s job).

## Layout

| Path | Purpose |
|---|---|
| `CnC_Remastered_Collection/` | upstream GPLv3+ source (unmodified) |
| `tools/prepare_source.py` | lowercase/include/EOF prep for clang |
| `tools/sweep_clang.py` | parallel parse-rate measurement |
| `tools/normalize_cpp2rust.py` | strip the cpp2rust runtime from generated Rust |
| `tools/prepare_crc.py` | pin Win32 `long` / `_lrotl` before translating CRC |
| `tools/patch_crc_output.py` | unaligned loads + wrapping arithmetic in CRC |
| `tools/prepare_lcw.py` | stop LCW truncating a pointer to 32 bits |
| `tools/patch_lcw_output.py` | unaligned stores + `wrapping_offset` in LCW |
| `tools/prepare_random.py` | pin the RNG seed to 32 bits |
| `tools/prepare_fixed.py` | spell `__int64` as `uint64_t` |
| `tools/patch_fixed_output.py` | `wrapping_shl`/`wrapping_shr` in `fixed` |
| `tools/prepare_sha.py` | pin the SHA digest union to 32 bits |
| `tools/patch_sha_output.py` | fix `Init` placement-new, `_rotl`, and the reversals |
| `tools/prepare_blowfish.py` | pin the Blowfish tables to 32 bits |
| `tools/prepare_lcwuncmp.py` | width pin + pointer cast for the second LCW decoder |
| `tools/patch_rgb_output.py` | drop `RGBClass::Set`, whose global lives in palette.cpp |
| `tools/prepare_rgb_reference.sh` | build the C++ RGB reference the harness links |
| `tools/patch_hsv_output.py` | drop `HSVClass::Set`, a pure palette side-effect |
| `tools/prepare_hsv_reference.sh` | build the C++ HSV reference the harness links |
| `tools/regen_mp.sh` | re-translate MP (two translation units) |
| `tools/prepare_data_tables.py` | width pin for the two lookup tables |
| `tools/prepare_pk_digits.py` | pin `digit` and the blowfish tables in the `pk` closure |
| `tools/patch_pkstraw_output.py` | the closure-specific gaps in the straw half of the `pk` closure |
| `tools/patch_pkpipe_output.py` | the same gaps, for the pipe half |
| `tools/patch_cstraw_output.py` | the assembly the `CacheStraw` closure needs |
| `tools/prepare_field.py` | route the field closure's byte-order helpers, and pin Win32 `long` |
| `tools/prepare_ini.py` | trim `INI.CPP` to its Straw/Pipe half, and drop `function.h` from `readline.cpp` |
| `tools/patch_ini_output.py` | flatten the `listnode.h` lists, link the sentinels, and emit both dispatch ends |
| `tools/patch_buff_output.py` | spell `Buffer`'s frees as the allocation its constructor made |
| `tools/prepare_shape.py` | pin `long` to 32 bits for the shape buffer's size global |
| `tools/patch_shape_output.py` | add the typed constructors cpp2rust numbered |
| `tools/patch_field_output.py` | and the same, for the field closure |
| `tools/prepare_mixfile.py` | drop the umbrella, pin the closure's five Win32 widths, and pin the header struct to the 6 bytes the format depends on |
| `tools/patch_mixfile_output.py` | the closure-specific assembly the MIX reader needs: the base impl's braces, the dispatch shims, the hoisted node fields, the in-place list sentinels, the prefix casts, `CryptRandom`, the digest's engine init and the `delete[]` shapes |
| `tools/prepare_packet.py` | route the packet closure's byte-order dependency at `<arpa/inet.h>`, replace MSVC's `min` macro, pin every `long` spelling, and publish the field's member set |
| `tools/patch_packet_output.py` | widen the one-byte-aligned wire accesses and field reads to `read_unaligned` / `write_unaligned`, and publish the packet's private state |
| `tools/prepare_ramfile.py` | de-virtualise `RAMFileClass` — the line that recovers the twelve method bodies — plus the ABC stub, the `long` pin and the umbrella drop |
| `tools/patch_ramfile_output.py` | publish the object's state and route `libc::SEEK_*` onto the shim; the destructor is re-emitted in the wrapper |
| `tools/prepare_bfiofile.py` | route `rawfile.h` at the POSIX base stub and de-virtualise, so the base's own members land rather than leaving the module's seven qualified calls dangling |
| `tools/patch_bfiofile_output.py` | hoist the base's six fields to the derived's offset zero (which makes the receiver cast sound), spell that cast, give the buffer's `delete[]` its allocation length, and route the `libc` spellings onto the shim |
| `tools/prepare_xstraw.py` | route `wwfile.h` at a non-virtual POSIX `FileClass` stub, drop `FUNCTION.H`, and pin `long` — the pre-pass that reopened the E0038 blocker |
| `tools/patch_xstraw_output.py` | publish every struct's state, give `Buffer`'s `delete[]` its allocation length, route the `libc` spellings onto the shim, and re-emit the `Pipe::End` the normaliser merges away |
| `tools/prepare_bmp8.py` | route the Windows headers at a stdio-and-recorder GDI stub, correct the shipped `hBitmap`/`hBMP` typo the file does not compile without, and cut `drawBmp` — GDI end to end |
| `tools/prepare_flasher.py` | route `function.h` at a three-symbol closure stub — the recipe that opens the 168-file blocker bucket (the tally then; superseded by `tools/gen_todo.py`'s `assert verdict blocked: includes function.h: 277 (REDALERT 159 + TIBERIANDAWN 118)`): measure what the preprocessor leaves, supply that, assert the result |
| `tools/prepare_facing.py` | the same recipe for a five-symbol closure; `ABS` is the one with no shipped source (it reaches only through the missing vendor `wwlib32.h`) and is disclosed as a deviation |
| `tools/prepare_fuse.py` | the same recipe for a nine-symbol closure; `COORDINATE` pinned to 32 bits, `Distance` carved out of `COORD.CPP` (whose assembler half no compiler here parses), `FileClass` spelled non-virtual over stdio |
| `tools/prepare_intro.py` | the same recipe for a two-symbol closure — `HousesType` and `Whom`, both from the tree — with `HOUSE_GOOD == 8` asserted |
| `tools/prepare_intro_td.py` | the same recipe for a four-symbol closure, and the assertion that matters: `HOUSE_GOOD == 0` and `SCEN_PLAYER_GDI == 0`, the Tiberian Dawn values. The Red Alert 8 does not belong here |
| `tools/prepare_ipx95.py` | the smallest closure yet — two spellings (`BOOL`, `__stdcall`), no behaviour — with all fifteen shipped functions and every shipped return value asserted |
| `tools/prepare_face.py` | the smallest pre-pass yet: the umbrella contributed nothing, so it is dropped and the module's own header is added. No stub, because there is nothing to stub |
| `tools/prepare_fly.py` | the pre-pass for the unit whose recorded wall was a *misdiagnosis*: "raw MSVC `__asm`, no route that does not reach the assembler" was true of the shipped file and false of the wall
| `tools/prepare_coord.py` | the first pre-pass that **re-spells MSVC inline assembly as an integer expression**: `calcx`/`calcy` are the shipped instruction sequence, every step a 16-bit integer operation, kept above each rewritten function so the diff is auditable |
| `tools/prepare_door.py` | the first pre-pass that **repairs a vendor header**: `FTIMER.H` reaches a dependent base's `Started`/`Timer` unqualified, which no conforming compiler accepts -- 19 errors, all of the same shape, repaired by qualifying exactly the 16 sites the compiler names (measured, 19 to 0). And it routes `<conio.h>`, the DOS console header `JSHELL.H` reaches for `getch`/`kbhit` the module never uses, onto a behaviour-free stub |
| `tools/patch_bmp8_output.py` | `#[repr(C, packed)]` on the Win32 structs (an unpacked spelling asks for 16 bytes where the header is 14), the recorder's half megabyte built on the heap behind an `UnsafeCell`, the palette's `delete[]` given its allocation length, and the `libc` spellings onto the shim |
| `tools/extract_module.py` | copy a module and its project-header closure |
| `tools/categorize_modules.py` | classify every translation unit by migratability |
| `tools/trial_batch.py` | trial-translate the candidates, measure the closure |
| `tools/regen_*.sh` | reproducible re-translation of each module |
| `tools/reproduce_all.sh` | assert every re-translation reproduces its checked-in file |
| `cpp/extracted/` | pre-transformed module extractions, one directory per module |
| `cpp/harness/` | differential tests against the original C++, on real assets |
| `rust/` | Rust workspace (`cnc_support`, `cnc_base64`, `cnc_crc`, `cnc_lcw`, `cnc_random`, `cnc_fixed`, `cnc_sha`, `cnc_rect`, `cnc_blowfish`, `cnc_lcwuncmp`, `cnc_rgb`, `cnc_hsv`, `cnc_mp`, `cnc_dtable`, `cnc_itable`, `cnc_straw`, `cnc_pipe`, `cnc_crcstraw`, `cnc_crcpipe`, `cnc_b64straw`, `cnc_b64pipe`, `cnc_blwstraw`, `cnc_blowpipe`, `cnc_lcwstraw`, `cnc_lcwpipe`, `cnc_palette`, `cnc_lzo1xc`, `cnc_lzo1xd`, `cnc_lzostraw`, `cnc_lzopipe`, `cnc_lzwstraw`, `cnc_lzwpipe`, `cnc_rndstraw`, `cnc_shastraw`, `cnc_shapipe`, `cnc_pkstraw`, `cnc_pkpipe`, `cnc_cstraw`, `cnc_field`, `cnc_ini`, `cnc_buff`, `cnc_shape`,
`cnc_mixfile`, `cnc_packet`, `cnc_ramfile`, `cnc_bfiofile`, `cnc_xstraw`, `cnc_bmp8`, `cnc_flasher`, `cnc_facing`, `cnc_fuse`, `cnc_intro`, `cnc_intro_td`, `cnc_ipx95`, `cnc_face`, `cnc_door`, `cnc_coord`, `cnc_fly`, …) — truncated list; full 490 in `rust/Cargo.toml` |
| `docs/` | findings, plan, and minimal repros |
