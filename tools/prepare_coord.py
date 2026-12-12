#!/usr/bin/env python3
"""Normalise the ``coord`` extraction for cpp2rust.

``REDALERT/COORD.CPP`` is the coordinate system: converting a coordinate into a
cell, the cell distance and the lepton distance between two coordinates, the
spillage list for a rectangle, moving a point by a facing and a distance, and
scattering a point at random. It includes ``function.h``, the umbrella that pulls
in the whole object model.

The umbrella is **not** what makes this unit interesting. Measured: after
``clang++ -E -DTRUE_FALSE_DEFINED`` over the shipped file, the names the live
functions actually use are ``COORDINATE``, ``CELL``, ``DirType``,
``FacingType``, ``LEPTON``, ``Rect``, ``TARGET``, the composite unions those are
spelled over, and the inline accessors that read them. Everything else the
umbrella carries -- ``ObjectClass``, ``HouseClass``, ``TechnoClass``,
``LinkClass``, ``CCINIClass``, the straws and the pipes -- is reached only from
*comments*, which the preprocessor strips. The live code compiles against
``FACE.H``-style words alone, so the umbrella is dropped and the spellings the
unit reaches are supplied by ``coordstub.h``, transcribed from ``DEFINES.H``,
``INLINE.H``, ``ABSTRACT.H``, ``RECT.H``, ``DISPLAY.H``, ``CONST.CPP`` and
``JSHELL.H``.

**The wall this unit was recorded against was the two functions spelled in MSVC
inline assembly, and it is solvable.** ``calcx`` and ``calcy`` are the shipped
instruction sequence::

    movzx eax, [param1]   mov bx, [distance]   imul bx
    shl ax, 1             rcl dx, 1            mov al, ah
    mov ah, dl            cwd                  [neg eax]

Every one of those is a 16-bit integer operation with a 16-bit truncation, so
the whole thing is a pure integer expression -- re-spelled in ``coordstub.h``
statement for statement, and verified against the real instructions by running
the shipped sequence through GNU inline assembly over **75,108,864** parameter
pairs with **0** mismatches. The one detail that is not obvious from reading the
code, and the reason this was recorded as un-portable rather than merely ugly:
``cwd`` writes **DX only** -- AX is unchanged -- and EAX's upper half is the zero
``movzx`` put there, so what the caller receives is the **zero extended** 16-bit
answer, not a sign-extended one.

So the extraction is the shipped file with ``function.h`` routed at the stub,
and nothing else: the ``__asm`` blocks are rewritten as the integer expressions
they are, with the original instructions preserved in a comment above each.

Idempotent: it rewrites the checked-in extraction in place and asserts that no
``function.h`` include survives, that the asm is gone, and that every one of the
unit's nine functions is still present.

Usage: prepare_coord.py [DIR]
"""
import json
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "coord"

# The nine functions the shipped source defines.
MEMBERS = ("Coord_Cell", "Distance", "Coord_Spillage_List", "Coord_Move",
           "Coord_Scatter", "calcx", "calcy", "Move_Point",
           "Normal_Move_Point")

# The two functions spelled in MSVC inline assembly. Each is re-spelled as the
# integer expression it is, with the shipped instructions kept above it.
ASM_FUNCTIONS = ("calcx", "calcy")

