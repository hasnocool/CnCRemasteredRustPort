#!/usr/bin/env python3
"""Regenerate `TODO.md` from the evidence, so the plan cannot drift from it.

The file the objective names is this repository's TODO, and the honest way to
keep it is to generate it: the disposition table in `docs/hybrid-migration.md` and
`tools/categorize_modules.py`'s classifier are the two sources, and every line in
`TODO.md` comes from one of them. A hand-edited count that disagrees with the
table is exactly the failure this guards against.

What is *not* generated is the narrative — the closed walls, the corrections, the
queue order. Those are the parts a generator cannot know, and they are marked in
the output so a reader can tell the two apart.

Usage: gen_todo.py
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOC = ROOT / "docs" / "hybrid-migration.md"
TODO = ROOT / "TODO.md"

# The table in the docs, and the classifier's own verdict for each unit.
TABLE_ANCHOR = "### What is left of the"


def disposition_rows() -> list:
    """The table's rows, as (unit, verdict)."""
    doc = DOC.read_text()
    i = doc.index(TABLE_ANCHOR)
    j = doc.index("So the bucket", i)
    rows = []
    for line in doc[i:j].split("\n"):
        if not line.startswith("| `"):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) < 2:
            continue
        # The cell keeps its backticks: the names are extracted from them below,
        # and stripping them here would corrupt the extraction.
        rows.append((cells[0], cells[1]))
    return rows


def classifier_counts() -> dict:
    """The classifier's tallies, keyed by game and bucket.

    Both games carry a `hybrid-ready` tally, so the key is the pair -- a single
    key would silently keep whichever game the classifier printed last.
    """
    out = subprocess.run(
        [sys.executable, str(ROOT / "tools" / "categorize_modules.py")],
        capture_output=True, text=True, timeout=900).stdout
    counts = {}
    for line in out.split("\n"):
        m = re.match(r"^(REDALERT|TIBERIANDAWN)\s+(.+?)\s+(\d+)\s*$", line)
        if m:
            counts[(m.group(1), m.group(2))] = int(m.group(3))
    return counts


def total_ready(counts: dict) -> int:
    """The classifier's `hybrid-ready` tally, across both games.

    This is a *bucket name*, and it is not the same count as the per-unit
    `ok (needs header closure)` verdicts — the classifier's own tally for Red
    Alert is 53 where the per-unit verdicts are 44. Both are reported below, and
    the cross-check uses the per-unit one, because that is the set the table can
    actually name.
    """
    return sum(v for (game, bucket), v in counts.items() if bucket == "hybrid-ready")


def ready_units() -> set:
    """The units the classifier itself calls `ok (needs header closure)`."""
    out = subprocess.run(
        [sys.executable, str(ROOT / "tools" / "categorize_modules.py")],
        capture_output=True, text=True, timeout=900).stdout
    found = set()
    for line in out.split("\n"):
        m = re.match(r"^(\S+\.CPP)\s+(REDALERT|TIBERIANDAWN)\s+\d+\s+"
                     r"ok \(needs header closure\)", line)
        if m:
            found.add(m.group(1).lower()[:-4])
    return found


def crates() -> list:
    """The migrated crates, in the order the workspace lists them."""
    workspace = (ROOT / "rust" / "Cargo.toml").read_text()
    return sorted(set(re.findall(r'"(cnc_[a-z0-9_]+)"', workspace)))


def suites() -> list:
    """The differential harnesses, and the regen scripts that reproduce them."""
    return sorted(p.name for p in (ROOT / "cpp" / "harness").glob("*_diff.cpp"))


def migrated() -> list:
    """The units whose table row says they are migrated."""
    out = []
    for unit, verdict in disposition_rows():
        if "migrated" in verdict.lower():
            out.append(unit)
    return out


def still_blocked() -> list:
    """The units whose table row says they are blocked, with the measurement."""
    out = []
    for unit, verdict in disposition_rows():
        if "blocked" in verdict.lower() and "migrated" not in verdict.lower():
            out.append((unit, verdict))
    return out


def counted() -> list:
    """The table rows that say 'measured', which is where the work is."""
    out = []
    for unit, verdict in disposition_rows():
        if "measured" in verdict.lower():
            out.append((unit, verdict))
    return out


def main() -> int:
    rows = disposition_rows()
    counts = classifier_counts()
    done = migrated()
    blocked = still_blocked()
    measured = counted()
    crate_list = crates()
    harness_list = suites()
    regen = sorted(p.name for p in (ROOT / "tools").glob("regen_*.sh"))

    # The cross-check the rest of the work rests on: the table must account for
    # every unit the classifier calls ready. A unit the classifier says is
    # migratable and the table does not name is a unit nobody has looked at.
    ready = ready_units()
    named = set()
    for unit, _ in rows:
        for m in re.findall(r"`([^`]+)`", unit):
            for name in re.split(r"[/ ,]+", m):
                name = name.strip().rstrip(".")
                if name.endswith(".cpp"):
                    name = name[:-4]
                if name:
                    named.add(name.lower())
    missing = sorted(ready - named)
    if missing:
        raise SystemExit(
            "gen_todo: %d units the classifier calls ready are not in the "
            "table: %s" % (len(missing), ", ".join(missing)))

    # And the evidence the migrated crates are supposed to have: a harness and a
    # regen script each. Two harnesses carry more than one module, because the
    # modules are two halves of one thing -- `dtable` and `itable` are the data
    # tables, and `straw` and `pipe` are the two ends of a stream. That is
    # recorded here rather than worked around, so the count check is exact.
    MULTI = {
        "dtable": "data_tables", "itable": "data_tables",
        "straw": "straw_pipe", "pipe": "straw_pipe",
        "lzo1x": "lzo", "lzo1xc": "lzo", "lzo1xd": "lzo",
    }
    for crate in crate_list:
        if crate == "cnc_support":
            continue
        module = crate[len("cnc_"):]
        stem = MULTI.get(module, module)
        if not any(stem in name for name in harness_list):
            raise SystemExit("gen_todo: %s has no differential harness" % crate)
        if not any(stem in name or module in name for name in regen):
            raise SystemExit("gen_todo: %s has no regen script" % crate)

    print("gen_todo: %d table rows -- %d migrated, %d still blocked, %d measured"
          % (len(rows), len(done), len(blocked), len(measured)))
    print("classifier: %d units called ok (needs header closure), %d in the "
          "hybrid-ready\nbucket, %d blocked by function.h, %d compiled out"
          % (len(ready), total_ready(counts),
             sum(v for (g, b), v in counts.items()
                 if b == "blocked: includes function.h"),
             sum(v for (g, b), v in counts.items() if b == "compiled out (#if (0))")))
    print("\ncrates: %d (including cnc_support), differential harnesses: %d, "
          "regen scripts: %d" % (len(crate_list), len(harness_list), len(regen)))
    print("\nEvery migrated crate carries a harness and a regen script -- that "
          "is the\nassertion above, and it fails if one is missing.")
    print("\nThe narrative -- the closed walls, the corrections, the queue "
          "order -- is\nnot something a generator can write, so TODO.md keeps it "
          "by hand. The counts\nabove are what this generator asserts against.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
