#!/usr/bin/env python3
"""Validate the ``ipx`` extraction (REDALERT/IPX.CPP) before translation.

Measured with ``tools/measure_units.py --defines shipped``: **4 own live
lines**, no ``*Class`` set. The shipped RA build defines ``WIN32``, so:

* ``IPX_SPX_Installed`` is live but its body is ``return false;`` followed
  by a ``#ifdef WIN32`` branch whose real work sits under ``#if (0)//PG``
  (and a ``#ifdef TIBERIAN_SUN`` alternative the shipped build never
  defines). Net live behaviour: always return 0.
* Every other function (``IPX_Open_Socket``, ``IPX_Send_Packet``, ...) is
  under ``#ifndef WIN32`` -- "WIN32 version is in IPX95.CPP" -- and is
  compiled out of the shipped build. Those bodies are preserved verbatim
  in the extraction as the shipped shape; they are NOT resurrected.

This pre-pass asserts:
1. Vendor unit present (1164 lines by splitlines; assignment says 1165).
2. Extraction differs from vendor only in the ``function.h`` -> ``ipxstub.h``
   include line; ``ipx.h``/``ipx95.h`` byte-equal to vendor.
3. Dead regions still present: 11 ``#ifndef WIN32`` guards, the ``#if (0)``
   PG block, and the live ``return false;``.
4. Extraction compiles to 0 errors with shipped defines (-DWIN32).

Idempotent: writes nothing. Usage: prepare_ipx.py [DIR]
"""
import hashlib
import subprocess
import sys
from pathlib import Path
from cnc_long import pin_long, ws_eq, without_preamble, clean_text

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "ipx"
VENDOR = REPO / "CnC_Remastered_Collection" / "REDALERT"

def md5(p: Path) -> str:
    return hashlib.md5(p.read_bytes()).hexdigest()

def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    vendor_cpp = VENDOR / "IPX.CPP"
    assert vendor_cpp.is_file(), f"vendor unit missing: {vendor_cpp}"
    vtext = vendor_cpp.read_text(errors="replace")
    vlines = len(vtext.splitlines())
    assert vlines == 1164, f"vendor IPX.CPP lines {vlines} != 1164"
    cpp = root / "ipx.cpp"
    assert cpp.is_file(), f"extraction missing: {cpp}"
    text = cpp.read_text(errors="replace")
    expected = vtext.replace('#include "function.h"',
        '#include "ipxstub.h"  /* extraction: umbrella routed to stub (see tools/prepare_ipx.py) */', 1)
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
    assert text.count("#ifndef WIN32") == 11, f"#ifndef WIN32 guards {text.count('#ifndef WIN32')} != 11"
    assert "#if (0)//PG" in text, "dead PG block missing"
    assert "return false;" in text, "live return missing"
    assert (root / "ipxstub.h").is_file(), "stub missing"
    cmd = ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
           "-DTRUE_FALSE_DEFINED", "-DWIN32", "-I" + str(root),
           "-fsyntax-only", str(cpp)]
    r = subprocess.run(cmd, capture_output=True, text=True)
    assert r.returncode == 0, f"extraction does not compile:\n{r.stderr[:2000]}"
    print(f"ipx: vendor {vlines} lines md5={md5(vendor_cpp)} extraction md5={md5(cpp)} live=IPX_SPX_Installed(4 lines) dead-guards=11 compile=0 errors")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
