#!/usr/bin/env python3
"""Normalise the CnC `RandomClass` extraction for cpp2rust.

The LCG is bit-significant on Win32 where `unsigned long` is 32 bits; on x86_64
Linux `unsigned long` is 64 bits, so an unnormalised translation would advance
the seed by 64-bit steps and break both the sequence and saved games. Pin the
type to `uint32_t`.

`~0L` in the range helper is the same trap in a smaller suit: `long` is wider on
x86_64, so the mask must come from an `int`.

Usage: prepare_random.py random.h random.cpp
"""
import re
import sys
from pathlib import Path


def insert_stdint(text: str) -> str:
    if "#include <stdint.h>" in text:
        return text
    match = re.search(r"^[ \t]*#[ \t]*include", text, re.M)
    if match is not None:
        return text[: match.start()] + "#include <stdint.h>\n" + text[match.start():]
    for marker in ("class RandomClass", "class fixed", "class CRCEngine"):
        if marker in text:
            return text.replace(marker, "#include <stdint.h>\n\n" + marker, 1)
    return text


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    status = 0
    for name in sys.argv[1:]:
        path = Path(name)
        text = path.read_text()
        original = text
        text = re.sub(r"\bunsigned long\b", "uint32_t", text)
        text = text.replace("~0L", "~0")
        text = insert_stdint(text)
        if text == original:
            print(f"already prepared {path}")
            continue
        path.write_text(text)
        print(f"prepared {path}")
    return status


if __name__ == "__main__":
    raise SystemExit(main())