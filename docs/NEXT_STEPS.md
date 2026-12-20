# NEXT_STEPS — Recommended Next Steps

Workspace: `CnCRemasteredRustMigration` · branch `feat/hybrid-path-a-winhide-loadfont-cell` · HEAD `6798294` (as of 2026-12-11).
Goal: closest possible 1:1 port of the original Red Alert / Tiberian Dawn games, launcher, map editor, and look/design.

---

## 1. Executive recommendation

**Fix correctness debt before adding surface.** The migration has 389 of 428 top-level translation units carried by real crates (historical, last verified run — see §2), but the shape audit found 20 P0 layout defects (bitfield expansion, suspected duplicate-base flattening) and a wire-format `memcpy` risk in `cnc_queue`. Every gameplay, rendering, and multiplayer milestone downstream inherits those layouts. Order of attack:

1. **Phase A — P0 layout correctness** (bitfield packing, duplicate-base sizeof verification, `cnc_queue` wire format). Highest leverage; blocks trustworthy parity everywhere.
2. **Phase B — launcher host wiring** (the launcher is a shell with no game host behind it).
3. **Phase C — rendering/asset pipeline completion** (LCW compress, XOR delta, MEG, TGA are missing).
4. **Phase D — editor behavior port** (no Rust editor exists; `cnc_mapedit*`/`cnc_mapeddlg*` are C++-derived crates at a different layer, not a WinForms port).
5. **Phase E — runtime gameplay via hybrid path A** (object model + `DLLInterface` walls).
6. **Phase F — multiplayer last** (Winsock/IPX/WOL walls open; `cnc_ipx95` documented stub).

Do **not** prioritize: cpp2rust path B, WOL, merging RA/TD, WinForms pixel port of the editor, Steamworks, waiver scaffolds.

**Current state, stated plainly:** no playable runtime and no working editor are verified. The launcher is a shell with menu state machines and no game host wired. The repo contains no original launcher source and no game asset binaries.

---

## 2. Evidence snapshot

**As-of: 2026-12-11.** Nothing below was re-run this session unless marked *fresh*. Historical numbers come from `TODO.md`'s generated ledger and `docs/MODULE_SHAPE_AUDIT.md` (2026-12-10) and are labelled accordingly.

| Item | Value | Status |
|---|---|---|
| Branch / HEAD | `feat/hybrid-path-a-winhide-loadfont-cell` @ `6798294` | fresh (git) |
| Dirty tree | Shared tree, time-bounded observations: initial inventory 2022 porcelain lines (2005 modified, 9 untracked incl. `AGENTS.md` and several tools); a later verifier pass measured 2026/2013 modified/10 untracked (the extra untracked file being this document); latest check 2033 porcelain lines (2017 modified, 10 untracked). Counts drift as agents work; treat as order-of-magnitude, not current | fresh (git status counts, three passes) |
| Workspace members | 499 declared in `rust/Cargo.toml` (incl. `cnc_launcher` at `rust/Cargo.toml:497`); 499 on-disk `rust/cnc_*` dirs | fresh (grep/ls) |
| `cpp/extracted` dirs | 455 | fresh (ls) |
| `cpp/harness` | 458 `*_diff.cpp` + `run.sh` | fresh (ls) |
| `cargo build --release` ok | historical (TODO.md contract table) | **unverified this session** |
| `tools/reproduce_all.sh` 449 scripts / 450 translations | historical (TODO.md contract table) | **unverified this session**; fresh file/count inspection (not an execution) found 457 regen scripts and 458 `generated.rs` files, all covered — TODO.md's own ledger also says regen-scripts 457, so the 449/450 contract row is stale |
| `cargo test` 3955 passed (debug+release) | historical (TODO.md) | **unverified this session** |
| `cpp/harness/run.sh` 388 suites / 14,899,009 checks / 0 failures | historical (TODO.md) | **unverified this session** |
| Shape audit: 20 P0 rows (bitfield expansion ×17 crates, duplicate-base suspicion ×3, CRC-conflation guard) | `docs/MODULE_SHAPE_AUDIT.md` §4/§5 (2026-12-10) | documented; **fixes not verified as applied** |
| `cnc_queue` wire `memcpy` of `size_of::<EventClass>()` | `rust/cnc_queue/src/generated.rs:2470,2858` (audit) | documented; **re-verify before claiming fixed** |
| `docs/MODULE_CENSUS.md`, `docs/MODULE_PAIR_AUDIT.md` | stale vs 2026-12-10 shape audit (+8 crates, +15 harness files, pair counts shifted) | stale |
| `docs/review.md` | describes 348-member state (2026-12-09) | stale |
| Original sources | `CnC_Remastered_Collection/REDALERT` (301 .cpp / 295 .h), `TIBERIANDAWN` (193 .cpp / 184 .h), each with `WIN32LIB/`; `CnCTDRAMapEditor` (257 .cs) | fresh (ls) |
| Original launcher source / GlyphX source / game assets | **not in repo** | fresh (absence) |

