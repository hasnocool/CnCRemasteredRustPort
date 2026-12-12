#!/usr/bin/env python3
"""Validate wsa_w32_td extraction (TIBERIANDAWN/WIN32LIB/WSA.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "wsa_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["Open_Animation(char const *file_name, char *user_buffer, cnc_long user_buffer_size, WSAOpenType user_flags, unsigned char *palette)", "Animate_Frame(void *handle, GraphicViewPortClass& view,", "Get_Animation_Size(void const *handle)", "Apply_Delta(SysAnimHeaderType *sys_header, int curr_frame, char *dest_ptr, int dest_w)"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    from cnc_long import pin_long, pin_long_file, ws_eq
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    cpp = (root / "wsa.cpp").read_text()
    assert '#include "wsa_w32_td.h"' in cpp, "routing missing"
    assert '"wsa.h"' not in cpp and "<wwstd.h>" not in cpp and '"wwmem.h"' not in cpp and "<file.h>" not in cpp and "<misc.h>" not in cpp and "<iff.h>" not in cpp, "original headers survive"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/WSA.CPP").read_bytes()
    expect = pin_long(orig.replace(b'#include \x3cwwstd.h>\n#include "wsa.h"\n#include \x3cwwmem.h>\n#include \x3cfile.h>\n#include \x3cmisc.h>\n#include \x3ciff.h>', b'#include "wsa_w32_td.h"', 1).decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
    assert ws_eq((root / "wsa.cpp").read_bytes(), expect), "not verbatim apart from routing"
    for tu in ["wsa.cpp", "wsastub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_wsa_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_wsa_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