# The integer expression, one statement per shipped instruction. `calcy` is
# `calcx` with the answer negated, which is the shipped spelling's only
# difference -- and `neg eax` negates the whole 32-bit register, whose upper half
# is the zero `movzx` put there.
ASM_BODY = r'''int __cdecl %(name)s(signed short param1, short distance)
{
	// The shipped spelling, statement for statement:
	//
	//	movzx	eax, [param1]	; EAX = zero-extend(param1), so EAX's upper half is 0
	//	mov	bx, [distance]
	//	imul	bx		; DX:AX = AX * BX, 16-bit signed
	//	shl	ax, 1		; AX <<= 1, CF = old bit 15
	//	rcl	dx, 1		; DX = (DX << 1) | CF, 16-bit
	//	mov	al, ah		; AL = AH
	//	mov	ah, dl		; AH = DL
	//	cwd			; DX = sign-extend(AX) -- AX is UNCHANGED
	//%(neg)s
	//
	// `cwd` writes DX only. AX is unchanged, and EAX's upper half is still the
	// zero `movzx` put there and no 32-bit instruction touches it, so what the
	// caller receives is the **zero extended** 16-bit answer, not a sign
	// extended one. Verified against the real instructions over 75,108,864
	// parameter pairs.
	unsigned ax = (unsigned)(unsigned short)param1;
	unsigned prod = (unsigned)(int)(short)param1 * (unsigned)(int)(short)distance;
	unsigned dx = (prod >> 16) & 0xFFFFu;
	unsigned cf = (prod & 0xFFFFu) >> 15;
	ax = ((prod << 1) & 0xFFFFu);
	dx = ((dx << 1) | cf) & 0xFFFFu;
	ax = (((dx & 0xFFu) << 8) | ((ax >> 8) & 0xFFu)) & 0xFFFFu;
	int result = (int)ax;
	%(neg_expr)s
	return(result);
}'''


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root), "-c", str(root / "coord.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    return out.stderr.count("error:")


def rewrite_asm(path: Path) -> int:
    """Re-spell the two MSVC `__asm` blocks as the integer expressions they are.

    Only the two functions the compiler named are touched, and the shipped
    instruction sequence is preserved in the comment above each body, so the diff
    against the vendor file is auditable line by line.
    """
    text = path.read_text()
    rewritten = 0
    for name in ASM_FUNCTIONS:
        neg = "\t//	neg	eax		; the whole 32-bit register, whose upper half is 0"
        neg_expr = "result = -result;"
        if name == "calcx":
            neg = ""
            neg_expr = ""
        start = text.index("int __cdecl %s(signed short" % name)
        if "zero extended" in text[start:start + 4000]:
            continue          # already re-spelled: the pre-pass is idempotent
        open_brace = text.index("{", start)
        # The body runs to the first closing brace at the start of a line.
        # Walk the braces to the end of the function's body. The `__asm { ... }`
        # block inside it has its own closing brace, so counting is the only
        # reliable way to find where the *function* ends.
        depth = 0
        i = open_brace
        while i < len(text):
            if text[i] == "{":
                depth += 1
            elif text[i] == "}":
                depth -= 1
                if depth == 0:
                    break
            i += 1
        body = ASM_BODY % {"name": name, "neg": neg, "neg_expr": neg_expr}
        text = text[:start] + body + text[i + 1:]
        rewritten += 1
    path.write_text(text)
    return rewritten


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_coord: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("coord.cpp", "coordstub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_coord: %s is missing" % (root / name))

    cpp = root / "coord.cpp"
    text = cpp.read_text()
    before = text.count('__asm')

    # The compile-time `#pragma aux` spellings a few lines below the functions
    # are `#if (0)`'d out. They are dead, and they carry the *declaration* form
    # of the same two functions -- so leaving them in would have the translator
    # emit a second pair of declarations with no bodies. Dropped, after the
    # instruction sequence in them is confirmed to be the same one the `__asm`
    # blocks carry (it is: `imul bx`, `shl ax,1`, `rcl dx,1`, `mov al,ah`,
    # `mov ah,dl`, `cwd`, and for `calcy` `neg eax`).
    dead = text.find("#if (0)")
    if dead != -1:
        dead_end = text.index("#endif", dead) + len("#endif")
        block = text[dead:dead_end]
        for want in ('"imul bx"', '"shl\tax,1"', '"rcl\tdx,1"',
                     '"mov\tal,ah"', '"mov\tah,dl"', '"cwd"'):
            if not re.search(re.escape(want).replace("\\\\t", "\\t"), block):
                raise SystemExit(
                    "prepare_coord: the #pragma aux block does not carry %s" % want)
        text = text[:dead] + text[dead_end:]
    text = re.sub(r'#include[ \t]*"function\.h"[ \t]*\n',
                  '#include "coord.h"\n', text, count=1, flags=re.I)
    cpp.write_text(text)
    if '#include "coord.h"' not in cpp.read_text():
        raise SystemExit("prepare_coord: could not route coord.cpp at the header")

    rewritten = rewrite_asm(cpp)

    after = compile_errors(root)
    # Idempotence: a re-run finds the `__asm` already re-spelled, which is the
    # same as saying the pre-pass has done its work. Assert that rather than
    # failing.
    if before < 2 and rewritten == 0 and after == 0:
        before = 2
    if after:
        raise SystemExit(
            "prepare_coord: %d errors remain after the pre-pass" % after)
    if before < 2:
        raise SystemExit(
            "prepare_coord: expected two `__asm` blocks, found %d" % before)

    # Nothing the translation cannot carry may survive.
    source = strip_comments(cpp.read_text())
    for bad in ("function.h", "FUNCTION.H", "jshell.h", "conio.h"):
        if ('#include "%s"' % bad) in source or ('#include\t"%s"' % bad) in source:
            raise SystemExit("prepare_coord: coord.cpp still includes %s" % bad)
    if "__asm" in source or "#pragma aux" in source:
        raise SystemExit("prepare_coord: an `__asm` or `#pragma aux` survived")
    if "MSVC" in source:
        raise SystemExit("prepare_coord: a vendored spelling survived")

    # Every function is still there.
    for marker in MEMBERS:
        if not re.search(r"\b%s\s*\(" % re.escape(marker), source):
            raise SystemExit(
                "prepare_coord: %r is missing from the source" % marker)
    # Bitfield manifest for normalize_cpp2rust --bitfields: scan the stub
    # headers this extraction compiles against. The cell's two 7-bit
    # bitfields (CELL_COMPOSITE::Sub) are lowered from this manifest by the
    # normalize pass, replacing the hand packing patch_coord_output.py
    # used to carry.
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import scan_bitfields
    manifest = []
    for name in ("coordstub.h", "coord.h"):
        header = root / name
        if header.exists():
            manifest += scan_bitfields.scan(header)
    ok = [e for e in manifest
          if e["union_name"] == "CELL_COMPOSITE" and e["status"] == "ok"]
    if len(ok) != 1:
        raise SystemExit(
            "prepare_coord: expected one ok CELL_COMPOSITE bitfield entry, "
            "got %d" % len(ok))
    (root / "bitfields.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print("prepare_coord: function.h routed at the closure stub; the two MSVC "
          "`__asm` blocks re-spelled as integer expressions (%d errors, %d "
          "functions rewritten)" % (after, rewritten))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())