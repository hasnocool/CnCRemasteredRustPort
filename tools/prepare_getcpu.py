#!/usr/bin/env python3
"""Validate the small GETCPU extraction before translation.

The source has no umbrella include. Its complete external closure is the three
CPUID.ASM symbols Detect_MMX_Availability, CPUType and VendorID. Init_MMX is
only declared by the shipped file and is never reached, so it is not carried.
Get_CPU_Clock belongs to MPU.CPP/MPU.H, not this unit.
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "getcpu"
MEMBERS = ("Get_CPU_Type", "Detect_MMX_Availability", "CPUType", "VendorID", "strncpy")
CLOSURE = ("Detect_MMX_Availability", "CPUType", "VendorID")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("getcpu.cpp", "getcpu.h", "getcpustub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_getcpu: %s is missing" % (root / name))
    source = strip_comments((root / "getcpu.cpp").read_text())
    header = strip_comments((root / "getcpu.h").read_text())
    stub = strip_comments((root / "getcpustub.h").read_text())

    if '#include "getcpu.h"' not in source:
        raise SystemExit("prepare_getcpu: getcpu.cpp is not routed at getcpu.h")
    if '#include "getcpustub.h"' not in header:
        raise SystemExit("prepare_getcpu: getcpu.h does not include getcpustub.h")
    for bad in ("function.h", "FUNCTION.H", "__asm", "#pragma aux", "windows.h"):
        if bad in source or bad in stub:
            raise SystemExit("prepare_getcpu: non-portable spelling survived: " + bad)
    for member in MEMBERS:
        if not re.search(r"\b%s\b" % re.escape(member), source):
            raise SystemExit("prepare_getcpu: source member missing: " + member)
    for member in CLOSURE:
        if not re.search(r"\b%s\b" % re.escape(member), stub):
            raise SystemExit("prepare_getcpu: closure member missing: " + member)
    if "Init_MMX" in stub or "Get_CPU_Clock" in stub:
        raise SystemExit("prepare_getcpu: closure grew beyond GETCPU.CPP")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root), "-c", str(root / "getcpu.cpp"),
         "-o", "/tmp/cnc_getcpu_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_getcpu: %d errors remain" % errors)
    print("prepare_getcpu: closure is exactly {Detect_MMX_Availability, CPUType, VendorID}; getcpu.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
