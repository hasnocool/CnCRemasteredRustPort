#!/usr/bin/env python3
"""Normalise the CnC `CRCEngine` extraction for cpp2rust.

The original targets 32-bit Windows, where `long` is 32 bits and `_lrotl` is an
MSVC intrinsic. cpp2rust runs natively on x86_64 Linux, where `long` is 64 bits,
so the type must be pinned to `int32_t` *before* translation or the accumulator
and the 4-byte staging union silently become 8 bytes.

`_lrotl` is replaced by a portable 32-bit rotate helper. The helper is added to
the header that already includes `<stdlib.h>`.

Usage: prepare_crc.py crc.h crc.cpp ...
"""
import re
import sys
from pathlib import Path

HELPER = """/*
**	cpp2rust pre-pass: CnC targets 32-bit Windows. Pin `long` to 32 bits and
**	provide the MSVC `_lrotl` intrinsic as a portable helper.
*/
#include <stdint.h>
typedef int32_t cnc_long;
static inline cnc_long cnc_lrotl(cnc_long value, int shift)
{
	return (cnc_long)(((uint32_t)value << shift) | ((uint32_t)value >> (32 - shift)));
}
"""


def transform(text: str, add_helper: bool) -> str:
    text = re.sub(r"\blong\b", "cnc_long", text)
    text = text.replace("_lrotl(", "cnc_lrotl(")
    if add_helper:
        for include in ("#include\t<stdlib.h>", "#include <stdlib.h>"):
            if include in text:
                text = text.replace(include, include + "\n" + HELPER, 1)
                break
        else:
            raise SystemExit("prepare_crc: no <stdlib.h> include found for helper")
    return text


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    for name in sys.argv[1:]:
        path = Path(name)
        text = path.read_text()
        if "cnc_long" in text and "cnc_lrotl" in text:
            print(f"already prepared {path}")
            continue
        text = transform(text, add_helper='#include "crc.h"' not in text)
        path.write_text(text)
        print(f"prepared {path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