---

## 3. Original-vs-Rust gap matrix

| Area | Original reference | Rust state | Gap |
|---|---|---|---|
| **Launcher** | No original launcher source in repo (GlyphX layer never shipped as source). Original UX: title PCX/palettes/fonts, `TextButtonClass` menus (`MENUS.CPP`), `INTRO.CPP` | `rust/cnc_launcher` (egui, `app.rs`/`lib.rs`/`main.rs`): registered state machine — `Screen::GameSelect/Title/MainMenu/Difficulty/SidePick/Expansion/Load/Multiplayer/Intro` per game; `--screen` screenshot mode | **No game host wired.** Menu selections record honest status but start nothing. Visual style approximates, not 1:1 (no original title PCX/palette assets in repo) |
| **RA/TD runtime** | `CnC_Init`/`DLLInterface.cpp` → `DLL_Startup`/`STARTUP.CPP` → `Main_Game`/`CONQUER.CPP` → `Select_Game`/`Main_Loop`; `MENUS.CPP`, `INIT.CPP`, `INTRO.CPP` | 389/428 units carried by crates (historical); `cnc_dllinterface`/`cnc_dllinterface_td` exist; `DLLInterface` (both games) remains a wall; object model (`function.h`, 322 units reach it) partially closed (`cnc_foot`/`cnc_drive` + TD twins migrated) | **Not playable.** `DLLInterface` both games open; remaining 39 units are mostly compiled-out scaffolds + RA `debug`; vendor/Windows/Winsock units compiled out |
| **Editor** | `CnCTDRAMapEditor` (257 .cs): `MobiusEditor` `Program.cs`/`MainForm.cs`, `GamePlugin` TD/RA, INI/BIN/MPR I/O, TGA preview/JSON, `tools/`, `dialogs/`, `render/`, `model/`; MEG/TILESETS.XML/LOC assets | No Rust editor. `cnc_mapedit*`/`cnc_mapeddlg*`/`cnc_mapedplc*`/`cnc_mapedsel*`/`cnc_mapedtm*` are C++-derived crates (the original DOS/Win95 editor layer), not the C# WinForms editor | **Entire C# editor behavior unported.** Map format I/O exists in sibling tooling (below) but no interactive editor |
| **Rendering/look** | `WIN32LIB` DDRAW surfaces, palettes, shape blitters, fonts | Decode-only crates exist: `cnc_shape`, `cnc_palette`(+`_w32`/`_td`/`c`), `cnc_bmp8`, `cnc_lcw`/`cnc_lcwpipe`/`cnc_lcwstraw`/`cnc_lcwuncmp`, `cnc_mixfile`(+`_td`) | **Missing: LCW compress** (`LCWCOMP.ASM`, out of scope per `rust/cnc_lcw/src/lib.rs:5`), **XOR delta generation**, **MEG reading/writing**, **TGA**. No compositor/renderer that assembles a game frame |
| **Assets** | MIX/MEG/SHP/AUD/VQA/pal/fnt inside game binaries — **no asset binaries in repo** | Sibling `/home/hyperion/Projects/cnc/cnc-asset-tools` has Rust format tooling: `mix`, `meg`, `shp`, `aud`, `vqa`, `map`, `pal`, `fnt`, `imaging`, `tileset`, `convert`, `batch` | Formats covered by sibling tools; provenance pipeline (user-supplied originals → verified extracts) not built into this workspace |
| **Multiplayer** | `WSPIPX.CPP` + `WSPUDP.CPP` per game (TODO.md:179 carries a `WSPPIPX` typo), `wsproto`, `mplib`/`mpmgrd`, WOL stack, `queue.h` event wire format | `cnc_queue`/`cnc_queue_td` migrated but with P0 wire-layout defect (bitfield expansion + `memcpy` of inflated struct); `cnc_ipx95`/`cnc_ipx95_td` documented stub; Winsock/vendor units compiled out | **Not functional.** Wire format must be fixed before any network test is meaningful; transports need a platform abstraction the tree lacks |

