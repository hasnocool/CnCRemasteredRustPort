#!/usr/bin/env python3
"""Normalise the ``wol_gsup`` extraction for cpp2rust.

``REDALERT/WOL_GSUP.CPP`` is the WOL game-setup dialog -- and under the shipped
preprocessor definitions it is **not**. The file is 3,499 lines; the whole
dialog class is inside ``#ifdef WOLAPI_INTEGRATION``, which
``REDALERT/RedAlert.vcxproj`` never defines. Measured with the shipped
definitions, the unit's live code is the tail below the ``#endif``: sixteen
lines defining two functions.

* ``bSpecialAftermathScenario`` compares a scenario description against seven
  literal names and answers true on a match.
* ``ScenarioIndex_From_Filename`` has its body ``#if (0)``'d out and answers
  ``-1`` for every input.

So the closure is one external name, ``strcmp``, which the host's ``<string.h>``
provides. The stub exists to say that rather than to supply anything: it
includes ``<string.h>`` and carries the measurement, because re-declaring
``strcmp`` next to the system header is a redeclaration error.

What the pre-pass does:

1. routes the module's own header at ``wol_gsup.h`` and has that header include
   ``wol_gsupstub.h`` (the recipe's K1 step);
2. keeps the shipped ``#ifdef WOLAPI_INTEGRATION`` region **as shipped** -- the
   extraction is the shipped file with its includes routed, not a hand cut of the
   dead region, so a reader can see that the region is off under the shipped
   definitions;
3. asserts the two live functions are present, that the extraction compiles with
   **0 errors** under the shipped definitions, and that its preprocessed live
   lines are the sixteen the measurement reports (measured, not asserted from a
   draft).

Idempotent: every rewrite is guarded and the post state is asserted.

Usage: prepare_wol_gsup.py [DIR]
"""
import os
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = (Path(__file__).resolve().parent.parent / "cpp" / "extracted"
           / "wol_gsup")

SHIPPED_DEFINES = ("TRUE_FALSE_DEFINED", "ENGLISH", "WIN32", "NDEBUG",
                   "_WINDOWS", "_USRDLL", "REDALERT_EXPORTS")

# The two functions the live tail defines.
FUNCTIONS = ("bSpecialAftermathScenario", "ScenarioIndex_From_Filename")

# The seven descriptions the shipped comparison spells, exactly.
DESCRIPTIONS = (
    "Booby Traps (Mega 8 players)",
    "Central Conflict Extreme (Mega 8 players)",
    "Circles of Death (Mega 8 players)",
    "Holy Grounds (Mega 8 players)",
    "Island Wars Extreme (Mega 8 players)",
    "King of the Hills Extreme (Mega 8 players)",
    "The Hills Have Eyes (Mega 8 players)",
)

# Measured: `tools/measure_units.py REDALERT/WOL_GSUP.CPP` reports 16 own live
# lines with the class list empty.
LIVE_LINES = 16


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def run(cmd, root: Path):
    """Run with the locale pinned: clang's line markers name paths, and a
    localized cwd would change them."""
    return subprocess.run(cmd, capture_output=True, text=True,
                          errors="replace", timeout=180, cwd=root,
                          env=dict(os.environ, LC_ALL="C"))
    cmd = ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w"]
    cmd += ["-D" + d for d in SHIPPED_DEFINES]
    cmd += ["-I", str(root), "-isystem", str(root.parent.parent / "win32shim"),
            "-c", "wol_gsup.cpp", "-o", "/tmp/wol_gsup.o"]
    out = run(cmd, root)
    if out.returncode != 0:
        raise SystemExit(
            "prepare_wol_gsup: the extraction does not compile: %s"
            % (out.stderr.strip().splitlines()[0] if out.stderr.strip() else "?"))
    return out.stderr.count("error:")


def compile_errors(root: Path) -> int:
    cmd = ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w"]
    cmd += ["-D" + d for d in SHIPPED_DEFINES]
    cmd += ["-I", str(root), "-isystem", str(root.parent.parent / "win32shim"),
            "-c", "wol_gsup.cpp", "-o", "/tmp/wol_gsup.o"]
    out = run(cmd, root)
    if out.returncode != 0:
        raise SystemExit(
            "prepare_wol_gsup: the extraction does not compile: %s"
            % (out.stderr.strip().splitlines()[0] if out.stderr.strip() else "?"))
    return out.stderr.count("error:")


