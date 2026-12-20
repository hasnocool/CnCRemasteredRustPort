# Bitwise C++/C# → Rust Comparison & Cohesive Integration Recommendations

**Date:** 2026-12-11
**Scope:** CnCRemasteredRustMigration workspace + sibling cnc-asset-tools + C# editor

---

## Executive Summary

The codebase is in a **hybrid migration state**:
- **499 Rust crates** migrated from C++ (389 of 428 object-model units + 61 utility crates)
- **C++ OO game core** remains in C++ behind `function.h` → `DLLInterface` wall
- **C# WinForms editor** (257 .cs) is a separate layer, not yet ported
- **Sibling cnc-asset-tools** provides format parity (MIX, map, SHP, AUD, VQA, imaging, tileset)

**Critical blocker:** 20 P0 bitfield/queue layout defects must be fixed before any cohesive integration.

---

## 1. Current Architecture Layers

```
┌─────────────────────────────────────────────────────────────────┐
│ C# WinForms Editor (MobiusEditor)                               │
│ - INI/BIN/MPR I/O (Model/*)                                     │
│ - Megafile/MEG/TGA (Utility/*)  ← NOT in Rust yet               │
│ - WinForms rendering (Render/*)                                 │
└─────────────────────────────────────────────────────────────────┘
                              ↑ uses
┌─────────────────────────────────────────────────────────────────┐
│ C++ OO Game Core (REDALERT + TIBERIANDAWN)                     │
│ - function.h → pulls in entire object model                     │
│ - DLLInterface.cpp → C API for external tools                   │
│ - Concrete inheritance (cannot be cpp2rust'd)                    │
└─────────────────────────────────────────────────────────────────┘
                              ↑ C ABI boundary
┌─────────────────────────────────────────────────────────────────┐
│ Rust Workspace (499 crates)                                    │
│ ┌─────────────────────────────────────────────────────────────┐ │
│ │ Layer 0: Pure utilities (no cnc_* deps except support)     │ │
│ │ cnc_base64, cnc_crc, cnc_lcw, cnc_random, cnc_fixed,        │ │
│ │ cnc_sha, cnc_rect, cnc_mp, cnc_dtable, cnc_itable,         │ │
│ │ cnc_straw, cnc_pipe families, Blowfish, RGB/HSV, MP,       │ │
│ │ INI, MIX, Palette, Shape                                     │ │
│ └─────────────────────────────────────────────────────────────┘ │
│ ┌─────────────────────────────────────────────────────────────┐ │
│ │ Layer 1: Object model skeleton (wave34, staged)             │ │
│ │ cnc_abstract, cnc_object, cnc_foot, cnc_techno,            │ │
│ │ cnc_unit, cnc_building, cnc_infantry, cnc_vessel,           │ │
│ │ cnc_aircraft, cnc_house, cnc_drive, cnc_sidebar, etc.      │ │
│ │ Currently: skeleton only, only cnc_support dep,            │ │
│ │ no cross-dependencies (yet)                                 │ │
│ └─────────────────────────────────────────────────────────────┘ │
│ ┌─────────────────────────────────────────────────────────────┐ │
│ │ Layer 2: DLLInterface wall (cnc_dllinterface, *_td)        │ │
│ │ C ABI → external tool entry point                           │ │
│ └─────────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────────┘
                              ↑ path deps (not linked)
┌─────────────────────────────────────────────────────────────────┐
│ Sibling cnc-asset-tools (separate workspace)                   │
│ - cnc-map (scenario INI/BIN parsing)                            │
│ - cnc-mix (MIX archive, install discovery)                     │
│ - cnc-imaging (PCX/TGA/BMP, palette, RGBA Image)               │
│ - cnc-tileset (terrain tilesets)                                │
│ - cnc-shp, cnc-aud, cnc-vqa (format decoders)                 │
└─────────────────────────────────────────────────────────────────┘
```

