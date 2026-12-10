#!/usr/bin/env python3
"""Regenerate `TODO.md` from the sources of truth, so the plan cannot drift.

The file the objective names is this repository's TODO, and the honest way to
keep it is to generate it. Every number the file carries is either computed
here from its source of truth -- the crate list, the on-disk unit census,
`tools/categorize_modules.py`'s classifier, the reproduce contract's coverage
and the two whole-workspace test runs -- or is narrative a generator cannot
know. The generated numbers are spliced into the file; the narrative is left
exactly as found, so a later hand edit of the prose survives this script.

Every asserted count prints one line, `assert <name>: <value> [ok]`. On drift
the script exits non-zero and names the file, the expected value and the found
value. To tell "the sources moved on, regenerate" from "a hand-edited count,
fail", the script keeps a ledger of the last generated values in an HTML
comment at the end of TODO.md: when the freshly computed values match the
ledger, the file's current numbers are asserted against the sources -- a
mismatch is a hand edit and fails; when they do not, the file is stale and is
regenerated. The counts themselves always come from disk and from the tools,
never from TODO.md's text.

Usage: gen_todo.py
"""
import json
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOC = ROOT / "docs" / "hybrid-migration.md"
TODO = ROOT / "TODO.md"
VENDOR = ROOT / "CnC_Remastered_Collection"
HARNESS_DIR = ROOT / "cpp" / "harness"

# The table in the docs, and the classifier's own verdict for each unit.
TABLE_ANCHOR = "### What is left of the"

# The two whole-workspace test runs. Both profiles are part of the contract
# (a bug only the optimiser has is invisible otherwise), and the generator
# runs them on every invocation: a hand-written test count in TODO.md must
# not survive any other assertion.
TEST_RELEASE = ["cargo", "test", "--release", "--workspace", "--tests",
                "--manifest-path", "rust/Cargo.toml", "--quiet"]
TEST_DEBUG = ["cargo", "test", "--workspace", "--tests",
              "--manifest-path", "rust/Cargo.toml", "--quiet"]

# TODO.md's prose column, and the generated fragments' line budget. The plan's
# later todos reference TODO.md's lines by number, so a generated paragraph
# that wraps to a different number of lines is a failure, not a reflow.
WRAP = 80

# The generated blockquote: what the generator owns, in seven lines, so the
# line numbers the plan references stay where they are.
BLOCKQUOTE = """\
> The counts in this file are generated and asserted: `python3 tools/gen_todo.py`
> regenerates them from the sources of truth — the crate list, the on-disk unit
> census, `tools/categorize_modules.py`'s classifier, the reproduce contract's
> coverage, the two whole-workspace test runs, and the differential harness run
> — and *exits non-zero naming the drift* if a hand-edited count disagrees.
> The narrative — the closed walls, the corrections, the queue order — is what
> a generator cannot write, so it is kept here by hand and marked as such."""

# The status sentence the generator renders into TODO.md. "of the 428" is
# spelled "of 428" nowhere — todo 5's grep must not find the bare phrase.
STATUS_RE = (r"^\*\*Status: (\d+) migrated modules; (\d+) top-level translation "
             r"units \((\d+) Red Alert \+ (\d+) Tiberian Dawn\)\.\*\* (-?\d+) remain\.")
STATUS_ANY_RE = r"^\*\*Status:.*?\*\*\s*(-?\d+) remain\.\s*(.*)$"

# The defined denominator sentence (todo 5). The status paragraph (:7-9) is
# budgeted at three lines and the plan pins TODO.md's line numbers above the
# ledger, so the sentence's home in this file is the end, next to the floating
# ledger comment -- the one place a generated paragraph can grow without
# shifting a referenced line. It is stripped and re-appended exactly like the
# ledger: found by its first line (this anchor), consumed to the end of the
# ">" run. Every current figure below is a census placeholder; the 67 and the
# 9 are history -- the values before todo 7 deleted `REDALERT/ft.cpp`, which
# the disk can no longer yield -- and are literals on purpose.
DENOMINATOR_ANCHOR = "> The denominator"
DENOMINATOR = (
    "The denominator, defined once (todo 5), rendered here from the census: "
    "**%d migrated modules of %d top-level translation units (%d Red Alert + "
    "%d Tiberian Dawn); a further %d shipped units sit in `WIN32LIB/` (%d) or "
    "carry mixed-case names (%d): %d of the WIN32LIB units now have `*_w32` "
    "crates, and of the mixed-case units `MiscAsm` and `DLLInterfaceEditor` "
    "(both games) are migrated, `DLLInterface` (both games) remains a wall, "
    "and `Shape` (both games) is carried by `cnc_shape`** (67 before "
    "todo 7 deleted the stray probe `REDALERT/ft.cpp`, one of the 9 mixed-case "
    "files). The classifier's `glob(\"*.CPP\")` never sees those %d -- they "
    "are the difference between the %d `.cpp` files on disk (any case, any "
    "depth) and the %d top-level `.CPP` units -- and no bucket in this file "
    "counts them in the denominator.")


