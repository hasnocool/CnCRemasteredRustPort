#!/usr/bin/env python3
"""Apply the closure-specific fixes the `Desired_Facing` translation needs.

`REDALERT/FACE.CPP` is the seventh `function.h`-blocked unit this repository
migrates, and the one with the smallest pre-pass: the umbrella contributes
nothing, so `tools/prepare_face.py` drops it and adds `face.h` — the header the
shipped file already had, which declares every name the unit reaches. The closure
is the header. There is no stub, because there is nothing to stub.

What the translation still needs is small, and most of it is assertions.

1. **Both functions, asserted.** The shipped file defines exactly two, and the
   patch refuses a translation that has lost either.
2. **The `DirType` enum, asserted against `FACE.H`'s values.** It is an
   `unsigned char` whose eight named values are ``k << 5`` — the same spelling
   `FACE.H` and `cnc_facing`'s `facingstub.h` carry. Both functions convert an
   integer to a `DirType` and mask it with `0x00FF`, so the values are what the
   answers are made of.
3. **The four operators, asserted.** `operator +` and `operator -`, each over
   `(DirType, DirType)` and `(DirType, int)`, all four masking with `0x00FF`.
   `Desired_Facing8` uses `index += adder` over plain integers, and
   `Desired_Facing256` over `composite`, so the operators carry the masking that
   keeps a facing a facing.
4. **Nothing to route.** There is no `libc` spelling in this closure and no
   buffer to free — the module is pure integer arithmetic.

Usage: patch_face_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

FUNCTIONS = ("Desired_Facing8", "Desired_Facing256")
OPERATORS = ("operator_add_0", "operator_add_1", "operator_sub_2",
             "operator_sub_3")

# `FACE.H`'s `DirType`: an `unsigned char` whose eight named values are `k << 5`.
DIR_VALUES = {
    "DirType_DIR_MIN": "0",
    "DirType_DIR_N": "0",
    "DirType_DIR_NE": "1 << 5",
    "DirType_DIR_E": "2 << 5",
    "DirType_DIR_SE": "3 << 5",
    "DirType_DIR_S": "4 << 5",
    "DirType_DIR_SW": "5 << 5",
    "DirType_DIR_W": "6 << 5",
    "DirType_DIR_NW": "7 << 5",
    "DirType_DIR_MAX": "255",
}


def assert_functions(text: str) -> None:
    for name in FUNCTIONS:
        if not re.search(r"fn %s_\d+\(" % name, text):
            raise SystemExit(
                "patch_face_output: `%s` is missing; the shipped file defines "
                "exactly two and the unit is not complete without both" % name)


def _value(spelling: str) -> int:
    """The value a constant's spelling has, because cpp2rust folds `1 << 5`."""
    try:
        return int(spelling.strip(), 0)
    except ValueError:
        return int(spelling.split("<<")[0].strip()) << int(spelling.split("<<")[1].strip())


def assert_dir_type(text: str) -> None:
    """`DirType`'s values are `FACE.H`'s."""
    if "pub type DirType" not in text:
        raise SystemExit("patch_face_output: the `DirType` alias is missing")
    for name, value in DIR_VALUES.items():
        match = re.search(r"pub const %s: DirType = ([^;]+);" % name, text)
        if match is None:
            raise SystemExit(
                "patch_face_output: `%s` is missing from the translation" % name)
        if _value(match.group(1).strip()) != _value(value):
            raise SystemExit(
                "patch_face_output: `%s` is %s, but `FACE.H` spells it %s"
                % (name, match.group(1).strip(), value))


def assert_operators(text: str) -> None:
    """All four `DirType` operators, each masking with `0x00FF`."""
    for name in OPERATORS:
        block = re.search(r"pub unsafe fn %s\(.*?\n\}\n" % re.escape(name),
                          text, re.S)
        if block is None:
            raise SystemExit(
                "patch_face_output: the operator `%s` is missing" % name)
        if not re.search(r"&\s*\(?\s*(0x00FF|0xFF|0xff|255)\s*\)?", block.group(0)):
            raise SystemExit(
                    "patch_face_output: the operator `%s` no longer masks to a "
                    "byte, so a sum of two facings can stop being a facing"
                    % name)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if "pub type DirType" not in text:
        raise SystemExit("patch_face_output: the `DirType` alias is missing")

    assert_functions(text)
    assert_dir_type(text)
    assert_operators(text)

    if re.search(r"\blibc::", text):
        raise SystemExit("patch_face_output: a libc-qualified name survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_face_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_face_output: %d bytes written to %s (both functions, "
          "DirType's ten values, all four operators)"
          % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())