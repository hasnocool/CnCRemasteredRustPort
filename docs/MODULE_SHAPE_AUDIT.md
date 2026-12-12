# Module shape audit — P0 bitfield parity records

Shape-parity verdicts for the bitfield-lowering lane (backlog detail in
`TODO.md` § "P0 bitfield lowering"). The shared
`normalize_cpp2rust.py --bitfields` pass lowers each contiguous `unsigned`
run (MSVC x86: one allocation unit per run) to one `Bits*` word with
`get_`/`set_` accessors; every row below is harness-verified against the
C++ reference compiled from `cpp/extracted/`.

| Crate | Packed flags | Layout verdict | Harness |
|---|---|---|---|
| `cnc_cell`, `cnc_cell_td` | cell runs | offsets match | green (see TODO) |
| `cnc_coord` | coord run | matches | green (see TODO) |
| `cnc_flasher` | flasher run | matches | green (see TODO) |
| `cnc_power`, `cnc_toggle`, `cnc_toggle_td`, `cnc_target` | respective runs | matches | green (see TODO) |
| `cnc_options` (RA) | 4 (`OPTIONS.H:91-94`) + `MultiScoreVolume` restored | `sizeof` 236 both sides | 859 checks |
| `cnc_options_td` | 5 (`OPTIONS.H:88-92`) | `sizeof` 20, MSVC layout (`-mms-bitfields`) | green |
| `cnc_team` (RA) | 12 | `sizeof` 152 (= C++ 160 − vptr) | 537 checks |
| `cnc_team_td` | 10 | `sizeof` 120, `Center` at shipped 36 | 466 checks |
| `cnc_mouse` | 1 (`IsSmall`) | same size, 1-bit semantics | 17 crate tests |
| `cnc_heap` | 1 (`IsAllocated`) | same size | 196 harness checks |
| `cnc_rules` | 3 (`RULES.H:54-56`) | −8 bytes | 3195 checks |
| `cnc_queue` (RA) | `Frame:26 ID:5 IsExecuted:1` | `Data` at shipped 8 | 194 checks |
| `cnc_queue_td` | `Frame:27 ID:4 IsExecuted:1` | `Data` at 12, `MPlayerID` at 8 | 246 checks |
| `cnc_mission` | 6 (`MissionControlClass`) | −20 bytes | 2057 checks |
| `cnc_radar` (RA) | 3 runs, 10 flags | offsets match on `RadarClass` and flattened `MapClass` | 413 checks |
| `cnc_radar_td` | 2 runs incl. `SpecialRadarFrame:3`, `RadarAnimFrame:6` | offsets match | 368 checks |
| `cnc_sidebar` (RA) | 2 runs + nested `StripClass` run | offsets match; `IsToRedraw` name collision resolved per-struct | 374 checks |
| `cnc_sidebar_td` | same runs | offsets match | 365 checks |
| `cnc_foot` (RA) | `FootClass` 13 + `AbstractClass` 2 (`Bits_IsActive`) | offsets match incl. derived structs | 1553 checks |
| `cnc_foot_td` | `FootClass` 8 + `AbstractClass` 2 | offsets match | 1637 checks |
| `cnc_vessel` (RA) | whole chain (Abstract..Vessel + *TypeClass stubs) | words per ancestor, no rebinding | 272 checks |

Known residual divergences (separate families, self-consistent per side):

- `cnc_queue`/`cnc_queue_td`: the `Data` union's total size still differs
  (xTargetClass expansion: RA `sizeof(EventClass)` C++ 144 vs Rust 192);
  the header shape (`Data` offset) matches and strides are per-side.
- `cnc_wspudp` `KeyboardClass`, pipe harness, extraction-gap inventory:
  P1 verdicts recorded in `TODO.md`.

Still open (fail loud in normalize today, none silently miscompiles):
`house{,_td}`, `infantry{,_td}`, `techno{,_td}`, `unit{,_td}`,
`object{,_td}`, `building{,_td}`, `drive{,_td}`, `aircraft{,_td}`, and
`vessel_td` — each needs a whole-chain manifest probe against the shared
attribution machinery (typed receivers, call/group receivers, indexed
roots, chain roots, copy impls, word names, literal folding).

Normalize sweep across all 25 manifest-carrying modules: clean.
