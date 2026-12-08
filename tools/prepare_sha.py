#!/usr/bin/env python3
"""Normalise the CnC `SHAEngine` extraction for cpp2rust.

`sha.h` stores the digest in a union:

```cpp
union {
    unsigned long Long[5];
    unsigned char Char[20];
} SHADigest;
```

Five 32-bit longs are exactly 20 bytes, which is what the `Char` alias assumes.
On x86_64 Linux `unsigned long` is 64 bits, so the union would be 40 bytes wide
and `Char[20]` and `Long[5]` would no longer alias the same storage: the digest
would be silently wrong. Pin the whole module to 32-bit `long`.

This is the same class of pre-pass as `prepare_random.py`, and the same stakes:
the value is compared byte for byte against a published test vector.

Usage: prepare_sha.py sha.h sha.cpp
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
        text = re.sub(r"\bunsigned long\b", "uint32_t", text)
        text = re.sub(r"\blong\b", "int32_t", text)
        if "#include <stdint.h>" not in text:
            match = re.search(r"^[ \t]*#[ \t]*include", text, re.M)
            if match is not None:
                text = text[:match.start()] + "#include <stdint.h>\n" + text[match.start():]
            else:
                marker = "class SHAEngine"
                text = text.replace(marker, "#include <stdint.h>\n\n" + marker, 1)
        if text == original:
            print(f"already prepared {path}")
            continue
        path.write_text(text)
        print(f"prepared {path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())