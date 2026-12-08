#!/usr/bin/env python3
"""Normalise the `ramfile` extraction for cpp2rust.

`REDALERT/RAMFILE.CPP` is `RAMFileClass`: a file object whose storage is a
caller-owned buffer instead of a disk. It is the last unit in the survey's
"hybrid-ready" bucket that needed nothing but a pre-pass, and the pre-pass is
one line of *de-virtualisation*.

The evidence for why the line is needed, in the order it was measured:

* `wwfile.h`'s `FileClass` is a **pure abstract base with no data members** --
  the case the feasibility note records as the one that flattens. It does not.
  With the base in place cpp2rust lowers `RAMFileClass` with an *empty* impl:
  the constructor and the destructor survive, and all twelve method bodies are
  dropped, because every one of them is a `virtual` override.
* Dropping the base but leaving the members `virtual` drops them all the same.
* Dropping `virtual` from the twelve declarations lowers all of them: 19
  functions instead of 3.

So the class is de-virtualised. That is the same shape of trim the `xstraw`
pre-passes apply to the `File` variants and `prepare_ini.py` applies to the file
overloads: remove the interface the translation cannot carry, keep the module's
own logic intact. What is removed here is the ABC's *dispatch* -- and the ABC
has no state, so no behaviour of this module depends on it. The differential
harness compiles the identical header on the C++ side, so both halves test the
same module.

Two more things follow, both already standard in this migration:

* `function.h` is dropped: the file's own logic needs none of it, and the three
  constants and `NULL` it reached through the DOS headers are supplied by
  `ramfilestub.h` (which also carries the data-less `FileClass` the shipped
  header derives from, so the header closure is complete without `wwfile.h`).
* Win32 `long` is pinned to 32 bits in the four signatures that use it
  (`Read`/`Seek`/`Size`/`Write`): on x86_64 Linux the sizes would be 64-bit and
  the byte arithmetic in `Seek` wrong.

Idempotent: it rewrites the checked-in extraction in place and asserts that no
`virtual`, no `function.h` and no `wwfile.h` include survives.

Usage: prepare_ramfile.py [DIR]
"""
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "ramfile"

UMBRELLA = '#include "function.h"'
WWFILE = '#include\t"wwfile.h"'
STUB = '#include "ramfilestub.h"'


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print(f"prepare_ramfile: {root} is not a directory", file=sys.stderr)
        return 1
    for name in ("ramfile.cpp", "ramfile.h", "ramfilestub.h"):
        if not (root / name).exists():
            raise SystemExit(f"prepare_ramfile: {root / name} is missing")

    cpp = root / "ramfile.cpp"
    text = cpp.read_text()
    # The upstream file spells the include upper-case on a case-sensitive
    # filesystem, so both spellings are dropped.
    text = __import__("re").sub(r'#include\s*"function\.h"\s*\n', "", text,
                               flags=__import__("re").I)
    cpp.write_text(text)

    header = root / "ramfile.h"
    htext = header.read_text()
    if WWFILE in htext:
        htext = htext.replace(WWFILE, STUB, 1)
    if ": public FileClass" in htext:
        htext = htext.replace("class RAMFileClass : public FileClass",
                              "class RAMFileClass", 1)
    # The de-virtualisation: this is the line that recovers the twelve methods.
    htext = __import__("re").sub(r"\bvirtual\s+", "", htext)
    # Win32 `long` to 32 bits, in the four signatures and the two definitions
    # that spell it out of line. `unsigned long` first, so it does not become
    # `unsigned int32_t`.
    htext = __import__("re").sub(r"\bunsigned long\b", "uint32_t", htext)
    htext = __import__("re").sub(r"\blong\b", "int32_t", htext)
    text = __import__("re").sub(r"\bunsigned long\b", "uint32_t", cpp.read_text())
    text = __import__("re").sub(r"\blong\b", "int32_t", text)
    if '#include <stdint.h>' not in htext:
        htext = htext.replace(STUB, STUB + '\n#include <stdint.h>', 1)
    header.write_text(htext)
    cpp.write_text(text)

    # Nothing the translation cannot carry may survive.
    for name in ("ramfile.cpp", "ramfile.h"):
        body = (root / name).read_text()
        for bad in ("function.h", "wwfile.h"):
            if f'#include "{bad}"' in body or f'#include\t"{bad}"' in body:
                raise SystemExit(f"prepare_ramfile: {name} still includes {bad}")
        # A `virtual` in a comment is not a `virtual` keyword.
        code = __import__("re").sub(r"/\*.*?\*/", "", body, flags=__import__("re").S)
        code = __import__("re").sub(r"//[^\n]*", "", code)
        if "virtual" in code:
            raise SystemExit(f"prepare_ramfile: {name} still has a `virtual`")
    htext = (root / "ramfile.h").read_text()
    for marker in ("class RAMFileClass\n", "int32_t Read(",
                   "int32_t Seek(", "int32_t Size(", "int32_t Write("):
        if marker not in htext:
            raise SystemExit(f"prepare_ramfile: {marker!r} is missing from the header")
    print("prepare_ramfile: function.h dropped, wwfile.h routed at the ABC stub, "
          "the class de-virtualised (12 methods recovered), `long` pinned to 32 bits")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())