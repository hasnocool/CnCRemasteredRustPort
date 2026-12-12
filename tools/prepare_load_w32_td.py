#!/usr/bin/env python3
"""Validate load_w32_td extraction (TIBERIANDAWN/WIN32LIB/LOAD.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "load_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["Load_Data(char const *name", "Write_Data(char const *name", "Load_Alloc_Data", "Load_Uncompress(char const *file", "Uncompress_Data(void const *src"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    # cnc_long pin: extracted files already pinned by regen's cnc_long pass; pin idempotently + pin expect.
    from cnc_long import pin_long, pin_long_file, ws_eq
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    cpp = (root / "load.cpp").read_text()
    assert '#include "load_w32_td.h"' in cpp, "routing missing"
    assert '"iff.h"' not in cpp and '"file.h"' not in cpp and "<wwmem.h>" not in cpp, "original headers survive"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/LOAD.CPP").read_bytes()
    expect = pin_long(orig.replace(b'#include "iff.h"\n#include "file.h"\n#include <misc.h>\n#include <wwstd.h>\n#include <dos.h>\n#include <wwmem.h>', b'#include "load_w32_td.h"', 1).decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
    assert ws_eq((root / "load.cpp").read_bytes(), expect), "not verbatim apart from routing"
    for tu in ["load.cpp", "loadstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_load_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_load_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
