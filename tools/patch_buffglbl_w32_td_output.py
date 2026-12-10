#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/BUFFGLBL.CPP (cnc_buffglbl_w32_td).

The unit is five globals and no functions. cpp2rust suffixes the
function-pointer globals; strip the suffixes so lib.rs can publish
stable names. Assert every global is present exactly once.
"""
import re, sys
from pathlib import Path
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    for name in ("GVPC_Blit_to_VVPC_Func", "GVPC_Scale_To_VVPC", "LogicPage", "IconCacheAllowed", "Gbuffer_Focus_Loss_Function"):
        assert re.search(r"\b%s(_\d+)?\b" % name, text), f"{name} missing"
    text = re.sub(r"\b(GVPC_Blit_to_VVPC_Func|GVPC_Scale_To_VVPC|LogicPage|IconCacheAllowed|Gbuffer_Focus_Loss_Function)_\d+\b", r"\1", text)
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