---

## 4. Prioritized phases

### Phase A — Correctness debt (P0 layout)

**Why first:** every differential-harness byte-compare and any future network/serialization parity depends on struct layouts matching the originals.

| Task | Files/symbols | Depends on | Acceptance criteria |
|---|---|---|---|
| A1. Re-verify P0 list is still open | `docs/MODULE_SHAPE_AUDIT.md` §5 rows; spot-check `rust/cnc_foot/src/generated.rs:2589-2596`, `rust/cnc_queue/src/generated.rs:1347-1352` | — | Each of the 20 P0 rows confirmed open or closed with evidence; no row assumed |
| A2. Bitfield packing via pipeline, never hand-edit | `tools/patch_coord_output.py:134-195` (pattern), `tools/patch_foot_output.py`, `tools/patch_house_output.py`, `tools/patch_infantry_output.py`, `tools/patch_object_output.py`, `tools/patch_options_output.py`, `tools/prepare_sidebar.py` (root cause: prepare strips `:1`), `tools/normalize_cpp2rust.py` | A1 | All 17 bitfield crates pack flags into original allocation units; `sizeof` matches harness expectations |
| A2a. **Partly closed (2026-12-12): `cnc_options` + `cnc_options_td`, `cnc_team` + `cnc_team_td`, `cnc_mouse`, `cnc_heap`** — the shared `--bitfields` pass with per-module manifests; Rust `sizeof` now matches the C++ reference minus the omitted vptr on every probed offset (`OptionsClass` 232 RA / 20 TD; `TeamClass` 152 RA / 120 TD); the harnesses gained `sizeof`/offset checks (`options` 807, `options_td` 403 with 1 pre-existing failure, `team` 537, `team_td` 466, `heap` 196 checks). `options_td` and `team_td` needed `-mms-bitfields` on the harness's C++ reference (MSVC puts the flag word on the next 4-byte boundary; clang's default packs it tighter — the shipped game is MSVC-built). Closing RA team took a shared-pass fix for cpp2rust's chained-assignment block spelling. **Open**: `cnc_queue`/`cnc_queue_td`, `radar{,_td}`, `rules`, `mission` — the pass cannot attribute accesses outside the target type's impl (free functions, other TUs' globals); it needs typed receivers in `normalize_cpp2rust.py`. See TODO.md "Backlog: P0 bitfield lowering". | A2 | — |
| A3. Duplicate-base sizeof gate | `rust/cnc_building/src/generated.rs:6482`, `rust/cnc_drive/src/generated.rs:4483`, `rust/cnc_aircraft/src/generated.rs:6563` (audit-reported suffixed duplicates: building 66 reproduced; drive 72 and aircraft 38 **not reproducible** under verifier counting — Drive HEAD 181/69 vs WT 219/107, Aircraft 144/37, drive_td HEAD 143/WT 174 — treat as unverified) | A1 | Harness sizeof checks run; if inflated, fix `normalize_cpp2rust.py` to emit each base subobject once; if correct, record as justified flattening. The sizeof gate is the authority, not the audit counts |
| A4. `cnc_queue` wire format | `rust/cnc_queue/src/generated.rs:2470,2858` (`memcpy` of `size_of::<EventClass>()`); RA `Frame:26 ID:5 IsExecuted:1`, TD `Frame:27 ID:4 MPlayerID` | A2 | Single packed `u32` word per game; Data offset matches C++; queue harness byte-compare passes |

**Line-citation drift:** all `generated.rs` line numbers above are HEAD-pinned and have already drifted in the dirty working tree (queue memcpy HEAD 2470/2858 vs WT 2494/2878+; foot HEAD 2589-2596 vs WT 2601; EventClass HEAD 1347-1352 vs WT 1373; building/drive/aircraft HEAD 6482/4483/6563 vs WT 6498/4517/6579). Re-pin every citation during A1 before acting on it.

**Verification (exact):**
```
cargo build --release --manifest-path rust/Cargo.toml
cargo test --release --workspace --tests --manifest-path rust/Cargo.toml
bash cpp/harness/run.sh
bash tools/regen_foot.sh && cargo test -p cnc_foot        # per-crate pattern
python3 tools/gen_todo.py                                  # must exit 0 (no count drift)
```

### Phase B — Launcher host wiring

**Why:** the launcher is the only user-visible surface that works today; wiring it to something real gives the first end-to-end value.

| Task | Files/symbols | Depends on | Acceptance criteria |
|---|---|---|---|
| B1. Define host trait | `rust/cnc_launcher/src/lib.rs` (`Launcher`, `Screen`); new host seam in `app.rs` | — | `Screen` transitions can invoke a host action; actions record honest status when host absent (current behavior preserved) |
| B2. Wire first real action | Map "Load" / "New Game" selection to a host call that at minimum loads a map via map-format crates | B1, D1 (map I/O; sibling `cnc-asset-tools/crates/map`) | Selecting a map in the launcher loads and displays map metadata; failure states honest |
| B3. Asset-path configuration | Launcher settings screen; user points at original game install for MIX/MEG files | B1 | Launcher validates presence of required MIX files and reports missing ones by name |

**Verification:** `cargo run -p cnc_launcher --manifest-path rust/Cargo.toml` (manual, plus `--screen` screenshot mode for regression).

### Phase C — Rendering / asset pipeline

| Task | Files/symbols | Depends on | Acceptance criteria |
|---|---|---|---|
| C1. LCW compressor | Port `LCWCOMP.ASM` algorithm; extend `rust/cnc_lcw` (currently decode-only, see `rust/cnc_lcw/src/lib.rs:5`) | — | Round-trip property test vs decoder over corpus; differential vs original compressor output on same input |
| C2. XOR delta generation | `REDALERT/WIN32LIB/DrawMisc.cpp` `Apply_XOR_Delta` (and `2KEYFRAM.CPP`); `cnc_shape` covers only `Set_Shape_Buffer` from `Shape.cpp` | C1 | Generated deltas byte-identical to originals for sampled shape sets |
| C3. MEG + TGA support | MEG format (sibling `cnc-asset-tools/crates/meg` as reference); **do not merge C# `Utility/CRC.cs` CRC32 into `cnc_crc`** — different algorithms (shape audit §7) | — | MEG archives readable/writable; TGA preview renders |
| C4. Frame compositor | Assemble palette + shapes + text into an RGBA frame buffer in memory (basis for in-game rendering and editor preview); CPU-side, bit-exact with the original 8-bit palettized blitters | C1–C3 | Renders a title/menu frame from real assets matching original screenshot within tolerance |
| C5. wgpu presentation | `wgpu` surface in `cnc_launcher` (eframe/egui built on the `wgpu` renderer): present the C4 frame, integer nearest-neighbor scaling to the window, screenshot capture path | C4 | Launcher window shows the composed frame; screenshot mode captures the same buffer the C4 tests compare |

**Rendering backend decision (2026-12-19): wgpu.** The compositor stays CPU-side and bit-exact with the original 8-bit blitters (the `WIN32LIB` DDRAW path); wgpu only presents the finished frame (surface, scaling, screenshots, egui UI). Blitting on the GPU would abandon frame parity for no measured need (repo rule §9.3: no silent behavior drops).

**Verification:** `cargo test -p cnc_lcw -p cnc_shape -p cnc_palette --manifest-path rust/Cargo.toml`; visual diff harness (screenshot compare) for C4; `cargo run -p cnc_launcher --manifest-path rust/Cargo.toml` shows the composed frame in the wgpu surface for C5.

### Phase D — Editor behavior port

**Design rule:** port the **behavior** of `CnCTDRAMapEditor` (INI/BIN/MPR read/write, trigger/waypoint/teams editing, TGA preview, MEG tileset access), not a WinForms pixel port. The C++-derived `cnc_mapedit*` crates are a different (original-editor) layer; keep both, do not conflate.

| Task | Files/symbols | Depends on | Acceptance criteria |
|---|---|---|---|
| D1. Map I/O parity | `CnCTDRAMapEditor` `MobiusEditor` model/INI/BIN/MPR writers vs sibling `cnc-asset-tools/crates/map` | — | Round-trip: load shipped map, save, byte-compare against original where deterministic; documented deltas otherwise |
| D2. Tileset/theater access | `TILESETS.XML`, MEG assets, `cnc-asset-tools/crates/tileset` | C3 | Editor can list and render theater tilesets from user-supplied assets |
| D3. Minimal interactive editor | egui app on the wgpu renderer (C5), reusing launcher shell patterns (`rust/cnc_launcher/src/app.rs`) | D1, D2, C5 | Open map, paint cells, place objects, save; TD and RA theaters |

**Verification:** `cargo test -p <map crates>`; manual editor session on a shipped original map.

### Phase E — Runtime gameplay (hybrid path A)

| Task | Files/symbols | Depends on | Acceptance criteria |
|---|---|---|---|
| E1. Close `DLLInterface` both games | `REDALERT/DLLInterface.cpp`, `TIBERIANDAWN/DLLInterface.cpp`; existing `cnc_dllinterface`/`cnc_dllinterface_td` | A (layouts), B1 | `DLL_Startup` path callable from host; harness parity for the interface surface |
| E2. Object-model remainder | Remaining 39 units (mostly compiled-out scaffolds + RA `debug` per TODO.md); `function.h` closure | A | Each unit migrated or measured-blocked with recorded wall, per TODO.md discipline |
| E3. Main loop spine | `CONQUER.CPP` `Main_Game`/`Main_Loop`, `Select_Game`, `INIT.CPP` | E1, C4 | Headless tick loop runs a skirmish map N frames with deterministic state hash matching harness expectations |
| E4. Platform shim for WIN32LIB units | `sprite`, `key`, `keyboard`, `w95trace`, `mplib`, `mpmgrd`, `dde`, `ccdde`, `wolapiob`, `wolstrng`, `wol_gsup`, `wspipx`, `wsproto`, `wspudp` (TODO.md open-walls table) | E3 | Each unit either shimmed (behavior-preserving) or measured compiled-out; no silent stubs |

**Verification:** `bash cpp/harness/run.sh`; `cargo test --workspace --tests`; deterministic headless run of E3.

### Phase F — Multiplayer (last)

| Task | Files/symbols | Depends on | Acceptance criteria |
|---|---|---|---|
| F1. Fix `cnc_queue`/`cnc_queue_td` wire format | Phase A4 | A4 | Wire bytes match C++ `EventClass` layout exactly |
| F2. Transport abstraction | Replace Winsock/IPX platform dependency; `cnc_ipx95` stub → real or documented-out with honest status | E4 | Two-process local loopback game syncs; desync detection via CRC of game state |
| F3. WOL | Out of scope for now (do-not-prioritize list) | — | — |

**Verification:** queue harness byte-compare; two-instance loopback match to first N frames with matching state hashes.

---

## 5. 1:1 design rules

1. **RA and TD stay separate.** Every unit gets its own crate and its own `_td` twin where the originals differ (`cnc_queue` vs `cnc_queue_td`, `cnc_foot` vs `cnc_foot_td`). Never merge constants or layouts across games.
2. **No GlyphX invention.** The original launcher/GlyphX source is not in the repo. Launcher UI approximates the original look from in-game evidence (`MENUS.CPP`, title screens); label approximations as such; never claim 1:1 for the launcher shell.
3. **Behavior vs layout distinction (editor).** Port C# editor *behavior* (formats, plugins, previews); do not port WinForms pixel-for-pixel. Keep the C++-derived `cnc_mapedit*` layer separate from the C#-behavior port.
4. **Asset provenance.** No game assets in repo. All asset-dependent features must take a user-supplied original install path, validate file presence, and never ship or fabricate binary assets. Record which original file each extracted asset came from.
5. **Never hand-edit `generated.rs`.** All layout fixes go through `tools/prepare_*.py` / `tools/patch_*_output.py` + `tools/regen_*.sh` (shape audit §6 recommendation 1).
6. **CRC conflation guard.** C# `Utility/CRC.cs` (standard CRC32, poly `0xEDB88320`) ≠ `rust/cnc_crc` (`CRCEngine` rotating additive). Do not merge; new crate only if MEG support needs it.
7. **Honest status in UI.** Launcher actions that cannot do anything yet must say so (current pattern in `rust/cnc_launcher`); no fake progress.

---

## 6. Immediate next actions (in order)

1. Re-run the verification suite to refresh the evidence base (nothing was re-run this session): `cargo build --release --manifest-path rust/Cargo.toml`, `cargo test --release --workspace --tests --manifest-path rust/Cargo.toml`, `bash cpp/harness/run.sh`, `bash tools/reproduce_all.sh`, `python3 tools/gen_todo.py`.
2. Confirm each of the 20 shape-audit P0 rows is still open (A1); record which, if any, were fixed since 2026-12-10.
3. Fix `tools/prepare_sidebar.py` bitfield stripping (proven root cause) and propagate the packing pattern from `tools/patch_coord_output.py:134-195` to the remaining bitfield crates (A2).
4. Run harness sizeof checks for `cnc_building`/`cnc_drive`/`cnc_aircraft` duplicate-base suspicion before touching `normalize_cpp2rust.py` (A3).
5. Pack `cnc_queue`/`cnc_queue_td` `EventClass` into the single wire word and byte-compare the queue harness (A4).
6. Regenerate `docs/MODULE_CENSUS.md` and `docs/MODULE_PAIR_AUDIT.md` from fresh counts (see §8).
7. Define the launcher host trait and wire the first honest action (B1–B2).
8. Port the LCW compressor into `rust/cnc_lcw` with round-trip + differential tests (C1).
9. Add launcher asset-path validation against a user-supplied original install (B3).
10. Commit the untracked `AGENTS.md` and tools or decide their disposition — the dirty tree (order of 2000 porcelain lines, see §2) must be preserved, not discarded.

---

## 7. Risks and blockers

| Risk | Impact | Mitigation |
|---|---|---|
| P0 layouts unfixed while features build on them | Every downstream parity claim unsound; `cnc_queue` `memcpy` could corrupt wire data | Phase A strictly first; no new feature crates until A2–A4 land |
| Duplicate-base suspicion may be correct multiple-inheritance flattening | Wasted pipeline rework if "fixed" blindly | sizeof gate (A3) before any change |
| No original launcher source/assets | Launcher parity unverifiable; asset features blocked without user files | Design rule 2 + provenance rule 4; launcher claims stay approximate |
| `DLLInterface` + object-model wall | Runtime stays unplayable regardless of crate count | Hybrid path A (E1–E3); measure walls per TODO.md discipline, never guess |
| Winsock/IPX/WOL platform gap | Multiplayer blocked at transport layer | Phase F last; transport abstraction, loopback first |
| Documentation drift (`MODULE_CENSUS.md`, `MODULE_PAIR_AUDIT.md`, `review.md` stale) | Future agents act on wrong counts | §8 reconciliation; `tools/gen_todo.py` as the only count authority |
| Dirty tree (~2000 porcelain lines, 10 untracked; exact counts drift, see §2) | Untracked tools/AGENTS.md invisible to builds and CI | Inventory, commit or disposition explicitly; never clean blindly |

---

## 8. Documentation reconciliation

- `docs/MODULE_CENSUS.md` — stale: says 490 packages / 450 generated.rs / 443 harness files; fresh counts are 499 registered / 499 dirs / 458 generated.rs / 458 `*_diff.cpp` (shape audit §2 said 498 registered + an unregistered launcher row, but the launcher is now registered, so 499/499 is current; confirmed by fresh ls this session). Regenerate.
- `docs/MODULE_PAIR_AUDIT.md` — stale: A=178 pairs / 22 both-missing; fresh `tools/audit_pairs.py` gives A=182 pairs / 25 both-missing, and A+B=184 total / 26 both-missing. Regenerate.
- `docs/review.md` — describes the 348-member state (2026-12-09); superseded by the 2026-12-10 shape audit. Mark superseded or archive.
- `docs/MODULE_SHAPE_AUDIT.md` — current (2026-12-10); its §5 rows are the P0 authority until Phase A1 re-verifies them.
- `TODO.md` — generated ledger is the count authority (`python3 tools/gen_todo.py` must exit 0 after any doc regeneration).

---

## 9. First milestone

**"Launcher that opens a real map."** Launcher (Phase B) + map I/O parity (D1) + tileset access (D2): user points the launcher at their original game install, picks RA or TD, opens a shipped original map, and sees it rendered (cells, terrain, objects) through the C5 wgpu surface with the correct theater palette. No gameplay yet — but it exercises asset provenance, map format parity, palette/shape decoding, and the launcher host seam end to end, all verifiable against the original files the user already owns. Explicitly **not** a parity claim: the runtime is still not playable, and this milestone does not pretend otherwise.
