---
name: asset-map
description: 'Map of asset, bin, and config files in CnCRemasteredRustMigration: tracked config, compile_commands.json, plugin manifests, and where game assets live off-repo.'
metadata:
    namespace: cnc
---

# Asset / bin / config file map

## Tracked config files (in-repo)

| Path | Kind |
|------|------|
| `rust/Cargo.toml` | Rust workspace manifest (~500 lines; member list, no root `[dependencies]`) |
| `rust/cnc_*/Cargo.toml` | Per-crate manifests (~250 crates; path deps + external) |
| `.gitignore` | Root gitignore |
| `.agents/plugins/cnc-dev-skills/plugin.json` | Tracked skill plugin manifest |
| `.agents/plugins/cnc-migration-reviewer/plugin.json` | Tracked reviewer plugin manifest |

## Generated compile_commands.json (tracked, per C++ module)

`cpp/extracted/{mixfile,vessel,ccini,ccfile,edit,edit_td,fly,ini,pk}/compile_commands.json`
`docs/repro-class-model/compile_commands.json`, `docs/repro-virtual-dispatch/compile_commands.json`

## Bin / media / data files

**Zero tracked `.bin`, `.pcx`, `.sha`, `.raw`, `.ico`, `.bmp`, `.wav`, `.mid`, `.mix`, `.va`, `.vl`, `.shp` files exist in the repo.** Game assets are NOT tracked in-repo.

## Game asset ground truth (off-repo, host)

Steam install: `/home/hyperion/.local/share/Steam/steamapps/common/CnCRemastered/`

- `Data/*.MEG` — archive containers; `Data/MEGAFILES.XML` — index
- `Data/TerrainEditorData/` — EMPTY on disk; real tileset XMLs live inside `Data/CONFIG.MEG` at `DATA\XML\TILESETS.XML` + per-theater `TilesetTypeClass` XMLs
- `Data/CNCDATA/`, `Data/CONQUER.INI`, `Data/REDALERT.INI`
- TD loose material: `Data/CNCDATA/TIBERIAN_DAWN/COMMUNITY/SCMC{0,5,6}EA.INI+.BIN`
- TD palettes: `Data/TIBERIAN_DAWN/CD1/TEMPERAT.PAL` (768B, 6-bit)
- RA CD1 archives `REDALERT.MIX`, `MAIN.MIX`, `EXPAND*.MIX` — BLOWFISH-ENCRYPTED (flag word `0x0002`; index is ciphertext without key). Needs PKey/Blowfish key lane wired into mixfile crates first.
- TD `GENERAL.MIX` — plaintext.

## Verify

`git ls-files --cached --others --exclude-standard | grep -iE '\.(bin|dat|pcx|sha|raw|ico|bmp|wav|mid|mix|va|vl|shp|ini|cfg|toml|json|xml|yaml|yml)$'` → only config/manifest/compile_commands.json, no media binaries.

## Search keys

`asset-map`, `game assets`, `Steam`, `MEG`, `MIX`, `blowfish`, `compile_commands.json`, `plugin.json`, `CONQUER.INI`, `REDALERT.INI`, `TEMPERAT.PAL`, `GENERAL.MIX`
