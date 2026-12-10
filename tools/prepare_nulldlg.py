#!/usr/bin/env python3
"""Normalise the ``nulldlg`` extraction for cpp2rust.

``REDALERT/NULLDLG.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured with ``tools/measure_units.py`` under both
the protocol defines and ``--defines shipped``: the unit is **1 own live
line** --

    GameType Select_Serial_Dialog(void) { return GAME_NORMAL; }

Everything else in the shipped file (7835 lines total) sits inside
``#if (0)//PG`` at line 58 through the closing ``#endif`` at end of file and
is compiled out of every build. The extraction keeps those bytes verbatim;
the pre-pass never resurrects them. ``clang -E`` excludes them, so cpp2rust
only ever sees the one live function plus the closure stub.

What the pre-pass does:

1. routes ``function.h`` at ``nulldlgstub.h``, which spells ``GameType``
   (``SESSION.H``'s ``GameEnum``, verbatim) -- the only external name the
   live line reaches, besides ``GAME_NORMAL`` itself;
2. asserts the extraction's shape (line/byte counts of the verbatim shipped
   file modulo the one include line), that the ``#if (0)`` block survives,
   that the live function is present verbatim, and that the preprocessed
   output reaches ``Select_Serial_Dialog``/``GAME_NORMAL``/``GameType``
   while reaching none of the dead bodies' entry points.

Idempotent: it rewrites the checked-in extraction in place and asserts that
no ``function.h`` include survives in live code.

Usage: prepare_nulldlg.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "nulldlg"

STUB = '#include "nulldlgstub.h"'
UMBRELLA = '#include "function.h"'

# The verbatim shipped unit, before the one-line include routing below.
SHIPPED_LINES = 7835  # logical lines; 7834 newlines, no trailing newline
SHIPPED_BYTES = 259007

# Names the live line reaches (closure), and dead entry points that must
# never reach the preprocessed output (they live inside `#if (0)`).
SUPPLIED = {"GameType": "SESSION.H", "GAME_NORMAL": "SESSION.H"}
DEAD = ("Init_Null_Modem", "Phone_Dialog", "Com_Scenario_Dialog",
        "Destroy_Null_Connection", "Test_Null_Modem", "Shutdown_Modem")
LIVE_FUNCTION = "GameType Select_Serial_Dialog(void) { return GAME_NORMAL; }"


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def preprocess(path: Path) -> str:
    """What the compiler sees, which is the only way to know the closure."""
    out = subprocess.run(
        ["clang", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", str(path)],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_nulldlg: clang -E failed: %s"
                         % out.stderr.splitlines()[:3])
    return out.stdout


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_nulldlg: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("nulldlg.cpp", "nulldlgstub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_nulldlg: %s is missing" % (root / name))

    cpp = root / "nulldlg.cpp"
    # Shipped file carries latin-1 bytes in dead comments; latin-1 decode
    # keeps reads/writes byte-preserving.
    raw = cpp.read_bytes()
    text = raw.decode("latin-1")
    lines = text.count("\n") + (0 if text.endswith("\n") else 1)
    routed = STUB in text
    expected_bytes = SHIPPED_BYTES + (len(STUB) - len(UMBRELLA) if routed else 0)
    if lines != SHIPPED_LINES:
        raise SystemExit(
            "prepare_nulldlg: extraction has %d lines, shipped unit has %d; "
            "the verbatim copy no longer matches REDALERT/NULLDLG.CPP"
            % (lines, SHIPPED_LINES))
    if len(raw) not in (SHIPPED_BYTES, expected_bytes):
        raise SystemExit(
            "prepare_nulldlg: extraction is %d bytes, expected %d (verbatim) "
            "or %d (include routed); refusing to prepare a drifted copy"
            % (len(raw), SHIPPED_BYTES, expected_bytes))
    if UMBRELLA in text:
        text = text.replace(UMBRELLA, STUB, 1)
        cpp.write_bytes(text.encode("latin-1"))

    body = strip_comments(cpp.read_bytes().decode("latin-1"))
    if '#include "function.h"' in body or '#include\t"function.h"' in body:
        raise SystemExit("prepare_nulldlg: still includes function.h")

    # The dead block and the one live function survive verbatim.
    if "#if (0)//PG" not in cpp.read_bytes().decode("latin-1"):
        raise SystemExit("prepare_nulldlg: the `#if (0)//PG` block is gone; "
                         "the extraction must keep the shipped dead code dead")
    if LIVE_FUNCTION not in cpp.read_bytes().decode("latin-1"):
        raise SystemExit("prepare_nulldlg: live function missing verbatim")

    live = preprocess(cpp)
    for name, src in SUPPLIED.items():
        if not re.search(r"\b%s\b" % re.escape(name), live):
            raise SystemExit(
                "prepare_nulldlg: `%s` (from %s) is no longer reached, so "
                "the closure no longer matches what the shipped unit used"
                % (name, src))
    if "Select_Serial_Dialog" not in live:
        raise SystemExit("prepare_nulldlg: `Select_Serial_Dialog` missing "
                         "from the preprocessed output")
    for name in DEAD:
        if re.search(r"\b%s\b" % re.escape(name), live):
            raise SystemExit(
                "prepare_nulldlg: dead entry point `%s` reached the "
                "preprocessed output; the `#if (0)` body must stay dead" % name)
    print("prepare_nulldlg: function.h routed at nulldlgstub.h (GameType "
          "from SESSION.H); 1 live line, dead `#if (0)` body untouched")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
