#!/usr/bin/env python3
"""Module pair audit: RA/TD originals and _w32 pairs.

Implements docs/MODULE_PAIR_AUDIT.md definitions exactly:
- Category A: cnc_<mod> + cnc_<mod>_td both exist as crates (mod may end _w32).
- Category B_RA: cnc_<mod> + cnc_<mod>_w32 both exist.
- Category B_TD: cnc_<mod>_td + cnc_<mod>_w32_td both exist.
- Original lookup (case-insensitive): A side files <MOD>.CPP/.H in
  REDALERT (RA) / TIBERIANDAWN (TD), no suffix stripping. B prim side
  <BASE>.CPP/.H, w32 side <BASE>_W32.CPP/.H, same-side directory.
- Classification: both_missing (no files either side) > file_set_differ
  (CPP/H presence differs) > identical (sets equal + SHA256 equal) >
  near_identical (CPP Jaccard >= 0.95) > present_different.
Outputs /tmp/pair_audit.json and /tmp/pair_audit_summary.txt.
"""
import hashlib, json
from collections import Counter
from pathlib import Path

BASE = Path(__file__).resolve().parent.parent
RUST = BASE / "rust"
REDALERT = BASE / "CnC_Remastered_Collection" / "REDALERT"
TIBERIANDAWN = BASE / "CnC_Remastered_Collection" / "TIBERIANDAWN"
_INDEX = {}

def index(d):
    if d not in _INDEX:
        p = Path(d)
        _INDEX[d] = {x.name.lower(): x for x in p.iterdir() if x.is_file()} if p.is_dir() else {}
    return _INDEX[d]

def find(d, stem, ext):
    return index(d).get(f"{stem}.{ext}".lower())

def files_for(d, stem):
    return (find(d, stem, "cpp"), find(d, stem, "h"))

def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest() if p else None

def jaccard(a, b):
    sa, sb = set(a), set(b)
    u = len(sa | sb)
    return len(sa & sb) / u if u else 0.0

def classify(fa, fb):
    """fa, fb: (cpp_path|None, h_path|None) per side. Returns (cls, reason, sim)."""
    ra_cpp, ra_h = fa; td_cpp, td_h = fb
    if not ra_cpp and not ra_h and not td_cpp and not td_h:
        return "both_missing", "Both original file sets missing", None
    if (bool(ra_cpp), bool(ra_h)) != (bool(td_cpp), bool(td_h)):
        return "file_set_differ", "CPP/H presence differs between sides", None
    if not ra_cpp:
        return "file_set_differ", "CPP files missing on one or both sides", None
    if sha(ra_cpp) == sha(td_cpp) and sha(ra_h) == sha(td_h):
        return "identical", "Identical", 1.0
    sim = jaccard(ra_cpp.read_text(errors="ignore").splitlines(),
                  td_cpp.read_text(errors="ignore").splitlines())
    if sim >= 0.95:
        return "near_identical", "Near-identical (similarity >= 95%)", sim
    return "present_different", "Files present but different", sim

def main():
    crates = sorted(p.name for p in RUST.iterdir() if p.is_dir() and p.name.startswith("cnc_"))
    cset = set(crates)
    results = []
    # Category A
    for c in crates:
        if c.endswith("_td"):
            continue
        mod = c[4:]
        if f"cnc_{mod}_td" in cset:
            fa = files_for(REDALERT, mod.upper())
            fb = files_for(TIBERIANDAWN, mod.upper())
            cls, reason, sim = classify(fa, fb)
            results.append({"category": "A", "mod": mod, "ra": c, "td": f"cnc_{mod}_td",
                            "classification": cls, "diff_reason": reason, "similarity": sim})
    # Category B_RA
    for c in crates:
        if c.endswith("_w32") and not c.endswith("_td"):
            base = c[4:-4]
            if f"cnc_{base}" in cset:
                fa = files_for(REDALERT, base.upper())
                fb = files_for(REDALERT, f"{base.upper()}_W32")
                cls, reason, sim = classify(fa, fb)
                results.append({"category": "B_RA", "mod": base, "ra_prim": f"cnc_{base}", "ra_w32": c,
                                "classification": cls, "diff_reason": reason, "similarity": sim})
    # Category B_TD
    for c in crates:
        if c.endswith("_w32_td"):
            base = c[4:-7]
            if f"cnc_{base}_td" in cset:
                fa = files_for(TIBERIANDAWN, base.upper())
                fb = files_for(TIBERIANDAWN, f"{base.upper()}_W32")
                cls, reason, sim = classify(fa, fb)
                results.append({"category": "B_TD", "mod": base, "td_prim": f"cnc_{base}_td", "td_w32": c,
                                "classification": cls, "diff_reason": reason, "similarity": sim})
    counts = {}
    for cat in ["A", "B_RA", "B_TD"]:
        cc = Counter(r["classification"] for r in results if r["category"] == cat)
        counts[cat] = {k: cc.get(k, 0) for k in ["identical", "near_identical", "present_different", "both_missing", "file_set_differ"]}
        counts[cat]["total"] = sum(counts[cat].values())
        counts[cat]["different"] = counts[cat]["present_different"] + counts[cat]["both_missing"] + counts[cat]["file_set_differ"]
    out = {"results": results, "counts": counts}
    Path("/tmp/pair_audit.json").write_text(json.dumps(out, indent=1))
    lines = ["RECOMMENDATION 2 AUDIT: RA vs TD originals and _w32 pairs",
             "Machine-readable output: /tmp/pair_audit.json. Summary: /tmp/pair_audit_summary.txt.", "",
             "Results summary",
             "| Category | Total pairs | Identical | Near-identical | Different | Both-missing | File-set differ |",
             "|----------|-------------|-----------|--------------|-----------|--------------|-----------------|"]
    for cat, label in [("A", "A: RA/TD"), ("B_RA", "B_RA"), ("B_TD", "B_TD")]:
        c = counts[cat]
        lines.append(f"| {label} | {c['total']} | {c['identical']} | {c['near_identical']} | {c['different']} | {c['both_missing']} | {c['file_set_differ']} |")
    tot = {k: sum(counts[c][k] for c in counts) for k in counts["A"]}
    lines.append(f"| Total (A+B) | {tot['total']} | {tot['identical']} | {tot['near_identical']} | {tot['different']} | {tot['both_missing']} | {tot['file_set_differ']} |")
    lines.append("")
    near = [r for r in results if r["classification"] == "near_identical"]
    lines.append(f"Near-identical pairs ({len(near)}):")
    for r in near:
        lines.append(f"| {r['mod']} | {r['similarity']*100:.1f}% |")
    lines.append("")
    bm = sorted(r["mod"] for r in results if r["category"] == "A" and r["classification"] == "both_missing")
    lines.append(f"A both-missing ({len(bm)}): {', '.join(bm)}")
    fs = sorted(r["mod"] for r in results if r["category"] == "A" and r["classification"] == "file_set_differ")
    lines.append(f"A file-set differ ({len(fs)}): {', '.join(fs)}")
    Path("/tmp/pair_audit_summary.txt").write_text("\n".join(lines) + "\n")
    print("\n".join(lines[:10]))

if __name__ == "__main__":
    main()
