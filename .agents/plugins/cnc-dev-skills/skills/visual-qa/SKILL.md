---
name: visual-qa
description: 'Capture and vision-verify launcher/editor/game windows on the Hyprland host: screenshot_window.sh / render_shot.sh usage, host traps, asset-derived ground-truth diff, vision judgment loop.'
metadata:
    namespace: cnc
---
# Visual QA loop

## Capture
1. Launch the binary first — a screenshot of nothing is not evidence: `cd rust && (cargo run -q -p cnc_launcher -- --screen <name> &)`.
2. Capture: `scripts/screenshot_window.sh [pattern]` (title/class regex; `-l` list; `-a` all; `-o DIR`). Output: `tools/shots/*.png` (gitignored).
3. One-shot render capture (launch + wait + capture + kill): `scripts/render_shot.sh [--game ra|td] <scenario>`.
4. Evidence = PNG path + `identify -format "%wx%h"` size + the matching `hyprctl clients -j` geometry line. Sizes must match exactly.

## Host traps the scripts already handle (do not re-solve)
- `hyprctl dispatch` is lua-shimmed, rejects `focuswindow address:…` → raw IPC socket via socat.
- grim `-o` + `-g` mutually exclusive; global `-g` is physical pixels while Hyprland layout is logical (eDP-1 scale 1.5) → capture whole output, crop with magick.
- egui windows have an EMPTY window class (no app_id) — match by title.

## Verification order (never eye-only)
1. Ground truth 1:1: independently recompute expected pixels from the ORIGINAL asset files via the migrated decoders (theater palette, tile data); diff sampled regions against the screenshot crop.
2. Vision judgment: a vision-capable agent reads the PNG (read decodes images) and judges: terrain cells visible, palette applied, dimensions match the scenario, no invented chrome.
3. Record verdict + artifact paths in `.omo/start-work/ledger.jsonl`.

## 1:1 discipline
Pixels only from original asset data through migrated decoders; cell geometry as the original blits; nearest-neighbor integer scaling; no invented UI chrome over the viewport. Undocumented mapping = report, never invent a value.

## Which archives render today (as of 2026-12-19)
- Renders NOW: TD — plaintext `GENERAL.MIX` (nested via `cnc_mixfile_td::open_nested`), loose TD scenarios (`Data/CNCDATA/TIBERIAN_DAWN/COMMUNITY/SCMC{0,5,6}EA.INI+.BIN`), loose `TEMPERAT.PAL`.
- BLOCKED on Blowfish key lane: RA CD1 archives (`REDALERT.MIX`, `MAIN.MIX`, `EXPAND*.MIX`) — flag `0x0002`, index is ciphertext without the key (verified: index misreads as nonsense counts, entropy ≈7.8; vendor `MIXFILE.CPP:220-225` gates through PKStraw+key; crates pass null key exactly as vendor does without key material). Do not ship an "RA frame" until a PKey/Blowfish lane wires key acquisition into the mixfile crates.
- Ground-truth rule for any vision verdict: recompute expected RGBA from the same asset files via the migrated decoders and diff sampled cells — the screenshot alone never proves 1:1.
