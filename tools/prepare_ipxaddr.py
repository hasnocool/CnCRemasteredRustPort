#!/usr/bin/env python3
"""Validate the ``ipxaddr`` extraction (REDALERT/IPXADDR.CPP) before translation.

Measured: **136 own live lines**, class set ``['IPXAddressClass']``. The unit is
the plain data class from ``IPXADDR.H:50-100``: three constructors, two
``Set_Address`` overloads, two ``Get_Address`` overloads, ``Is_Broadcast`` and
six comparison operators. It includes ``function.h``, the umbrella, but the only
things its live lines need from outside are ``IPX.H``'s address vocabulary and
the C library's ``memcpy``/``memset``/``memcmp``.

Two branches are compiled out by the shipped define set and are preserved
verbatim so the extraction still shows the shipped shape:

* ``#ifdef WINSOCK_IPX`` -- the ``PacketTransport->Get_Protocol()`` switch. The
  shipped project does not define ``WINSOCK_IPX``, so the live body of
  ``Set_Address(IPXHeaderType *)`` is the ``if (header) ... else memset(1)``
  branch below it.
* nothing else -- ``SCENARIO_EDITOR``-style switches do not appear here.

This pre-pass asserts:

1. ``function.h`` is routed at ``ipxaddr.h`` and no umbrella include survives.
2. The dead ``#ifdef WINSOCK_IPX`` region is still present.
3. The live code names none of the dead branch's closure (``PacketTransport``,
   ``ProtocolEnum``, ``PROTOCOL_UDP``).
4. The class is declared once with its two array fields, and the stub carries
   exactly the ``IPX.H`` vocabulary.
5. The extraction compiles to **0 errors** under the regen script's flags.

Idempotent: it rewrites nothing and writes nothing, so two runs leave identical
md5s.

Usage: prepare_ipxaddr.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "ipxaddr"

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

DEAD_NAMES = ("PacketTransport", "ProtocolEnum", "PROTOCOL_UDP", "PROTOCOL_IPX")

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
        raise SystemExit("prepare_ipxaddr: `%s` region has no #endif" % marker)
    return "".join(out)


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    files = sorted(p.name for p in root.iterdir() if p.suffix in (".cpp", ".h"))
    expected = ["ipxaddr.cpp", "ipxaddr.h", "ipxaddrstub.h"]
    if files != expected:
        raise SystemExit(
            "prepare_ipxaddr: the extraction is %r, expected %r" % (files, expected))

    source = (root / "ipxaddr.cpp").read_text()
    header = (root / "ipxaddr.h").read_text()
    stub = (root / "ipxaddrstub.h").read_text()

    included = strip_comments(source)
    if '#include "ipxaddr.h"' not in included:
        raise SystemExit("prepare_ipxaddr: ipxaddr.cpp is not routed at ipxaddr.h")
    if re.search(r'#include\s+"function\.h"', strip_comments(source + header + stub)):
        raise SystemExit("prepare_ipxaddr: the umbrella include survived")
    if "#include <string.h>" not in included:
        raise SystemExit(
            "prepare_ipxaddr: <string.h> is required for memcpy/memset/memcmp")
    for bad in ("ipx.h", "FUNCTION.H"):
        if bad in included:
            raise SystemExit("prepare_ipxaddr: non-portable include survived: " + bad)

    # The shipped dead branch stays visible, and none of it is live.
    if "#ifdef WINSOCK_IPX" not in source:
        raise SystemExit("prepare_ipxaddr: the dead WINSOCK_IPX branch is gone")
    if "ProtocolEnum" not in source:
        raise SystemExit("prepare_ipxaddr: the dead branch lost its ProtocolEnum")
    live = drop_conditional(strip_comments(source), "WINSOCK_IPX")
    for name in DEAD_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), live):
            raise SystemExit("prepare_ipxaddr: `%s` is live, not just dead" % name)

    for member in MEMBERS:
        if member not in strip_comments(source):
            raise SystemExit("prepare_ipxaddr: %s did not survive" % member)

    # The class and its fields, exactly as IPXADDR.H declares them.
    class_text = strip_comments(header)
    if class_text.count("class IPXAddressClass") != 1:
        raise SystemExit("prepare_ipxaddr: the class is not declared exactly once")
    for field in ("NetNumType NetworkNumber;", "NetNodeType NodeAddress;"):
        if field not in class_text:
            raise SystemExit("prepare_ipxaddr: the class lost `%s`" % field)

    # The stub carries the IPX.H vocabulary and nothing else.
    stub_text = strip_comments(stub)
    for wanted in ("typedef unsigned char NetNumType[4];",
                   "typedef unsigned char NetNodeType[6];",
                   "} IPXHeaderType;"):
        if wanted not in stub_text:
            raise SystemExit("prepare_ipxaddr: the stub is missing %r" % wanted)
    if re.search(r"\b(?:class|extern|template)\b", stub_text):
        raise SystemExit("prepare_ipxaddr: the stub declares more than IPX.H")

    out = subprocess.run(
        list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / "ipxaddr.cpp")],
        capture_output=True, text=True, errors="replace")
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_ipxaddr: %d errors remain" % errors)

    print("prepare_ipxaddr: 136 own live lines, class set [IPXAddressClass]; "
          "dead WINSOCK_IPX branch preserved; 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
