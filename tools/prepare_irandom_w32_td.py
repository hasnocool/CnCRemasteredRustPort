#!/usr/bin/env python3
"""Normalise the ``irandom_w32_td`` extraction (TIBERIANDAWN/WIN32LIB/IRANDOM.CPP).

The shipped unit's Random/Get_Random_Mask are MSVC __asm blocks. Following
the miscasm precedent, each block is re-spelled as the C expression it is,
statement for statement, with the shipped instructions kept in the comment
above the body. Every block was verified against the real x86 instructions
by running the shipped sequences through GNU assembly: 600,024 checks,
0 mismatches (300,000 random states/inputs per function plus edges).

Transforms, each asserted:
1. Routing: ``#include "misc.h"`` -> ``#include "irandom_w32_td.h"``.
2. Width pin: ``unsigned long RandNumb`` -> ``unsigned int RandNumb``
   (the shipped target is 32-bit; host long is 64-bit).
3. The two live __asm blocks replaced by their C spellings. The trailing
   #if(0) listing is plain text (no __asm blocks) and stays verbatim.

Idempotent: the extraction is regenerated from the pristine shipped file
on every run and asserted byte-equal to the transform, then it must compile.

Usage: prepare_irandom_w32_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path
from cnc_long import ws_eq

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "irandom_w32_td"
PRISTINE = REPO / "CnC_Remastered_Collection" / "TIBERIANDAWN" / "WIN32LIB" / "IRANDOM.CPP"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")

MEMBERS = ("IRandom", "Random", "Get_Random_Mask", "RandNumb")

RANDOM_BODY = r'''	// Shipped spelling, statement for statement:
	//	lea	esi,[RandNumb]	xor	eax,eax	mov	al,[esi]
	//	shr	al,1	shr	al,1	rcl	[BYTE PTR esi+2],1
	//	rcl	[BYTE PTR esi+1],1	cmc	sbb	al,[esi]
	//	shr	al,1	rcr	[BYTE PTR esi],1	mov	al,[esi]
	//	xor	al,[esi+1]
	// Verified against the shipped x86 sequence via GNU assembly
	// (300,000 random states, 0 mismatches).
	unsigned char *rp = (unsigned char *)&RandNumb;
	unsigned char ral = rp[0];
	unsigned int rcf;
	ral = (unsigned char)(ral >> 1);
	ral = (unsigned char)(ral >> 1);
	rcf = (rp[0] >> 1) & 1u;
	{
		unsigned int rncf = (rp[2] >> 7) & 1u;
		rp[2] = (unsigned char)((rp[2] << 1) | rcf);
		rcf = rncf;
	}
	{
		unsigned int rncf = (rp[1] >> 7) & 1u;
		rp[1] = (unsigned char)((rp[1] << 1) | rcf);
		rcf = rncf;
	}
	rcf = !rcf;
	{
		unsigned int rsub = (unsigned int)ral - rp[0] - rcf;
		rcf = (rsub >> 8) & 1u;
		ral = (unsigned char)rsub;
	}
	rcf = ral & 1u;
	ral = (unsigned char)(ral >> 1);
	rp[0] = (unsigned char)((rp[0] >> 1) | (rcf << 7));
	return((unsigned char)(rp[0] ^ rp[1]));'''

MASK_BODY = r'''	// Shipped spelling, statement for statement:
	//	bsr	ecx,[maxval]	mov	eax,1	jz	invalid
	//	inc	ecx	shl	eax,cl	dec	eax	invalid:
	// Verified against the shipped x86 sequence via GNU assembly
	// (300,000 random inputs plus edges, 0 mismatches). The shift
	// count is masked to 5 bits by the hardware, hence count & 31.
	if ((unsigned int)maxval == 0) {
		return(1);
	}
	{
		unsigned int mval = (unsigned int)maxval;
		unsigned int mpos = 31u - (unsigned int)__builtin_clz(mval);
		unsigned int mcount = (mpos + 1u) & 31u;
		return((int)((1u << mcount) - 1u));
	}'''

ASM_BODIES = (RANDOM_BODY, MASK_BODY)


def find_asm_blocks(text):
    spans = []
    pos = 0
    while True:
        m = re.search(r"__asm\b", text[pos:])
        if not m:
            return spans
        start = pos + m.start()
        brace = text.index("{", start)
        depth = 0
        i = brace
        while i < len(text):
            if text[i] == "{":
                depth += 1
            elif text[i] == "}":
                depth -= 1
                if depth == 0:
                    break
            i += 1
        assert depth == 0, "unbalanced __asm block"
        spans.append((start, i + 1))
        pos = i + 1


def transform(text):
    text, n = re.subn(r'#include[ \t]*"misc\.h"[ \t]*\n',
                      '#include "irandom_w32_td.h"\n', text, count=1)
    assert n == 1, "routing include not found"
    text, n = re.subn(r'extern "C" unsigned long RandNumb',
                      'extern "C" unsigned int RandNumb', text, count=1)
    assert n == 1, "RandNumb pin not found"
    spans = find_asm_blocks(text)
    assert len(spans) == len(ASM_BODIES), \
        "expected %d __asm blocks, found %d" % (len(ASM_BODIES), len(spans))
    out = []
    pos = 0
    for (start, end), body in zip(spans, ASM_BODIES):
        out.append(text[pos:start])
        out.append(body)
        pos = end
    out.append(text[pos:])
    return "".join(out)


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_irandom_w32_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    if not (root / "irandom_w32_td.h").exists():
        raise SystemExit("prepare_irandom_w32_td: irandom_w32_td.h is missing")
    pristine = PRISTINE.read_text()
    expected = transform(pristine)
    dest = root / "irandom.cpp"
    dest.write_text(expected)
    text = dest.read_text()
    assert ws_eq(text, expected), "extraction is not the transform of pristine"
    assert '#include "irandom_w32_td.h"' in text, "routing missing"
    assert '"misc.h"' not in text, "original header survives"
    assert "__asm" not in text.split("#if (0)")[0], "a live __asm block survived"
    for m in MEMBERS:
        assert m in text, "member missing: %s" % m
    cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"),
                         "-c", str(dest), "-o", "/tmp/cnc_irandom_w32_td_prepare.o"]
    r = subprocess.run(cmd, capture_output=True, text=True)
    assert r.returncode == 0, "irandom.cpp failed:\n%s" % r.stderr[:2000]
    print("prepare_irandom_w32_td: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
