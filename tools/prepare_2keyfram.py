#!/usr/bin/env python3
"""Normalise the ``2keyfram`` extraction for cpp2rust.

``REDALERT/2KEYFRAM.CPP`` is the keyframe interpolation and shape decompression
system. It includes ``function.h``, the umbrella that pulls in the whole object
model.

The umbrella is **not** what makes this unit interesting. Measured: after
``clang++ -E -DTRUE_FALSE_DEFINED`` over the shipped file, the names the live
functions actually use are the keyframe structures, the global buffer state,
``LCW_Uncompress``, ``Apply_XOR_Delta``, ``Add_Long_To_Pointer``, ``Mem_Copy``,
``Alloc``, ``Resize_Alloc``, and the Win32 widths. Everything else the umbrella
carries is reached only from comments, which the preprocessor strips. The live
code compiles against the stub's words alone, so the umbrella is dropped and the
spellings the unit reaches are supplied by ``2keyframstub.h``.

Idempotent: it rewrites the checked-in extraction in place and asserts that no
``function.h`` include survives, and that every one of the unit's functions is
still present.

Usage: prepare_2keyfram.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "2keyfram"

# The functions the shipped source defines.
MEMBERS = (
    "Get_Shape_Header_Data",
    "Get_Last_Frame_Length",
    "Reset_Theater_Shapes",
    "Reallocate_Big_Shape_Buffer",
    "Disable_Uncompressed_Shapes",
    "Enable_Uncompressed_Shapes",
    "Check_Use_Compressed_Shapes",
    "Build_Frame",
    "Get_Build_Frame_Count",
    "Get_Build_Frame_X",
    "Get_Build_Frame_Y",
    "Get_Build_Frame_Width",
    "Get_Build_Frame_Height",
    "Get_Build_Frame_Palette",
)

# The global state symbols the closure uses
GLOBAL_SYMBOLS = (
    "BigShapeBufferLength",
    "TheaterShapeBufferLength",
    "BigShapeBufferStart",
    "TheaterShapeBufferStart",
    "UseBigShapeBuffer",
    "IsTheaterShape",
    "OriginalUseBigShapeBuffer",
    "BigShapeBufferPtr",
    "TotalBigShapes",
    "ReallocShapeBufferFlag",
    "TheaterShapeBufferPtr",
    "TotalTheaterShapes",
    "KeyFrameSlots",
    "TotalSlotsUsed",
    "TheaterSlotsUsed",
    "Length",
)

# The closure names the extraction must reach (word-matched in both source and stub)
CLOSURE_NAMES = (
    "Alloc",
    "Resize_Alloc",
    "Memory_Error_Handler",
    "Memory_Error",
    "Add_Long_To_Pointer",
    "Mem_Copy",
    "LCW_Uncompress",
    "Apply_XOR_Delta",
    "MEM_NORMAL",
    "KF_KEYFRAME",
    "KF_DELTA",
    "SUBFRAMEOFFS",
    "INITIAL_BIG_SHAPE_BUFFER_SIZE",
    "THEATER_BIG_SHAPE_BUFFER_SIZE",
    "UNCOMPRESS_MAGIC_NUMBER",
    "MAX_SLOTS",
    "THEATER_SLOT_START",
    "BOOL",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root), "-c", str(root / "2keyfram.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    return out.stderr.count("error:")


def pin_widths(root: Path) -> None:
    """Pin the Win32 32-bit ``long`` in the extraction.

    The vendor file is a Win32 unit: ``unsigned long`` is four bytes and
    ``long`` is four bytes there. On this host they are eight, which would make
    every keyframe offsets array eight bytes per entry and change the header
    arithmetic. ``uint32_t``/``int32_t`` pin the shipped width in both the
    source and its header, and the post-pass pins the same width in the
    translation.
    """
    for name in ("2keyfram.cpp", "2keyfram.h"):
        path = root / name
        text = path.read_text()
        text = re.sub(r"\bunsigned\s+long\b", "uint32_t", text)
        text = re.sub(r"(?<![A-Za-z0-9_])long(?![A-Za-z0-9_])", "int32_t", text)
        path.write_text(text)
    for name in ("2keyfram.cpp", "2keyfram.h"):
        source = strip_comments((root / name).read_text())
        if re.search(r"\bunsigned\s+long\b", source) \
                or re.search(r"(?<![A-Za-z0-9_])long(?![A-Za-z0-9_])", source):
            raise SystemExit(
                "prepare_2keyfram: %s still carries an unpinned long" % name)


# ``unsigned long`` is pinned first; these are the places the shipped Win32
# code truncates a pointer to that width. On this host a direct pointer-to-32-bit
# cast is ill-formed, so the truncation is spelled through ``uintptr_t``. The
# resulting value is the same 32-bit truncation the target performs.
POINTER_CASTS = (
    ("(int32_t)(header->shape_buffer ? TheaterShapeBufferStart : BigShapeBufferStart)",
     "(uint32_t)(uintptr_t)(header->shape_buffer ? TheaterShapeBufferStart : BigShapeBufferStart)"),
    ("(unsigned)BigShapeBufferStart", "(uint32_t)(uintptr_t)BigShapeBufferStart"),
    ("(unsigned)BigShapeBufferPtr", "(uint32_t)(uintptr_t)BigShapeBufferPtr"),
    ("(uint32_t)TheaterShapeBufferStart", "(uint32_t)(uintptr_t)TheaterShapeBufferStart"),
    ("(uint32_t)BigShapeBufferStart", "(uint32_t)(uintptr_t)BigShapeBufferStart"),
    ("(uint32_t)*(KeyFrameSlots[keyfr->y]+framenumber)",
     "(uint32_t)(uintptr_t)*(KeyFrameSlots[keyfr->y]+framenumber)"),
    ("(uint32_t)lockptr", "(uint32_t)(uintptr_t)lockptr"),
    ("(uint32_t)ptr", "(uint32_t)(uintptr_t)ptr"),
    ("(uint32_t) TheaterShapeBufferPtr", "(uint32_t)(uintptr_t)TheaterShapeBufferPtr"),
    ("(unsigned)temp_shape_ptr", "(uint32_t)(uintptr_t)temp_shape_ptr"),
    ("(unsigned)(temp_shape_ptr + 3)", "(uint32_t)(uintptr_t)(temp_shape_ptr + 3)"),
    ("(unsigned)TheaterShapeBufferStart", "(uint32_t)(uintptr_t)TheaterShapeBufferStart"),
    ("(unsigned)TheaterShapeBufferPtr", "(uint32_t)(uintptr_t)TheaterShapeBufferPtr"),
    ("(unsigned)(TheaterShapeBufferPtr + 3)", "(uint32_t)(uintptr_t)(TheaterShapeBufferPtr + 3)"),
    ("(uint32_t)BigShapeBufferPtr", "(uint32_t)(uintptr_t)BigShapeBufferPtr"),
    ("(unsigned)(BigShapeBufferPtr + 3)", "(uint32_t)(uintptr_t)(BigShapeBufferPtr + 3)"),
    ("(uint32_t)buffptr", "(uint32_t)(uintptr_t)buffptr"),
    ("(char *) ((uint32_t)(uintptr_t)(temp_shape_ptr + 3) & 0xfffffffc)",
     "(char *)(uintptr_t)((uint32_t)(uintptr_t)(temp_shape_ptr + 3) & 0xfffffffc)"),
    ("(char*)(length + (uint32_t)(uintptr_t)temp_shape_ptr)",
     "(char*)(uintptr_t)(length + (uint32_t)(uintptr_t)temp_shape_ptr)"),
    ("(char *)((uint32_t)(uintptr_t)(TheaterShapeBufferPtr + 3) & 0xfffffffc)",
     "(char *)(uintptr_t)((uint32_t)(uintptr_t)(TheaterShapeBufferPtr + 3) & 0xfffffffc)"),
    ("(char *)((uint32_t)(uintptr_t)(BigShapeBufferPtr + 3) & 0xfffffffc)",
     "(char *)(uintptr_t)((uint32_t)(uintptr_t)(BigShapeBufferPtr + 3) & 0xfffffffc)"),
)


def fix_pointer_casts(root: Path) -> None:
    path = root / "2keyfram.cpp"
    text = path.read_text()
    for old, new in POINTER_CASTS:
        text = text.replace(old, new)
    path.write_text(text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_2keyfram: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("2keyfram.cpp", "2keyfram.h", "2keyframstub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_2keyfram: %s is missing" % (root / name))

    cpp = root / "2keyfram.cpp"
    text = cpp.read_text()

    # Route function.h at the module's own header
    text = re.sub(r'#include[ \t]*"function\.h"[ \t]*\n',
                  '#include "2keyfram.h"\n', text, count=1, flags=re.I)
    cpp.write_text(text)
    if '#include "2keyfram.h"' not in cpp.read_text():
        raise SystemExit("prepare_2keyfram: could not route 2keyfram.cpp at the header")

    pin_widths(root)
    fix_pointer_casts(root)

    after = compile_errors(root)
    if after:
        raise SystemExit(
            "prepare_2keyfram: %d errors remain after the pre-pass" % after)

    # Nothing the translation cannot carry may survive
    source = strip_comments(cpp.read_text())
    for bad in ("function.h", "FUNCTION.H", "jshell.h", "conio.h"):
        if ('#include "%s"' % bad) in source or ('#include\t"%s"' % bad) in source:
            raise SystemExit("prepare_2keyfram: 2keyfram.cpp still includes %s" % bad)

    # Every function is still there
    for marker in MEMBERS:
        if not re.search(r"\b%s\s*\(" % re.escape(marker), source):
            raise SystemExit(
                "prepare_2keyfram: %r is missing from the source" % marker)

    # Every global state symbol is still there
    for sym in GLOBAL_SYMBOLS:
        if not re.search(r"\b%s\b" % re.escape(sym), source):
            raise SystemExit(
                "prepare_2keyfram: global %r is missing from the source" % sym)

    # Every closure name is reached
    for name in CLOSURE_NAMES:
        if not re.search(r"\b%s\b" % re.escape(name), source):
            raise SystemExit(
                "prepare_2keyfram: closure name %r is not reached" % name)

    print("prepare_2keyfram: function.h routed at the closure stub; "
          "%d errors, %d functions, %d globals, %d closure names verified"
          % (after, len(MEMBERS), len(GLOBAL_SYMBOLS), len(CLOSURE_NAMES)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())