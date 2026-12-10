#!/usr/bin/env python3
"""Normalise the ``_wsproto`` extraction for cpp2rust.

``REDALERT/_WSPROTO.CPP`` is 37 lines with 1 own live line under shipped
defines (``tools/measure_units.py --defines shipped``): the definition
``WinsockInterfaceClass *PacketTransport = 0;``. Its header ``_WSProto.h``
only forward-declares the class and the extern global, so the closure is
the forward declaration itself -- no umbrella, no behaviour.

Usage: prepare__wsproto.py [DIR]
"""
import re, subprocess, sys
from pathlib import Path
DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "_wsproto"

def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare__wsproto: %s is not a directory" % root, file=sys.stderr); return 1
    for name in ("_wsproto.cpp", "_wsproto.h"):
        if not (root / name).exists():
            raise SystemExit("prepare__wsproto: %s is missing" % (root / name))
    cpp = root / "_wsproto.cpp"; text = cpp.read_text()
    # Pristine tree spells the header "_WSProto.h"; the extracted tree is
    # lowercased, so route the include at the extracted spelling.
    text = text.replace('#include\t"_WSProto.h"', '#include "_wsproto.h"')
    text = text.replace('#include "_WSProto.h"', '#include "_wsproto.h"')
    cpp.write_text(text)
    header = (root / "_wsproto.h").read_text()
    if "class WinsockInterfaceClass;" not in header:
        raise SystemExit("prepare__wsproto: forward declaration missing")
    if "extern WinsockInterfaceClass *PacketTransport;" not in header:
        raise SystemExit("prepare__wsproto: extern PacketTransport missing")
    if "PacketTransport = 0" not in text:
        raise SystemExit("prepare__wsproto: definition PacketTransport = 0 missing")
    for bad in ("function.h", "windows.h"):
        if bad in text or bad in header:
            raise SystemExit("prepare__wsproto: %s unexpectedly reached" % bad)
    out = subprocess.run(["clang","-x","c++","-std=gnu++14","-E","-DTRUE_FALSE_DEFINED","-P",str(cpp)],
                         capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare__wsproto: clang -E failed: %s" % out.stderr[:500])
    if not re.search(r"\bPacketTransport\b", out.stdout):
        raise SystemExit("prepare__wsproto: PacketTransport not in preprocessed output")
    print("prepare__wsproto: _WSProto.h routed at _wsproto.h; PacketTransport = 0 survives (1 live line)")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
