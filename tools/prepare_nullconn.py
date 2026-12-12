#!/usr/bin/env python3
"""Validate the ``NULLCONN`` extraction before translation.

``REDALERT/NULLCONN.CPP`` includes ``function.h``, the umbrella that pulls in
the whole game. Measured: **43 own live lines**, classes
``ConnectionClass`` and ``NullModemConnClass`` -- the connection-system classes
declared by the module's own ``connect.h``/``nullconn.h``, not the game object
model. ``NullModemConnClass`` derives from ``ConnectionClass``; the reached base
members are flattened into ``nullconnstub.h`` and the base's hardware-dependent
``Send`` is de-virtualised, because this module is its only override in this
closure and never dispatches through the base.

What the pre-pass asserts, idempotently:

1. ``function.h`` and the ``wincomm.h`` include are gone; the source routes at
   ``nullconn.h``, which reaches ``nullconnstub.h``.
2. the shipped ``unsigned long`` return of ``Actual_Max_Packet`` is pinned to
   ``uint32_t``, and the stub's ``CommHeaderType`` uses ``uint32_t PacketID``.
3. the de-virtualised shape is in place: no ``virtual`` in the closure, and the
   unit's own ``Send`` is the translated override.
4. the dead ``#if (0)//PG`` body under ``Send`` is still present.
5. every member the unit defines is still defined exactly once.
6. the extraction compiles to **0 errors** under the exact flags
   ``compile_commands.json`` uses.
7. the shipped values are pinned by a probe compiled and run with those flags:
   ``sizeof(CommHeaderType) == 8``, ``sizeof(SerialHeaderType) == 6``,
   ``sizeof(SerialCRCType) == 4``, ``Packet_Overhead_Size() == 18``,
   ``Actual_Max_Packet() == maxlen + 19``, and ``Compute_CRC("123456789") ==
   25541``.

Idempotent: every rewrite is guarded and writes nothing when already prepared.

Usage: prepare_nullconn.py [DIR]
"""
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path
from class_hierarchy import scan_hierarchy

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "nullconn"
ROOT = DEFAULT.parent.parent.parent

# The shipped definitions; `Init` has a WIN32 and a PORT spelling, both kept.
MEMBERS = {
    "NullModemConnClass::NullModemConnClass": 1,
    "NullModemConnClass::~NullModemConnClass": 1,
    "void NullModemConnClass::Init": 2,
    "int NullModemConnClass::Send": 1,
    "int NullModemConnClass::Compute_CRC": 1,
    "int NullModemConnClass::Packet_Overhead_Size": 1,
}

STUB_NAMES = (
    "typedef void *HANDLE;",
    "unsigned char Code;",
    "uint32_t PacketID;",
    "class ConnectionClass {",
    "int Send (char *buf, int buflen, void *extrabuf,",
    "int MaxPacketLen;",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_one(root: Path, name: str) -> None:
    with tempfile.TemporaryDirectory() as tmp:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-DWIN32", "-I", str(root),
             "-isystem", str(ROOT / "cpp" / "win32shim"),
             "-c", str(root / name), "-o", str(Path(tmp) / (name + ".o"))],
            capture_output=True, text=True, errors="replace", timeout=180)
        if result.returncode != 0:
            first = next((line for line in result.stderr.splitlines()
                          if "error:" in line), result.stderr.strip()[:200])
            raise SystemExit(
                "prepare_nullconn: %s does not compile to 0 errors: %s"
                % (name, first))


