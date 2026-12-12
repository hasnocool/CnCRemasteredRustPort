#!/usr/bin/env python3
"""Normalise the ``bfiofile`` extraction for cpp2rust.

``REDALERT/BFIOFILE.CPP`` is ``BufferIOFileClass``: a buffered file object that
caches part of a disk file in RAM and commits the changes on ``Close``. It sits
on ``RawFileClass``, which is the case the feasibility note records as the hard
one -- a base with **data members** (``Handle``, ``Filename``, ``Rights``,
``BiasStart``, ``BiasLength``), **virtuals**, and a POSIX file handle. Two
earlier attempts on this repository's tree established the shape of the fix:

* ``tools/prepare_ramfile.py`` proved that a *pure* abstract base costs cpp2rust
  every overridden method, and that de-virtualising recovers them;
* ``mixfilestub.h`` proved that a file object's six members can be spelled over
  POSIX.

This pre-pass does both. The measurement, in the order the attempts were made:

| Shape of ``bfiofile.cpp`` | Result |
|---|---|
| shipped, ``class BufferIOFileClass : public RawFileClass`` | ``RawFileClass``'s 16 methods are never in the translation unit -- they live in ``RAWFILE.CPP`` -- so the module cannot be translated as shipped |
| de-virtualised, base's data and virtuals intact | cpp2rust emits ``unreachable!("RawFileClass::destroy is never defined")`` for four runtime traits, because the base's own methods are in another unit |
| de-virtualised, base replaced by ``bfiostub.h`` | all 20 methods land: the 11 the module defines plus the 9 inherited ones, flattened onto the derived impl |
| the same, ``virtual`` dropped from the module's own declarations too | the same |

So the module is translated against ``bfiostub.h``: a POSIX spelling of the
base's data and its two raw members. That is the same trimming ``xstraw``
applies to the ``File`` variants and ``mixfilestub.h`` applies to the file
object. Both halves of the differential harness compile the same extraction, so
what is compared is ``BufferIOFileClass``'s own logic -- the cache, the commit,
the buffering.

The pre-pass itself:

1. routes ``rawfile.h`` at ``bfiostub.h``, so the base's data and its two raw
   members are in the unit;
2. de-virtualises ``bfiofile.h``'s own declarations;
3. pins Win32 ``long`` to 32 bits in the six signatures that use it.

Idempotent: it rewrites the checked-in extraction in place and asserts that no
``virtual``, no ``rawfile.h`` include and no unpinned ``long`` survives.

Usage: prepare_bfiofile.py [DIR]
"""
import json
import re
import sys
from pathlib import Path

from class_hierarchy import scan_hierarchy

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "bfiofile"


def strip_comments(text):
    """Comments matter for readability, but not for `virtual` detection."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


HOIST_ONLY_PAIRS = [
    ("BufferIOFileClass", "RawFileClass"),
]


def write_hierarchy(root: Path) -> None:
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        "bfiofile.h": (root / "bfiofile.h").read_text(),
        "bfiostub.h": (root / "bfiostub.h").read_text(),
    }
    manifest = scan_hierarchy(texts, hoist_only_pairs=HOIST_ONLY_PAIRS)
    keep = set(HOIST_ONLY_PAIRS)
    manifest["pairs"] = [
        p for p in manifest["pairs"]
        if (p["derived"], p["base"]) in keep]
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_bfiofile: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("bfiofile.cpp", "bfiofile.h", "bfiostub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_bfiofile: %s is missing" % (root / name))

    # The .cpp: normalise the include spelling, reach `errno.h` directly (the
    # umbrella is gone), and pin `long` in the two out-of-line definitions that
    # spell it out.
    cpp = root / "bfiofile.cpp"
    text = cpp.read_text()
    text = text.replace('#include\t"bfiofile.h"', '#include "bfiofile.h"', 1)
    if "#include <errno.h>" not in text:
        text = text.replace('#include "bfiofile.h"',
                            '#include "bfiofile.h"\n#include <errno.h>', 1)
    text = re.sub(r"\bunsigned long\b", "uint32_t", text)
    text = re.sub(r"\blong\b", "int32_t", text)
    cpp.write_text(text)

    # The .h: route the base at the POSIX stub, de-virtualise, pin `long`.
    header = root / "bfiofile.h"
    htext = header.read_text()
    if '#include\t"rawfile.h"' in htext:
        htext = htext.replace('#include\t"rawfile.h"', '#include "bfiostub.h"', 1)
    # De-virtualise. With the base's own declarations reachable through the
    # stub, the module's overrides and the base's both land either way -- so
    # this is tidying rather than recovery, which is the difference between
    # this unit and `ramfile`.
    htext = re.sub(r"\bvirtual\s+", "", htext)
    htext = re.sub(r"\bunsigned long\b", "uint32_t", htext)
    htext = re.sub(r"\blong\b", "int32_t", htext)
    if "#include <stdint.h>" not in htext:
        htext = htext.replace('#include "bfiostub.h"',
                              '#include "bfiostub.h"\n#include <stdint.h>', 1)
    header.write_text(htext)

    # Nothing the translation cannot carry may survive. Comments excepted: the
    # shipped header's `virtual` in prose is not a keyword.
    for name in ("bfiofile.cpp", "bfiofile.h"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "rawfile.h", "windows.h", "dos.h"):
            if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
                raise SystemExit("prepare_bfiofile: %s still includes %s" % (name, bad))
        if "virtual" in body:
            raise SystemExit("prepare_bfiofile: %s still has a `virtual`" % name)
        if re.search(r"\blong\b", body):
            raise SystemExit("prepare_bfiofile: %s still has an unpinned `long`" % name)

    htext = (root / "bfiofile.h").read_text()
    for marker in ("class BufferIOFileClass : public RawFileClass",
                   "int32_t Read(", "int32_t Seek(", "int32_t Size(",
                   "int32_t Write("):
        if marker not in htext:
            raise SystemExit("prepare_bfiofile: %r is missing from the header" % marker)
    write_hierarchy(root)
    print("prepare_bfiofile: rawfile.h routed at the POSIX base stub, the class "
          "de-virtualised, `long` pinned to 32 bits")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())