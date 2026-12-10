#!/usr/bin/env python3
"""Prepare the `combuf` extraction for cpp2rust.

`REDALERT/COMBUF.CPP` includes `function.h` (umbrella), `connect.h`
(command names) and `wwlib32.h` (mono output): 505 own live lines.
All three route at `combufstub.h` (mono recorders + ConnectionClass).
The shipped header is taken verbatim except the virtual destructor is
de-virtualised (the `cnc_ipxmgr` precedent; the queue logic never
dispatches virtually). Asserts every member is present and compiles
the extraction under the exact regen flags.

Usage: prepare_combuf.py [DIR]
"""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "cpp" / "extracted" / "combuf"
PRISTINE_CPP = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "COMBUF.CPP"
PRISTINE_H = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "COMBUF.H"

MEMBERS = (
    "CommBufferClass::CommBufferClass(int numsend, int numreceive, int maxlen,",
    "CommBufferClass::~CommBufferClass()",
    "void CommBufferClass::Init(void)",
    "void CommBufferClass::Init_Send_Queue(void)",
    "int CommBufferClass::Queue_Send(void *buf, int buflen, void *extrabuf,",
    "int CommBufferClass::UnQueue_Send(void *buf, int *buflen, int index,",
    "SendQueueType * CommBufferClass::Get_Send(int index)",
    "int CommBufferClass::Queue_Receive(void *buf, int buflen, void *extrabuf,",
    "int CommBufferClass::UnQueue_Receive(void *buf, int *buflen, int index,",
    "ReceiveQueueType * CommBufferClass::Get_Receive(int index)",
    "void CommBufferClass::Add_Delay(unsigned long delay)",
    "unsigned long CommBufferClass::Avg_Response_Time(void)",
    "unsigned long CommBufferClass::Max_Response_Time(void)",
    "void CommBufferClass::Reset_Response_Time(void)",
    "void CommBufferClass::Configure_Debug(int type_offset, int type_size,",
    "void CommBufferClass::Mono_Debug_Print(int refresh)",
    "void CommBufferClass::Mono_Debug_Print2(int refresh)",
)


def derive_header(text: str) -> str:
    old = "virtual ~CommBufferClass();"
    if text.count(old) != 1:
        raise SystemExit("prepare_combuf: virtual dtor not found once")
    return text.replace(old, "~CommBufferClass();", 1)


def derive_cpp(text: str) -> str:
    for inc in ('#include\t"function.h"', '#include "connect.h"\t// for command names for debug output',
                '#include "wwlib32.h"\t// to enable mono output'):
        if text.count(inc) != 1:
            raise SystemExit(f"prepare_combuf: include {inc!r} not found once")
        text = text.replace(inc, '#include "combufstub.h"', 1)
    return text


def compile_check(root: Path):
    for src in ("combuf.cpp", "combufstub.cpp"):
        cmd = [
            "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
            "-DTRUE_FALSE_DEFINED", "-I", str(root),
            "-isystem", str(ROOT / "cpp" / "win32shim"),
            "-c", str(root / src), "-o", "/tmp/cnc_combuf_prepare.o",
        ]
        proc = subprocess.run(cmd, capture_output=True, text=True)
        if proc.returncode != 0:
            raise SystemExit(f"prepare_combuf: compile check failed for {src}\n{proc.stderr[-4000:]}")


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    (root / "combuf.h").write_bytes(derive_header(PRISTINE_H.read_bytes().decode("latin-1")).encode("latin-1"))
    text = derive_cpp(PRISTINE_CPP.read_bytes().decode("latin-1"))
    for member in MEMBERS:
        if member not in text:
            raise SystemExit(f"prepare_combuf: missing body {member!r}")
    for bad in ('#include\t"function.h"', '"connect.h"', '"wwlib32.h"'):
        if bad in text:
            raise SystemExit(f"prepare_combuf: umbrella survived {bad!r}")
    dest = root / "combuf.cpp"
    dest.write_bytes(text.encode("latin-1"))
    compile_check(root)
    print(f"prepare_combuf: wrote {dest} ({len(text)} bytes), compiles clean")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
