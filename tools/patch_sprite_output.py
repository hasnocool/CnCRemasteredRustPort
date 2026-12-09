#!/usr/bin/env python3
"""Apply the closure-specific fixes the `SPRITE` translation needs.

`REDALERT/SPRITE.CPP` is one member, `GraphicBufferClass::Scale_Rotate`, and
`tools/prepare_sprite.py` gets it as far as compiling by routing `<wwlib32.h>`
at `spritestub.h` (the three plain classes the interpolation touches) and
pinning `long` to 32 bits.

The translation cpp2rust produces is already the whole module: the two tables,
the corner arithmetic, the two Bresenham cases, and the destination writes.
What the patch does is assert that shape and keep the ABI stable:

1. **The module's two tables keep their shipped names.** cpp2rust renames the
   file-scope arrays `_SineTab_0` and `_CosineTab_1` (the `_0`/`_1` are its
   deduplication suffixes). The Rust wrapper and the harness expose them under
   the shipped names, and a second translation must not silently move them.

2. **The one member and the two stub members are all present.** `Scale_Rotate`
   is the module; `construct` and `Get_Buffer` are the de-virtualised
   `GraphicBufferClass` surface. A missing one is a shape change, not a fix.

3. **The object's fields stay public.** The wrapper builds the source and
   destination objects field by field, exactly as the shipped constructors do;
   cpp2rust already emits them public, so the assertion catches a regression.

Usage: patch_sprite_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # 1. The two tables the module reads, under cpp2rust's deduplicated names.
    for translated in ("_SineTab_0", "_CosineTab_1"):
        if "pub static %s:" % translated not in text:
            raise SystemExit("patch_sprite_output: %s is missing" % translated)
        if "pub unsafe fn %s_get()" % translated not in text:
            raise SystemExit("patch_sprite_output: %s's accessor is missing"
                             % translated)

    # 2. The module and the two stub members.
    for marker in ("pub unsafe fn Scale_Rotate(",
                   "pub unsafe fn construct(",
                   "pub unsafe fn Get_Buffer("):
        if marker not in text:
            raise SystemExit("patch_sprite_output: %s is missing" % marker)

    # 3. The object's fields are the wrapper's construction surface.
    marker = "pub struct GraphicBufferClass {"
    i = text.index(marker)
    j = text.index("\n}\n", i)
    body = text[i:j]
    for name in ("Width", "Height", "Data"):
        if not re.search(r"\bpub\s+%s\s*:" % name, body):
            raise SystemExit("patch_sprite_output: GraphicBufferClass::%s is private"
                             % name)

    # The generated code carries no libc surface; assert it stayed that way so a
    # re-translation cannot quietly pull the crate off `cnc_support`.
    if "::libc::" in text:
        raise SystemExit("patch_sprite_output: a libc spelling survived")

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