---

## 2. Bitwise Layout Comparison (P0 Defects)

The shape audit identified **20 P0 layout defects** that must be fixed before any cohesive integration:

### 2.1 Bitfield Expansion (17 crates)

**Problem:** cpp2rust expands `unsigned :1` bitfields to full `u32` instead of packing them.

| Crate | Original Layout | Rust Current Layout | Size Delta |
|-------|----------------|---------------------|------------|
| cnc_foot | AbstractClass 6 bits, DifficultyClass 4 bits, Sidebar 5 bits | Each as `u32` | +48B (Abstract) +52B (Difficulty) +72B (Sidebar) |
| cnc_house | Same pattern | Same expansion | +~48B |
| cnc_infantry | Abstract bitfields | Expanded | +~32B |
| cnc_sidebar | SidebarClass 5×`:1` | 5×`u32` | +72B |
| cnc_techno | Abstract/Object flags (20B) | Expanded to 5×`u32` | +12B |
| cnc_unit, cnc_vessel, cnc_aircraft | Chain of Abstract/Object bitfields | Full expansion | +~40B each |
| cnc_options | 4×`:1` flags | 4×`u32` | +12B |
| cnc_rules | DifficultyClass 27×`:1` | 27×`u32` | +104B |
| cnc_radar | 10 bitfields (TD +3 more) | Full expansion | +~40B |

**Fix pipeline:** `tools/patch_*_output.py` per-module following `tools/patch_coord_output.py:134-195` pattern. Root cause in `tools/prepare_sidebar.py` stripping `:1`.

### 2.2 Queue Wire Format (cnc_queue, cnc_queue_td)

**Problem:** `EventClass` bitfields expanded, then `memcpy(size_of::<EventClass>())` used for wire serialization.

| Game | Original Bits | Rust Current | Wire Risk |
|------|--------------|-------------|-----------|
| RA | `Frame:26 ID:5 IsExecuted:1` | 3×`u32` (12B) | Wire memcpy sends 12B instead of 4B |
| TD | `Frame:27 ID:4 IsExecuted:1` + MPlayerID | Separate `u32` | Same wire overflow |

**Fix:** Pack into single `u32` word (26/5/1 or 27/4/1) in `prepare_queue.py`/`patch_queue_output.py`.

### 2.3 Suspected Duplicate-Base Flattening (3 crates)

| Crate | Suspicion | Verification Needed |
|-------|-----------|---------------------|
| cnc_building | 151 fields, 66 suffixed duplicates (`Coord_ObjectClass…`) | `sizeof` harness check; if inflated, fix `normalize_cpp2rust.py` |
| cnc_drive | 184 fields, 72 suffixed duplicates | Same |
| cnc_aircraft | 152 fields, 38 suffixed duplicates | Same |

**Verification command per audit:**
```bash
cargo test -p cnc_building -p cnc_drive -p cnc_aircraft + building harness from cpp/harness/run.sh
```

---

## 3. Dependency Layers and Cohesion Gaps

### 3.1 Pure Utility Layer (Cohesive Now)

These crates have **no cnc_* dependencies except cnc_support** and are differentially tested:

**Codec/data utilities:**
- `cnc_base64` — 434 harness checks, 0 failures
- `cnc_crc` — 7,269,993 harness checks, 0 failures
- `cnc_lcw` — 324 harness checks, 0 failures
- `cnc_random` — 1,414 harness checks, 0 failures
- `cnc_fixed` — 294 harness checks, 0 failures
- `cnc_sha` — 1,119 harness checks, 0 failures
- `cnc_rect` — 320 harness checks, 0 failures
- `cnc_mp` — 1,188 harness checks, 0 failures
- `cnc_dtable`, `cnc_itable` — 2,854 harness checks, 0 failures

