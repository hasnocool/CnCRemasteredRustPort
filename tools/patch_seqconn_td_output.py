#!/usr/bin/env python3
"""Assert the `seqconn_td` translation is exactly the measured empty module.

`TIBERIANDAWN/SEQCONN.CPP` includes `function.h` at line 43 before the
`#if (0)` guard at line 46 (`// PG_TO_FIX`), which wraps the rest of the
file to line 561, so the measured live code is 0 own live lines with an
empty class set: no function, no global, no type. The normalised
translation is therefore only the init marker:

    pub unsafe fn __cpp2rust_init_globals() {}

This script refuses any other shape: a function, a type, or a global means
the translation is no longer the shipped unit. It rewrites nothing; the
assertions are the patch.

Usage: patch_seqconn_td_output.py IN.rs OUT.rs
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
            "patch_seqconn_td_output: translation shape changed: %r, expected "
            "only __cpp2rust_init_globals (the shipped unit is inside #if (0))"
            % (functions,))

    if text.strip("\n") + "\n" != SHIPPED:
        raise SystemExit("patch_seqconn_td_output: the translation grew beyond "
                         "the empty shipped unit")

    for bad in ("function.h", "FUNCTION.H", "libcc2rs::", "std::cell::LazyCell::",
                "::libc::", "extern crate libc", "SequencedConnClass",
                "ConnectionClass", "CommQueueClass"):
        if bad in text:
            raise SystemExit("patch_seqconn_td_output: %s survived" % bad)

    if text.count("{") != text.count("}"):
        raise SystemExit("patch_seqconn_td_output: braces are unbalanced")

    dest.write_text(text.strip("\n") + "\n")
    print("patch_seqconn_td_output: empty translation (init marker only) pinned -> %s"
          % dest)
    return 0


if __name__ == "__main__":
    sys.exit(main())
