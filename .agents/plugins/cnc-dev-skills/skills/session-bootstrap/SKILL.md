---
name: session-bootstrap
description: 'Read this at session start in CnCRemasteredRustMigration before touching anything: state-file read order, worktree placement constraint, vendored-crate collision trap, game asset ground truth.'
metadata:
    namespace: cnc
---
# Session bootstrap

State files outrank memory; read in this order, cheaply:

1. `.omo/boulder.json` — active work id, status, worktree_path.
2. `tail -3 .omo/start-work/ledger.jsonl` — where the last run stopped; contract states are quoted there (harness checks, test counts).
3. `git branch --show-current` + `git status --short <your-paths>` — feature branch only, never main; the tree carries 2000+ dirty files from other agents, your paths only.
4. Plan: grep `- \[ \] .omo/plans/<plan>.md` for open checkboxes; read only the section you execute (plan is >1000 lines).

## Worktree placement (load-bearing)

Workspace crates use sibling path deps `../../../cnc-asset-tools/...`. Worktrees must live inside `cnc/` at the same depth as the repo:

```
/home/hyperion/Projects/cnc-new/cnc/CnCRemasteredRustMigration-wt/<plan>-<wave>
```

A worktree under `/tmp` or `~/` silently breaks every sibling dep.

Landing nuance: the four-`../` fix is WORKTREE-ONLY. Main-repo Cargo.toml
sibling lines carry three `../`; when a wave lands, revert the touched
sibling-dep lines to main-repo depth or the next main-checkout build breaks
(every wave worktree re-introduces this — adjust at merge time, never
before).

Depth gotcha (cost a worker a fix): a wave worktree at
`cnc/CnCRemasteredRustMigration-wt/<wave>/` sits ONE level deeper than the
repo, so from `rust/<crate>/` the sibling deps need FOUR `../` segments
(`../../../../cnc-asset-tools/...`), not three. If a worker copies dep paths
from the main checkout's Cargo.toml, they break silently at resolve time.

## Resume-after-harness-death (429s, kills)

A lane that dies mid-run (Agnes 429 or other harness failure) may have
PARTIAL EDITS on disk. Before any resume: `git status --short <owned paths>`
+ `git diff <owned paths>`, then continue from that state — never assume
clean, never redo landed work, never revert the dead lane's work. Ledger
corrections are append-only: if you recorded a wrong state claim, append a
correction entry, never edit history.

## Vendored-crate collision trap

`cnc-asset-tools/crates/mix` depends on `crates/vendor/cnc_{blwstraw,crc,pkstraw}` (added 2026-12-14). The workspace owns same-name same-version crates, so ANY dependency chain reaching `vendor/` makes the whole workspace unresolvable — symptom: `cargo check` fails on any untouched crate with a lockfile collision error.

Rules: verify a sibling crate's `[dependencies]` chain is vendor-free before adding it (safe today: `map`→`lcw`, `tileset`→`imaging(png)`, `meg`→`miniz_oxide`). Fix = remove the dead dep that pulls it; never bump versions; never edit the sibling repo.
- A DEAD DECLARED DEP is enough: `cnc_launcher` declared `cnc-map`/`cnc-mix` with zero `use` sites and still triggered the collision. Any `[dependencies]` entry with no imports is a removal candidate.
- A committed lib may never have compiled (`pub mod host;` pointing at a file that exists in no commit). Scoped-check a crate before building on it.

## Build/test scoping

- `CARGO_TARGET_DIR=<worktree>/rust/target cargo check -p <crate>` — scoped checks only; never whole-workspace for a one-crate change.
- CI gate: `scripts/ci-local.sh`. Harness parity: `cpp/harness/run.sh`. Count authority: `python3 tools/gen_todo.py` must exit 0 after doc regeneration.

## Game assets (host ground truth)

Steam install: `/home/hyperion/.local/share/Steam/steamapps/common/CnCRemastered/` — `Data/*.MEG`, `MEGAFILES.XML`, `TerrainEditorData/` (EMPTY on disk — real tileset XMLs live inside `Data/CONFIG.MEG` at `DATA\XML\TILESETS.XML` + per-theater `TilesetTypeClass` XMLs), `CNCDATA/`, `CONQUER.INI`, `REDALERT.INI`. Loose TD material that needs no MIX: scenarios `Data/CNCDATA/TIBERIAN_DAWN/COMMUNITY/SCMC{0,5,6}EA.INI+.BIN`, palettes `TIBERIAN_DAWN/CD1/TEMPERAT.PAL` (768B, 6-bit). RA CD1 archives (`REDALERT.MIX`, `MAIN.MIX`, `EXPAND*.MIX`) are BLOWFISH-ENCRYPTED (flag word `0x0002`; index is ciphertext without key) — reading them needs a PKey/Blowfish key lane wired into the mixfile crates first; TD `GENERAL.MIX` is plaintext. 24px cells proven: `TIBERIANDAWN/DISPLAY.H:42-49`, `REDALERT/DISPLAY.H:42`. 1:1 rule: pixels only from these files through migrated decoders; undocumented mapping = report, never invent. Palette 6→8-bit expansion `v<<2` grounded: `TIBERIANDAWN/WIN32LIB/DDRAW.CPP:739-741`. TD theater MIXes hold tileset blobs DIRECTLY (TEMPERAT.MIX 140, WINTER.MIX 142, DESERT.MIX 168 entries — no nesting; GENERAL.MIX holds only scenario INI/briefing text); TD non-temperate palettes sit inside their theater MIX (DESERT.PAL, WINTER.PAL at CRC-keyed entries). TD `.BIN` map cells are u16 LE — **LOW byte = template, HIGH byte = icon** (`template = cell & 0xFF`, `icon = cell >> 8`; vendor `MAP.CPP:675-679`, CORRECTED 2026-12-20: an earlier `(template << 8) | icon` note was wrong and produced an 83%-black render). `0xFF` template = TEMPLATE_NONE: vendor draws CLEAR1 + `Clear_Icon()`, never black; theater-masked templates draw black. TD template-index → blob mapping is NOT derivable from workspace crates or loose files (oracle-verified 2026-12-20; candidates: vendor TemplateTypeClass source, CONFIG.MEG TilesetTypeClass XMLs, compiled EXE only). RESOLVED 2026-12-20: mapping = vendor CDATA.CPP full ctor block (~75-2770) — 216 enum entries / 217 ctor calls (TEMPLATE_CLEAR1 twice, later wins; an earlier "196" research figure was wrong); blob = `<IniName>.<suffix>` per CONST.CPP:425-430. Free plaintext extended-header test material (no Blowfish key needed): AFTERMATH/MAIN.MIX + COUNTERSTRIKE/MAIN.MIX carry flags-header `0x0` — index plain, campaign scenarios two levels deep. Secondary ground truth: skills/cnc/remastered-modding-manual/SKILL.md (field-manual distillation; vendor source outranks it).

## Premise discipline (cost a wave four dead lanes)

A worker's claim about asset layout is NOT evidence. R0.1 claimed "TD theater tilesets live in a nested MIX" — oracle disproved it after 4 integration lanes died silently chasing the false premise. Before dispatching any lane that DEPENDS on a layout claim: probe it (list archive entries, check CRCs) or dispatch an oracle/hi-effort diagnosis first. Contradiction between evidence files and reality = stop-and-record, never improvise around it.
