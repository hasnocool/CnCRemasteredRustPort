#!/usr/bin/env python3
"""Normalise the ``connect`` extraction for cpp2rust.

``TIBERIANDAWN/CONNECT.CPP`` is the shipped ``ConnectionClass``: the packet
constructor/destructor, the ``Service`` polling branch, the clock read and the
command-name table. Measured (authoritative): **44 own live lines**, reaching
``ConnectionClass`` (the module's own class) and ``TimerClass`` (the clock). It
includes ``function.h``, the umbrella that pulls in the whole game, but the live
lines never reach the object model.

What this pre-pass does, idempotently:

1. routes ``#include "function.h"`` at the module's own header (``connect.h``)
   and removes the shipped ``TIMER.H``/``<sys\\timeb.h>`` selection, which the
   stub replaces (K1);
2. inserts ``#include "connectstub.h"`` right after ``CONNECTION_H``'s guard;
3. pins every shipped ``unsigned long`` to ``uint32_t`` in the source and the
   header. The header's ``CommHeaderType`` is 8 bytes on Win32 (2 + 1 + pad +
   4) and 16 bytes on this host if ``unsigned long`` stays 64-bit; the extra
   padding would change ``MaxPacketLen`` by 8 for every connection;
4. asserts the extraction compiles to **0 errors** under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
5. asserts every member of the unit still survives, that the stub carries
   exactly the clock closure, and that the shipped values are pinned
   (``PACKET_COUNT`` is 3, the three command names are the shipped strings, and
   ``sizeof(CommHeaderType)`` is 8).

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_connect_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "connect_td"

# The five definitions the shipped unit owns.
MEMBERS = (
    "ConnectionClass::ConnectionClass",
    "ConnectionClass::~ConnectionClass",
    "int ConnectionClass::Service",
    "uint32_t ConnectionClass::Time",
    "char *ConnectionClass::Command_Name",
)

# The stub's exact closure: the clock and nothing else.
STUB_NAMES = (
    "class TimerClass {",
    "uint32_t Time(void);",
    "extern TimerClass TickCount;",
)

STUB_DEFINES = (
    "uint32_t TimerClass::Time(void)",
    "TimerClass TickCount;",
)

SHIPPED_STRINGS = ('"ADATA"', '"NDATA"', '"ACK"')


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella, drop the time include, insert the stub."""
    changed = False

    source = root / "connect.cpp"
    text = source.read_text()
    new = text.replace('#include "function.h"', '#include "connect.h"')
    new = re.sub(
        r'#ifdef WWLIB32_H\n#include "timer\.h"\n#else\n#include <sys\\timeb\.h>\n#endif\n',
        "", new)
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "connect.h"
    text = header.read_text()
    if '#include "connectstub.h"' not in text:
        new = text.replace(
            "#ifndef CONNECTION_H",
            '#ifndef CONNECTION_H\n\n#include "connectstub.h"', 1)
        if new != text:
            header.write_text(new)
            changed = True

    changed = pin_widths(root) or changed
    changed = strip_extra_qualification(root) or changed
    return changed


def strip_extra_qualification(root: Path) -> bool:
    """Drop the non-ISO ``ConnectionClass::`` on the in-class static array.

    `CONNECT.H:337` writes ``static char *ConnectionClass::Commands[...]``; the
    shipped MSVC build accepts the extra qualification and clang does so only
    under ``-fms-extensions``. The harness build is plain C++14, so the
    extraction keeps the declaration and drops the qualifier.
    """
    header = root / "connect.h"
    text = header.read_text()
    new = text.replace("static char *ConnectionClass::Commands[PACKET_COUNT];",
                       "static char *Commands[PACKET_COUNT];")
    if new != text:
        header.write_text(new)
        return True
    return False


def pin_widths(root: Path) -> bool:
    """Pin Win32's 32-bit ``unsigned long`` in both the source and the header."""
    changed = False
    for name in ("connect.cpp", "connect.h"):
        path = root / name
        text = path.read_text()
        new = text.replace("unsigned long", "uint32_t")
        if new != text:
            path.write_text(new)
            changed = True
    return changed


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-DWWLIB32_H", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_connect_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def probe_header_size(root: Path) -> None:
    """`CommHeaderType` must be the shipped Win32 8 bytes, not the host's 16."""
    prog = """
#include "connect.h"
#include <stdio.h>
int main(void) { printf("%zu\\n", sizeof(CommHeaderType)); return 0; }
"""
    with tempfile.TemporaryDirectory() as tmp:
        src = Path(tmp) / "size.cpp"
        src.write_text(prog)
        out = Path(tmp) / "size"
        build = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-DWWLIB32_H", "-I", str(root), str(src),
             "-o", str(out)],
            capture_output=True, text=True, errors="replace", timeout=120)
        if build.returncode != 0:
            raise SystemExit("prepare_connect_td: the header-size probe failed: %s"
                             % build.stderr.strip())
        result = subprocess.run([str(out)], capture_output=True, text=True,
                                timeout=30)
    if result.stdout.strip() != "8":
        raise SystemExit(
            "prepare_connect_td: sizeof(CommHeaderType) is %s, not the shipped 8"
            % result.stdout.strip())


def assert_closure(root: Path) -> None:
    source = (root / "connect.cpp").read_text()
    header = (root / "connect.h").read_text()
    stub_h = (root / "connectstub.h").read_text()
    stub_cpp = (root / "connectstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_connect_td: the umbrella is still included")
    if "timer.h" in source.replace("#include \"connect.h\"", "") or "timeb.h" in source:
        raise SystemExit("prepare_connect_td: the shipped time header is still included")

    guard = header.index("#ifndef CONNECTION_H")
    stub_include = header.index('#include "connectstub.h"')
    define = header.index("#define CONNECTION_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_connect_td: connectstub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_connect_td: `%s` is missing" % member)
    if "class ConnectionClass" not in header:
        raise SystemExit("prepare_connect_td: the class declaration is missing")
    if "PACKET_COUNT," not in header:
        raise SystemExit("prepare_connect_td: PACKET_COUNT is missing")
    if "static char *Commands[PACKET_COUNT];" not in header:
        raise SystemExit("prepare_connect_td: the command table is missing")

    if "unsigned long" in source or "unsigned long" in header:
        raise SystemExit(
            "prepare_connect_td: an unpinned 64-bit `unsigned long` survived")
    for field in ("uint32_t PacketID;", "uint32_t RetryDelta;",
                  "uint32_t MaxRetries;", "uint32_t Timeout;"):
        if field not in header:
            raise SystemExit("prepare_connect_td: `%s` is not pinned" % field)

    for name in SHIPPED_STRINGS:
        if name not in source:
            raise SystemExit(
                "prepare_connect_td: the shipped command name %s is missing" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_connect_td: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit("prepare_connect_td: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("ConnectionClass", "GadgetClass", "ObjectClass",
                      "function.h", "TIMER.H"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_connect_td: the stub carries the foreign `%s`" % forbidden)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_connect_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "connect.cpp")
    compile_one(root, "connectstub.cpp")
    probe_header_size(root)
    assert_closure(root)

    print("prepare_connect_td: umbrella routed at connectstub.h; "
          "0 errors, 2 TUs, %d members, sizeof(CommHeaderType)=8%s"
          % (len(MEMBERS), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
