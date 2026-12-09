#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``FlasherClass``
translation needs.

``TIBERIANDAWN/FLASHER.CPP`` is the Tiberian Dawn twin of ``REDALERT/FLASHER.CPP``.
Measured: after ``clang++ -E -DTRUE_FALSE_DEFINED`` over the shipped file, the
unit's live lines reach exactly **one** external name, ``HOUSE_COUNT``. The RA
twin's closure also carries ``NoInitClass`` because its header declares a
``FlasherClass(NoInitClass const &)`` constructor; the TD header does not, so the
translations are not interchangeable.

**The constants are the whole risk.** ``HOUSE_COUNT`` is the count of
``HousesType``'s enumerators in ``DEFINES.H``: Tiberian Dawn's enum runs
``HOUSE_GOOD=0`` through ``HOUSE_MULTI6=9``, so ``HOUSE_COUNT`` is **10**, not
Red Alert's 20. It is the array bound and both loop bounds. The shipped header
also fixes the bit widths -- ``FlashCount:7`` and ``IsBlushing:1`` -- which the
translation flattens into ``u32``; the wrapper applies the 7-bit truncation, and
``cpp/harness/flasher_td_diff.cpp`` pins the wrap (128 becomes 0) on both sides.
This post-pass refuses a translation whose ``HOUSE_COUNT`` is anything else,
naming the constant, because a carried-over 20 would change every answer.

What the translation still needs:

1. **The constructor.** cpp2rust emits the shipped inline ``FlasherClass(void)``
   as a ``DefaultConstructibleUnsafe`` impl that the normaliser drops; the plain
   zeroing constructor the wrapper and harness need is re-emitted here from the
   shipped spelling (zero the count, clear the flag, walk the per-player array
   to ``HOUSE_COUNT``).
2. **Shape assertions before any rewrite:** the struct, exactly its three
   fields, both methods and the array bound.

Usage: patch_flasher_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

FIELDS = ("FlashCount", "IsBlushing", "FlashCountPerPlayer")
METHODS = ("Process", "Get_Flashing_Flags")

CONSTRUCT = '''
// `FlasherClass(void)` from the shipped header: zero the count, clear the flag,
// and walk the per-player array to `HOUSE_COUNT` -- 10 in Tiberian Dawn.
impl FlasherClass {
    pub unsafe fn construct(this: *mut Self) {
        (*this).FlashCount = 0_u32;
        (*this).IsBlushing = (false as u32);
        let mut i: i32 = 0;
        while (i) < (%s as i32) {
            (*this).FlashCountPerPlayer[(i) as usize] = 0_u32;
            i += 1;
        }
    }
}
'''


def assert_shape(text: str) -> str:
    """Assert the translation's shape and every shipped constant before rewriting.

    Returns the translated ``HOUSE_COUNT`` constant name so the constructor can
    use it rather than a second copy of the number.
    """
    if "pub struct FlasherClass {" not in text:
        raise SystemExit("patch_flasher_td_output: the FlasherClass struct is missing")

    struct_start = text.index("pub struct FlasherClass {")
    struct_end = text.index("\n}\n", struct_start)
    body = text[struct_start:struct_end]
    for field in FIELDS:
        if re.search(r"\n\s*pub %s\s*:" % re.escape(field), body) is None:
            raise SystemExit(
                "patch_flasher_td_output: the field `%s` is missing" % field)
    if len(re.findall(r"\n\s*pub \w+\s*:", body)) != len(FIELDS):
        raise SystemExit(
            "patch_flasher_td_output: the struct does not carry exactly the three "
            "shipped fields")

    for method in METHODS:
        if len(re.findall(r"pub unsafe fn %s\(" % re.escape(method), text)) != 1:
            raise SystemExit(
                "patch_flasher_td_output: the method `%s` is missing or duplicated"
                % method)

    bound = re.search(r"pub FlashCountPerPlayer: \[u32; (\d+)\]", text)
    if bound is None:
        raise SystemExit(
            "patch_flasher_td_output: `FlashCountPerPlayer` is missing, so its "
            "bound cannot be checked against `HOUSE_COUNT`")
    if bound.group(1) != "10":
        raise SystemExit(
            "patch_flasher_td_output: `FlashCountPerPlayer` is bound at %s, but "
            "Tiberian Dawn's `HOUSE_COUNT` is 10 -- a carried-over Red Alert "
            "value would change every answer" % bound.group(1))

    const = re.search(
        r"pub const (anon_\d+_HOUSE_COUNT): anon_\d+ = (\d+);", text)
    if const is None:
        raise SystemExit(
            "patch_flasher_td_output: the constant `HOUSE_COUNT` is missing from "
            "the translation")
    if const.group(2) != "10":
        raise SystemExit(
            "patch_flasher_td_output: the constant `HOUSE_COUNT` is %s, expected "
            "10 (Tiberian Dawn's HousesType enum), so the shipped value disagrees"
            % const.group(2))
    for loop in re.finditer(r"while \(\(i\) < \(([^)]+)\)\)", text):
        if "HOUSE_COUNT" not in loop.group(1):
            raise SystemExit(
                "patch_flasher_td_output: a loop walks `%s`, not `HOUSE_COUNT`"
                % loop.group(1))
    return const.group(1)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    const_name = assert_shape(text)

    # The constructor, unless the translation already has one.
    if "fn construct(" not in text:
        text = text.rstrip("\n") + "\n" + (CONSTRUCT % const_name)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_flasher_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_flasher_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