def live_lines(root: Path) -> int:
    """Own live lines, the measurement protocol's way: `clang -E` line markers."""
    cmd = ["clang++", "-x", "c++", "-std=gnu++14", "-E"]
    cmd += ["-D" + d for d in SHIPPED_DEFINES]
    cmd += ["-I", str(root), "-isystem", str(root.parent.parent / "win32shim")]
    cmd.append("wol_gsup.cpp")
    out = run(cmd, root)
    if out.returncode != 0:
        return -1
    current = None
    count = 0
    for line in out.stdout.splitlines():
        m = re.match(r'^# (\d+) "([^"]*)"', line)
        if m:
            current = m.group(2)
            if current.startswith("./"):
                current = current[2:]
            current = current.replace("\\", "/").rsplit("/", 1)[-1]
            continue
        if current is not None and current.lower() == "wol_gsup.cpp" \
                and line.strip():
            count += 1
    return count


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    if not root.is_dir():
        print("prepare_wol_gsup: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("wol_gsup.cpp", "wol_gsup.h", "wol_gsupstub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_wol_gsup: %s is missing" % (root / name))

    cpp = root / "wol_gsup.cpp"
    header = root / "wol_gsup.h"

    text = cpp.read_text()
    if '#include "wol_gsup.h"' not in text:
        text = '#include "wol_gsup.h"\n' + text
    cpp.write_text(text)

    head = header.read_text()
    if '#include "wol_gsupstub.h"' not in head:
        raise SystemExit(
            "prepare_wol_gsup: wol_gsup.h lost its closure stub include")
    header.write_text(head)

    source = strip_comments(cpp.read_text())

    # The shipped dead region is still there, still guarded by the symbol the
    # shipped build never defines -- that is what makes the live tail visible.
    # It is `#ifdef WOLAPI_INTEGRATION` in the shipped file; matching the
    # opening is enough, and the exact spelling is asserted against the vendor
    # file by the evidence, not by this pre-pass.
    if not re.search(r"#ifdef\s+WOLAPI_INTEGRATION", source):
        raise SystemExit(
            "prepare_wol_gsup: the shipped `#ifdef WOLAPI_INTEGRATION` region "
            "is gone; the extraction is supposed to keep it as shipped")
    if "#endif" not in source:
        raise SystemExit("prepare_wol_gsup: the region's `#endif` is gone")

    # The two live functions and their shapes.
    for fn in FUNCTIONS:
        if not re.search(r"\b%s\s*\(" % fn, source):
            raise SystemExit(
                "prepare_wol_gsup: %r is missing from the source" % fn)
    for description in DESCRIPTIONS:
        if '"%s"' % description not in source:
            raise SystemExit(
                "prepare_wol_gsup: the shipped description %r is missing"
                % description)
    # `ScenarioIndex_From_Filename` returns -1 unconditionally. The shipped
    # source spells `#if (0)//PG`; matching the opening is enough, because the
    # extraction's own header comment also spells the region's name.
    if re.search(r"#if\s*\(\s*0\s*\)", source) is None:
        raise SystemExit(
            "prepare_wol_gsup: the `#if (0)` that disables the filename lookup "
            "is gone")

    after = compile_errors(root)
    if after:
        raise SystemExit(
            "prepare_wol_gsup: %d errors remain after the pre-pass" % after)
    lines = live_lines(root)
    if lines != LIVE_LINES:
        raise SystemExit(
            "prepare_wol_gsup: the live tail is %d lines, but the measurement "
            "reports %d -- the extraction no longer matches the shipped unit"
            % (lines, LIVE_LINES))
    print("prepare_wol_gsup: the shipped `#ifdef WOLAPI_INTEGRATION` region is "
          "kept as shipped and is off under the shipped definitions; %d live "
          "lines, both functions present, %d errors" % (lines, after))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