# Multi-module harness/regen stems. Two harnesses carry more than one module,
# because the modules are two halves of one thing -- `dtable` and `itable` are
# the data tables, and `straw` and `pipe` are the two ends of a stream. The
# `_diptabl_w32` entries are the same kind of aliasing: the crate stem carries
# a leading underscore (`cnc__diptabl_w32`, from `_DIPTABL.CPP`) that the
# harness and regen names (`diptabl_w32_diff.cpp`, `regen_diptabl_w32.sh`)
# do not.
MULTI = {
    "dtable": "data_tables", "itable": "data_tables",
    "straw": "straw_pipe", "pipe": "straw_pipe",
    "lzo1x": "lzo", "lzo1xc": "lzo", "lzo1xd": "lzo",
    "_diptabl_w32": "diptabl_w32", "_diptabl_w32_td": "diptabl_w32_td",
}


def denominator_units(out: str) -> list:
    """(stem, game) for every per-unit classifier row: the 428 denominator."""
    found = []
    for line in out.split("\n"):
        m = re.match(r"^(\S+\.CPP)\s+(REDALERT|TIBERIANDAWN)\s+\d+\s+", line)
        if m:
            found.append((m.group(1).lower()[:-4], m.group(2)))
    return found


def canonical_crate(stem: str, game: str, crate_set: set) -> str:
    """The game-correct crate for a denominator unit, or its bare name.

    Tiberian Dawn twins carry `_td` when that crate exists (the bare crate
    is then the Red Alert twin); the one Red Alert twin with a `_ra` crate
    (`cnc_ipx95_ra`, whose bare name carries the Tiberian Dawn source under
    its older name) wins for Red Alert. Older duplicate crates for the same
    unit (`cnc_ipx95`, `cnc_lzo1xc`) are therefore never double-counted, and
    crates outside the denominator (`*_w32`, mixed-case) never inflate the
    count -- which is what broke the old crates-minus-support definition
    once those crates landed (489 > 428, remain negative).
    """
    if game == "TIBERIANDAWN" and "cnc_%s_td" % stem in crate_set:
        return "cnc_%s_td" % stem
    if game == "REDALERT" and "cnc_%s_ra" % stem in crate_set:
        return "cnc_%s_ra" % stem
    return "cnc_%s" % stem


def is_compiled_out_scaffold(crate: str) -> bool:
    """True iff the crate is a compiled-out scaffold: its lib.rs documents
    compiled-out status and no generated.rs exists (nothing translated --
    the defining trait of a compiled-out scaffold). Live crates merely
    mentioning compiled-out branches fail this test, as do bare scaffolds
    with no marker."""
    lib_rs = ROOT / "rust" / crate / "src" / "lib.rs"
    return (lib_rs.is_file()
            and bool(re.search(r"compiled[ -]out", lib_rs.read_text(),
                               re.IGNORECASE))
            and not (ROOT / "rust" / crate / "src" / "generated.rs").is_file())


def has_harness_and_regen(crate: str, harness_list: list, regen: list) -> bool:
    """The evidence loop's stem rule, shared with the denominator count."""
    module = crate[len("cnc_"):]
    stem = MULTI.get(module, module)
    return (any(stem in name for name in harness_list)
            and any(stem in name or module in name for name in regen))


def denominator_migrated(out: str, crate_list: list,
                         harness_list: list, regen: list) -> int:
    """Denominator units with real migration evidence, counted once each.

    A unit counts iff its game-correct crate exists, is not a compiled-out
    scaffold, carries a generated.rs or a lib.rs with code beyond doc
    comments, and has both a differential harness and a regen script.
    Crates outside the 428 denominator and duplicate-name crates for a
    unit already counted never enter the numerator.
    """
    crate_set = set(crate_list)
    count = 0
    for stem, game in denominator_units(out):
        crate = canonical_crate(stem, game, crate_set)
        if crate not in crate_set or is_compiled_out_scaffold(crate):
            continue
        lib_rs = ROOT / "rust" / crate / "src" / "lib.rs"
        if not lib_rs.is_file():
            continue
        code = [l for l in lib_rs.read_text().split("\n")
                if l.strip() and not l.strip().startswith("//")]
        if not ((ROOT / "rust" / crate / "src" / "generated.rs").is_file()
                or code):
            continue
        if not has_harness_and_regen(crate, harness_list, regen):
            continue
        count += 1
    return count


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


def classifier_output() -> str:
    """One classifier run, shared by every count that reads its verdicts."""
    r = subprocess.run(
        [sys.executable, str(ROOT / "tools" / "categorize_modules.py")],
        capture_output=True, text=True, timeout=900)
    if r.returncode != 0:
        raise SystemExit("gen_todo: categorize_modules.py failed:\n"
                         + (r.stderr or r.stdout)[-2000:])
    return r.stdout


