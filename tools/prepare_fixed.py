#!/usr/bin/env python3
"""Normalise the CnC `fixed` extraction for cpp2rust.

`fixed.h` uses the MSVC `__int64` spelling for the 64-bit intermediate product.
clang accepts `__int64` as an extension, but the identifier is a Windows-ism
and cpp2rust maps it to whatever the host's equivalent is, so make the width
explicit with `uint64_t` instead.

The union mixes an `unsigned int Raw` with a bitfield-free struct of two
`unsigned short`, which cpp2rust handles correctly (no bitfields here), so no
further pre-pass is needed.

Usage: prepare_fixed.py fixed.h fixed.cpp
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
    # No include block at all: put it just before the class it belongs to.
    for marker in ("class fixed", "class RandomClass", "class CRCEngine"):
        if marker in text:
            return text.replace(marker, "#include <stdint.h>\n\n" + marker, 1)
    return text


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    for name in sys.argv[1:]:
        path = Path(name)
        text = path.read_text()
        original = text
        text = re.sub(r"\bunsigned\s+__int64\b", "uint64_t", text)
        text = re.sub(r"\b__int64\b", "int64_t", text)
        text = insert_stdint(text)
        if text == original:
            print(f"already prepared {path}")
            continue
        path.write_text(text)
        print(f"prepared {path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())