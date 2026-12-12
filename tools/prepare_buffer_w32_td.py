#!/usr/bin/env python3
"""Validate buffer_w32_td extraction (TIBERIANDAWN/WIN32LIB/BUFFER.CPP). Idempotent."""
import re, subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "buffer_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["BufferClass::BufferClass", "BufferClass::~BufferClass"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    from cnc_long import pin_long, pin_long_file, ws_eq
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    # LONG is the win32shim typedef (LP64 long); header decls are pinned to
    # cnc_long, so pin the out-of-line definitions in buffer.cpp to match.
    cpp_path = root / "buffer.cpp"
    cpp_path.write_bytes(re.sub(rb"\bLONG\b", b"cnc_long", cpp_path.read_bytes()))
    cpp = cpp_path.read_text()
    assert '#include "buffer_w32_td.h"' in cpp, "routing missing"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/BUFFER.CPP").read_bytes()
    expect = re.sub(rb"\bLONG\b", b"cnc_long", pin_long(orig.replace(b'#include "buffer.h"', b'#include "buffer_w32_td.h"', 1).decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape"))
    assert ws_eq((root / "buffer.cpp").read_bytes(), expect), "not verbatim apart from routing + pinning"
    for tu in ["buffer.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_buffer_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_buffer_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
