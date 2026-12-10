#!/usr/bin/env python3
"""Prepare the `seqconn` (Red Alert) extraction for cpp2rust.

`REDALERT/SEQCONN.CPP` is compiled out in the shipped build: `#if (0)//PG`
wraps the whole file, and `tools/measure_units.py` reports 0 own live
lines. The extraction resurrects the body verbatim so the translation has
something to translate:

1. the `#if (0)//PG` line and the trailing `#endif` are dropped;
2. `#include "function.h"` and `#include "WolDebug.h"` collapse to the
   single `#include "seqconn.h"` the extraction carries (`seqconn.h`
   includes `seqconnstub.h`, which supplies `ConnectionClass`,
   `CommQueueClass` and `CommHeaderType`);
3. the shipped `unsigned long` parameters and locals are pinned to
   `uint32_t` (the Win32 width; see `seqconnstub.h`);
4. asserts all seven shipped members are still present;
5. compiles the extraction under the exact flags `regen_seqconn.sh` uses
   and requires 0 errors.

Deterministic and byte-stable from the pristine source.

Usage: prepare_seqconn.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "cpp" / "extracted" / "seqconn"
PRISTINE = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "SEQCONN.CPP"

GUARD = "#if (0)//PG\n"
INCLUDES = '#include "function.h"\n\n#include "WolDebug.h"\n'
MEMBERS = (
    "SequencedConnClass::SequencedConnClass (int numsend, int numreceive,",
    "SequencedConnClass::~SequencedConnClass ()",
    "SequencedConnClass::Init (void)",
    "SequencedConnClass::Send_Packet (void * buf, int buflen, int ack_req)",
    "SequencedConnClass::Receive_Packet (void * buf, int buflen)",
    "SequencedConnClass::Get_Packet (void * buf, int *buflen)",
    "SequencedConnClass::Service_Send_Queue (void)",
    "SequencedConnClass::Service_Receive_Queue (void)",
)


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def derive(text: str) -> str:
    if text.count(GUARD) != 1:
        raise SystemExit("prepare_seqconn: expected one #if (0)//PG guard")
    text = text.replace(GUARD, "", 1)
    stripped = text.rstrip()
    if not stripped.endswith("#endif"):
        raise SystemExit("prepare_seqconn: file does not end with #endif")
    text = stripped[: -len("#endif")].rstrip() + "\n"
    if text.count(INCLUDES) != 1:
        raise SystemExit("prepare_seqconn: include pair not found verbatim")
    text = text.replace(INCLUDES, '#include "seqconn.h"\n', 1)
    # Pin the shipped `unsigned long` to the Win32 width. The banner
    # comments keep their spelling; only code lines change because the
    # replacement targets the declaration forms the body uses.
    text = text.replace("unsigned long retry_delta,\n\tunsigned long max_retries, unsigned long timeout",
                        "uint32_t retry_delta,\n\tuint32_t max_retries, uint32_t timeout")
    text = text.replace("unsigned long curtime;", "uint32_t curtime;")
    return text


def compile_check(root: Path):
    out = Path("/tmp/cnc_seqconn_prepare.o")
    cmd = [
        "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I", str(root),
        "-isystem", str(ROOT / "cpp" / "win32shim"),
        "-c", str(root / "seqconn.cpp"), "-o", str(out),
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True)
    if proc.returncode != 0:
        raise SystemExit(
            f"prepare_seqconn: compile check failed\n{proc.stderr[-4000:]}")


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    text = derive(PRISTINE.read_text())
    for member in MEMBERS:
        if member not in text:
            raise SystemExit(f"prepare_seqconn: missing body {member!r}")
    code = strip_comments(text)
    for bad in ("function.h", "WolDebug.h", "unsigned long"):
        if bad in code:
            raise SystemExit(f"prepare_seqconn: {bad!r} survived in code")
    dest = root / "seqconn.cpp"
    dest.write_text(text)
    compile_check(root)
    print(f"prepare_seqconn: wrote {dest} ({len(text)} bytes), compiles clean")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
