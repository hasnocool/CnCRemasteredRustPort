#!/usr/bin/env python3
"""Normalise the ``noseqcon_td`` extraction for cpp2rust.

``TIBERIANDAWN/NOSEQCON.CPP`` is the shipped ``NonSequencedConnClass``: the
constructor that allocates the ``CommBufferClass`` queue, the destructor, the
queue-reset ``Init``, the packet send/receive/get paths, and the two queue
service routines. Measured (authoritative): **245 own live lines**, reaching
``NonSequencedConnClass`` (the module's own class), ``ConnectionClass`` (its
base) and ``CommBufferClass`` (the queue). All three are declared by the
module's own headers, not by the game object model.

What this pre-pass does, idempotently:

1. routes ``#include "function.h"`` at the module's own header (``noseqcon.h``)
   and replaces the ``connect.h``/``combuf.h`` pair with
   ``noseqconstub.h``, which carries the reached slices of the two dependency
   classes with their shipped bodies;
2. pins every shipped ``unsigned long`` to ``uint32_t`` in the source and the
   header, so ``CommHeaderType`` stays the Win32 8 bytes and every queue
   timestamp stays 32-bit;
3. asserts the extraction compiles to **0 errors** for the module and the
   recorder TU;
4. asserts every member of the unit survives, that the base and queue members
   the unit reaches are carried by the stub, and that the shipped values are
   pinned (``PACKET_COUNT`` is 3 and ``sizeof(CommHeaderType)`` is 8).

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_noseqcon_td.py [DIR]
"""
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path
from class_hierarchy import scan_hierarchy

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "noseqcon_td"

# The eight definitions the shipped unit owns.
MEMBERS = (
    "NonSequencedConnClass::NonSequencedConnClass",
    "NonSequencedConnClass::~NonSequencedConnClass",
    "void NonSequencedConnClass::Init",
    "int NonSequencedConnClass::Send_Packet",
    "int NonSequencedConnClass::Receive_Packet",
    "int NonSequencedConnClass::Get_Packet",
    "int NonSequencedConnClass::Service_Send_Queue",
    "int NonSequencedConnClass::Service_Receive_Queue",
)

# The dependency members the unit's live lines reach.
STUB_NAMES = (
    "typedef struct {\n\tunsigned short MagicNumber;",
    "uint32_t PacketID;",
    "class ConnectionClass {",
    "uint32_t Time (void);",
    "class CommBufferClass {",
    "int Queue_Send (void *buf, int buflen);",
    "int Queue_Receive (void *buf, int buflen);",
    "SendQueueType * Get_Send (int index);",
    "ReceiveQueueType * Get_Receive (int index);",
    "void Add_Delay (uint32_t delay);",
    "int MaxPacketLen;",
    "char *PacketBuf;",
)

SHIPPED_SOURCE = (
    "Queue = new CommBufferClass",
    "Queue->Init();",
    "Queue->Queue_Send(PacketBuf,buflen + sizeof(CommHeaderType))",
    "Queue->Queue_Receive (buf, buflen)",
    "Queue->UnQueue_Send(NULL,NULL,i);",
    "Queue->UnQueue_Receive(NULL,NULL,i);",
    "Queue->Add_Delay(Time() - send_entry->FirstTime);",
)

SHIPPED_STUB = (
    "MaxPacketLen = maxlen + (int)sizeof(CommHeaderType);",
    "PacketBuf = new char [ MaxPacketLen ];",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def de_virtualise(root: Path) -> bool:
    """Drop the shipped `virtual` spellings; this extraction is their only
    user and never dispatches through a base."""
    changed = False
    for name in ("noseqcon.cpp", "noseqcon.h"):
        path = root / name
        text = path.read_text()
        new = text.replace("virtual ", "")
        if new != text:
            path.write_text(new)
            changed = True
    return changed


def pin_widths(root: Path) -> bool:
    changed = False
    for name in ("noseqcon.cpp", "noseqcon.h"):
        path = root / name
        text = path.read_text()
        new = text.replace("unsigned long", "uint32_t")
        if new != text:
            path.write_text(new)
            changed = True
    return changed


def route(root: Path) -> bool:
    """Route the umbrella and the two dependency headers, idempotently."""
    changed = False

    source = root / "noseqcon.cpp"
    text = source.read_text()
    new = text.replace('#include "function.h"', '#include "noseqcon.h"', 1)
    # Red Alert spells the module header directly; the Tiberian Dawn copy does
    # not. Route either spelling at the prepared header.
    new = new.replace('#include "NOSEQCON.H"', '#include "noseqcon.h"')
    new = new.replace('#include "noseqcon.h"\n#include "noseqcon.h"',
                      '#include "noseqcon.h"')
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "noseqcon.h"
    text = header.read_text()
    new = text
    if '#include "connect.h"' in new or '#include "combuf.h"' in new:
        new = new.replace('#include "connect.h"\n#include "combuf.h"',
                          '#include "noseqconstub.h"')
        new = new.replace('#include "connect.h"', '#include "noseqconstub.h"')
        new = new.replace('#include "combuf.h"', '#include "noseqconstub.h"')
    if '#include "noseqconstub.h"' not in new:
        new = new.replace(
            "#define NONSEQCONN_H",
            '#define NONSEQCONN_H\n\n#include "noseqconstub.h"', 1)
    if new != text:
        header.write_text(new)
        changed = True

    changed = de_virtualise(root) or changed
    changed = pin_widths(root) or changed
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
            timeout=180)
    if result.returncode != 0:
        first = next((line for line in result.stderr.splitlines()
                      if "error:" in line), result.stderr.strip()[:300])
        raise SystemExit("prepare_noseqcon_td: %s does not compile to 0 errors: %s"
                         % (name, first))


