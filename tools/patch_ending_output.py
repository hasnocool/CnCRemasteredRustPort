#!/usr/bin/env python3
"""Assert the `ending` translation is exactly the measured empty module.

`REDALERT/ENDING.CPP` defines two functions and both bodies are inside
`#ifdef NEVER`. The measured live code is therefore two nullary functions with
no statements, no globals, and no external symbols. The normalised translation
is:

    pub unsafe fn GDI_Ending_0() {}
    pub unsafe fn Nod_Ending_1() {}
    pub unsafe fn __cpp2rust_init_globals() {}

This script refuses any other shape: a body, a parameter, a type, a global, or
an extra function means the translation is no longer the shipped unit. It
rewrites nothing; the assertions are the patch.

Usage: patch_ending_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

FUNCTIONS = (
    (r"pub unsafe fn GDI_Ending_\d+\(\) \{\}", "GDI_Ending"),
    (r"pub unsafe fn Nod_Ending_\d+\(\) \{\}", "Nod_Ending"),
)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    for pattern, member in FUNCTIONS:
        matches = list(re.finditer(pattern, text))
        if len(matches) != 1:
            raise SystemExit(
                "patch_ending_output: expected one empty %s, found %d "
                "(the shipped body is inside #ifdef NEVER)" % (member, len(matches)))

    functions = re.findall(r"pub unsafe fn (\w+)", text)
    expected = {"GDI_Ending_0", "Nod_Ending_1", "__cpp2rust_init_globals"}
    actual = set(functions)
    if len(functions) != 3 or actual != expected:
        raise SystemExit(
            "patch_ending_output: translation shape changed: %r, expected %r"
            % (functions, sorted(expected)))

    if "pub unsafe fn __cpp2rust_init_globals() {}" not in text:
        raise SystemExit("patch_ending_output: the init marker is not empty")

    for bad in ("function.h", "FUNCTION.H", "libcc2rs::", "std::cell::LazyCell::",
                "::libc::", "extern crate libc"):
        if bad in text:
            raise SystemExit("patch_ending_output: %s survived" % bad)

    if text.count("{") != text.count("}"):
        raise SystemExit("patch_ending_output: braces are unbalanced")

    dest.write_text(text)
    print("patch_ending_output: two empty functions and the init marker pinned -> %s"
          % dest)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
