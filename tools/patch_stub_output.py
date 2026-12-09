#!/usr/bin/env python3
"""Finish the ``stub`` translation: one library call, no runtime wrapper.

cpp2rust treats a C++ ``main`` as the program entry point and emits a
``pub fn main()`` that calls its own ``cpp2rust_exit``. That wrapper is not this
unit and cannot link in a library crate, so the patch drops it and exposes the
translated body -- ``main_0`` -- as ``stub_main``.

The body's only call is ``printf`` with a literal format and no conversions.
The normaliser leaves it as ``libc::printf``; the crate provides
``cnc_printf``, which writes the same bytes to the same standard output and
returns the same count. The patch rewrites the call and asserts nothing else
from the translator's runtime survives.

Usage: patch_stub_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

WRAPPER = """pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        cpp2rust_exit(main_0() as i32);
    }
}
"""

PRINTF = ('libc::printf(c"Run C&C.COM.\\n".as_ptr() as *const c_char)',
          'cnc_printf(c"Run C&C.COM.\\n".as_ptr())')


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if WRAPPER not in text:
        raise SystemExit(
            "patch_stub_output: the translator's `main` wrapper is not the "
            "shape this patch drops")
    text = text.replace(WRAPPER, "", 1)
    if "cpp2rust_exit" in text:
        raise SystemExit(
            "patch_stub_output: `cpp2rust_exit` survives the wrapper drop")
    if "pub fn main(" in text:
        raise SystemExit(
            "patch_stub_output: a `pub fn main` survives -- the crate must not "
            "define a program entry point")

    if "unsafe fn main_0() -> i32" not in text:
        raise SystemExit(
            "patch_stub_output: the translated body `main_0` is missing")
    text = text.replace("unsafe fn main_0() -> i32",
                        "pub unsafe fn stub_main() -> i32", 1)

    if PRINTF[0] not in text:
        raise SystemExit(
            "patch_stub_output: the printf call is not the literal call this "
            "patch rewrites")
    text = text.replace(PRINTF[0], PRINTF[1], 1)
    # The normaliser leaves the `c_char` import the rewritten printf call used.
    if "use std::ffi::{c_char};" not in text:
        raise SystemExit(
            "patch_stub_output: the `c_char` import is not the shape this "
            "patch removes")
    text = text.replace("use std::ffi::{c_char};\n", "", 1)
    if "c_char" in text:
        raise SystemExit(
            "patch_stub_output: a `c_char` reference survives the printf "
            "lowering")

    if "libc::" in text:
        raise SystemExit(
            "patch_stub_output: a `libc::` call survives -- the crate has no "
            "libc dependency")
    if "pub unsafe fn stub_main()" not in text:
        raise SystemExit("patch_stub_output: `stub_main` is missing")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_stub_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_stub_output: %d bytes written to %s (runtime `main` wrapper "
          "dropped, body exposed as `stub_main`, printf lowered to cnc_printf)"
          % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
