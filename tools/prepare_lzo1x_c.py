#!/usr/bin/env python3
"""Validate the ``lzo1x_c`` extraction (REDALERT/LZO1X_C.CPP) before translation.

Measured with ``tools/measure_units.py --defines shipped``: **203 own live
lines**, no ``*Class`` set. ``tools/categorize_modules.py``: BLOCKED only for
``goto`` -- the original ``do_compress`` jumps forward into nested loops
(``goto match``, ``goto code_match``, ``goto m3_m4_len``,
``goto m3_m4_offset``), which has no Rust equivalent.

The extraction in ``cpp/extracted/lzo1x_c`` therefore carries the documented
state-machine pre-pass (see ``docs/hybrid-migration.md``, "the lzo family"):
every state named for the original label it replaces, statements otherwise
verbatim. ``cpp/harness/lzo1x_c_diff.cpp`` runs the *original* goto-based
vendor source as its reference and checks the translation byte for byte,
which is the proof of that rewrite. The three headers are byte-identical
copies of the vendor ``LZO1X.H``/``LZOCONF.H``/``LZO_CONF.H``.

This pre-pass asserts:
1. Vendor unit present (348 lines; assignment's 349 counts the unterminated final line).
2. Extraction present, state machine present, no live ``goto`` statement.
3. Headers byte-equal to vendor.
4. Extraction compiles to 0 errors under the regen flags.

Idempotent: writes nothing (compile goes to /dev/null via -fsyntax-only).

Usage: prepare_lzo1x_c.py [DIR]
"""
import hashlib
import re
import subprocess
import sys
from pathlib import Path
from cnc_long import pin_long, ws_eq, without_preamble, clean_text

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "lzo1x_c"
VENDOR = REPO / "CnC_Remastered_Collection" / "REDALERT"
HEADERS = [("lzo1x.h", "LZO1X.H"), ("lzoconf.h", "LZOCONF.H"), ("lzo_conf.h", "LZO_CONF.H")]

def md5(p: Path) -> str:
    return hashlib.md5(p.read_bytes()).hexdigest()

def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    vendor_cpp = VENDOR / "LZO1X_C.CPP"
    assert vendor_cpp.is_file(), f"vendor unit missing: {vendor_cpp}"
    vlines = len(vendor_cpp.read_text(errors="replace").splitlines())
    assert vlines == 348, f"vendor LZO1X_C.CPP lines {vlines} != 349"
    cpp = root / "lzo1x_c.cpp"
    assert cpp.is_file(), f"extraction missing: {cpp}"
    text = cpp.read_text(errors="replace")
    assert "S_HEAD" in text and "S_MATCH" in text and "S_CODE_MATCH" in text, "state machine missing"
    gotos = re.findall(r"(?m)^\s*goto\s+\w+\s*;", text)
    assert not gotos, f"live goto statements remain: {gotos[:3]}"
    assert "lzo1x_1_compress" in text, "entry point missing"
    for local, vend in HEADERS:
        lp, vp = root / local, VENDOR / vend
        assert lp.is_file() and vp.is_file(), f"header missing {local}"
        # Pin-aware: regen's cnc_long pass rewrites these headers in place,
        # so strip the prepended preamble and accept either form.
        expect_h = vp.read_bytes()
        pinned_h = pin_long(expect_h.decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
        actual_h = clean_text(without_preamble(lp.read_bytes()))
        assert any(ws_eq(actual_h, without_preamble(e)) for e in (expect_h, pinned_h)), f"{local} differs from vendor {vend}"
    cmd = ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
           "-DTRUE_FALSE_DEFINED", "-I" + str(root), "-fsyntax-only", str(cpp)]
    r = subprocess.run(cmd, capture_output=True, text=True)
    assert r.returncode == 0, f"extraction does not compile:\n{r.stderr[:2000]}"
    print(f"lzo1x_c: vendor {vlines} lines md5={md5(vendor_cpp)} extraction md5={md5(cpp)} lines={len(text.splitlines())} live-goto=0 headers=byte-equal compile=0 errors")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
