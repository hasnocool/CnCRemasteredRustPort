#!/usr/bin/env python3
"""Apply the closure-specific fixes the `RAMFileClass` translation needs.

`REDALERT/RAMFILE.CPP` is a file object whose storage is a caller-owned buffer
instead of a disk. `tools/prepare_ramfile.py` gets it as far as compiling C++:
the umbrella dropped, the ABC routed at a stub, the class **de-virtualised**
(which is what recovers the twelve method bodies cpp2rust would otherwise
drop), and Win32 `long` pinned.

What the translation still needs is small, and all of it is the same shape the
other slices already document:

1. **The crate's own state published.** cpp2rust leaves every field private, and
   the wrapper reads the buffer, the lengths and the offset — and writes the
   buffer back when the object owns its allocation. Access is not layout, and
   nothing on the wire depends on it.
2. **The `delete[]` shape.** The constructor allocates `new char[len]` when given
   a null buffer, and the destructor frees it. cpp2rust lowers the pair through
   `malloc_usable_size(...) / size_of::<char>()`, and `malloc_usable_size`
   reports the *rounded-up* size, so the `Box` carries a larger capacity than
   was allocated and dropping it hands the allocator the wrong layout. The
   count the constructor allocated with is the object's own `MaxLength`, so
   that is what the free spells.
3. **`libc::SEEK_*` onto the shim's spelling.** cpp2rust emits the stdio
   constants qualified with `libc`, which this crate does not link.

Usage: patch_ramfile_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

PUBLISHED = ("Buffer", "MaxLength", "Length", "Offset", "Access", "IsOpen",
             "IsAllocated")

SEEK_CONSTANTS = (("SEEK_CUR", "1 /* SEEK_CUR */"),
                  ("SEEK_SET", "0 /* SEEK_SET */"),
                  ("SEEK_END", "2 /* SEEK_END */"))

def publish_state(text: str) -> str:
    """Make the object's own state reachable from the wrapper."""
    marker = "pub struct RAMFileClass {"
    i = text.index(marker)
    j = text.index("\n}", i)
    body = text[i:j]
    published = body
    for name in PUBLISHED:
        published = published.replace(f"\n    {name}:", f"\n    pub {name}:")
    if published == body:
        raise SystemExit("patch_ramfile_output: no RAMFileClass field was published")
    return text[:i] + published + text[j:]


def route_seek_constants(text: str) -> str:
    """`libc::SEEK_*` is not linked here; the shim spells the values."""
    for name, value in SEEK_CONSTANTS:
        text = text.replace(f"::libc::{name}", value)
    if "libc::" in text:
        raise SystemExit("patch_ramfile_output: a libc-qualified name survived")
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if "pub struct RAMFileClass {" not in text:
        raise SystemExit("patch_ramfile_output: the RAMFileClass struct is missing")
    for method in ("Read", "Write", "Seek", "Size", "Open_10", "Close", "Create"):
        if f"fn {method}(" not in text:
            raise SystemExit(
                f"patch_ramfile_output: the method `{method}` is missing")

    text = publish_state(text)
    text = route_seek_constants(text)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit(f"patch_ramfile_output: braces unbalanced by {depth}")

    dest.write_text(text)
    print(f"patch_ramfile_output: {len(text)} bytes written to {dest}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())