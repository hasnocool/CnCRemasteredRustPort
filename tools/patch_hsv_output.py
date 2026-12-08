#!/usr/bin/env python3
"""Apply the semantic fixes the HSV translation needs.

`HSVClass::Set` converts to RGB and writes the result into
`PaletteClass::CurrentPalette`, a reference whose storage is the
`CurrentPalette[]` byte array declared in `pal.asm`. That symbol has no
declaration here, so the raw translation does not compile as-is: cpp2rust
emits the unresolvable reference, and (because `operator RGBClass()` is
*defined* in the carried copy of `rgb.cpp` while `RGBClass::Set` itself is
skipped) the call to `RGBClass::Set` dangles.

The palette slice (`cnc_palette`) supplies that storage now, so `HSVClass::Set`
is kept rather than dropped. Its body is restored with the exact structure of
the original -- convert, then the two `Raw_*` no-ops, then the palette write --
with the write routed through `cnc_palette::set_index`, the entry point
`cnc_rgb` uses for the same operation.

The conversion survives as `to_RGBClass_3`, called at its numbered definition
(the normaliser rewrites the unnumbered call site).

Usage: patch_hsv_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The normaliser writes an impl's members at column 0, so the signature is
# matched on the code itself and the indentation is recovered from the match:
# cpp2rust's physical layout varies from run to run.
HSV_SET_SIGNATURE = "pub unsafe fn Set(this: *const Self, mut color: i32) {"


def find_signature(text: str, signature: str) -> tuple[str, int]:
    """Return (the matched line including its indentation, start offset)."""
    at = text.index(signature)
    start = text.rfind("\n", 0, at) + 1
    return text[start:at + len(signature)], start


def cut_function(text: str, signature: str) -> tuple[str, int]:
    """Return (text with `signature`'s function removed, start offset)."""
    brace = text.find("{", text.index(signature))
    depth = 0
    for i in range(brace, len(text)):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                end = i + 1
                break
    else:
        raise AssertionError("unbalanced braces after %r" % signature)
    start = text.index(signature)
    return text[:start] + text[end:], start


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if "pub unsafe fn to_RGBClass_3(" not in text:
        print("patch_hsv_output: to_RGBClass_3 definition not found", file=sys.stderr)
        return 1

    if HSV_SET_SIGNATURE not in text:
        print("patch_hsv_output: HSVClass::Set not found", file=sys.stderr)
        return 1

    restored = '''pub unsafe fn Set(this: *const Self, mut color: i32) {
        let mut rgb: RGBClass = (unsafe { HSVClass::to_RGBClass_3(&raw const (*this)) });
        // The remainder is `RGBClass::Set` as restored in `cnc_rgb`: the
        // `Raw_*` calls are the Win32 no-ops they are in the original, and the
        // palette write funnels into `cnc_palette`, which owns the storage the
        // `pal.asm` byte array provided.
        (unsafe { RGBClass::Raw_Color_Prep((color as u8)) });
        (unsafe { RGBClass::Raw_Set(&raw const rgb) });
        cnc_palette::set_index(color, rgb.Red, rgb.Green, rgb.Blue);
    }'''
    text, start = cut_function(text, HSV_SET_SIGNATURE)
    text = text[:start] + restored + text[start:]
    text = re.sub(r"\n{3,}", "\n\n", text)

    assert "to_RGBClass(" not in text, "unnumbered to_RGBClass call survived"
    assert "CurrentPalette_" not in text, "unresolved CurrentPalette reference survived"
    assert "cnc_palette::set_index" in text, "Set routing lost"

    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
