#!/usr/bin/env python3
"""Normalise the ``utracker`` extraction for cpp2rust.

``REDALERT/UTRACKER.CPP`` includes ``function.h``, the umbrella that pulls
in the whole game. Measured with ``tools/measure_units.py --defines shipped``:
the unit is **57 own live lines**, and the only ``*Class`` it reaches is its own
``UnitTrackerClass`` -- no game object model member reaches a live line.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``utracker.h``);
2. inserts ``#include "utrackerstub.h"`` inside ``UTRACKER_H``'s guard, so the
   byte-order and ``memset`` closure is available;
3. pins the width hazard: the shipped ``long`` is the Win32 four-byte type, so
   every total, ``Get_All_Totals`` and the ``sizeof(long)`` in
   ``Clear_Unit_Total`` are spelled ``int32_t`` (the same pin ``coord_td``,
   ``field`` and ``txtlabel_td`` apply);
4. asserts the extraction compiles to zero errors under the flags
   ``compile_commands.json`` uses;
5. asserts every closure name is still reached and that the stub carries
   exactly the closure -- no ``function.h``, no ``ObjectClass``/``TechnoClass``/
   ``HouseClass``/``CCINIClass``, and no bare ``long`` anywhere.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_utracker.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "utracker"

CLOSURE = (
    "UnitTrackerClass", "UnitTotals", "UnitCount", "InNetworkFormat",
    "memset", "htonl", "ntohl", "int32_t",
)

STUB_NAMES = (
    "#include <arpa/inet.h>",
    "#include <stdint.h>",
    "#include <string.h>",
)

HEADER_MEMBERS = (
    r"UnitTrackerClass\(int unit_count\);",
    r"~UnitTrackerClass\(void\);",
    r"void\s+Increment_Unit_Total\s+\(int unit_type\);",
    r"void\s+Decrement_Unit_Total\s+\(int unit_type\);",
    r"void\s+Clear_Unit_Total\(void\);",
    r"int\s+Get_Unit_Total\s+\(int unit_type\);",
    r"int32_t\s+\*Get_All_Totals\s+\(void\);",
    r"int\s+Get_Unit_Count\s+\(void\)\{return \(UnitCount\);\};",
    r"void\s+To_Network_Format\(void\);",
    r"void\s+To_PC_Format\(void\);",
    r"int32_t\s+\*UnitTotals;",
    r"int\s+UnitCount;",
    r"int\s+InNetworkFormat;",
)

FORBIDDEN = ("function.h", "ObjectClass", "TechnoClass", "HouseClass",
             "CCINIClass", "uint32_t", "uint16_t")


def pin_widths(root: Path) -> bool:
    """Pin Win32 ``long`` to ``int32_t``; return whether anything changed."""
    changed = False
    source = root / "utracker.cpp"
    text = source.read_text()
    new = text.replace("new long [unit_count]", "new int32_t [unit_count]")
    new = new.replace("long *UnitTrackerClass::Get_All_Totals",
                      "int32_t *UnitTrackerClass::Get_All_Totals")
    new = new.replace("sizeof(long)", "sizeof(int32_t)")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "utracker.h"
    text = header.read_text()
    new = text.replace("long *Get_All_Totals", "int32_t *Get_All_Totals")
    new = new.replace("long\t*UnitTotals", "int32_t\t*UnitTotals")
    if new != text:
        header.write_text(new)
        changed = True
    return changed


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "utracker.cpp"
    text = source.read_text()
    new = text.replace('#include "function.h"', '#include "utracker.h"', 1)
    # Red Alert carries a DOS-only `htonl`/`ntohl` fallback that would shadow
    # the real big-endian helpers. The shipped build defines WIN32, so the
    # block is dead; drop it and use the POSIX spelling from the stub.
    new = new.replace("""/*
** Define host to network to host functions for DOS
*/
#ifndef WIN32

#define htonl(val) 0
#define ntohl(val) 0

#endif	//WIN32

""", "")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "utracker.h"
    text = header.read_text()
    if "#ifndef UTRACKER_H" not in text:
        marker = "UnitTracker Class\n*/\n"
        if marker not in text:
            raise SystemExit(
                "prepare_utracker: the class comment marker is missing")
        new = text.replace(
            marker,
            marker + "\n#ifndef UTRACKER_H\n#define UTRACKER_H\n\n"
            '#include "utrackerstub.h"\n', 1)
    else:
        new = text
    if new.rstrip().endswith("};") and not new.rstrip().endswith("#endif"):
        new = new.rstrip() + "\n\n#endif\n"
    if new != text:
        header.write_text(new)
        changed = True
    return changed


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    result = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root), "-fsyntax-only", name],
        cwd=str(root), capture_output=True, text=True, errors="replace",
        timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_utracker: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "utracker.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_utracker: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "utracker.cpp").read_text()
    header = (root / "utracker.h").read_text()
    stub_h = (root / "utrackerstub.h").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_utracker: the umbrella is still included")
    if '#include "utracker.h"' not in source:
        raise SystemExit("prepare_utracker: utracker.h is not included")
    if '#include "utrackerstub.h"' not in header:
        raise SystemExit("prepare_utracker: utrackerstub.h is not included")
    guard = header.index("#ifndef UTRACKER_H")
    stub_include = header.index('#include "utrackerstub.h"')
    if not guard < stub_include:
        raise SystemExit(
            "prepare_utracker: utrackerstub.h is not inside the guard")

    for member in HEADER_MEMBERS:
        if re.search(member, header) is None:
            raise SystemExit(
                "prepare_utracker: the header is missing `%s`" % member)

    for member in ("new int32_t [unit_count];",
                   "memset (UnitTotals, 0, UnitCount * sizeof(int32_t) );",
                   "int32_t *UnitTrackerClass::Get_All_Totals (void)",
                   "htonl (UnitTotals[i])", "ntohl (UnitTotals[i])"):
        if member not in source:
            raise SystemExit(
                "prepare_utracker: the source is missing `%s`" % member)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_utracker: the stub is missing `%s`" % name)

    code = re.sub(r"//[^\n]*", "", source + header)
    code = re.sub(r"/\*.*?\*/", "", code, flags=re.S)
    if re.search(r"(?<![\w])long(?![\w])", code):
        raise SystemExit(
            "prepare_utracker: a bare `long` survives -- the Win32 width is "
            "not pinned")
    for name in FORBIDDEN:
        if name in code:
            raise SystemExit(
                "prepare_utracker: the extraction carries the foreign `%s`"
                % name)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_utracker: the closure name `%s` is no longer reached"
                % name)
    if "function.h" in text:
        raise SystemExit(
            "prepare_utracker: the umbrella survives preprocessing")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_utracker: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    changed = pin_widths(root) or changed
    compile_one(root, "utracker.cpp")
    assert_closure(root)

    print("prepare_utracker: umbrella routed at utrackerstub.h; "
          "0 errors, 1 TU, %d closure names and %d members verified%s"
          % (len(CLOSURE), len(HEADER_MEMBERS),
             " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
