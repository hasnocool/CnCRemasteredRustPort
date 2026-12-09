#!/usr/bin/env python3
"""Normalise the ``coord_td`` extraction for cpp2rust.

``TIBERIANDAWN/COORD.CPP`` is the coordinate system: the spillage list for an
object size, moving a point by a facing and a distance, moving a coordinate the
same way, and scattering one at random. It includes ``function.h``, the umbrella
that pulls in the whole object model.

Measured, the umbrella contributes nothing this unit's live code reaches:
``clang++ -E -DTRUE_FALSE_DEFINED`` over the shipped file resolves the live
lines to ``COORDINATE``, ``CELL``, ``DirType``, ``FacingType``/``FACING_COUNT``,
``MIN``, ``Fixed_To_Cardinal``, ``Pixel2Lepton``, the four inline accessors,
``XY_Coord``, ``Coord_Snap`` and ``Random_Pick`` -- and to no class at all
(``tools/measure_units.py`` reports ``classes: []``). The Red Alert twin's
closure also carries ``COORD_COMPOSITE``/``CELL_COMPOSITE``/``LEPTON_COMPOSITE``,
``Rect``, ``TargetClass`` and ``Direction``; the Tiberian Dawn copy spells none
of them, because it is typed directly over ``COORDINATE`` and ``CELL``. The stub
is asserted to carry *this* closure and to carry none of the Red Alert names --
inheriting the Red Alert stub here would compile, and would translate the wrong
unit.

Two things the shipped spelling needs and cannot get from the tree:

* ``calcx``/``calcy`` are MSVC ``__asm`` blocks, re-spelled statement for
  statement as the integer expression they are (the Red Alert record, reused
  verbatim: the two shipped blocks are the same instructions). ``cwd`` writes
  DX only, so the answer is the zero-extended 16-bit value, not a sign-extended
  one. The shipped instructions stay above the expression in a comment.
* ``Fixed_To_Cardinal`` is defined in ``COORDA.ASM``, not in ``COORD.CPP`` (the
  copy in the shipped file is under ``#ifdef OBSOLETE``), and ``MIN`` is used by
  the shipped file and defined nowhere in the tree. Both are shipped-semantics
  definitions in ``coordstub.h``, and this pre-pass asserts the stub is what
  supplies them.

**Constant sweep warning (from the plan):** the twin's constants must NOT be
assumed from the Red Alert crate. The Tiberian Dawn map is 64x64 cells (Red
Alert's is 128x128), and ``DIR_MAX`` is 254 (Red Alert's is 255). The
``patch_coord_td_output.py`` post-pass asserts the shipped values and fails on a
disagreement.

What the pre-pass does:

1. routes ``function.h`` at ``coord.h``, which includes ``coordstub.h``;
2. drops the ``#if (0)`` ``#pragma aux`` block, which carries *declarations* of
   the two asm functions with no bodies;
3. re-spells the two ``__asm`` blocks;
4. asserts the result compiles to 0 errors, every closure name is reached, every
   module member survives, and the stub carries this closure and not the Red
   Alert one.

Idempotent: it rewrites the checked-in extraction in place, guards each rewrite
on its post state, and asserts the result rather than the reduction.

Usage: prepare_coord_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "coord_td"

STUB = '#include "coord.h"'

# The five functions the shipped source defines and the live code reaches. The
# two functions under `#ifdef OBSOLETE` are compiled out and are not members.
MEMBERS = ("Coord_Spillage_List", "Coord_Move", "Coord_Scatter",
           "calcx", "calcy", "Move_Point")

# The closure the measurement names, and the shipped file each name comes from.
# `MIN` and `Random_Pick` expand at the use site, so they are checked in the
# source; the rest survive preprocessing.
CLOSURE = {
    "COORDINATE": "DEFINES.H",
    "CELL": "DEFINES.H",
    "DirType": "DEFINES.H",
    "FACING_COUNT": "DEFINES.H",
    "MAP_CELL_W": "DEFINES.H",
    "REFRESH_EOL": "DEFINES.H",
    "ICON_PIXEL_W": "DISPLAY.H",
    "ICON_PIXEL_H": "DISPLAY.H",
    "Fixed_To_Cardinal": "COORDA.ASM",
    "Pixel2Lepton": "CONST.CPP",
    "Coord_X": "FUNCTION.H",
    "Coord_Y": "FUNCTION.H",
    "Coord_XLepton": "FUNCTION.H",
    "Coord_YLepton": "FUNCTION.H",
    "XY_Coord": "FUNCTION.H",
    "Coord_Snap": "FUNCTION.H",
    "MIN": "(no shipped definition -- see coordstub.h's preamble)",
    "Random_Pick": "FUNCTION.H",
}
MACROS = {"MIN", "MAP_CELL_W", "REFRESH_EOL", "ICON_PIXEL_W", "ICON_PIXEL_H"}

# The Red Alert twin's closure. None of it may appear in this stub: the shipped
# Tiberian Dawn unit is typed over COORDINATE/CELL and reads bytes, so a stub
# that carries the Red Alert unions would translate a different unit and still
# compile. This is the "exactly the closure" assertion that matters here.
NOT_THIS_CLOSURE = ("COORD_COMPOSITE", "CELL_COMPOSITE", "LEPTON_COMPOSITE",
                    "TargetClass", "Rect", "TRect", "Direction", "LEPTON",
                    "As_Coord", "SLUFF_BITS")

# The two functions spelled in MSVC inline assembly. Each is re-spelled as the
# integer expression it is, with the shipped instructions kept above it.
ASM_FUNCTIONS = ("calcx", "calcy")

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
	// extended one.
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
    """The exact flags `compile_commands.json` uses, with `-fsyntax-only`.

    `-fsyntax-only` is what keeps the pre-pass from leaving a `coord.o` in the
    working directory: the compile errors are the check, the object file never
    is.
    """
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-isystem", str(root.parent.parent / "win32shim"),
         "-I", str(root), "-fsyntax-only", str(root / "coord.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    return out.stderr.count("error:")


def rewrite_asm(path: Path) -> int:
    """Re-spell the two MSVC `__asm` blocks as the integer expressions they are.

    The shipped instruction sequence is preserved in the comment above each body,
    so the diff against the vendor file is auditable line by line.
    """
    text = path.read_text()
    rewritten = 0
    for name in ASM_FUNCTIONS:
        if name == "calcx":
            neg = ""
            neg_expr = ""
        else:
            neg = "\t//	neg	eax		; the whole 32-bit register, whose upper half is 0"
            neg_expr = "result = -result;"
        marker = "int __cdecl %s(signed short" % name
        if marker not in text:
            raise SystemExit(
                "prepare_coord_td: the declaration/definition of `%s` is missing"
                % name)
        start = text.index(marker)
        if "zero extended" in text[start:start + 4000]:
            continue          # already re-spelled: the pre-pass is idempotent
        open_brace = text.index("{", start)
        # The body runs to the matching closing brace. The `__asm { ... }` block
        # inside it has its own braces, so counting is the only reliable way to
        # find where the *function* ends.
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
        print("prepare_coord_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("coord.cpp", "coord.h", "coordstub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_coord_td: %s is missing" % (root / name))

    cpp = root / "coord.cpp"
    text = cpp.read_text()

    # 1. Route the umbrella at the module's own header, which includes the stub.
    if '#include "coord.h"' not in text:
        text = re.sub(r'#include[ \t]*"function\.h"[ \t]*\n',
                      STUB + "\n", text, count=1, flags=re.I)
    cpp.write_text(text)
    if '#include "coord.h"' not in cpp.read_text():
        raise SystemExit("prepare_coord_td: could not route coord.cpp at coord.h")

    # 2. Drop the `#if (0)` `#pragma aux` block. It carries *declarations* of the
    #    same two asm functions with no bodies; leaving it in would give the
    #    translator a second pair of declarations. It is dead in the shipped
    #    build too.
    text = cpp.read_text()
    dead = text.find("#if (0)")
    if dead != -1:
        dead_end = text.index("#endif", dead) + len("#endif")
        block = text[dead:dead_end]
        for want in ('"imul bx"', '"shl\tax,1"', '"rcl\tdx,1"',
                     '"mov\tal,ah"', '"mov\tah,dl"', '"cwd"'):
            if want not in block:
                raise SystemExit(
                    "prepare_coord_td: the #pragma aux block does not carry %s"
                    % want)
        text = text[:dead] + text[dead_end:]
        cpp.write_text(text)

    # 3. Re-spell the two asm blocks.
    rewritten = rewrite_asm(cpp)

    # 4. Nothing the translation cannot carry may survive.
    source = strip_comments(cpp.read_text())
    for bad in ("function.h", "FUNCTION.H"):
        if ('#include "%s"' % bad) in source or ('#include\t"%s"' % bad) in source:
            raise SystemExit("prepare_coord_td: coord.cpp still includes %s" % bad)
    if "__asm" in source or "#pragma aux" in source:
        raise SystemExit("prepare_coord_td: an `__asm` or `#pragma aux` survived")

    # Every live function is still there.
    for member in MEMBERS:
        if not re.search(r"\b%s\s*\(" % re.escape(member), source):
            raise SystemExit(
                "prepare_coord_td: %r is missing from the source" % member)

    # The stub carries this closure, and every one of its names is spelled there.
    stub = strip_comments((root / "coordstub.h").read_text())
    for name in CLOSURE:
        if not re.search(r"\b%s\b" % re.escape(name), stub):
            raise SystemExit(
                "prepare_coord_td: the stub does not carry `%s` (from %s)"
                % (name, CLOSURE[name]))
    # And it carries none of the Red Alert twin's closure.
    for name in NOT_THIS_CLOSURE:
        if re.search(r"\b%s\b" % re.escape(name), stub):
            raise SystemExit(
                "prepare_coord_td: the stub carries `%s`, which belongs to the Red "
                "Alert twin's closure, not this one" % name)
    # The Win32 widths are pinned in the stub.
    if "typedef uint32_t COORDINATE;" not in stub:
        raise SystemExit(
            "prepare_coord_td: COORDINATE is not pinned to 32 bits")
    if "typedef signed short CELL;" not in stub:
        raise SystemExit("prepare_coord_td: CELL is not the shipped short")

    # 5. The result compiles cleanly under the extraction's own flags.
    after = compile_errors(root)
    if after:
        raise SystemExit(
            "prepare_coord_td: %d errors remain after the pre-pass" % after)

    # The closure is reached by the source (macros expand at the use site, so
    # those are checked in the source; the rest survive preprocessing).
    live = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-E", "-P",
         "-DTRUE_FALSE_DEFINED", "-I", str(root), str(root / "coord.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180).stdout
    for name in CLOSURE:
        haystack = source if name in MACROS else live
        if not re.search(r"\b%s\b" % re.escape(name), haystack):
            raise SystemExit(
                "prepare_coord_td: `%s` (from %s) is no longer reached, so the "
                "closure no longer matches what the shipped unit used"
                % (name, CLOSURE[name]))

    print("prepare_coord_td: function.h routed at the closure stub; the two MSVC "
          "`__asm` blocks re-spelled as integer expressions (%d errors, %d "
          "functions rewritten); the TD closure is verified, and the post-pass "
          "asserts the shipped map and facing values" % (after, rewritten))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
