#!/usr/bin/env python3
"""Apply the semantic fixes the `fixed` translation needs.

`fixed::operator<<=` / `operator>>=` shift `unsigned int` by a runtime value. On
MSVC that is an x86 `shl`/`shr`, which masks the count to five bits; Rust's
`<<` panics in debug builds when the count reaches the type width. Use
`wrapping_shl` / `wrapping_shr`, which matches the original's behaviour instead
of panicking.

Everything else (the 64-bit intermediates, the divide rounding) already uses
`wrapping_*` arithmetic, so it reproduces the 32-bit Win32 semantics.

Usage: patch_fixed_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

REPLACEMENTS: list[tuple[re.Pattern, str, str, int]] = [
    (
        re.compile(r"\(\*this\)\.Data\.Raw >>= rvalue;"),
        "(*this).Data.Raw = (*this).Data.Raw.wrapping_shr(rvalue);",
        "wrapping_shr for operator>>=",
        1,
    ),
    (
        re.compile(r"\(\*this\)\.Data\.Raw <<= rvalue;"),
        "(*this).Data.Raw = (*this).Data.Raw.wrapping_shl(rvalue);",
        "wrapping_shl for operator<<=",
        1,
    ),
]


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    for pattern, replacement, why, expected in REPLACEMENTS:
        text, count = pattern.subn(replacement, text)
        if count != expected:
            print(
                f"patch_fixed_output: found {count} matches, expected {expected} ({why})",
                file=sys.stderr,
            )
            return 1
    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())