#!/usr/bin/env python3
"""Assert the `iconlist` translation is exactly the measured empty module.

`REDALERT/ICONLIST.CPP` sits whole under `#ifdef WOLAPI_INTEGRATION`
(`ICONLIST.CPP:16-907`) and `REDALERT/ICONLIST.H` likewise
(`ICONLIST.H:16-190`), so the measured live code is 0 own live lines
with an empty class set: no function, no global, no type. The
normalised translation is therefore only the init marker:

    pub unsafe fn __cpp2rust_init_globals() {}

This script refuses any other shape: a function, a type, or a global means
the translation is no longer the shipped unit. It rewrites nothing; the
assertions are the patch.

Usage: patch_iconlist_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

SHIPPED = "pub unsafe fn __cpp2rust_init_globals() {}\n"


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    functions = re.findall(r"pub unsafe fn (\w+)", text)
    if functions != ["__cpp2rust_init_globals"]:
        raise SystemExit(
            "patch_iconlist_output: translation shape changed: %r, expected "
            "only __cpp2rust_init_globals (the shipped unit is inside "
            "WOLAPI_INTEGRATION)" % (functions,))

    if text.strip("\n") + "\n" != SHIPPED:
        raise SystemExit("patch_iconlist_output: the translation grew beyond "
                         "the empty shipped unit")

    for bad in ("function.h", "FUNCTION.H", "libcc2rs::", "std::cell::LazyCell::",
                "::libc::", "extern crate libc", "IconListClass", "ICONKIND"):
        if bad in text:
            raise SystemExit("patch_iconlist_output: %s survived" % bad)

    if text.count("{") != text.count("}"):
        raise SystemExit("patch_iconlist_output: braces are unbalanced")

    dest.write_text(text.strip("\n") + "\n")
    print("patch_iconlist_output: empty translation (init marker only) pinned -> %s"
          % dest)
    return 0


if __name__ == "__main__":
    sys.exit(main())