def probe_header(root: Path) -> None:
    """`CommHeaderType` must be the shipped Win32 8 bytes, and the enum 3."""
    prog = """
#include "noseqcon.h"
#include <stdio.h>
int main(void) {
	printf("%zu %d\\n", sizeof(CommHeaderType),
		(int)ConnectionClass::PACKET_COUNT);
	return 0;
}
"""
    with tempfile.TemporaryDirectory() as tmp:
        src = Path(tmp) / "size.cpp"
        src.write_text(prog)
        out = Path(tmp) / "size"
        build = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-DWWLIB32_H", "-I", str(root), str(src),
             "-o", str(out)],
            capture_output=True, text=True, errors="replace", timeout=180)
        if build.returncode != 0:
            raise SystemExit("prepare_noseqcon_td: the header-size probe failed: %s"
                             % build.stderr.strip())
        result = subprocess.run([str(out)], capture_output=True, text=True,
                                timeout=30)
    if result.stdout.strip() != "8 3":
        raise SystemExit(
            "prepare_noseqcon_td: probe answered %r, not the shipped `8 3`"
            % result.stdout.strip())


def assert_closure(root: Path) -> None:
    source = (root / "noseqcon.cpp").read_text()
    header = (root / "noseqcon.h").read_text()
    stub = (root / "noseqconstub.h").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_noseqcon_td: the umbrella is still included")
    if "connect.h" in header or "combuf.h" in header:
        raise SystemExit("prepare_noseqcon_td: a dependency header survived")
    if '#include "noseqcon.h"' not in source:
        raise SystemExit("prepare_noseqcon_td: noseqcon.h is not included")
    if '#include "noseqconstub.h"' not in header:
        raise SystemExit("prepare_noseqcon_td: noseqconstub.h is not included")

    live = strip_comments(source)
    for member in MEMBERS:
        if live.count(member) != 1:
            raise SystemExit(
                "prepare_noseqcon_td: `%s` appears %d times, expected 1"
                % (member, live.count(member)))
    for name in STUB_NAMES:
        if name not in stub:
            raise SystemExit(
                "prepare_noseqcon_td: the stub is missing `%s`" % name)
    for name in SHIPPED_SOURCE:
        if name not in live:
            raise SystemExit(
                "prepare_noseqcon_td: the source is missing `%s`" % name)
    for name in SHIPPED_STUB:
        if name not in stub:
            raise SystemExit(
                "prepare_noseqcon_td: the stub is missing `%s`" % name)
    code = strip_comments(source + header)
    if re.search(r"(?<![\w])long(?![\w])", code):
        raise SystemExit(
            "prepare_noseqcon_td: a bare `long` survives -- the Win32 width "
            "is not pinned")
    if "virtual" in strip_comments(stub):
        raise SystemExit(
            "prepare_noseqcon_td: the stub is not de-virtualised")
    if "virtual" in strip_comments(header):
        raise SystemExit(
            "prepare_noseqcon_td: the module header is not de-virtualised")


HOIST_ONLY_PAIRS = [
    ('NonSequencedConnClass', 'ConnectionClass'),
]
def write_hierarchy(root):
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        "noseqcon.h": (root / "noseqcon.h").read_text(),
        "noseqconstub.h": (root / "noseqconstub.h").read_text(),
    }
    manifest = scan_hierarchy(texts, hoist_only_pairs=HOIST_ONLY_PAIRS)
    keep = set(HOIST_ONLY_PAIRS)
    manifest["pairs"] = [
        p for p in manifest["pairs"]
        if (p["derived"], p["base"]) in keep]
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")

def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not (root / "noseqcon.cpp").is_file():
        raise SystemExit("prepare_noseqcon_td: %s has no noseqcon.cpp" % root)

    changed = route(root)
    compile_one(root, "noseqcon.cpp")
    compile_one(root, "noseqconstub.cpp")
    probe_header(root)
    assert_closure(root)

    write_hierarchy(root)
    print("prepare_noseqcon_td: umbrella routed at noseqconstub.h; 0 errors, "
          "2 TUs, 8 members and %d stub names verified; sizes 8/3%s"
          % (len(STUB_NAMES), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
