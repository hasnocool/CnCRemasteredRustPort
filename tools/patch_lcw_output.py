#!/usr/bin/env python3
"""Apply the semantic fixes the LCW translation needs.

`REDALERT/LCW.CPP` is x86 code that cpp2rust copies literally. Three of those
copies are undefined behaviour in Rust although they work on x86:

1. **Unaligned 32-bit stores.** The long-run branch writes two `unsigned`
   words at a time through an `unsigned *`, so the destination need not be
   4-byte aligned. Replace the stores with `write_unaligned`.
2. **Pointers before the allocation.** `dest_ptr - offset` and
   `dest_ptr + 4 - (dest_ptr & 3)` compute addresses *before* the destination
   buffer; `offset()` on such a pointer is UB even when it is never
   dereferenced (the loops only compare against it and skip). Use
   `wrapping_offset`, which has no in-bounds requirement, so a malformed
   stream faults exactly like the original instead of being miscompiled.

Arithmetic already uses `wrapping_add` and truncating casts, matching the
original's 32-bit unsigned arithmetic.

Usage: patch_lcw_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

REPLACEMENTS: list[tuple[re.Pattern, str, str, int]] = [
    # 1. copy_ptr = dest_ptr - (byte + (op & 0x0f) << 8)   [short copy]
    (
        re.compile(r"dest_ptr\.offset\(\s*-\("),
        "dest_ptr.wrapping_offset(-(",
        "wrapping_offset for short-copy back reference",
        1,
    ),
    # 2. copy_ptr = dest_ptr + 4 - (dest_ptr & 3)            [long run align]
    (
        re.compile(
            r"dest_ptr\s*\.offset\(\(4\)\s*as\s*isize\)\s*"
            r"\.offset\(-\(\(\(dest_ptr\s*as\s*usize\)\s*&\s*\(\s*3_usize\s*\)\)\s*as\s*isize\)\)"
        ),
        "dest_ptr\n                        .wrapping_offset((4) as isize)\n"
        "                        .wrapping_offset(-(((dest_ptr as usize) & (3_usize)) as isize))",
        "wrapping_offset for long-run word alignment",
        1,
    ),
    # 3. *word_dest_ptr = word_data;  *(word_dest_ptr + 1) = word_data;
    (
        re.compile(r"\(\*word_dest_ptr\)\s*=\s*word_data;"),
        "word_dest_ptr.write_unaligned(word_data);",
        "write_unaligned for long-run word doubling",
        1,
    ),
    (
        re.compile(
            r"\(\*\(word_dest_ptr\.offset\(\(1\)\s*as\s*isize\)\)\)\s*=\s*word_data;"
        ),
        "word_dest_ptr\n                            .offset((1) as isize)\n"
        "                            .write_unaligned(word_data);",
        "write_unaligned for long-run word doubling (second word)",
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
                f"patch_lcw_output: found {count} matches, expected {expected} "
                f"({why})",
                file=sys.stderr,
            )
            return 1
    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())