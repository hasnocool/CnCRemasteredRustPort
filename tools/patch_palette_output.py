#!/usr/bin/env python3
"""Post-steps for the `cnc_palette` translation.

Two things need doing after `normalize_cpp2rust.py`:

1. **The CurrentPalette cluster is removed.** `PaletteClass::CurrentPalette` is a
   reference to a `PaletteClass` whose storage is the `CurrentPalette[]` byte
   array declared in `pal.asm` -- an external symbol with no declaration in this
   translation unit, exactly like the `LCW_Comp` ASM routine. cpp2rust emits a
   reference to it but no definition, so the module would not link. Rather than
   stub an array nobody owns, the crate supplies that storage itself, as a
   process-global, and `RGBClass::Set` is redirected at it. The generated
   `CurrentPalette_3`/`_4` statics go with it.

2. **`Raw_Color_Prep`/`Raw_Set` are dropped.** Their real bodies write VGA
   registers on DOS and are commented out on Win32; cpp2rust emits them as empty
   stubs, so calling them is a no-op and they are left out.

Usage:
    patch_palette_output.py SRC DEST
"""
import re
import sys
from pathlib import Path


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    t = src.read_text()
    lines = t.split("\n")

    struct = "struct CurrentPalette_3_SyncCell<T>(T);"
    try:
        first = next(k for k, l in enumerate(lines) if l.strip() == struct)
    except StopIteration:
        first = None
    if first is not None:
        getter = "pub unsafe fn CurrentPalette_3_get_mut()"
        last = next(k for k, l in enumerate(lines)
                    if l.strip().startswith(getter))
        depth = 0
        end = None
        for k in range(last, len(lines)):
            depth += lines[k].count("{") - lines[k].count("}")
            if depth == 0 and k > last:
                end = k
                break
        assert end is not None, "CurrentPalette_3_get_mut has no closing brace"
        # `first - 3` also removes the doc comment above the struct.
        del lines[first - 3:end + 1]
        t = "\n".join(lines)

    # The generated global-init hook still names the removed accessor; drop that
    # one statement so the hook is left with only the statics that remain.
    t = t.replace("    *CurrentPalette_3_get();\n", "")

    # Redirect RGBClass::Set at the crate's own global. The body is found by
    # brace matching rather than a regex: its closing brace is not at the
    # four-space indent a lazy pattern would stop at.
    sig = "pub unsafe fn Set(this: *const Self, mut color: i32) {"
    start = t.index(sig)
    open_at = start + len(sig) - 1
    depth = 0
    end = None
    for i in range(open_at, len(t)):
        if t[i] == "{":
            depth += 1
        elif t[i] == "}":
            depth -= 1
            if depth == 0:
                end = i + 1
                break
    assert end is not None, "RGBClass::Set has no closing brace"
    t = t[:start] + '''pub unsafe fn Set(this: *const Self, mut color: i32) {
    // `Raw_Color_Prep` and `Raw_Set` are dropped: their bodies are commented out
    // on Win32, so they would be no-ops, and the register writes are DOS-only.
    crate::palette_set_entry(color, this)
}''' + t[end:]

    assert "CurrentPalette_" not in t, "CurrentPalette statics survived"
    assert "palette_set_entry" in t, "Set redirect lost"
    dest.write_text(t)
    print("%s -> %s (%d bytes)" % (src, dest, len(t)))
    return 0


if __name__ == "__main__":
    sys.exit(main())