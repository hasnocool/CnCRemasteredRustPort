#!/usr/bin/env python3
"""Apply the closure-specific fixes the `FlasherClass` translation needs.

`REDALERT/FLASHER.CPP` is the first `function.h`-blocked unit this repository
migrates, and it migrates because the umbrella turned out to be doing less for it
than the survey recorded. Measured: after `clang++ -E -DTRUE_FALSE_DEFINED` over
the shipped file, `flasher.cpp` is 31 live lines whose only external names are
`HOUSE_COUNT` and `NoInitClass`. `MonoClass`, which `Debug_Dump` needs, sits
behind `#ifdef CHEAT_KEYS` and that is not defined anywhere -- so it never reaches
the translation unit at all. `tools/prepare_flasher.py` supplies the two names and
the module's own header, and the translation that comes out is complete.

What the translation still needs is small, and it is the same shape the other
slices document:

1. **The ctor overload that takes no arguments.** cpp2rust emits `construct_1`
   for the `FlasherClass(NoInitClass const &)` overload -- the "leave it alone"
   constructor the object model tags its members with -- and the plain
   `FlasherClass(void)` in the header, which zeroes the three fields, is the one
   the wrapper and the harness need. Its body is in the header, so it is
   re-emitted here from the shipped spelling.
2. **`HOUSE_COUNT` is asserted, not assumed.** It is baked into the array bound
   and both loops as 20, and the value is the count of the `HousesType`
   enumerators in `Defines.H`. A wrong number changes the module's answers, so
   the patch refuses a translation that spells anything else.

Usage: patch_flasher_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# `FlasherClass(void)` from the shipped header.
DEFAULT_CTOR = '''
// `FlasherClass(void)` from the shipped header: zero the count, clear the flag,
// and walk the per-player array to its own bound.
impl FlasherClass {
    pub unsafe fn construct(this: *mut Self) {
        unsafe { FlasherClass::construct_1(this, std::ptr::null()) };
    }
}
'''


def assert_house_count(text: str) -> None:
    """`HOUSE_COUNT` is 20 -- measured from `Defines.H`'s `HousesType` enum."""
    bound = re.search(r"pub FlashCountPerPlayer: \[u32; (\d+)\]", text)
    if bound is None:
        raise SystemExit(
            "patch_flasher_output: `FlashCountPerPlayer` is missing, so its "
            "bound cannot be checked against `HOUSE_COUNT`")
    if bound.group(1) != "20":
        raise SystemExit(
            "patch_flasher_output: `FlashCountPerPlayer` is bound at %s, but "
            "`HOUSE_COUNT` is 20 -- the module's answers would differ from the "
            "shipped ones" % bound.group(1))
    for loop in re.finditer(r"while \(\(i\) < \((\d+)\)\)", text):
        if loop.group(1) != "20":
            raise SystemExit(
                "patch_flasher_output: a loop walks `HOUSE_COUNT` as %s, not 20"
                % loop.group(1))


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if "pub struct FlasherClass {" not in text:
        raise SystemExit("patch_flasher_output: the FlasherClass struct is missing")
    for method in ("Process", "Get_Flashing_Flags"):
        if "fn %s(" % method not in text:
            raise SystemExit(
                "patch_flasher_output: the method `%s` is missing" % method)

    assert_house_count(text)
    # The bitfield pass lowers `FlashCount` to a packed `Bits` word with
    # get_/set_ accessors, but it does not rewrite the chained
    # `FlashCount.postfix_dec()` site in `Process` (the decrement is guarded
    # by a non-zero check, so wrapping_sub cannot underflow here).
    dec = "(*this).FlashCount.postfix_dec();"
    if text.count(dec) != 1:
        raise SystemExit(
            "patch_flasher_output: expected one FlashCount postfix_dec site, "
            "found %d" % text.count(dec))
    text = text.replace(
        dec,
        "(*this).set_FlashCount((*this).get_FlashCount().wrapping_sub(1));", 1)

    # The no-argument constructor, unless the translation already has one.
    if "fn construct(" not in text:
        text = text.rstrip("\n") + "\n" + DEFAULT_CTOR

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_flasher_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_flasher_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())