def classifier_counts(out: str) -> dict:
    """The classifier's tallies, keyed by game and bucket.

    Both games carry a `hybrid-ready` tally, so the key is the pair -- a single
    key would silently keep whichever game the classifier printed last.
    """
    counts = {}
    for line in out.split("\n"):
        m = re.match(r"^(REDALERT|TIBERIANDAWN)\s+(.+?)\s+(\d+)\s*$", line)
        if m:
            counts[(m.group(1), m.group(2))] = int(m.group(3))
    return counts


def total_ready(counts: dict) -> int:
    """The classifier's `hybrid-ready` tally, across both games.

    This is a *bucket name*, and it is not the same count as the per-unit
    `ok (needs header closure)` verdicts -- the classifier's own tally for Red
    Alert is 53 where the per-unit verdicts are 44. Both are reported below, and
    the cross-check uses the per-unit one, because that is the set the table can
    actually name.
    """
    return sum(v for (game, bucket), v in counts.items() if bucket == "hybrid-ready")


def ready_units(out: str) -> set:
    """The units the classifier itself calls `ok (needs header closure)`."""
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
    return sorted(p.name for p in HARNESS_DIR.glob("*_diff.cpp"))


def regen_scripts() -> list:
    return sorted(p.name for p in (ROOT / "tools").glob("regen_*.sh"))


def unit_census() -> dict:
    """The on-disk translation-unit census, by the categories the docs use.

    The classifier's glob is `*.CPP` (exact case, top level per game) -- that is
    the 428. Also on disk, and seen by no bucket: `WIN32LIB/` (58) and the
    mixed-case top-level names. The mixed-case count follows the disk: 9 while
    the stray probe `REDALERT/ft.cpp` existed, 8 after todo 7 deleted it
    (never-seen 67 then, 66 now) -- the generator follows the disk, and the 67
    and 9 survive only as history, in the denominator sentence below.
    """
    def cpp(path):
        return [p for p in Path(path).iterdir() if p.suffix == ".CPP"]

    def anycpp(path):
        return [p for p in Path(path).iterdir() if p.suffix.lower() == ".cpp"]

    ra = len(cpp(VENDOR / "REDALERT"))
    td = len(cpp(VENDOR / "TIBERIANDAWN"))
    win32 = len(anycpp(VENDOR / "REDALERT" / "WIN32LIB")) \
        + len(anycpp(VENDOR / "TIBERIANDAWN" / "WIN32LIB"))
    mixed = len([p for p in anycpp(VENDOR / "REDALERT") + anycpp(VENDOR / "TIBERIANDAWN")
                 if p.suffix == ".cpp"])
    on_disk = sum(len(anycpp(dirpath)) for dirpath, _, _ in os.walk(VENDOR)
                  if Path(dirpath).name != ".git")
    return {"red-alert": ra, "tiberian-dawn": td, "win32lib": win32,
            "mixed-case": mixed, "on-disk": on_disk,
            "top-level-units": ra + td, "never-seen": on_disk - ra - td}


def coverage() -> tuple:
    """The reproduce contract's coverage, reusing reproduce_all.sh:74-86's rule.

    The script's own check is: every checked-in `rust/cnc_*/src/generated.rs`
    must have been laid hands on by at least one regen script -- the hole the
    snapshot loop closed was a script whose module name was not its output's
    crate. The generator answers the same question from the scripts' own text:
    the set of `generated.rs` paths the scripts actually write, against the set
    checked in. Byte identity is reproduce_all.sh's job; *reach* is asserted
    here, because a translation no script writes is outside the contract
    entirely and the contract's own run is the only thing that would say so.
    """
    total = sorted(p.relative_to(ROOT).as_posix()
                   for p in ROOT.glob("rust/cnc_*/src/generated.rs"))
    written = set()
    for name in regen_scripts():
        text = (ROOT / "tools" / name).read_text()
        written |= set(re.findall(r"rust/cnc_[A-Za-z0-9_]+/src/generated\.rs", text))
    return written, total


def cargo_passed(cmd: list) -> tuple:
    """Run one whole-workspace test profile; return (passed, failed).

    A cargo failure is an assertion failure carrying cargo's output, never a
    silent pass: the test count is the assertion's input.
    """
    env = dict(os.environ)
    env["PATH"] = os.path.join(Path.home(), ".cargo", "bin") + os.pathsep + env["PATH"]
    try:
        r = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True,
                           timeout=3600, env=env)
    except subprocess.TimeoutExpired:
        raise SystemExit("gen_todo: `%s` timed out after 3600s"
                         % " ".join(cmd))
    except OSError as e:
        raise SystemExit("gen_todo: could not run cargo: %s" % e)
    out = (r.stdout or "") + (r.stderr or "")
    if r.returncode != 0:
        raise SystemExit("gen_todo: `%s` failed (exit %d) -- the tests are the "
                         "assertion's input, so this is a failure, not a skip:\n%s"
                         % (" ".join(cmd), r.returncode,
                            "\n".join(out.split("\n")[-30:])))
    results = re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed", out)
    if not results:
        raise SystemExit("gen_todo: `%s` printed no `test result:` lines -- "
                         "cannot assert the passed total:\n%s"
                         % (" ".join(cmd), "\n".join(out.split("\n")[-30:])))
    return (sum(int(a) for a, _ in results), sum(int(b) for _, b in results))


