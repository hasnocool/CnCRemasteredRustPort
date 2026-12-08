#!/usr/bin/env python3
"""Normalise the CnC data-table extractions for cpp2rust.

`DTABLE.CPP` and `ITABLE.CPP` are pure lookup data: no includes, no classes, no
code. `ITABLE` needs nothing at all (`unsigned short` is 16 bits everywhere CnC
runs). `DTABLE` declares `long DiffTable[]`, and Win32 `long` is 32 bits while
x86_64 `long` is 64, so an unpinned table silently doubles in stride and every
read returns the wrong entry.

Rewrites:
  * `long` -> `int32_t` (DTABLE only)
  * prepends `<stdint.h>`, which has no other use

Usage: prepare_data_tables.py dtable.cpp [itable.cpp ...]
"""
import re
import sys
from pathlib import Path


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    for name in sys.argv[1:]:
        path = Path(name)
        text = path.read_text()
        original = text
        if "DiffTable[]" in text or "long " in text:
            text = re.sub(r"\blong\b", "int32_t", text)
        if "#include <stdint.h>" not in text:
            text = "#include <stdint.h>\n" + text
        if text == original:
            print(f"already prepared {path}")
            continue
        path.write_text(text)
        print(f"prepared {path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())