def run_probe(root: Path) -> None:
    probe = r'''
#include "nullconn.h"
#include <stdio.h>

static_assert(sizeof(CommHeaderType) == 8, "CommHeaderType must be Win32 8");
static_assert(sizeof(SerialHeaderType) == 6, "SerialHeaderType");
static_assert(sizeof(SerialCRCType) == 4, "SerialCRCType");

int main() {
	NullModemConnClass conn(8, 8, 100, 0xDABD);
	if (conn.Actual_Max_Packet() != 119) { printf("Actual_Max_Packet %u\n", (unsigned)conn.Actual_Max_Packet()); return 1; }
	if (NullModemConnClass::Packet_Overhead_Size() != 18) { printf("overhead %d\n", NullModemConnClass::Packet_Overhead_Size()); return 2; }
	char value[] = "123456789";
	if (NullModemConnClass::Compute_CRC(value, 9) != 25541) { printf("crc %d\n", NullModemConnClass::Compute_CRC(value, 9)); return 3; }
	return 0;
}
'''
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        (tmp / "probe.cpp").write_text(probe)
        build = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-DWIN32", "-I", str(root),
             "-isystem", str(ROOT / "cpp" / "win32shim"),
             str(tmp / "probe.cpp"), str(root / "nullconn.cpp"),
             "-o", str(tmp / "probe")],
            capture_output=True, text=True, errors="replace", timeout=180)
        if build.returncode != 0:
            raise SystemExit(
                "prepare_nullconn: the shipped-value probe does not compile: %s"
                % build.stderr.strip()[:300])
        result = subprocess.run([str(tmp / "probe")], capture_output=True,
                                text=True, timeout=60)
        if result.returncode != 0:
            raise SystemExit(
                "prepare_nullconn: the shipped-value probe failed: %s"
                % (result.stdout.strip() or result.stderr.strip()))


def assert_closure(root: Path) -> None:
    source = (root / "nullconn.cpp").read_text()
    header = (root / "nullconn.h").read_text()
    stub = (root / "nullconnstub.h").read_text()

    if "function.h" in source:
        raise SystemExit("prepare_nullconn: the umbrella still reaches the source")
    if "wincomm.h" in source:
        raise SystemExit("prepare_nullconn: the wincomm include is still present")
    if source.count('#include "nullconn.h"') != 1:
        raise SystemExit(
            "prepare_nullconn: the source must route at nullconn.h exactly once")
    if '#include "connect.h"' in header:
        raise SystemExit("prepare_nullconn: the base header is still included")
    if header.count('#include "nullconnstub.h"') != 1:
        raise SystemExit(
            "prepare_nullconn: the header must reach nullconnstub.h once")
    if "unsigned long Actual_Max_Packet" in header:
        raise SystemExit(
            "prepare_nullconn: Actual_Max_Packet is not pinned to uint32_t")
    if (re.search(r"\bvirtual\b", strip_comments(stub))
            or re.search(r"\bvirtual\b", strip_comments(header))):
        raise SystemExit(
            "prepare_nullconn: the closure is not de-virtualised")
    for name in STUB_NAMES:
        if name not in stub:
            raise SystemExit(
                "prepare_nullconn: the stub is missing %r" % name)
    live = strip_comments(source)
    for member, expected in MEMBERS.items():
        if live.count(member) != expected:
            raise SystemExit(
                "prepare_nullconn: %r appears %d times, expected %d"
                % (member, live.count(member), expected))
    if source.count("#if (0)//PG") != 1:
        raise SystemExit(
            "prepare_nullconn: the shipped dead Send body is no longer present")
    if "PortHandle = NULL;" in source and "PortHandle = port_handle;" not in source:
        raise SystemExit(
            "prepare_nullconn: the port-handle branch changed shape")
    if "PACKET_SERIAL_START\t\t\t\t0xDABD" not in header:
        raise SystemExit(
            "prepare_nullconn: PACKET_SERIAL_START is not the shipped 0xDABD")
    if "PACKET_SERIAL_VERIFY\t\t\t\t0xDEAF" not in header:
        raise SystemExit(
            "prepare_nullconn: PACKET_SERIAL_VERIFY is not the shipped 0xDEAF")


HOIST_ONLY_PAIRS = [
    ('NullModemConnClass', 'ConnectionClass'),
]
def write_hierarchy(root):
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        "nullconn.h": (root / "nullconn.h").read_text(),
        "nullconnstub.h": (root / "nullconnstub.h").read_text(),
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
    if not (root / "nullconn.cpp").is_file():
        raise SystemExit("prepare_nullconn: %s has no nullconn.cpp" % root)
    assert_closure(root)
    compile_one(root, "nullconn.cpp")
    run_probe(root)
    write_hierarchy(root)
    print("prepare_nullconn: closure is the de-virtualised ConnectionClass "
          "slice; dead Send body preserved; sizes 8/6/4, overhead 18, "
          "maxlen+19, CRC 25541; 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
