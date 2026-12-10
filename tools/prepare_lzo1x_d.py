#!/usr/bin/env python3
"""Assert the ``lzo1x_d`` extraction is prepared for cpp2rust.

``REDALERT/LZO1X_D.CPP`` (206 lines, 107 own live lines under shipped
defines) jumps forward into nested loops (`goto first_literal_run`,
`goto match`, ...), which Rust/cpp2rust cannot express. The extraction in
``cpp/extracted/lzo1x_d/lzo1x_d.cpp`` is therefore the documented
state-machine pre-pass (see ``docs/hybrid-migration.md``, "the lzo
family"): every state named for the original label, every statement the
original's. The headers are verbatim vendor copies. This script asserts
that shape -- files present, state machine present, no goto outside
comments, preprocesses clean -- so regen is byte-stable from the
prepared tree. The differential harness runs the original goto-based
vendor source as its reference.

Usage: prepare_lzo1x_d.py [DIR]
"""
import re, subprocess, sys
from pathlib import Path
DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "lzo1x_d"
STATES = ("S_START","S_OUTER_HEAD","S_FIRST_LITERAL_RUN","S_INNER_TEST",
          "S_INNER_BODY","S_MATCH","S_MATCH_DONE","S_EOF_FOUND")
def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)
def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_lzo1x_d: %s is not a directory" % root, file=sys.stderr); return 1
    for name in ("lzo1x_d.cpp", "lzo1x.h", "lzoconf.h", "lzo.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_lzo1x_d: %s is missing" % (root / name))
    cpp = root / "lzo1x_d.cpp"; text = cpp.read_text()
    body = strip_comments(text)
    if re.search(r"\bgoto\b", body):
        raise SystemExit("prepare_lzo1x_d: goto survived the state-machine pre-pass")
    for s in STATES:
        if s not in body:
            raise SystemExit("prepare_lzo1x_d: state %s missing" % s)
    if "lzo1x_decompress" not in body:
        raise SystemExit("prepare_lzo1x_d: lzo1x_decompress missing")
    if '#include "lzo1x.h"' not in text:
        raise SystemExit("prepare_lzo1x_d: lzo1x.h include missing")
    out = subprocess.run(["clang","-x","c++","-std=gnu++14","-E","-DTRUE_FALSE_DEFINED","-P",str(cpp)],
                         capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_lzo1x_d: clang -E failed: %s" % out.stderr[:500])
    if "lzo1x_decompress" not in out.stdout:
        raise SystemExit("prepare_lzo1x_d: lzo1x_decompress not in preprocessed output")
    print("prepare_lzo1x_d: state-machine extraction asserted (%d bytes, %d states, no goto)"
          % (cpp.stat().st_size, len(STATES)))
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
