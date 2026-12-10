# CnC Remastered Rust Migration — Module Pair Audit

**Date:** 2026-12-10  
**Method:** Script `/tmp/audit_pairs.py` ran against original C++ sources in `CnC_Remastered_Collection/REDALERT` (RA) and `CnC_Remastered_Collection/TIBERIANDAWN` (TD). Machine-readable output: `/tmp/pair_audit.json`. Summary: `/tmp/pair_audit_summary.txt`.

## Pair definitions

### Category A: RA/TD pairs
Base module present as crate on both sides: `cnc_<mod>` (RA) and `cnc_<mod>_td` (TD).  
Example: `cnc_aadata` + `cnc_aadata_td` (mod = `aadata`).

### Category B: _w32 pairs
Base + _w32 variant crates on same side.

**RA side:** `cnc_<mod>` + `cnc_<mod>_w32` both exist in RA crates.  
Example: `cnc_palette` + `cnc_palette_w32` (mod = `palette`).

**TD side:** `cnc_<mod>_td` + `cnc_<mod>_w32_td` both exist in TD crates.  
Example: `cnc_alloc_td` + `cnc_alloc_w32_td` (mod = `alloc`).

**Suffix stripping rules:**
- RA _w32: strip trailing `_w32` (4 chars) to get base crate name.
- TD _w32_td: strip trailing `_w32_td` (7 chars) to get base mod, then append `_td` for TD base crate.
- Double suffixes: `_w32_td` is treated as a single suffix (not `_w32` + `_td` separately). Modules like `regionsz_w32_td` have base mod `regionsz`.

**Overlap:** If a mod falls in both A and B, it is counted in both categories but flagged. In this audit, **no overlap exists** (A ∩ B_RA = ∅, A ∩ B_TD = ∅).

## Comparison method

**Primary comparison:** Original `.CPP` + `.H` files from `CnC_Remastered_Collection/REDALERT` (RA) and `CnC_Remastered_Collection/TIBERIANDAWN` (TD).

For each pair:
- File sets compared (which of .CPP/.H exist on each side)
- SHA256 hashes computed for each file
- Similarity computed on .CPP text using Jaccard index: `similarity = |lines_A ∩ lines_B| / |lines_A ∪ lines_B|`, stated as percentage
- Classification:
  - **Identical:** All paired original files hash-equal AND file sets equal (both sides have same .CPP/.H presence, and hashes match)
  - **Near-identical:** Similarity >= 95% but not identical (files differ but are very similar)
  - **Different:** Similarity < 95% OR file sets differ OR original files missing

**Secondary data** (extracted dirs, generated Rust code) not included in primary verdict; audit focuses on original sources per contract.

## Results summary

| Category | Total pairs | Identical | Near-identical | Different | Both-missing | File-set differ |
|----------|-------------|-----------|----------------|-----------|--------------|-----------------|
| **A: RA/TD** | 178 | 0 | 5 | 145 | 25 | 3 |
| **B_RA: _w32 (RA)** | 1 | 0 | 0 | 0 | 1 | 0 |
| **B_TD: _w32 (TD)** | 1 | 0 | 0 | 0 | 0 | 1 |
| **Total (A+B)** | 180 | 0 | 5 | 145 | 26 | 4 |

**RA/TD split for Category A:** All 178 pairs are RA/TD cross-game pairs by definition.

**Overlap:** 0 modules appear in both A and B categories. Totals reconcile: 178 + 1 + 1 = 180 pair instances, 180 unique mod-category combinations.

## Category A: RA/TD pairs (178 total)

### Near-identical pairs (5)

These 5 pairs have Jaccard similarity >= 95% but are not hash-identical (original files differ but are very similar):

| Mod | Similarity |
|-----|------------|
| field | 97.87% |
| noseqcon | 96.54% |
| packet | 95.5% |
| rawfile | 99.52% |
| seqconn | 98.0% |

