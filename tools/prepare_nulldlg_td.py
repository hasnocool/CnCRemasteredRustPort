#!/usr/bin/env python3
"""Prepare the ``nulldlg_td`` (Tiberian Dawn) extraction for cpp2rust.

``TIBERIANDAWN/NULLDLG.CPP`` includes ``function.h``, ``wincomm.h``,
``modemreg.h`` and ``tcpip.h``. Measured with
``tools/measure_units.py --defines shipped``: the unit is **98 own
live lines** -- the three functions after the closing ``#endif`` of
the big ``#if (0)`` block (line 8169):

    void Smart_Printf( char *format, ... )
    void Hex_Dump_Data( char *buffer, int length )
    void itoh( int i, char *s)

Everything from line 54 to line 8169 sits inside ``#if (0)`` and is
compiled out of every build. The extraction keeps those bytes
verbatim; the pre-pass never resurrects them. ``clang -E`` excludes
them, so cpp2rust only ever sees the three live functions plus the
closure stub.

What the pre-pass does:

1. derives ``nulldlg_td.cpp`` from the pristine shipped file,
   routing the four umbrella includes at ``nulldlgtdstub.h`` (the
   one include line the live bodies need), byte-for-byte otherwise
   (the shipped file carries latin-1 bytes, e.g. the ``0xB3`` in
   ``Hex_Dump_Data``'s separator strings, so all I/O is bytes);
2. asserts the extraction's shape (byte-identical to the pristine
   file modulo that routing), that the ``#if (0)`` block and the
   three live functions survive verbatim, and that the preprocessed
   output reaches the closure names (``Smart_Printf``,
   ``Hex_Dump_Data``, ``itoh``, ``Debug_Smart_Print``,
   ``Debug_Heap_Dump``, ``Special``, ``Mono_Printf``) while reaching
   none of the dead bodies' entry points;
3. compiles both TUs under the exact flags ``regen_nulldlg_td.sh``
   uses and requires 0 errors.

Idempotent: it rewrites the checked-in extraction from the pristine
source on every run.

Usage: prepare_nulldlg_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "cpp" / "extracted" / "nulldlg_td"
PRISTINE = ROOT / "CnC_Remastered_Collection" / "TIBERIANDAWN" / "NULLDLG.CPP"

UMBRELLA = (b'#include "function.h"\n#include "wincomm.h"\n'
            b'#include "modemreg.h"\n#include "tcpip.h"\n')
STUB = b'#include "nulldlgtdstub.h"\n'

# Names the three live bodies reach (closure), and dead entry points
# that must never reach the preprocessed output (inside `#if (0)`).
SUPPLIED = ("Smart_Printf", "Hex_Dump_Data", "itoh",
            "Debug_Smart_Print", "Debug_Heap_Dump", "Special",
            "Mono_Printf")
DEAD = ("Init_Null_Modem", "Phone_Dialog", "Com_Scenario_Dialog",
        "Destroy_Null_Connection", "Test_Null_Modem", "Shutdown_Modem",
        "Select_Serial_Dialog", "Reconnect_Null_Modem")
LIVE = ("void Smart_Printf( char *format, ... )",
        "void Hex_Dump_Data( char *buffer, int length )",
        "void itoh( int i, char *s)")


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def preprocess(path: Path) -> str:
    """What the compiler sees, which is the only way to know the closure."""
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-w",
         "-DTRUE_FALSE_DEFINED", "-P", "-I", str(path.parent),
         "-isystem", str(ROOT / "cpp" / "win32shim"), str(path)],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_nulldlg_td: clang -E failed: %s"
                         % out.stderr.splitlines()[:3])
    return out.stdout


def compile_check(root: Path):
    for name in ("nulldlg_td.cpp", "nulldlgtdstub.cpp"):
        out = Path(f"/tmp/cnc_nulldlg_td_prepare_{name}.o")
        cmd = [
            "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
            "-DTRUE_FALSE_DEFINED", "-I", str(root),
            "-isystem", str(ROOT / "cpp" / "win32shim"),
            "-c", str(root / name), "-o", str(out),
        ]
        proc = subprocess.run(cmd, capture_output=True, text=True)
        if proc.returncode != 0:
            raise SystemExit(
                "prepare_nulldlg_td: compile check failed for %s\n%s"
                % (name, proc.stderr[-4000:]))


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_nulldlg_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    if not (root / "nulldlgtdstub.h").exists():
        raise SystemExit("prepare_nulldlg_td: %s is missing"
                         % (root / "nulldlgtdstub.h"))

    pristine = PRISTINE.read_bytes()
    if pristine.count(UMBRELLA) != 1:
        raise SystemExit("prepare_nulldlg_td: the four umbrella includes "
                         "were not found verbatim in the shipped unit")
    expected = pristine.replace(UMBRELLA, STUB, 1)
    cpp = root / "nulldlg_td.cpp"
    cpp.write_bytes(expected)

    text = expected.decode("latin-1")
    body = strip_comments(text)
    for bad in ('#include "function.h"', '#include "wincomm.h"',
                '#include "modemreg.h"', '#include "tcpip.h"'):
        if bad in body:
            raise SystemExit("prepare_nulldlg_td: %s survives in live code" % bad)
    if "#if (0)" not in text:
        raise SystemExit("prepare_nulldlg_td: the `#if (0)` block is gone; "
                         "the extraction must keep the shipped dead code dead")
    for fn in LIVE:
        if fn not in text:
            raise SystemExit("prepare_nulldlg_td: live function missing "
                             "verbatim: %s" % fn)

    live = preprocess(cpp)
    for name in SUPPLIED:
        if not re.search(r"\b%s\b" % re.escape(name), live):
            raise SystemExit(
                "prepare_nulldlg_td: `%s` is no longer reached, so the "
                "closure no longer matches what the shipped unit used" % name)
    for name in DEAD:
        if re.search(r"\b%s\b" % re.escape(name), live):
            raise SystemExit(
                "prepare_nulldlg_td: dead entry point `%s` reached the "
                "preprocessed output; the `#if (0)` body must stay dead" % name)

    compile_check(root)
    print("prepare_nulldlg_td: umbrella routed at nulldlgtdstub.h; "
          "98 live lines (Smart_Printf/Hex_Dump_Data/itoh), dead "
          "`#if (0)` body untouched, both TUs compile clean")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