**Straw/Pipe chains:**
- `cnc_straw`, `cnc_pipe`, `cnc_crcstraw`, `cnc_crcpipe`, `cnc_b64straw`, `cnc_b64pipe`, `cnc_blwstraw`, `cnc_blwpipe` — all parity verified

**Asset format I/O:**
- `cnc_mixfile` — 1,005 harness checks, 0 failures
- `cnc_ini` — 214 harness checks, 0 failures
- `cnc_palette` — parity verified
- `cnc_shape` — decode+render verified

**Cohesion status:** These are already cohesive as a library. They could be published as `cnc-codec` and `cnc-format` crates.

### 3.2 Object Model Skeleton Layer (Wave34, Staged)

Currently skeleton-only with no cross-dependencies. Each crate only depends on `cnc_support`.

| Crate | Status | What's Missing for Cohesion |
|-------|--------|------------------------------|
| cnc_abstract | Generated | Layout fixes, harness |
| cnc_object | Skeleton | Layout fixes, harness |
| cnc_foot | Generated | P0 bitfield fixes (§2.1), harness |
| cnc_techno | Generated | P0 bitfield fixes, harness |
| cnc_unit, cnc_vessel, cnc_aircraft | Skeleton | P0 bitfield fixes, P2 duplicate-base verification |
| cnc_building | Skeleton | P0 bitfield fixes, P2 duplicate-base verification |
| cnc_infantry | Skeleton | P0 bitfield fixes, harness |
| cnc_house, cnc_drive | Skeleton | P0 bitfield fixes, harness |
| cnc_sidebar | Generated | P0 bitfield fixes, harness |

**Cohesion gap:** These need to:
1. Fix P0 layout defects
2. Establish `sizeof` harness verification
3. Define dependency chain (e.g., Techno → Unit/Building/Infantry → Foot/Drive)
4. Wire into DLLInterface for external tool access

### 3.3 DLLInterface Wall (Layer 2)

`cnc_dllinterface` (RA) and `cnc_dllinterface_td` (TD) provide C ABI functions:

```rust
pub unsafe extern "C" fn cnc_dllinterface_version(version_in: u32) -> u32;
pub unsafe extern "C" fn cnc_dllinterface_get_palette(palette_in: *mut [[u8; 3]; 256]) -> bool;
pub unsafe extern "C" fn cnc_dllinterface_set_difficulty(difficulty: i32);
pub unsafe extern "C" fn cnc_dllinterface_get_game_state(...);
// ... 50+ functions covering instance lifecycle, game state export, input, multiplayer, save/load
```

