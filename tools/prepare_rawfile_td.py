#!/usr/bin/env python3
"""Normalise the `rawfile_td` extraction for cpp2rust.

`TIBERIANDAWN/RAWFILE.CPP` is the Tiberian Dawn copy of `RawFileClass`: the same
class, the same DOS file API, and the same three translation hazards. The only
differences in the shipped pair are a `#pragma warning` line and one cast the
Red Alert copy spells and this one does not, so the pre-pass is the Red Alert
one -- `tools/prepare_rawfile.py` -- applied to this directory. The differences
it does find (`const char *Filename` instead of `char const * const`) are already
handled by the same rewrites, and the post-state assertions are the same.

Usage: prepare_rawfile_td.py [DIR]
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import prepare_rawfile  # noqa: E402

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "rawfile_td"


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_rawfile_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    prepare_rawfile.prepare(root)
    print("prepare_rawfile_td: wwfile.h routed at the stdio stub, the class "
          "de-virtualised, the const filename member and the bitfield spelled "
          "plainly, `long` pinned to 32 bits")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
