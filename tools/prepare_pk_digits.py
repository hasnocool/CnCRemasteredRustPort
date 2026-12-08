#!/usr/bin/env python3
"""Pin the Win32 widths the `pk` closure depends on.

The public-key closure is the first one that carries the long-precision
engine (`mp.cpp`, `int.h`) *and* blowfish (`blowfish.cpp`) in the same
translation unit set, and both are bit-significant on Win32 in ways an
unpinned x86_64 Linux build is not:

1. **`digit` is `unsigned long`.** `mp.h` defines it that way, and every
   `precision * sizeof(digit)` in the engine assumes it is 32 bits wide:
   `UNITSIZE` is 32 and the digit arrays are walked a 32-bit unit at a time.
   On x86_64 Linux `unsigned long` is 64 bits, so a 122-bit modulus decodes
   from its DER encoding as a 57-bit one -- the byte-order fixups in
   `XMP_Signed_Decode` walk the buffer backwards in *bytes*, and half the
   value lands outside the region that is later read back. The key exchange
   cannot work at all until this is pinned. Pinning `digit` to `uint32_t`
   also pins every local spelled `unsigned long` in `mp.cpp`, which are all
   carry/quotient temporaries for digit arithmetic.

2. **`BlowfishEngine`'s tables are `unsigned long`.** The same width pin the
   `blowfish` and `blwstraw` extractions already apply; without it this
   closure's blowfish would not agree with `cnc_blowfish`, and the payload
   half of the key exchange would differ from the crate that already
   verifies it.

3. **`RandomStraw::Seed_Long` and `PKey::Fast_Exponent` are `long`.** Both are
   32-bit Win32 values; `Fast_Exponent` in particular is a fixed constant the
   key maths depends on.

Idempotent: it rewrites the checked-in extraction in place and asserts that
no unpinned spelling survives, so running it twice is a no-op.

Usage: prepare_pk_digits.py [DIR]
"""
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "pk"

# Files whose `unsigned long` / `signed long` spellings mean a Win32 32-bit
# digit or a Win32 32-bit integer.
MP_FILES = ("mp.cpp", "mp.h", "int.h", "pk.cpp", "pk.h")


def rewrite(text: str, pairs) -> str:
    for old, new in pairs:
        text = text.replace(old, new)
    return text


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print(f"prepare_pk_digits: {root} is not a directory", file=sys.stderr)
        return 1

    # 1. The long-precision engine: `digit` is a 32-bit Win32 type.
    mp_h = root / "mp.h"
    text = mp_h.read_text()
    text = rewrite(text, [
        ("#define\tdigit\tunsigned long", "#define\tdigit\tuint32_t"),
        ("#define\tsigneddigit\tsigned long", "#define\tsigneddigit\tint32_t"),
    ])
    if "#include <stdint.h>" not in text:
        text = text.replace('#include\t<stdlib.h>',
                            '#include\t<stdlib.h>\n#include <stdint.h>', 1)
        if "#include <stdint.h>" not in text:
            text = '#include <stdint.h>\n' + text
    mp_h.write_text(text)

    # Every other spelling of the same widths in the engine and the key class.
    for name in MP_FILES:
        p = root / name
        text = p.read_text()
        text = rewrite(text, [
            ("unsigned long", "uint32_t"),
            ("signed long", "int32_t"),
        ])
        p.write_text(text)

    # `Fast_Exponent` is a Win32 32-bit constant, and `Seed_Long` takes one.
    pk_h = root / "pk.h"
    text = pk_h.read_text()
    text = rewrite(text, [
        ("static long Fast_Exponent(void) {return(65537L);}",
         "static uint32_t Fast_Exponent(void) {return(65537u);}"),
    ])
    if "#include <stdint.h>" not in text:
        text = text.replace('#include\t"int.h"', '#include <stdint.h>\n#include\t"int.h"', 1)
    pk_h.write_text(text)
    for name in ("rndstraw.h", "rndstraw.cpp"):
        p = root / name
        text = p.read_text()
        text = text.replace("Seed_Long(long seed)", "Seed_Long(int32_t seed)")
        text = text.replace("void RandomStraw::Seed_Long(long seed)",
                            "void RandomStraw::Seed_Long(int32_t seed)")
        p.write_text(text)

    # 2. Blowfish, the same way the blowfish and blwstraw extractions pin it.
    for name in ("blowfish.h", "blowfish.cpp"):
        p = root / name
        text = p.read_text()
        text = text.replace("unsigned long", "uint32_t")
        if "#include <stdint.h>" not in text:
            text = text.replace('#include\t<limits.h>',
                                '#include <stdint.h>\n#include\t<limits.h>', 1)
        if "#include <stdint.h>" not in text:
            text = text.replace('#include "blowfish.h"',
                                '#include <stdint.h>\n#include "blowfish.h"', 1)
        if "#include <stdint.h>" not in text:
            text = '#include <stdint.h>\n' + text
        p.write_text(text)

    # Nothing unpinned may survive.
    for name in ("mp.cpp", "mp.h", "int.h", "pk.h", "pk.cpp", "blowfish.h",
                 "blowfish.cpp", "rndstraw.h", "rndstraw.cpp"):
        text = (root / name).read_text()
        for bad in ("unsigned long", "signed long"):
            if bad in text:
                print(f"prepare_pk_digits: {name} still has '{bad}'",
                      file=sys.stderr)
                return 1
    if "#define\tdigit\tuint32_t" not in mp_h.read_text():
        print("prepare_pk_digits: digit was not pinned", file=sys.stderr)
        return 1
    print(f"prepare_pk_digits: {root.name} pinned (digit, blowfish tables, Fast_Exponent)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())