All 5 have hashes differ between RA and TD (C++ source differs but line overlap is very high).

### Different pairs (173)
Different umbrella =173

The 173 different pairs break down as follows (umbrella = 173):
- Missing original files: 25
- File-set differ (RA CPP+H, TD CPP only; also similarity <95%): 3 — ini, internet, scenario
- Similarity <95% only (file sets equal, files present): 145

**Reason breakdown:**
- Missing original files: 25
- File-set differ (RA CPP+H, TD CPP only; also similarity <95%): 3 — ini, internet, scenario
- Similarity <95% only (file sets equal, files present): 145
- Both original file sets missing: 25

### Identical pairs (0)

Zero RA/TD pairs are fully hash-identical between REDALERT and TIBERIANDAWN original sources.

## Category B: _w32 pairs

### B_RA: RA _w32 pairs (1 total)

| Mod | Primary crate | _w32 crate | Classification | Reason |
|-----|---------------|------------|----------------|--------|
| palette | cnc_palette | cnc_palette_w32 | Different | Both original file sets missing |

**Identical:** 0  
**Near-identical:** 0  
**Different:** 1

Only `palette` has both base and _w32 crates in RA. Most RA _w32 crates (23 total) lack a corresponding base crate without _w32 suffix (e.g., `cnc_buffer_w32` exists but `cnc_buffer` does not).

### B_TD: TD _w32 pairs (1 total)

| Mod | Primary crate | _w32 crate | Classification | Reason |
|-----|---------------|------------|----------------|--------|
| alloc | cnc_alloc_td | cnc_alloc_w32_td | Different | Second original file set missing |

**Identical:** 0  
**Near-identical:** 0  
**Different:** 1

Only `alloc` has both base TD crate and _w32_td variant. Most TD _w32_td crates (29 total) lack a corresponding base TD crate without _w32 (e.g., `cnc_buffer_w32_td` exists but `cnc_buffer_td` does not).

## Edge cases

### Name mismatches and special modules

**`cnc__diptabl_w32` / `cnc__diptabl_w32_td`**
- Double underscore prefix (`__diptabl` instead of `diptabl`)
- Forms a Category A pair (mod = `_diptabl_w32`)
- Classification: Different (both original file sets missing)
- No base `cnc_diptabl` or `cnc_diptabl_w32` (single underscore) exists

**`cnc_ipx95_ra`**
- RA-only module with `_ra` suffix
- No TD counterpart (`cnc_ipx95_ra_td` does not exist)
- Not in Category A (requires both RA and TD crates)
- Classified as RA by census no-`_td` rule

**`cnc_tcpip_td_td`**
- TD crate with double `_td` suffix
- Base modules: `cnc_tcpip` (RA) and `cnc_tcpip_td` (TD) form a Category A pair
- `cnc_tcpip_td_td` is a separate crate, not part of the A pair
- Empty directory noted in census

**`cnc_lzo1xc` / `cnc_lzo1xd`**
- RA-only modules, no underscore variant of `lzo1x_c`/`lzo1x_d`
- No TD counterparts (`cnc_lzo1xc_td`, `cnc_lzo1xd_td` do not exist)
- Not in Category A

**`cnc_regionsz_w32_td`**
- TD _w32 variant with base mod `regionsz`
- No corresponding `cnc_regionsz_td` base crate exists
- Not in Category B_TD (requires both base and _w32_td)
- Listed as stub in census

**Double suffix handling**
- `_w32_td` treated as single suffix (7 chars: `_w32_td`)
- Stripping `_w32_td` from `cnc_<mod>_w32_td` yields `cnc_<mod>`, then TD base is `cnc_<mod>_td`
- Modules with `_td_td` (e.g., `tcpip_td_td`) are distinct crates, not stripped twice

## Diff reason breakdown

### Category A (178 pairs)
- **Identical:** 0 (0.0%)
- **Different — similarity <95%:** 145 (81.5%)
- **Near-identical (95-99.9%):** 5 (2.8%)
- **Different — both originals missing:** 25 (14.0%)
- **Different — file-set differ:** 3 (1.7%) — ini, internet, scenario

