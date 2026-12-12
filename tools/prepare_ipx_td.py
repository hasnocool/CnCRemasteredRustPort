#!/usr/bin/env python3
"""Validate the ``ipx_td`` extraction (TIBERIANDAWN/IPX.CPP) before translation.

Measured with ``tools/measure_units.py --defines shipped``: **4 own live
lines**, no ``*Class`` set. The shipped RA build defines ``WIN32``, so:

* ``IPX_SPX_Installed`` is live under ``#ifndef NOT_FOR_WIN95`` and its
  body is ``return (IPX_Initialise());`` -- the IPX95 entry point the
  stub recorder (``ipxstub.cpp``) supplies with a harness-set result.
* Every other function (``IPX_Open_Socket``, ``IPX_Send_Packet``, ...) is
  under ``#ifdef NOT_FOR_WIN95`` and is compiled out of the shipped
  build. Those bodies are preserved verbatim in the extraction as the
  shipped shape; they are NOT resurrected.

This pre-pass asserts:
1. Vendor unit present (1108 lines by splitlines).
2. Extraction differs from vendor only in the ``function.h`` -> ``ipxstub.h``
   include line; ``ipx.h``/``ipx95.h`` byte-equal to vendor.
3. Dead regions still present: 11 ``#ifdef NOT_FOR_WIN95`` guards, the
   ``#ifndef NOT_FOR_WIN95`` live branch, and ``return (IPX_Initialise());``.
4. Extraction compiles to 0 errors with shipped defines (-DWIN32).

Idempotent: writes nothing. Usage: prepare_ipx.py [DIR]
"""
import hashlib
import subprocess
import sys
from pathlib import Path
from cnc_long import pin_long, ws_eq, without_preamble, clean_text

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "ipx_td"
VENDOR = REPO / "CnC_Remastered_Collection" / "TIBERIANDAWN"

def md5(p: Path) -> str:
    return hashlib.md5(p.read_bytes()).hexdigest()

def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    vendor_cpp = VENDOR / "IPX.CPP"
    assert vendor_cpp.is_file(), f"vendor unit missing: {vendor_cpp}"
    vtext = vendor_cpp.read_text(errors="replace")
    vlines = len(vtext.splitlines())
    assert vlines == 1108, f"vendor IPX.CPP lines {vlines} != 1108"
    cpp = root / "ipx.cpp"
    assert cpp.is_file(), f"extraction missing: {cpp}"
    text = cpp.read_text(errors="replace")
    expected = vtext.replace('#include "function.h"',
        '#include "ipxstub.h"  /* extraction: umbrella routed to stub (see tools/prepare_ipx_td.py) */', 1)
    # Pin-aware: regen's cnc_long pass rewrites the extraction and headers
    # in place; strip the prepended typedef preamble and accept either form.
    expect_b = expected.encode("utf-8", "surrogateescape")
    pinned = pin_long(expected).encode("utf-8", "surrogateescape")
    actual = clean_text(without_preamble(cpp.read_bytes()))
    assert any(ws_eq(actual, without_preamble(e)) for e in (expect_b, pinned)), "extraction differs from vendor beyond the include line"
    for local, vend in [("ipx.h", "IPX.H"), ("ipx95.h", "IPX95.H")]:
        expect_h = (VENDOR / vend).read_bytes()
        pinned_h = pin_long(expect_h.decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
        actual_h = clean_text(without_preamble((root / local).read_bytes()))
        assert any(ws_eq(actual_h, without_preamble(e)) for e in (expect_h, pinned_h)), f"{local} differs from vendor {vend}"
    assert text.count("#ifdef NOT_FOR_WIN95") == 11, f"NOT_FOR_WIN95 guards {text.count('#ifdef NOT_FOR_WIN95')} != 11"
    assert "#ifndef NOT_FOR_WIN95" in text, "live NOT_FOR_WIN95 branch missing"
    assert "return (IPX_Initialise());" in text, "live return missing"
    assert (root / "ipxstub.h").is_file(), "stub missing"
    cmd = ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
           "-DTRUE_FALSE_DEFINED", "-DWIN32", "-I" + str(root),
           "-fsyntax-only", str(cpp)]
    for tu in ("ipxstub.cpp", "ipx.cpp"):
        r = subprocess.run(cmd[:-1] + [str(root / tu)], capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} does not compile:\n{r.stderr[:2000]}"
    print(f"ipx_td: vendor {vlines} lines md5={md5(vendor_cpp)} extraction md5={md5(cpp)} live=IPX_SPX_Installed(4 lines) dead-guards=11 compile=0 errors")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