def ok(name: str, value) -> None:
    print("assert %s: %s [ok]" % (name, value))


def drift(where: str, expected, found) -> None:
    sys.stderr.write("gen_todo: drift in %s: expected %s, found %s\n"
                     % (where, expected, found))
    raise SystemExit(1)


def wrap(text: str, width: int = WRAP) -> list:
    """Greedy word-wrap, for the generated paragraphs."""
    out, line = [], ""
    for word in text.split():
        if line and len(line) + 1 + len(word) > width:
            out.append(line)
            line = word
        else:
            line = word if not line else line + " " + word
    if line:
        out.append(line)
    return out


def read_ledger(text: str):
    """The last generated values, from the comment at the end of TODO.md."""
    m = re.search(r"<!-- gen_todo ledger (\{.*\}) -->", text)
    if not m:
        return None
    try:
        return json.loads(m.group(1))
    except ValueError:
        return None


def ledger_cheap(ledger):
    """Everything but the test counts -- the part that can fail fast."""
    if ledger is None:
        return None
    return {k: v for k, v in ledger.items() if not k.startswith("test-")}


def harness_counts(log: Path, tool: Path) -> dict:
    """The whole-workspace differential run's totals, counted from its log.

    `cpp/harness/run.sh` now prints the line `TODO.md`'s harness row quotes
    (todo 9), and the counting rules are one shell tool, `tools/
    harness_summary.sh`, that reads a log. The row is spliced from the same
    counter, so the row cannot drift from the run: a hand-edited checks total
    fails this script exactly like every other count in the file.

    The totals are not derivable from the suites' sources -- a check count is a
    runtime value a single suite's binary produces -- so the row's numbers come
    from the run's own log, which the caller captures once and hands here.
    """
    r = subprocess.run(["bash", str(tool)], stdin=open(log, "rb"),
                       capture_output=True, text=True, timeout=900)
    line = ""
    for candidate in r.stdout.split("\n"):
        if candidate.startswith("==> "):
            line = candidate
    m = re.match(r"^==> (\d+) of (\d+) suites at 0, (\d+) checks$", line)
    if not m:
        raise SystemExit("gen_todo: %s printed no summary line on %s:\n%s%s"
                         % (tool.name, log, r.stdout, r.stderr))
    return {"trailers": int(m.group(1)), "suites": int(m.group(2)),
            "checks": int(m.group(3)),
            "failures": r.stderr and int(
                re.search(r"(\d+) failures", r.stderr).group(1)) or 0}