**Cohesion gap:** Currently these are translated stubs. They need to:
1. Wire to the actual C++ game core (still in C++)
2. Provide the bridge for external tools (C# editor, launcher)

### 3.4 C# Editor Layer (CnCTDRAMapEditor)

**Components:**
- `Model/*` — INI/BIN/MPR map serialization (BasicSection, MapSection, Terrain, Infantry, Units, Buildings, etc.)
- `Utility/*` — Megafile, MEG reading, TGA codec, LCW compress, XOR delta
- `Render/*` — GDI+ isometric renderer
- `Controls/*` — WinForms UI panels

**Cohesion gaps:**
- **MEG format** — not in Rust (MIX ≠ MEG)
- **TGA codec** — not in Rust (5977 lines in TGASharpLib.cs)
- **LCW compressor** — not in Rust (LCWCOMP.ASM, not C#)
- **XOR delta generation** — not in Rust
- **WinForms UI** — no Rust equivalent

**Sibling cnc-asset-tools equivalents:**
- `cnc-map` — covers Model/* INI/BIN parsing
- `cnc-mix` — MIX, not MEG
- `cnc-imaging` — PCX/BMP, TGA decode only (no write)
- `cnc-lcw` — decode only (no compress)

---

## 4. Recommended Integration Path

### Phase 0: Fix P0 Layout Defects (Must Block Everything Else)

**Commands:**
```bash
# Fix bitfield packing per module pattern
# Start with foot (template for others)
python3 tools/prepare_foot.py  # Ensure :1 not stripped
python3 tools/patch_foot_output.py  # Pack bitfields
bash tools/regen_foot.sh
cargo test -p cnc_foot

# Repeat for: house, infantry, sidebar, techno, unit, vessel, aircraft, options, rules, radar
# Then fix queue wire format
python3 tools/prepare_queue.py
python3 tools/patch_queue_output.py
bash tools/regen_queue.sh
cargo test -p cnc_queue
```

**Acceptance:** All harness checks pass, `sizeof` matches C++ expectations.

### Phase 1: Cohesive Utility Library (Can Start Now)

Create a cohesive library crate from Layer 0 utilities:

**Structure:**
```
rust/cnc_utility/
├── Cargo.toml
├── src/
│   ├── lib.rs          (re-exports cnc_base64, cnc_crc, etc.)
│   ├── codec/          (base64, crc, lcw, random, fixed, sha, rect)
│   ├── format/         (mix, ini, palette, shape)
│   └── stream/         (straw, pipe families)
```

**Path deps:** Keep crates separate in workspace for independent testing, then a `cnc_utility` facade crate re-exports them.

**Verification:** `cargo test -p cnc_utility` runs all downstream tests.

### Phase 2: Object Model Dependency Chain (After Phase 0)

Define and wire the object model dependency chain:

```
cnc_abstract → cnc_object → cnc_techno
                           → cnc_foot
                           → cnc_drive
                           → cnc_house
                           → cnc_building
                           → cnc_infantry
                           → cnc_unit
                           → cnc_vessel
                           → cnc_aircraft
```

**Steps:**
1. Fix bitfield expansion per Phase 0
2. Add `pub use` dependencies in Cargo.toml where inheritance needs flattening
3. Regen with pipeline triplet
4. Harness verify `sizeof` at each step
5. Add differential harness for each crate

**Verification:** `cargo test -p cnc_object -p cnc_techno -p cnc_foot ...` + harness runs.

### Phase 3: DLLInterface Wiring (After Phase 2)

Wire the DLLInterface crate to the object model:

1. Import object model types as wire structures (pack(1))
2. Implement C ABI functions that call into the object model
3. Provide a test harness that compares DLLInterface calls against C++ reference
4. Document which functions are implemented vs stubbed

**Cohesion outcome:** External tools (C# editor, launcher) can call Rust via DLLInterface instead of C++.

### Phase 4: Editor Asset Pipeline (Parallel to Phase 2-3)

Port C# editor asset I/O to Rust using sibling cnc-asset-tools:

| C# Component | Rust Equivalent | Gap | Priority |
|--------------|----------------|-----|----------|
| Model/* INI/BIN | cnc-map (sibling) | None | P1 — integrate path dep |
| Utility/Megafile | New `cnc_megfile` crate | Format different from MIX | P1 — needs standard CRC32 |
| Utility/TGASharpLib | cnc-imaging (decode only) | No write, no TGA in sibling | P1 — extend cnc-imaging |
| Utility/WWCompression (LCW compress) | New crate or extend cnc-lcw | LCWCOMP.ASM source | P2 if editor needed |
| Utility/WWCompression (XOR delta) | New crate | Apply side exists in cnc_drawmisc_w32 | P2 if editor needed |

**Recommendation:** Do NOT force 1:1 C# pixel port. Port the **behavior** (formats, plugins, previews) using Rust crates + egui on a wgpu renderer (`NEXT_STEPS.md` C4/C5).

### Phase 5: Launcher Integration (Already Started)

The launcher host wiring (started but interrupted) should:

1. Use `cnc-map` from sibling tooling for scenario discovery
2. Add map rendering using `cnc-tileset` + `cnc-imaging`, presented via the wgpu surface (`NEXT_STEPS.md` C4/C5)
3. Wire to `cnc_dllinterface` when Phase 3 completes for actual game spawn

---

## 5. Bitwise Comparison Summary

| Component | C++/C# Source | Rust Current | Parity Status | Cohesion Blocker |
|-----------|---------------|-------------|---------------|-------------------|
| Base64 codec | REDALERT/BASE64.CPP | cnc_base64 | ✅ 434 checks, 0 failures | None |
| CRC | REDALERT/CRC.CPP | cnc_crc | ✅ 7.27M checks, 0 failures | None |
| LCW decode | REDALERT/LCW.CPP | cnc_lcw | ✅ 324 checks, 0 failures | None |
| MixFile | REDALERT/MIX.CPP | cnc_mixfile | ✅ 1,005 checks, 0 failures | None |
| INI parser | REDALERT/INI.CPP | cnc_ini | ✅ 214 checks, 0 failures | None |
| Shape/2keyfram | REDALERT/SHAPE.CPP, 2KEYFRAM.CPP | cnc_shape, cnc_2keyfram | ✅ Verified | None |
| Foot bitfields | FOOT.H/CPP | cnc_foot | ❌ Bitfield expansion | P0 layout fix |
| Object bitfields | OBJECT.H/CPP | cnc_object | ❌ Bitfield expansion | P0 layout fix |
| Queue wire | QUEUE.H/CPP | cnc_queue | ❌ Wire format mismatch | P0 layout fix |
| Building/Drive/Aircraft | BUILDING.CPP, DRIVE.CPP, AIRCRAFT.CPP | cnc_building, cnc_drive, cnc_aircraft | ⚠️ Suspected duplicate-base | sizeof harness verification |
| Megafile | Utility/MegafileManager.cs | None | N/A | New crate needed |
| TGA codec | Utility/TGASharpLib.cs | None (decode only in sibling) | N/A | Extend cnc-imaging |
| LCW compress | LCWCOMP.ASM | None | N/A | New crate (ASM port) |
| XOR delta | Utility/WWCompression.cs | Partial (apply only) | N/A | Generate side needed |

---

## 6. Immediate Next Actions

1. **Run Phase 0:** Fix P0 bitfield/queue layout defects (stopgap for integration)
2. **Create cnc_utility facade:** Cohesive utility library from Layer 0
3. **Add path dep from workspace to cnc-asset-tools:** For map/mix integration
4. **Finish launcher host wiring:** Use cnc-map for scenario discovery
5. **Measure duplicate-base sizeof:** Verify building/drive/aircraft before pipeline changes

---

## 7. Risks and Open Questions

| Risk | Impact | Mitigation |
|------|--------|------------|
| Bitfield fix cascade | Fixing prepare/patch scripts may affect many crates | Fix per-module, run harness after each; pipeline pattern proven in coord |
| Duplicate-base flattening may be justified | If sizeof matches C++, no fix needed | Run harness gate before changing normalize_cpp2rust.py |
| C# MEG/TGA/LCW compressor scope | These are editor-only, not game runtime | Port only if editor target is scoped; use sibling tooling where possible |
| Launcher can't spawn game without C++ core | DLLInterface still calls C++ | Phase 3 closes this wall; interim: honest status messages |
| Sibling workspace path dep fragility | Relative path `../../../cnc-asset-tools` | Git subtree or vendor-in critical crates if needed |

---

## 8. Conclusion

The codebase is **well-positioned for cohesive integration** once P0 layout defects are fixed. The pure utility layer is already cohesive and parity-verified. The object model layer needs layout fixes and dependency wiring. The C# editor layer needs asset pipeline ports (MEG, TGA, LCW compress) but should not force 1:1 WinForms pixel port.

**Recommendation:** Execute Phase 0 first (P0 fixes), then Phase 1 (utility library), then decide between Phase 2 (object model) vs Phase 4 (editor asset pipeline) based on target (game runtime vs editor).
