#!/usr/bin/env python3
"""Apply the semantic fixes the RGB translation needs.

`RGBClass::Set` writes into `PaletteClass::CurrentPalette`, a reference whose
storage is the `CurrentPalette[]` byte array declared in `pal.asm`. That symbol
has no declaration in this translation unit, so cpp2rust emits a reference to an
undeclared static (`CurrentPalette_5`) and the module does not compile as-is.

The palette slice (`cnc_palette`) supplies that storage now, so `Set` is kept
rather than dropped: its body is rewritten to route the write through
`cnc_palette::set_index`, keeping the two `Raw_*` calls exactly where the
original has them. The `Raw_*` bodies are commented out on Win32 (they write
VGA registers on DOS), and cpp2rust lowers them to empty stubs, so they remain
the no-ops they are in the original Win32 build.

`assign_unsafe!` is already rewritten structurally by the normaliser, which is
what this module needed most.

Usage: patch_rgb_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The normaliser writes an impl's members at column 0, so the signature is
# matched on the code itself: cpp2rust's physical layout varies from run to run.
SET_START = "pub unsafe fn Set(this: *const Self, mut color: i32) {"


def cut_function(text: str, signature: str) -> tuple[str, int]:
    """Return (text with `signature`'s function removed, end offset)."""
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

    if SET_START not in text:
        print("patch_rgb_output: RGBClass::Set not found", file=sys.stderr)
        return 1

    restored = '''pub unsafe fn Set(this: *const Self, mut color: i32) {
        (unsafe { RGBClass::Raw_Color_Prep((color as u8)) });
        (unsafe { RGBClass::Raw_Set(this) });
        // `CurrentPalette` is the `pal.asm` byte array; `cnc_palette` owns that
        // storage now, so the write funnels through its public entry point.
        cnc_palette::set_index(
            color,
            (*this).Red,
            (*this).Green,
            (*this).Blue,
        );
    }'''
    text, start = cut_function(text, SET_START)
    text = text[:start] + restored + text[start:]
    # Collapse the blank line the rewrite can leave behind.
    text = re.sub(r"\n{3,}", "\n\n", text)

    assert "CurrentPalette_" not in text, "unresolved CurrentPalette reference survived"
    assert "cnc_palette::set_index" in text, "Set routing lost"

    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