def main() -> int:
    rows = disposition_rows()
    cls_out = classifier_output()
    counts = classifier_counts(cls_out)
    ready = ready_units(cls_out)
    done = migrated(rows)
    blocked = still_blocked(rows)
    measured = counted(rows)
    crate_list = crates()
    harness_list = suites()
    regen = regen_scripts()

    # The whole-workspace differential run, run once, and its log kept for the
    # counting pass below. It is the third contract, so it runs here exactly
    # like the two cargo profiles do -- and it is the last slow thing, after
    # the cheap assertions, so a drift in them fails without paying for it.
    run_sh = ROOT / "cpp" / "harness" / "run.sh"
    summary_tool = ROOT / "tools" / "harness_summary.sh"
    with tempfile.TemporaryDirectory(prefix="gen_todo-") as tmp:
        harness_log = Path(tmp) / "harness.log"
        r = subprocess.run(["bash", str(run_sh)], cwd=ROOT, capture_output=True,
                           text=True, timeout=7200)
        harness_log.write_text(r.stdout + r.stderr)
        if r.returncode != 0:
            raise SystemExit("gen_todo: cpp/harness/run.sh failed (exit %d) -- "
                             "the differential run is an assertion's input, so "
                             "this is a failure, not a skip:\n%s"
                             % (r.returncode,
                                "\n".join((r.stdout + r.stderr).split("\n")[-30:])))
        hc = harness_counts(harness_log, summary_tool)

    cen = unit_census()
    written, total = coverage()
    uncovered = sorted(set(total) - written)
    stale_paths = sorted(written - set(total))
    if uncovered or stale_paths:
        raise SystemExit(
            "gen_todo: the reproduce contract's coverage is %d of %d -- a "
            "checked-in translation no regen script writes is outside the "
            "contract entirely (uncovered: %s; writing a path that does not "
            "exist: %s)" % (len(written), len(total),
                            ", ".join(uncovered) or "none",
                            ", ".join(stale_paths) or "none"))

    # Migrated modules are denominator units with real migration evidence
    # (see denominator_migrated), not workspace crates minus cnc_support:
    # crates outside the denominator (WIN32LIB `*_w32`, mixed-case) and
    # duplicate-name crates pushed the old definition past 428.
    modules = denominator_migrated(cls_out, crate_list, harness_list, regen)
    fn_h = sum(v for (g, b), v in counts.items() if b == "blocked: includes function.h")
    comp_out = sum(v for (g, b), v in counts.items() if b == "compiled out (#if (0))")
    tally_sum = sum(counts.values())
    remain = cen["top-level-units"] - modules

    # ---- the source-side assertions. Every asserted count prints one line. ----
    if ra_td_win_mixed(cen) != cen["on-disk"]:
        raise SystemExit("gen_todo: the census does not reconcile: %d + %d + %d "
                         "+ %d != %d on disk" % (cen["red-alert"], cen["tiberian-dawn"],
                                                 cen["win32lib"], cen["mixed-case"],
                                                 cen["on-disk"]))
    if tally_sum != cen["top-level-units"]:
        raise SystemExit("gen_todo: the classifier tallied %d rows but the "
                         "denominator is %d" % (tally_sum, cen["top-level-units"]))

    ok("crates (including cnc_support)", len(crate_list))
    ok("migrated-modules (denominator units with real migration evidence)", modules)
    ok("regen-scripts", len(regen))
    ok("differential-harnesses", len(harness_list))
    ok("coverage (regen scripts write every checked-in translation)",
       "%d of %d" % (len(written), len(total)))
    ok("classifier-rows", tally_sum)
    for bucket in sorted({b for (_, b) in counts}):
        ra_v = counts.get(("REDALERT", bucket), 0)
        td_v = counts.get(("TIBERIANDAWN", bucket), 0)
        ok("verdict %s" % bucket,
           "%d (REDALERT %d + TIBERIANDAWN %d)" % (ra_v + td_v, ra_v, td_v))
    ok("ready-units (per-row ok-needs-header-closure)", len(ready))
    ok("top-level-units (.CPP)", "%d (REDALERT %d + TIBERIANDAWN %d)"
       % (cen["top-level-units"], cen["red-alert"], cen["tiberian-dawn"]))
    ok("win32lib-units", cen["win32lib"])
    ok("mixed-case-units", cen["mixed-case"])
    ok("on-disk-units", cen["on-disk"])
    ok("never-seen-by-the-classifier-glob", cen["never-seen"])
    ok("remain (top-level minus migrated modules)", remain)
    ok("harness-suites", hc["suites"])
    ok("harness-checks", hc["checks"])
    ok("harness-failures", hc["failures"])

    # The cross-check the rest of the work rests on: the table must account for
    # every unit the classifier calls ready. A unit the classifier says is
    # migratable and the table does not name is a unit nobody has looked at.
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
    for crate in crate_list:
        if crate == "cnc_support":
            continue
        # Compiled-out units (whole unit under never-defined guards) are
        # tally-only in TODO.md by convention; a harness for dead code
        # would fabricate evidence. Skip both asserts for scaffolds only
        # (see is_compiled_out_scaffold).
        if is_compiled_out_scaffold(crate):
            continue
        module = crate[len("cnc_"):]
        stem = MULTI.get(module, module)
        if not any(stem in name for name in harness_list):
            raise SystemExit("gen_todo: %s has no differential harness" % crate)
        if not any(stem in name or module in name for name in regen):
            raise SystemExit("gen_todo: %s has no regen script" % crate)

    # ---- the ledger, and the file-side assertions -------------------------
    old_text = TODO.read_text()
    full_ledger = read_ledger(old_text)
    ledger = ledger_cheap(full_ledger)
    computed = {"crates": len(crate_list), "migrated-modules": modules,
                "regen-scripts": len(regen), "differential-harnesses": len(harness_list),
                "classifier-rows": tally_sum, "ready-units": len(ready),
                "top-level-units": cen["top-level-units"],
                "red-alert": cen["red-alert"], "tiberian-dawn": cen["tiberian-dawn"],
                "win32lib": cen["win32lib"], "mixed-case": cen["mixed-case"],
                "on-disk": cen["on-disk"], "never-seen": cen["never-seen"],
                "remain": remain, "coverage": len(total),
                "harness-suites": hc["suites"], "harness-checks": hc["checks"],
                "harness-failures": hc["failures"]}
    generated = {}          # fresh values for the spliced fragments
    stale_file = ledger != {k: v for k, v in computed.items()}

    todo_lines = old_text.split("\n")
    # The ledger comment is machine state, not content: it is stripped here and
    # a fresh one is appended at the end, so it cannot accumulate or shift a
    # line the plan references.
    todo_lines = [l for l in todo_lines if not l.startswith("<!-- gen_todo ledger")]

    def find_line(pattern, what):
        for i, line in enumerate(todo_lines):
            if re.search(pattern, line):
                return i
        raise SystemExit("gen_todo: TODO.md is missing %s -- the file is damaged "
                         "beyond splicing; restore it and re-run" % what)

    # The status paragraph (:7-9): three generated lines, so the lines the plan
    # references stay put. The narrative after the bold status sentence is the
    # file's own and is carried through.
    i = find_line(r"^\*\*Status:", "the status paragraph")
    j = next(k for k in range(i, len(todo_lines)) if not todo_lines[k].strip())
    joined = " ".join(todo_lines[i:j])
    m = re.match(STATUS_ANY_RE, joined)
    if not m:
        raise SystemExit("gen_todo: TODO.md's status paragraph (%d) does not "
                         "parse -- restore the file and re-run" % (i + 1))
    prose = m.group(2)
    prefix = ("**Status: %d migrated modules; %d top-level translation units "
              "(%d Red Alert + %d Tiberian Dawn).** %d remain."
              % (modules, cen["top-level-units"], cen["red-alert"],
                 cen["tiberian-dawn"], remain))
    para = wrap(prefix + " " + prose)
    if len(para) != 3:
        raise SystemExit("gen_todo: the status paragraph wraps to %d lines (want "
                         "3) -- TODO.md's line roles must not shift" % len(para))
    if not stale_file:
        m = re.match(STATUS_RE, joined)
        if not m:
            drift("TODO.md:%d (status sentence)" % (i + 1),
                  "the generated sentence", "hand-written prose")
        for name, exp, found in (("migrated modules", modules, int(m.group(1))),
                                 ("top-level translation units",
                                  cen["top-level-units"], int(m.group(2))),
                                 ("Red Alert units", cen["red-alert"], int(m.group(3))),
                                 ("Tiberian Dawn units", cen["tiberian-dawn"],
                                  int(m.group(4))),
                                 ("remain", remain, int(m.group(5)))):
            if found != exp:
                drift("TODO.md:%d (%s)" % (i + 1, name), exp, found)
    todo_lines[i:j] = para

    # The blockquote (:11-17): the generator's self-description, verbatim.
    i = find_line(r"^> The counts in this file are", "the counts blockquote")
    j = i
    while j < len(todo_lines) and todo_lines[j].startswith(">"):
        j += 1
    if not stale_file and "\n".join(todo_lines[i:j]) != BLOCKQUOTE:
        drift("TODO.md:%d (the counts blockquote)" % (i + 1),
              "the generated blockquote", "hand-written prose")
    todo_lines[i:j] = BLOCKQUOTE.split("\n")

    # The contracts table: the regen count and coverage are generated, the
    # comparisons middle is reproduce_all.sh's own output and stays until todo 9
    # (drift row J) makes it generated.
    i = find_line(r"^\| `tools/reproduce_all\.sh` \|", "the reproduce contract row")
    m = re.match(r"^\| `tools/reproduce_all\.sh` \| \*\*(\d+) scripts, (.*?) — all "
                 r"(\d+) checked-in translations covered\*\* \|$", todo_lines[i])
    if not m:
        raise SystemExit("gen_todo: TODO.md:%d (the reproduce row) does not parse"
                         % (i + 1))
    if not stale_file:
        if int(m.group(1)) != len(regen):
            drift("TODO.md:%d (regen scripts)" % (i + 1), len(regen), int(m.group(1)))
        if int(m.group(3)) != len(total):
            drift("TODO.md:%d (covered translations)" % (i + 1), len(total),
                  int(m.group(3)))
    todo_lines[i] = ("| `tools/reproduce_all.sh` | **%d scripts, %s — all %d "
                     "checked-in translations covered** |"
                     % (len(regen), m.group(2), len(total)))

    # The two whole-workspace test runs: the long poles. The generator runs
    # them on every invocation and asserts their `passed` totals.
    release_passed, release_failed = cargo_passed(TEST_RELEASE)
    debug_passed, debug_failed = cargo_passed(TEST_DEBUG)
    ok("cargo-test-release-passed", release_passed)
    ok("cargo-test-release-failed", release_failed)
    ok("cargo-test-debug-passed", debug_passed)
    ok("cargo-test-debug-failed", debug_failed)
    if release_failed or debug_failed:
        raise SystemExit("gen_todo: the workspace tests are not green "
                         "(release %d failed, debug %d failed)"
                         % (release_failed, debug_failed))
    test_match = (full_ledger is not None and not stale_file
                  and full_ledger.get("test-release-passed") == release_passed
                  and full_ledger.get("test-debug-passed") == debug_passed)

    for pattern, what, passed, failed in (
            (r"^\| `cargo test --release --workspace --tests` \|", "the release test row",
             release_passed, release_failed),
            (r"^\| `cargo test --workspace --tests` \|", "the debug test row",
             debug_passed, debug_failed)):
        i = find_line(pattern, what)
        m = re.match(r"^\| `cargo test [^`]+` \| \*\*(\d+) passed, (\d+) failed\*\* \|$",
                     todo_lines[i])
        if not m:
            raise SystemExit("gen_todo: TODO.md:%d (%s) does not parse" % (i + 1, what))
        if test_match and (int(m.group(1)) != passed or int(m.group(2)) != failed):
            drift("TODO.md:%d (%s)" % (i + 1, what),
                  "%d passed, %d failed" % (passed, failed),
                  "%s passed, %s failed" % (m.group(1), m.group(2)))
        todo_lines[i] = re.sub(r"\*\*\d+ passed, \d+ failed\*\*",
                               "**%d passed, %d failed**" % (passed, failed),
                               todo_lines[i])

    # The harness row: the suite count, the checks total and the failures are
    # all generated. The row used to be typed by hand -- the 7,508,353 was
    # prose, and the only way the row could be right was that someone rebuilt
    # and re-counted by hand. Now the generator runs the harness and asserts the
    # row against the line it prints (todo 9).
    i = find_line(r"^\| `cpp/harness/run\.sh` \|", "the harness row")
    m = re.match(r"^\| `cpp/harness/run\.sh` \| \*\*(\d[\d,]*) checks, (\d+) failures "
                 r"— (\d+) of (\d+) suites at 0\*\* \|$", todo_lines[i])
    if not m:
        raise SystemExit("gen_todo: TODO.md:%d (the harness row) does not parse"
                         % (i + 1))
    if not stale_file:
        if int(m.group(3)) != hc["suites"]:
            drift("TODO.md:%d (harness suites)" % (i + 1), hc["suites"],
                  int(m.group(3)))
        if int(m.group(4)) != hc["suites"]:
            drift("TODO.md:%d (harness suites)" % (i + 1), hc["suites"],
                  int(m.group(4)))
        if int(m.group(2)) != hc["failures"]:
            drift("TODO.md:%d (harness failures)" % (i + 1), hc["failures"],
                  int(m.group(2)))
        if int(m.group(1).replace(",", "")) != hc["checks"]:
            drift("TODO.md:%d (harness checks)" % (i + 1), hc["checks"],
                  int(m.group(1).replace(",", "")))
    todo_lines[i] = ("| `cpp/harness/run.sh` | **%s checks, %d failures — %d of %d "
                     "suites at 0** |"
                     % ("{:,}".format(hc["checks"]), hc["failures"],
                        hc["suites"], hc["suites"]))

    # The two classifier counts the narrative names, and the remain they share.
    i = find_line(r"^\* \*\*\d+ compiled-out units\*\*", "the compiled-out bullet")
    m = re.match(r"^\* \*\*(\d+) compiled-out units\*\*", todo_lines[i])
    if not stale_file and int(m.group(1)) != comp_out:
        drift("TODO.md:%d (compiled-out units)" % (i + 1), comp_out, int(m.group(1)))
    todo_lines[i] = re.sub(r"\*\*\d+ compiled-out units\*\*",
                           "**%d compiled-out units**" % comp_out, todo_lines[i])

    i = find_line(r"^\* \*\*The object model itself\*\*", "the object-model bullet")
    m = re.search(r"(\d+) units reach `function\.h`", todo_lines[i])
    if not m:
        raise SystemExit("gen_todo: TODO.md:%d does not name the function.h count"
                         % (i + 1))
    if not stale_file and int(m.group(1)) != fn_h:
        drift("TODO.md:%d (function.h units)" % (i + 1), fn_h, int(m.group(1)))
    todo_lines[i] = todo_lines[i].replace("%d units reach `function.h`" % int(m.group(1)),
                                          "%d units reach `function.h`" % fn_h)

    i = find_line(r"bulk of the -?\d+ that remain", "the remain fragment")
    m = re.search(r"bulk of the (-?\d+) that remain", todo_lines[i])
    if not stale_file and int(m.group(1)) != remain:
        drift("TODO.md:%d (remain)" % (i + 1), remain, int(m.group(1)))
    todo_lines[i] = todo_lines[i].replace("bulk of the %d that remain" % int(m.group(1)),
                                          "bulk of the %d that remain" % remain)
    # ---- the denominator sentence (todo 5) ----------------------------------
    # Find existing denominator anchor or append before ledger
    i = None
    for idx, line in enumerate(todo_lines):
        if line.strip().startswith(DENOMINATOR_ANCHOR):
            i = idx
            break

    denom = DENOMINATOR % (
        modules,                          # migrated modules
        cen["top-level-units"],           # top-level translation units
        cen["red-alert"],                 # Red Alert
        cen["tiberian-dawn"],             # Tiberian Dawn
        cen["win32lib"] + cen["mixed-case"],  # shipped units (WIN32LIB + mixed-case)
        cen["win32lib"],                  # WIN32LIB
        cen["mixed-case"],                # mixed-case
        sum(1 for c in crate_list if "_w32" in c),  # WIN32LIB units with crates
        cen["never-seen"],                # never-seen count
        cen["on-disk"],                   # on-disk files
        cen["top-level-units"],           # top-level .CPP units
    )
    denom_lines = wrap(denom)

    if i is not None:
        # Replace existing denominator block
        j = i
        while j < len(todo_lines) and todo_lines[j].startswith(">"):
            j += 1
        todo_lines[i:j] = ["> " + l for l in denom_lines]
    else:
        # Append before ledger
        todo_lines.extend([""] + ["> " + l for l in denom_lines] + [""])

    # ---- assert prose counts in README.md -----------------------------------
    readme_path = ROOT / "README.md"
    readme_text = readme_path.read_text()
    readme_lines = readme_text.split("\n")
    readme_joined = "\n".join(readme_lines)

    # Prose counts that must match in README.md
    readme_assertions = [
        (r"cnc_support.*?plus (\d+) migrated modules", modules, "README.md migrated modules"),
        (r"\*\*(\d+) migrated modules of (\d+)", modules, "README.md migrated modules (denominator)"),
        (r"top-level translation units \((\d+) Red Alert \+ (\d+) Tiberian Dawn\)", cen["red-alert"], "README.md Red Alert units"),
        (r"top-level translation units \(\d+ Red Alert \+ (\d+) Tiberian Dawn\)", cen["tiberian-dawn"], "README.md Tiberian Dawn units"),
    ]
    for pattern, expected, desc in readme_assertions:
        found = None
        m = re.search(pattern, readme_joined)
        if m:
            found = int(m.group(1))
        if found is None:
            raise SystemExit("gen_todo: %s: pattern %r not found" % (desc, pattern))
        if found != expected:
            drift("%s" % desc, expected, found)

    # Prose counts that must match in docs/hybrid-migration.md
    doc_text = DOC.read_text()
    doc_lines = doc_text.split("\n")
    doc_joined = "\n".join(doc_lines)
    doc_assertions = [
        (r"\*\*(\d+)\s+migrated modules of (\d+) top-level translation units", modules, "hybrid-migration.md migrated modules"),
        (r"= (\d+) top-level \`\.CPP\` translation units", cen["top-level-units"], "hybrid-migration.md top-level units (decomposition)"),
        (r"(\d+) top-level \`\.CPP\` translation units \+", cen["top-level-units"], "hybrid-migration.md top-level units (decomp alt)"),
        (r"\((\d+) Red Alert \+ (\d+)\s+Tiberian Dawn\); a further", cen["red-alert"], "hybrid-migration.md Red Alert (decomp)"),
        (r"Red Alert \+ (\d+)\s+Tiberian Dawn\); a further", cen["tiberian-dawn"], "hybrid-migration.md TD (decomp)"),
    ]
    for pattern, expected, desc in doc_assertions:
        found = None
        m = re.search(pattern, doc_joined)
        if m:
            found = int(m.group(1))
        if found is None:
            raise SystemExit("gen_todo: %s: pattern %r not found" % (desc, pattern))
        if found != expected:
            drift("%s" % desc, expected, found)

    # ---- regenerate, with the ledger --------------------------------------
    new_ledger = dict(computed)
    new_ledger.update({"test-release-passed": release_passed,
                       "test-debug-passed": debug_passed})
    marker = "<!-- gen_todo ledger %s -->" % json.dumps(new_ledger, sort_keys=True)
    new_text = ("\n".join(todo_lines).rstrip("\n") + "\n\n" + marker + "\n")
    if new_text != old_text:
        TODO.write_text(new_text)
        print("\nTODO.md: regenerated from the sources of truth "
              "(%d lines)" % len(new_text.split("\n")))
    else:
        print("\nTODO.md: already byte-identical to the generated state")

    print("\ngen_todo: %d table rows -- %d migrated, %d still blocked, %d measured"
          % (len(rows), len(done), len(blocked), len(measured)))
    print("classifier: %d units called ok (needs header closure), %d in the "
          "hybrid-ready\nbucket, %d blocked by function.h, %d compiled out"
          % (len(ready), total_ready(counts), fn_h, comp_out))

    print("\ncrates: %d (including cnc_support), differential harnesses: %d, "
          "regen scripts: %d" % (len(crate_list), len(harness_list), len(regen)))
    print("\nEvery migrated crate carries a harness and a regen script -- that "
          "is the assertion above, and it fails if one is missing. The two "
          "whole-workspace\ntest runs ran inside this invocation; their passed "
          "totals are asserted\nagainst TODO.md's contract rows.")
    print("\nThe narrative -- the closed walls, the corrections, the queue "
          "order -- is\nnot something a generator can write, so TODO.md keeps it "
          "by hand. The counts\nabove are what this generator asserts against.")
    return 0


def ra_td_win_mixed(cen: dict) -> int:
    return (cen["red-alert"] + cen["tiberian-dawn"] + cen["win32lib"]
            + cen["mixed-case"])


def migrated(rows) -> list:
    """The units whose table row says they are migrated."""
    out = []
    for unit, verdict in rows:
        if "migrated" in verdict.lower():
            out.append(unit)
    return out


def still_blocked(rows) -> list:
    """The units whose table row says they are blocked, with the measurement."""
    out = []
    for unit, verdict in rows:
        if "blocked" in verdict.lower() and "migrated" not in verdict.lower():
            out.append((unit, verdict))
    return out


def counted(rows) -> list:
    """The table rows that say 'measured', which is where the work is."""
    out = []
    for unit, verdict in rows:
        if "measured" in verdict.lower():
            out.append((unit, verdict))
    return out


if __name__ == "__main__":
    raise SystemExit(main())