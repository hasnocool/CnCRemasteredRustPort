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
	shift &= 31;
	if (shift == 0) {
		return value;
	}
	return (cnc_long)(((uint32_t)value << shift) | ((uint32_t)value >> (32 - shift)));
}
"""


_IDENT = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")


def _replace_tokens(text: str) -> str:
    """Replace `long`/`_lrotl(` identifier tokens only.

    Comments, string literals, character literals and raw strings are copied
    verbatim (same skip-noncode approach as fix_label_shadows.py's tokenizer,
    but with C++ comment nesting rules: block comments do not nest). A plain
    regex also rewrote prose such as "long word" inside comments.
    """
    out = []
    i, n = 0, len(text)
    while i < n:
        c = text[i]
        if text.startswith("//", i):
            j = text.find("\n", i)
            j = n if j < 0 else j
            out.append(text[i:j])
            i = j
            continue
        if text.startswith("/*", i):
            j = text.find("*/", i + 2)
            j = n if j < 0 else j + 2
            out.append(text[i:j])
            i = j
            continue
        if c == '"':
            j = i + 1
            while j < n:
                if text[j] == "\\":
                    j += 2
                    continue
                if text[j] == '"':
                    j += 1
                    break
                j += 1
            out.append(text[i:j])
            i = j
            continue
        if c == "'":
            # Digit separator (1'000'000) is code punctuation, not a literal.
            if i > 0 and text[i - 1].isdigit() and i + 1 < n and text[i + 1].isdigit():
                out.append(c)
                i += 1
                continue
            j = i + 1
            closed = False
            while j < n and text[j] != "\n":
                if text[j] == "\\":
                    j += 2
                    continue
                if text[j] == "'":
                    closed = True
                    j += 1
                    break
                j += 1
            if closed:
                out.append(text[i:j])
                i = j
                continue
            out.append(c)
            i += 1
            continue
        if c.isalpha() or c == "_":
            m = _IDENT.match(text, i)
            word, j = m.group(0), m.end()
            # Raw string: [encoding]R"delim( ... )delim" -- copy verbatim.
            if word.endswith("R") and j < n and text[j] == '"':
                k = j + 1
                while k < n and text[k] != "(" and text[k] not in ' \t\n\\"':
                    k += 1
                if k < n and text[k] == "(":
                    close = ")" + text[j + 1:k] + '"'
                    e = text.find(close, k + 1)
                    e = n if e < 0 else e + len(close)
                    out.append(text[i:e])
                    i = e
                    continue
            if word == "long":
                out.append("cnc_long")
            elif word == "_lrotl" and j < n and text[j] == "(":
                out.append("cnc_lrotl")
            else:
                out.append(word)
            i = j
            continue
        out.append(c)
        i += 1
    return "".join(out)


def transform(text: str, add_helper: bool) -> str:
    text = _replace_tokens(text)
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
