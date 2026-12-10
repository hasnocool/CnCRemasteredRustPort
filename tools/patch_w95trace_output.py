#!/usr/bin/env python3
"""Post-cpp2rust fixes for cnc_w95trace. Usage: IN.rs OUT.rs

Asserts the shipped shape: the single live function
`OutputDebugStringW95_0` with an empty body (the implementation is
`#if 0` in `W95TRACE.CPP:29-125`). No rewrites are needed.
"""
import sys
from pathlib import Path

SHAPE = "pub unsafe fn OutputDebugStringW95_0(mut _a0: *const c_char, __args: Box<[VaArg]>) {}"

# cpp2rust lowers the C variadic tail to `Box<[VaArg]>` but emits no
# `VaArg` type (the `cnc_support` shim has none); spell the lowered
# varargs type here, as `cnc_combuf`'s patch does. The shipped body is
# empty, so no variant is ever constructed by the translation.
VAARG = """
/// C varargs, lowered by cpp2rust to a `Box<[VaArg]>` at the
/// `OutputDebugStringW95` call sites; the shipped body is `#if 0`, so
/// the translation never reads them.
pub enum VaArg {
    Int(i64),
    UInt(u64),
    Str(*const c_char),
}
"""


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    if text.count(SHAPE) != 1:
        raise SystemExit("patch_w95trace: OutputDebugStringW95_0 empty shape not found once")
    if "enum VaArg" in text:
        raise SystemExit("patch_w95trace: VaArg already present")
    anchor = "use std::ffi::{c_char};\n"
    if text.count(anchor) != 1:
        raise SystemExit("patch_w95trace: use line not found once")
    text = text.replace(anchor, anchor + VAARG, 1)
    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
