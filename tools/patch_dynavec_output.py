#!/usr/bin/env python3
"""Semantic fixes the DynamicVectorClass translation needs. Usage: IN.rs OUT.rs

cpp2rust drops the base class entirely: `DynamicVectorClass` carries only
`ActiveCount`/`GrowthStep`, its constructor never calls the base
constructor, and the qualified base calls (`VectorClass::Resize(this, ...)`)
pass the derived pointer where a base pointer is expected. The shipped
layout puts the base first, so the fix flattens the base fields into the
derived struct (the shape cpp2rust itself produces for the noseqcon
inheritance), constructs the base prefix in the derived constructor, and
casts `this` to the base pointer at every qualified base call. Fields are
made `pub` for the wrapper's drop path.

Every replacement is asserted.
"""
import re
import sys
from pathlib import Path

STRUCT_OLD = """pub struct DynamicVectorClass {
    ActiveCount: i32,
    GrowthStep: i32,
}"""
STRUCT_NEW = """pub struct DynamicVectorClass {
    pub Vector: *mut u8,
    pub VectorMax: u32,
    pub IsAllocated: bool,
    pub ActiveCount: i32,
    pub GrowthStep: i32,
}"""

CONSTRUCT_ANCHOR = """pub unsafe fn construct(this: *mut Self, mut size: u32, mut array: *const u8) {
        (&raw mut (*this).ActiveCount).write(0_i32);"""
CONSTRUCT_NEW = """pub unsafe fn construct(this: *mut Self, mut size: u32, mut array: *const u8) {
        VectorClass::construct(this.cast::<VectorClass>(), size, array);
        (&raw mut (*this).ActiveCount).write(0_i32);"""


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    if text.count(STRUCT_OLD) != 1:
        raise SystemExit("patch_dynavec: derived struct shape not found once")
    text = text.replace(STRUCT_OLD, STRUCT_NEW, 1)
    if text.count(CONSTRUCT_ANCHOR) != 1:
        raise SystemExit("patch_dynavec: derived construct not found once")
    text = text.replace(CONSTRUCT_ANCHOR, CONSTRUCT_NEW, 1)

    # Base-class fields of VectorClass itself become pub too.
    for field in ("Vector", "VectorMax", "IsAllocated"):
        pat = re.compile(r"(?m)^(\s*)" + field + r":")
        text, n = pat.subn(r"\1pub " + field + ":", text, count=1)
        if n != 1:
            raise SystemExit(f"patch_dynavec: VectorClass field {field} not made pub")

    # Restrict the `this` casts to the derived impl block.
    marker = "impl DynamicVectorClass {"
    head, sep, tail = text.partition(marker)
    if not sep:
        raise SystemExit("patch_dynavec: derived impl not found")
    tail, n1 = re.subn(r"(?<![A-Za-z])(VectorClass::\w+)\(this([,)])",
                       r"\1(this.cast::<VectorClass>()\2", tail)
    tail, n2 = re.subn(r"(?<![A-Za-z])(VectorClass::\w+)\(&raw mut \(\*this\)",
                       r"\1((&raw mut (*this)).cast::<VectorClass>()", tail)
    if n1 < 1 or n2 < 1:
        raise SystemExit(f"patch_dynavec: base-call casts found {n1}/{n2}")
    text = head + sep + tail
    # The C++ `const_cast` from `T const *` storage: raw-pointer mutability
    # casts in the two assignment sites of the base ctor/`Resize`.
    for old, new in (("(*this).Vector = array;", "(*this).Vector = array as *mut u8;"),
                     ("newptr = array;", "newptr = array as *mut u8;")):
        if text.count(old) != 1:
            raise SystemExit(f"patch_dynavec: {old!r} not found once")
        text = text.replace(old, new, 1)
    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes); "
          f"casts: this={n1} rawmut={n2}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
