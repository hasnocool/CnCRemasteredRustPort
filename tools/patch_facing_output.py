#!/usr/bin/env python3
"""Apply the closure-specific fixes the `FacingClass` translation needs.

`REDALERT/FACING.CPP` is the second `function.h`-blocked unit this repository
migrates, and it migrates for the same reason `FLASHER.CPP` did: measured, the
umbrella was supplying far less than the survey recorded. After
`clang++ -E -DTRUE_FALSE_DEFINED` over the shipped file the unit is 40 live lines
whose only external names are `DirType`, `Facing32`, `min`, `ABS` and
`NoInitClass` -- four of them spelled from headers that *are* in the tree
(`FACE.H`, `CONST.CPP`'s live table, `JSHELL.H`'s `min`, `FTIMER.H`'s
`NoInitClass`) and one, `ABS`, with no shipped source anywhere. `tools/prepare_facing.py`
supplies them and the translation that comes out is complete: all fourteen of the
class's members, the four operators, the table, and the `DirType` enum.

What the translation still needs is small:

1. **The no-argument constructor.** cpp2rust emits `construct_1` for the
   `FacingClass(DirType)` overload and `construct_2` for the `NoInitClass` one;
   the plain `FacingClass(void)` in the header, which sets both facings to
   `DIR_N`, is the one the wrapper and the harness need. Its body is in the
   header, so it is re-emitted here from the shipped spelling.
2. **Every field published.** cpp2rust leaves them private, and the wrapper reads
   both facings.
3. **`Facing32` reachable.** The table lives in `facingstub.cpp` in the C++
   closure and is emitted as a translated static here; the wrapper reads it
   through the accessors, so nothing has to be duplicated.

Usage: patch_facing_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

PUBLISHED = ("CurrentFacing", "DesiredFacing")

# `FacingClass(void)` from the shipped header.
DEFAULT_CTOR = '''
// `FacingClass(void)` from the shipped header: both facings start at `DIR_N`.
impl FacingClass {
    pub unsafe fn construct(this: *mut Self) {
        // `DirType` is a type alias in the translation, so the value is cast
        // rather than constructed.
        unsafe { FacingClass::construct_1(this, 0 as DirType) };
    }
}
'''


def publish_state(text: str) -> str:
    """Make the object's own state reachable from the wrapper."""
    marker = "pub struct FacingClass {"
    i = text.index(marker)
    j = text.index("\n}\n", i)
    body = text[i:j]
    for name in PUBLISHED:
        body = re.sub(r"\n(\s*)(pub\s+)?%s:" % re.escape(name),
                      lambda m: "\n%spub %s:" % (m.group(1), name), body)
    text = text[:i] + body + text[j:]
    for name in PUBLISHED:
        if re.search(r"\n\s*pub %s\s*:" % re.escape(name), text) is None:
            raise SystemExit("patch_facing_output: %s is still private" % name)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if "pub struct FacingClass {" not in text:
        raise SystemExit("patch_facing_output: the FacingClass struct is missing")
    for method in ("Set_Desired", "Set_Current", "Rotation_Adjust",
                   "Is_Rotating", "Difference_12", "Difference_13"):
        if "fn %s(" % method not in text:
            raise SystemExit(
                "patch_facing_output: the method `%s` is missing" % method)
    # `Facing32` is emitted as a translated static with the normaliser's
    # `_N` suffix, because the closure has one definition of it.
    if not re.search(r"\bDirType\b", text):
        raise SystemExit("patch_facing_output: the closure name `DirType` is missing")
    if not re.search(r"\bFacing32_\d+_get", text):
        raise SystemExit(
            "patch_facing_output: the closure name `Facing32` is missing -- the "
            "normaliser emits it as a translated static named `Facing32_N`")

    text = publish_state(text)

    # The no-argument constructor, unless the translation already has one.
    if "fn construct(" not in text:
        text = text.rstrip("\n") + "\n" + DEFAULT_CTOR

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_facing_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_facing_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())