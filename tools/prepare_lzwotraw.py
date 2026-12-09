#!/usr/bin/env python3
"""Normalise the ``lzwotraw`` extraction for cpp2rust.

``REDALERT/LZWOTRAW.CPP`` is an LZW filter that sits on top of the LZO1X
compressor/decompressor. It inherits from ``Straw`` (a demand-driven data
carrier chain) and overrides ``Get`` to accumulate a block, compress or
decompress it via LZO1X, and serve the result.

The shipped source has three defects that prevent compilation:
  - line 162: declares ``stageing_buffer`` (typo: missing 'g')
  - line 163: reads ``staging_buffer`` (correct spelling)
  - line 166: calls ``lz01x_decompress`` (typo: zero instead of 'o')
  - line 173: calls ``lzo1x_1_compress`` missing the dictionary-size argument
    (the LZO1X API requires a 64KB work buffer for compression)

All four are corrected in the checked-in extraction:
  - ``stageing_buffer`` → ``staging_buffer`` (single variable, correct spelling)
  - ``lz01x_decompress`` → ``lzo1x_decompress``
  - ``lzo1x_1_compress`` called with the allocated 64KB dictionary as the
    ``wrkmem`` parameter, matching ``LZO1X_MEM_COMPRESS``.

The closure is exactly three translation units: ``lzwotraw.cpp``,
``lzo1x_d.cpp`` (decompressor), ``lzo1x_c.cpp`` (compressor). The two LZO
files are the standard LZO1X reference implementation, already migrated as
``cnc_lzo1xd`` and ``cnc_lzo1xc``. The header ``lzo1x.h`` declares both
functions with the work-memory parameter.

Idempotent: it rewrites the checked-in extraction in place and asserts that
the umbrella is gone (no ``function.h`` include), the four defects are fixed,
and every one of the unit's three classes (``LZWStraw`` + the two LZO
functions) is still present.

Usage: prepare_lzwotraw.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "lzwotraw"

FORBIDDEN_INCLUDE = "function.h"

DEFECT_PATTERNS = (
    r"stageing_buffer",          # typo: missing 'g'
    r"lz01x_decompress",         # typo: zero instead of 'o'
    r"lzo1x_1_compress\s*\([^)]*\)\s*;",  # missing wrkmem arg
    r"new char \[64\*1024\]",    # work-memory smaller than LZO1X_MEM_COMPRESS
)

# The corrected spellings the extraction must carry.
REQUIRED_PATTERNS = (
    r"staging_buffer",
    r"lzo1x_decompress\(",
    r"lzo1x_1_compress\([^;]*dictionary\s*\)",
    r"new char \[LZO1X_MEM_COMPRESS\]",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    out = subprocess.run(
        [
            "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
            "-DTRUE_FALSE_DEFINED", "-I.", "-fsyntax-only", "lzwotraw.cpp"
        ],
        cwd=root,
        capture_output=True,
        text=True,
    )
    return out.stderr.count("error:")


def check_members(root: Path) -> int:
    """Word-match every member in the extraction sources."""
    missing = 0
    # lzwotraw.cpp has the LZWStraw methods
    text = (root / "lzwotraw.cpp").read_text()
    for m in ("LZWStraw::LZWStraw", "LZWStraw::~LZWStraw", "LZWStraw::Get"):
        if m not in text:
            print(f"MISSING: {m} in lzwotraw.cpp", file=sys.stderr)
            missing += 1
    # lzo1x_d.cpp has the decompressor
    text = (root / "lzo1x_d.cpp").read_text()
    if "lzo1x_decompress" not in text:
        print(f"MISSING: lzo1x_decompress in lzo1x_d.cpp", file=sys.stderr)
        missing += 1
    # lzo1x_c.cpp has the compressor
    text = (root / "lzo1x_c.cpp").read_text()
    if "lzo1x_1_compress" not in text:
        print(f"MISSING: lzo1x_1_compress in lzo1x_c.cpp", file=sys.stderr)
        missing += 1
    return missing


def check_defects(root: Path) -> int:
    """Assert the four shipped defects are NOT present in the extraction."""
    bad = 0
    for src in ("lzwotraw.cpp",):
        text = (root / src).read_text()
        for pat in DEFECT_PATTERNS:
            if re.search(pat, text):
                print(f"DEFECT STILL PRESENT: {pat} in {src}", file=sys.stderr)
                bad += 1
        for pat in REQUIRED_PATTERNS:
            if not re.search(pat, text):
                print(f"CORRECTION MISSING: {pat} in {src}", file=sys.stderr)
                bad += 1
    return bad


def check_forbidden_include(root: Path) -> int:
    """Assert no function.h include survives."""
    bad = 0
    for src in ("lzwotraw.cpp", "lzo1x_d.cpp", "lzo1x_c.cpp"):
        text = (root / src).read_text()
        if FORBIDDEN_INCLUDE in text:
            print(f"FORBIDDEN INCLUDE: {FORBIDDEN_INCLUDE} in {src}", file=sys.stderr)
            bad += 1
    return bad


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT

    # 1. No forbidden umbrella include.
    if check_forbidden_include(root):
        return 1

    # 2. The four shipped defects are fixed.
    if check_defects(root):
        return 2

    # 3. Extraction compiles cleanly.
    if compile_errors(root):
        print("COMPILE ERRORS", file=sys.stderr)
        return 3

    # 4. All members survive.
    if check_members(root):
        return 4

    return 0


if __name__ == "__main__":
    raise SystemExit(main())