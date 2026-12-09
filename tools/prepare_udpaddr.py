#!/usr/bin/env python3
"""Validate the ``UDPADDR`` extraction before translation.

``REDALERT/UDPADDR.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured: **4 own live lines**, class set **[]**. The only
live code is::

    bool Get_Broadcast_Addresses (void)
    {
        return false;
    #if (0)//PG
        ... the entire address-list dialog ...
    #endif
    }

Everything in the dialog is compiled out. The measurement is therefore right
that the closure is empty: no class, no global, and no call survives. This
pre-pass asserts:

1. ``function.h`` is gone and the include is routed at ``udpaddr.h``; the
   ``WSPUDP.h`` include is gone too, because its only use
   (``PacketTransport->Set_Broadcast_Address``) is inside the same dead branch.
2. The dead ``#if (0)//PG`` block is still present, so the extraction did not
   silently delete the shipped dialog.
3. ``Get_Broadcast_Addresses`` is still defined exactly once, and its live body
   is exactly ``return false;``.
4. No live line names the object-model or Winsock closure; the stub is empty.
5. The extraction compiles to **0 errors** under the exact flags the regen
   script's ``compile_commands.json`` uses.

Idempotent: it rewrites nothing and writes nothing, so two runs leave identical
md5s.

Usage: prepare_udpaddr.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "udpaddr"

# The one member the unit defines.
MEMBER = "Get_Broadcast_Addresses"

# Names that exist only in the dead branch (or in the dropped WSPUDP include).
DEAD_NAMES = (
    "PacketTransport", "UDPInterfaceClass", "WinsockInterfaceClass",
    "ColorListClass", "TextButtonClass", "GadgetClass", "CCINIClass",
    "CCFileClass", "RemapControlType", "KeyNumType", "WWDebugString",
    "AllSurfaces", "CCPalette", "Fancy_Text_Print", "Dialog_Box",
    "Format_Window_String", "Load_Title_Page", "Hide_Mouse", "Show_Mouse",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def live_text(source: str) -> str:
    """Remove the shipped ``#if (0)//PG`` dialog and comment noise.

    The dialog nests a second ``#if (GERMAN | FRENCH)``, so the dead region is
    found by matching conditional depth, not by the first ``#endif``.
    """
    text = strip_comments(source)
    lines = text.splitlines(keepends=True)
    start = next((i for i, line in enumerate(lines) if line.strip() == "#if (0)"), None)
    if start is None:
        raise SystemExit("prepare_udpaddr: the shipped `#if (0)//PG` is gone")
    depth = 0
    end = None
    for i in range(start, len(lines)):
        token = lines[i].strip()
        if token.startswith("#if"):
            depth += 1
        elif token.startswith("#endif"):
            depth -= 1
            if depth == 0:
                end = i
                break
    if end is None:
        raise SystemExit("prepare_udpaddr: the dead `#if (0)//PG` has no #endif")
    return "".join(lines[:start] + lines[end + 1:])


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    for name in ("udpaddr.cpp", "udpaddr.h", "udpaddrstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_udpaddr: %s is missing" % (root / name))

    files = sorted(p.name for p in root.iterdir()
                   if p.suffix in (".cpp", ".h") and not p.name.endswith(".raw.rs"))
    expected = ["udpaddr.cpp", "udpaddr.h", "udpaddrstub.h"]
    if files != expected:
        raise SystemExit(
            "prepare_udpaddr: the extraction is %r, expected %r" % (files, expected))

    source = (root / "udpaddr.cpp").read_text()
    included = strip_comments(source)
    header = strip_comments((root / "udpaddr.h").read_text())
    stub = strip_comments((root / "udpaddrstub.h").read_text())
    live = live_text(source)

    if '#include "udpaddr.h"' not in included:
        raise SystemExit("prepare_udpaddr: udpaddr.cpp is not routed at udpaddr.h")
    for bad in ("function.h", "FUNCTION.H", "WSPUDP.h", "WSProto.h", "nspapi.h"):
        if bad in included:
            raise SystemExit("prepare_udpaddr: non-portable include survived: " + bad)

    # The extraction must keep the shipped dead branch, not delete it.
    if "#if (0)//PG" not in source:
        raise SystemExit("prepare_udpaddr: the shipped `#if (0)//PG` is gone")
    for name in ("PacketTransport", "ColorListClass", "CCINIClass"):
        if name not in source:
            raise SystemExit("prepare_udpaddr: the dead dialog lost `%s`" % name)

    # ... and none of it may appear in live code.
    for name in DEAD_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), live):
            raise SystemExit("prepare_udpaddr: `%s` is live, not just dead" % name)

    if len(re.findall(r"\bbool\s+%s\s*\(\s*void\s*\)" % MEMBER, live)) != 1:
        raise SystemExit("prepare_udpaddr: `%s` is not defined exactly once" % MEMBER)
    body = re.search(
        r"\bbool\s+%s\s*\(\s*void\s*\)\s*\{\s*return\s+false\s*;\s*\}" % MEMBER,
        live)
    if body is None:
        raise SystemExit(
            "prepare_udpaddr: the live body is not exactly `return false;`")

    # The closure is empty: the stub declares nothing and the live code calls
    # nothing. `bool` is the language type here, not a closure member.
    if re.search(r"\b(?:extern|class|struct|union|enum|typedef|#include)\b", stub):
        raise SystemExit("prepare_udpaddr: the stub is not an empty closure")
    if re.search(r"\b[A-Za-z_]\w*\s*\(", live.split("{", 1)[1]):
        raise SystemExit("prepare_udpaddr: the live body calls something")

    if not re.search(r"\bbool\s+%s\s*\(\s*void\s*\)\s*;" % MEMBER, header):
        raise SystemExit("prepare_udpaddr: udpaddr.h does not declare %s" % MEMBER)
    declared = re.findall(r"\b([A-Za-z_]\w*)\s*\([^;{}]*\)\s*;", header)
    if declared != [MEMBER]:
        raise SystemExit(
            "prepare_udpaddr: udpaddr.h declares %r, expected [%r]"
            % (declared, MEMBER))

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root), "-isystem",
         str(root.parents[1] / "win32shim"),
         "-c", str(root / "udpaddr.cpp"), "-o", "/tmp/cnc_udpaddr_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_udpaddr: %d errors remain" % errors)

    print("prepare_udpaddr: live body is exactly `return false;`; the dead "
          "#if (0)//PG dialog is preserved; closure is empty; 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
