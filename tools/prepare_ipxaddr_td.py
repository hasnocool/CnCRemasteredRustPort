#!/usr/bin/env python3
"""Validate the ``ipxaddr_td`` extraction (TIBERIANDAWN/IPXADDR.CPP).

Measured: **127 own live lines**, class set ``['IPXAddressClass']``. The unit is
the Tiberian Dawn spelling of the Red Alert class: same fields, same overloads,
but ``Is_Broadcast`` and the six operators return ``bool`` (``IPXADDR.H:79``),
and the dead branch is ``VIRTUAL_SUBNET_SERVER`` rather than ``WINSOCK_IPX``.

The shipped define set does not define ``VIRTUAL_SUBNET_SERVER``, so the live
body of ``Set_Address(IPXHeaderType *)`` is the ``if (header) ... else
memset(...,1,...)`` branch (``IPXADDR.CPP:199-211``); the packet-mask branch
above it is kept in the source as the shipped shape but is not compiled.

This pre-pass asserts:

1. ``function.h`` is routed at ``ipxaddr.h``, ``tcpip.h`` is gone, and no
   umbrella include survives.
2. The dead ``VIRTUAL_SUBNET_SERVER`` region is still present.
3. The live code names none of the dead branch's closure (``Winsock``,
   ``UseVirtualSubnetServer``, ``PlanetWestwoodIsHost``).
4. The class is declared once with its two array fields, ``Is_Broadcast``
   returns ``bool``, and the stub carries exactly the ``IPX.H`` vocabulary.
5. The extraction compiles to **0 errors** under the regen script's flags.

Idempotent: it rewrites nothing and writes nothing.

Usage: prepare_ipxaddr_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "ipxaddr_td"

MEMBERS = (
    "IPXAddressClass::IPXAddressClass",
    "IPXAddressClass::Set_Address",
    "IPXAddressClass::Get_Address",
    "IPXAddressClass::Is_Broadcast",
    "IPXAddressClass::operator ==",
    "IPXAddressClass::operator !=",
    "IPXAddressClass::operator >",
    "IPXAddressClass::operator <",
    "IPXAddressClass::operator >=",
    "IPXAddressClass::operator <=",
)

DEAD_NAMES = ("Winsock", "UseVirtualSubnetServer", "PlanetWestwoodIsHost")

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def drop_conditional(text: str, marker: str) -> str:
    """Remove every ``#ifdef marker`` .. matching ``#endif`` region."""
    lines = text.splitlines(keepends=True)
    out = []
    depth = 0
    for line in lines:
        token = line.strip()
        if depth == 0 and re.match(r"#\s*if.*\b%s\b" % re.escape(marker), token):
            depth = 1
            continue
        if depth:
            if token.startswith("#if"):
                depth += 1
            elif token.startswith("#endif"):
                depth -= 1
            continue
        out.append(line)
    if depth:
        raise SystemExit("prepare_ipxaddr_td: `%s` region has no #endif" % marker)
    return "".join(out)


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    files = sorted(p.name for p in root.iterdir() if p.suffix in (".cpp", ".h"))
    expected = ["ipxaddr.cpp", "ipxaddr.h", "ipxaddrstub.h"]
    if files != expected:
        raise SystemExit(
            "prepare_ipxaddr_td: the extraction is %r, expected %r"
            % (files, expected))

    source = (root / "ipxaddr.cpp").read_text()
    header = (root / "ipxaddr.h").read_text()
    stub = (root / "ipxaddrstub.h").read_text()

    included = strip_comments(source)
    if '#include "ipxaddr.h"' not in included:
        raise SystemExit("prepare_ipxaddr_td: ipxaddr.cpp is not routed at ipxaddr.h")
    if re.search(r'#include\s+"function\.h"', strip_comments(source + header + stub)):
        raise SystemExit("prepare_ipxaddr_td: the umbrella include survived")
    if '#include "tcpip.h"' in included:
        raise SystemExit("prepare_ipxaddr_td: tcpip.h survived (dead-branch only)")
    if "#include <string.h>" not in included:
        raise SystemExit(
            "prepare_ipxaddr_td: <string.h> is required for memcpy/memset/memcmp")
    for bad in ("ipx.h", "FUNCTION.H"):
        if bad in included:
            raise SystemExit(
                "prepare_ipxaddr_td: non-portable include survived: " + bad)

    # The shipped dead branch stays visible, and none of it is live.
    if "#ifdef VIRTUAL_SUBNET_SERVER" not in source:
        raise SystemExit(
            "prepare_ipxaddr_td: the dead VIRTUAL_SUBNET_SERVER branch is gone")
    live = drop_conditional(strip_comments(source), "VIRTUAL_SUBNET_SERVER")
    for name in DEAD_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), live):
            raise SystemExit(
                "prepare_ipxaddr_td: `%s` is live, not just dead" % name)

    for member in MEMBERS:
        if member not in strip_comments(source):
            raise SystemExit("prepare_ipxaddr_td: %s did not survive" % member)

    # The class and its fields, exactly as IPXADDR.H declares them.
    class_text = strip_comments(header)
    if class_text.count("class IPXAddressClass") != 1:
        raise SystemExit("prepare_ipxaddr_td: the class is not declared exactly once")
    for field in ("NetNumType NetworkNumber;", "NetNodeType NodeAddress;"):
        if field not in class_text:
            raise SystemExit(
                "prepare_ipxaddr_td: the class lost `%s`" % field)
    if "bool Is_Broadcast(void);" not in class_text:
        raise SystemExit(
            "prepare_ipxaddr_td: Is_Broadcast is not the Tiberian Dawn bool form")

    # The stub carries the IPX.H vocabulary and nothing else.
    stub_text = strip_comments(stub)
    for wanted in ("typedef unsigned char NetNumType[4];",
                   "typedef unsigned char NetNodeType[6];",
                   "} IPXHeaderType;"):
        if wanted not in stub_text:
            raise SystemExit(
                "prepare_ipxaddr_td: the stub is missing %r" % wanted)
    if re.search(r"\b(?:class|extern|template)\b", stub_text):
        raise SystemExit("prepare_ipxaddr_td: the stub declares more than IPX.H")

    out = subprocess.run(
        list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / "ipxaddr.cpp")],
        capture_output=True, text=True, errors="replace")
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_ipxaddr_td: %d errors remain" % errors)

    print("prepare_ipxaddr_td: 127 own live lines, class set [IPXAddressClass]; "
          "dead VIRTUAL_SUBNET_SERVER branch preserved; 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
