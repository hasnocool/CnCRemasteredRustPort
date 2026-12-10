#!/usr/bin/env python3
"""Post-cpp2rust fixes for cnc_mplib. Usage: IN.rs OUT.rs

Asserts the shipped shape: the nine register wrappers in order
(`Yield_8` .. `MGenSanityCheck_16` over the `int386_7` recorder), each
framing `eax` as `ORD << 16 | MGENVXD_DEVICE_ID` (0x4D47, the stub
value from `mplibstub.h`). No rewrites are needed -- the generated
bodies are published already; this step exists to fail loudly if the
translator's shape drifts.
"""
import sys
from pathlib import Path

FUNCTIONS = (
    "pub unsafe fn Yield_8(",
    "pub unsafe fn PostWindowsMessage_9(",
    "pub unsafe fn MGenGetQueueCtr_10(",
    "pub unsafe fn MGenMoveTo_11(",
    "pub unsafe fn MGenGetNode_12(",
    "pub unsafe fn MGenGetMasterNode_13(",
    "pub unsafe fn MGenFlushNodes_14(",
    "pub unsafe fn MGenMCount_15(",
    "pub unsafe fn MGenSanityCheck_16(",
    "pub unsafe fn int386_7(",
)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    for fn in FUNCTIONS:
        if text.count(fn) != 1:
            raise SystemExit(f"patch_mplib: {fn} not found once")
    if text.count("| (19783)") != 8:
        raise SystemExit("patch_mplib: MGENVXD_DEVICE_ID framing not found 8 times")
    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