### Category B_RA (1 pair)
- **Different — both originals missing:** 1 (100%)

### Category B_TD (1 pair)
- **Different — file-set differ:** 1 (100%)

**Top diff reasons overall:**
Similarity <95% (files present but different): 145 pairs (81.5% of A)
File set mismatch: 3 pairs (1.7% of A) — ini, internet, scenario
3. Both original file sets missing: 25 pairs (14.0% of A)

## Method and reproducibility

**Script:** `/tmp/audit_pairs.py`  
**Command:** `python3 /tmp/audit_pairs.py`  
**Outputs:**
- `/tmp/pair_audit.json` — machine-readable full results
- `/tmp/pair_audit_summary.txt` — human-readable summary

**Algorithm:**
1. Scan `rust/cnc_*` directories; classify RA (no `_td` suffix) vs TD (`_td` suffix)
2. Category A: intersect RA mods and TD mods (strip `_td` from TD mod names)
3. Category B_RA: find RA crates ending `_w32` where base crate exists in RA
4. Category B_TD: find TD crates ending `_w32_td` where base TD crate exists
5. For each pair, locate original files:
   - Strip `cnc_` prefix from crate name to get mod
   - Strip `_td` suffix if present (original files have no `_td` in name)
   - **RA crate → REDALERT/<MOD>.CPP/.H only** (per-side lookup fix)
   - **TD crate → TIBERIANDAWN/<MOD>.CPP/.H only** (per-side lookup fix)
   - Return (cpp_path, h_path) with None for missing files, or None if neither exists
6. Compare file sets, SHA256 hashes, and Jaccard similarity on .CPP text
7. Classify per thresholds above

**Similarity formula:** `similarity = |lines_A ∩ lines_B| / |lines_A ∪ lines_B|` where lines are sets of unique lines from .CPP files. Stated as percentage (0-100).

**Threshold:** >= 95% = Near-identical, < 95% = Different. Identical requires 100% hash equality.

## Caveats

**Audit only — no merges made.** This report documents pair similarities for Recommendation 2. No crates were merged, renamed, or deleted. No code or tooling was changed.

**Rec1 policy stands:** Keep RA/TD/_w32 crates separate where original source differs. The 5 near-identical A pairs indicate originals are very similar between RA and TD but not byte-identical; crates remain separate per Rec1 (1:1 parity verification takes priority over consolidation).

**Primary vs secondary:** Verdicts based solely on original .CPP/.H files. Extracted directories (`cpp/extracted/`) and generated Rust code (`src/generated.rs`) were not compared in primary classification. Secondary comparison would require separate audit.

**Missing originals:** 25 A pairs lack original files (the `_w32` modules where both originals are absent). The B_RA palette and B_TD alloc pairs also lack original files. These may use alternative naming, be Windows-only implementations, or have originals elsewhere in the collection. Absence of files does not imply crates are valid — only that original-source comparison is not possible under current naming rules.

**Near-identical pairs:** 5 pairs fall in 95-99.9% similarity range. These require manual review for potential consolidation opportunities, but crates remain separate per Rec1.

**Double suffix handling:** `_w32_td` treated as single suffix (7 chars). Stripping `_w32_td` from `cnc_<mod>_w32_td` yields `cnc_<mod>`, then TD base is `cnc_<mod>_td`. Modules with `_td_td` (e.g., `tcpip_td_td`) are distinct crates, not stripped twice.

**Per-side lookup fix:** The script bug was in `get_original_files()` which searched both REDALERT and TIBERIANDAWN for any crate, returning the first hit for both RA and TD crates — causing RA vs TD = same path vs itself → false identical 153. Fixed: RA crate → REDALERT only, TD crate → TIBERIANDAWN only. This correctly produces 0 identical, 5 near-identical A pairs.
