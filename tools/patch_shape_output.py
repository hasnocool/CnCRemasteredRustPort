#!/usr/bin/env python3
"""Apply the closure-specific fixes the `shape` translation needs.

`REDALERT/SHAPE.CPP` is the C++ replacement for the `SHAPE.ASM` module: two
globals the shape compressor builds its frames into (`_ShapeBuffer`,
`_ShapeBufferSize`) and one setter that installs them. There is no header, no
base class and no allocation, so the translation needs no surgical work -- but
it does need two things pinned down, and a re-translation whose shape changed
must fail loudly rather than silently lose them:

1. **The 32-bit pin survives.** `prepare_shape.py` pins `long` to `int32_t`
   (Win32's width); if the generated code says `i64` the pin was lost and the
   global is twice the width the rest of the game was built against.
2. **The entry points are all reachable.** The generated names keep cpp2rust's
   `_0`/`_1`/`_2` suffixes, which is fine for Rust but a poor API surface; the
   wrapper renames them through use-aliases here rather than by rewriting the
   generated file, so the mapping stays visible and asserted.

Usage: patch_shape_output.py IN.rs OUT.rs
"""
import sys
from pathlib import Path

REQUIRED = (
    "pub static _ShapeBuffer_0:",
    "pub static _ShapeBufferSize_1:",
    "pub unsafe fn _ShapeBuffer_0_get()",
    "pub unsafe fn _ShapeBuffer_0_get_mut()",
    "pub unsafe fn _ShapeBufferSize_1_get()",
    "pub unsafe fn _ShapeBufferSize_1_get_mut()",
    "pub unsafe fn Set_Shape_Buffer_2(",
)

FORBIDDEN = (
    # A 64-bit `long` means the Win32 pin was lost.
    "SyncCell<i64>",
    # The runtime machinery the normaliser is supposed to have removed. The
    # accessors' doc comments name the lowering they replaced, so the check is
    # for the type in code rather than for the name in a comment.
    "LazyCell",
    "libcc2rs",
)

# Doc comments are allowed to name what was replaced; code is not.


def code_without_comments(text: str) -> str:
    return "\n".join(
        line for line in text.split("\n") if not line.lstrip().startswith("///")
    )


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    for name in REQUIRED:
        if name not in text:
            raise SystemExit(f"patch_shape_output: {name!r} missing from the translation")
    code = code_without_comments(text)
    for name in FORBIDDEN:
        if name in code:
            raise SystemExit(f"patch_shape_output: {name!r} survived the normaliser")

    # The width pin: `Set_Shape_Buffer` takes an `int` and stores it in the
    # pinned global, so the store must be an i32 store, not a widening one.
    if "(size as i64)" in text:
        raise SystemExit("patch_shape_output: the size store widened -- the pin is gone")

    dest.write_text(text)
    print(f"patch_shape_output: {len(text)} bytes written to {dest}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())