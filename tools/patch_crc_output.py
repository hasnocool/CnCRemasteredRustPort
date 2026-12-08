#!/usr/bin/env python3
"""Apply the two semantic fixes the CRC translation needs.

`REDALERT/CRC.CPP` relies on two x86/32-bit assumptions that cpp2rust copies
literally into Rust, where they are undefined behaviour or panic:

1. **Unaligned long loads.** The bulk loop casts an arbitrary `char const *`
   to `long const *` and dereferences it. The generated Rust does the same with
   `*const i32`, which is UB when the buffer is not 4-byte aligned. Replace the
   dereference with `read_unaligned()`.
2. **Signed overflow.** `_lrotl(CRC, 1) + value` wraps on 32-bit MSVC. Rust `+`
   panics in debug builds and is undefined with overflow checks off, so use
   `wrapping_add`.

Both replacements are asserted, so a future re-translation that changes shape
fails loudly instead of silently reintroducing the bug.

Usage: patch_crc_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# Whitespace-tolerant: cpp2rust's own rustfmt step may or may not have run.
REPLACEMENTS: list[tuple[re.Pattern, str, str, int]] = [
    (
        re.compile(
            r"\)\s*\+\s*\(\s*\(\s*\*\s*this\s*\)\s*\.\s*StagingBuffer\s*\.\s*Composite\s*\)"
        ),
        r").wrapping_add((*this).StagingBuffer.Composite)",
        "wrapping_add for staging-buffer contribution",
        1,
    ),
    (
        re.compile(
            r"\)\s*\+\s*\(\s*\*\s*longptr\s*\.\s*postfix_inc\(\)\s*\)"
        ),
        r").wrapping_add(longptr.postfix_inc().read_unaligned())",
        "wrapping_add + read_unaligned for bulk longword loop",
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
                f"patch_crc_output: found {count} matches, expected {expected} "
                f"({why})",
                file=sys.stderr,
            )
            return 1
    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
