---
name: launcher-rendering
description: 'How rust/cnc_launcher renders classic TD terrain today (wgpu/egui surface, scenario cells, 216-row template registry, theater MIX blob resolution, palette, fit-to-window scaling) plus the traps from the wgpu switch. Read before any render/crate work in the launcher.'
metadata:
    namespace: cnc
---
# Launcher rendering (classic pipeline, TD terrain as of 2026-12-20)

## Presentation surface
- `rust/cnc_launcher` = eframe/egui 0.29 pinned to wgpu: `default-features = false`, features `["accesskit","default_fonts","web_screen_reader","wgpu","wayland","x11"]`, explicit `eframe::Renderer::Wgpu` in `main.rs`. Do not re-add glow.
- Frame flow: CPU composes a full RGBA map frame (`render_map_rgba`), egui texture draws it integer-scaled and centered on solid black, zero chrome (`app.rs`). Scale rule (`app.rs:100-105`): largest integer scale that fits; if even 1 does not fit, 1/n fit-to-window (Remastered client behavior), nearest-neighbor.

## Terrain pipeline (render.rs, all vendor-cited)
1. Scenario cells: sibling `.BIN` first via `cnc_map::parse_bin_cropped` ([Map] X/Y crop); fallback = INI MapPack on a fixed 128x128 grid (`render.rs:100,129-133`).
2. Cell u16: low byte = template id, high byte = icon (vendor `MapClass::Read_Binary`).
3. Template registry `templates.rs`: vendor `CDATA.CPP` ctor order = heap index; 216 entries (`DEFINES.H` `TemplateType` 1098-1325, `TEMPLATE_COUNT == 216`); `TEMPLATE_NONE` = `0xFF` low byte.
4. Theater mask mirrors `THEATERF_*` (`DEFINES.H:1989-2003`): DESERT=0, JUNGLE=1, TEMPERATE=2, WINTER=3 (bit0..3). A cell whose template is masked out of this theater is left clear, never black — vendor `TemplateTypeClass::Init` loads image data only for masked-in theaters. Bad icon -> vendor `Clear_Icon` (CELL.CPP), also clear.
5. Tileset blobs: theater MIX opened from the install tree (`{stem}.MIX` under `Data/CNCDATA/<root>/...`, `render.rs:201-206`); blob name = `<TemplateIniName>.<theater suffix>` (suffix per vendor `CONST.CPP` `Theaters[]`: DES/TEM/WIN...), CRC-looked-up (`tileset_for_template`). Only templates actually referenced by map cells decode.
6. Icons 24x24; palette = 768-byte 6-bit: loose `<stem>.PAL` first (TD temperate = `TEMPERAT.PAL`, 8-letter DOS stem), fallback = same-name palette inside the theater MIX (`DESERT.PAL`, `WINTER.PAL`). RA theater palettes live only inside encrypted `REDALERT.MIX`/`MAIN.MIX` — blocked on the Blowfish key lane (see visual-qa).

## Traps from the wgpu switch (fixed 2026-12-19, commit on `feat/wgpu-launcher`)
- Dead declared deps are collision vectors: launcher declared `cnc-map`/`cnc-mix` it never imported; the sibling `cnc-asset-tools` vendored `cnc_{blwstraw,crc,pkstraw}` copies made the whole workspace unresolvable. Rule: any `[dependencies]` entry with zero `use` sites in the crate is a removal candidate, not a TODO.
- A committed lib can still never have compiled: `pub mod host;` pointed at a file that never existed in any commit. Before building on a crate, run its scoped check once (`CARGO_TARGET_DIR=<wt>/rust/target cargo check -p <crate>`).
- `glow v0.13` in `cargo tree` is wgpu's own GLES backend dependency, NOT eframe's glow renderer — check for `egui_glow`/`glutin` absence instead.

## Object wave — verified so far (2026-12-20, render-objects-wave R0)
- SHP decode: sibling `cnc-asset-tools/crates/shp` (`cnc_shp`) — 14-byte header (`frames,x,y,width,height,delta_size,flags`), `frames+2` x 8-byte frame table, formats `0x80` LCW / `0x40` XOR-base / `0x20` XOR-chain, palette index 0 = transparent. Vendor-free dep chain (`lcw` none, `imaging` png) — safe sibling dep (todo 1 confirmed by independent verifier).
- **CONQUER.MIX holds TD unit SHPs** (`CD1/CONQUER.MIX`, plaintext): MTNK.SHP 64 frames 36x36, HTNK.SHP 48x48, GTWR.SHP 3f, CYCL.SHP 48f decoded green. GENERAL.MIX / TRANSIT.MIX: zero SHP hits.
- Scenario object sections (shipped SCMC*.INI, empirical): `[Units] [Structures] [Infantry] [Aircraft]`, entries `NNN=House,Type,Strength,Cell,...` (Strength 256 = 100%). Shipped COMMUNITY maps carry 0 units/infantry (SCMC5EA: 18 structures only) — unit test data must come from campaign INIs in MIXes or a declared vendor-format fixture.
- Cell math: map grid is 64-wide; `[Map]` X/Y crop applies as `cell_no = (map_y+cy)*64 + (map_x+cx)` (same convention as terrain; verified cell 2408, crop 1,1 -> (39,36)).
- Parser lives in `rust/cnc_launcher/src/scenario.rs` (workspace-owned; `cnc_map` is a sibling crate, never edit it).

## State and scope
- Implemented -> built -> tested -> validated (vision QA 6/6 + independent verifier PASS) -> merged on `feat/wgpu-launcher` (2026-12-20). TD scenarios SCMC{0,5,6}EA render; RA still blocked on the key lane.
- Units/buildings/infantry drawing on top of terrain: planned next wave — object-data facts land in this file only after their wave verifies them.
- QA loop, capture scripts, evidence rules: `visual-qa` skill. Asset/archive ground truth: `remastered-modding-manual`.
