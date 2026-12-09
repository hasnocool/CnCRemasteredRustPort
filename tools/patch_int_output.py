#!/usr/bin/env python3
"""Finish the ``int`` translation: the four statics and nothing else.

``REDALERT/INT.CPP`` is four definitions. The normalised cpp2rust output carries
all four -- ``Error``, ``Carry``, ``Borrow`` and the 64-digit ``Remainder`` --
once ``tools/prepare_int.py`` has spelled the last one the way a definition must
be spelled. An explicit specialization of a static data member is a definition
only when its declaration carries an initializer, so the shipped
``bignum bignum::Remainder;`` is rewritten to
``template<> bignum bignum::Remainder = bignum();``. Without that, Clang emits
no storage and the translation silently loses a quarter of the unit.

What this patch removes is the header's noise. ``mp.h``'s seven inline helpers
-- ``XMP_Digits_To_Bits``, ``XMP_Bits_To_Digits``, ``XMP_Bits_To_Mask``,
``XMP_Is_Negative``, ``XMP_Test_Eq_Int``, ``XMP_Set_Bit`` and ``XMP_Test_Bit``
-- are inline definitions in the header, so cpp2rust emits all seven even though
none of the four definitions calls them. ``XMP_Test_Eq_Int`` in turn calls
``XMP_Significance``, which is defined in ``MP.CPP`` and would be an unresolved
symbol. They are dropped: the unit is the statics, and dead helpers that cannot
link are not part of it.

The patch asserts the shape it is patching: all four statics and ``Int_64_``
survive, the seven helpers were present and are gone.

Usage: patch_int_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

STATICS = ("pub static Error_9:", "pub static Carry_10:",
           "pub static Borrow_11:", "pub static Remainder_12:")
HELPERS = (
    "XMP_Digits_To_Bits_1",
    "XMP_Bits_To_Digits_2",
    "XMP_Bits_To_Mask_3",
    "XMP_Is_Negative_4",
    "XMP_Test_Eq_Int_5",
    "XMP_Set_Bit_7",
    "XMP_Test_Bit_8",
)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    for static in STATICS:
        if static not in text:
            raise SystemExit(
                "patch_int_output: `%s` is missing -- the four statics are the "
                "whole unit" % static)
    if "pub struct Int_64_" not in text or "reg: [u32; 64]" not in text:
        raise SystemExit(
            "patch_int_output: `Int_64_` is not the 64-digit type, so the "
            "statics' layout is not the shipped one")
    for accessor in ("Remainder_12_get", "Remainder_12_get_mut"):
        if "pub unsafe fn %s()" % accessor not in text:
            raise SystemExit(
                "patch_int_output: `%s` is missing -- the statics must be "
                "reachable the way the normaliser hands them out" % accessor)

    for helper in HELPERS:
        if not re.search(r"pub unsafe fn %s\(" % helper, text):
            raise SystemExit(
                "patch_int_output: the inline helper `%s` is not in the "
                "translation, so this patch is not trimming what it documents"
                % helper)
        # Each helper is a top-level function whose body closes at column 0.
        text = re.sub(
            r"pub unsafe fn %s\(.*?\n\}\n" % re.escape(helper), "", text,
            count=1, flags=re.S)
    if "XMP_" in text:
        raise SystemExit(
            "patch_int_output: an `XMP_` name survives the helper trim")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_int_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_int_output: %d bytes written to %s (Error, Carry, Borrow and "
          "the zeroed 64-digit Remainder; seven unused mp.h helpers trimmed)"
          % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
