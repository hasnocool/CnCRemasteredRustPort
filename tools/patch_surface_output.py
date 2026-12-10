#!/usr/bin/env python3
"""Semantic fixes the Surface translation needs. Usage: IN.rs OUT.rs

1. **Placement new is dropped.** cpp2rust lowers
   `new(&SurfaceData) Buffer(...)` to a leaked boxed `Buffer` whose value is
   discarded, leaving `SurfaceData` as the pre-zeroed null buffer. Both
   shipped placement-news become direct construction on `SurfaceData`.
2. **Constructor numbering drifts.** Normalisation renumbers `Buffer`'s
   constructors (the dropped copy constructor shifts them), but the calls
   inside `Surface` keep the raw numbering: `construct_4/5/6` are the
   normalised `construct_2/1/3`. Remapped with asserted counts.
3. **The buffer copy moves out of a raw pointer.** `SurfaceData = *buffer`
   cannot move out of `*const Buffer`; `std::ptr::read` is the same copy.
4. **Fields stay private.** The safe wrapper in `lib.rs` must reach
   `SurfaceData` to run `Buffer::Reset` on drop, and the harness ABI reads
   `Width`/`Height`/`Pitch` through the generated accessors only -- so the
   `Buffer` and `Surface` fields are made `pub` (the C++ members are public
   or the wrapper is the class's own friend surface; `Rect`'s already are).

Both replacements are asserted.
"""
import re
import sys
from pathlib import Path

PLACEMENT_OWNED = re.compile(
    r"let mut __p: \*mut Buffer = Box::leak\(Box::new\(std::mem::zeroed\(\)\)\);\s*"
    r"Buffer::construct_5\(__p, \(unsafe \{ Surface::Logical_Size\(\(this\)\.cast_const\(\)\) \}\)\);\s*"
    r"__p",
)
PLACEMENT_OWNED_REPL = (
    "Buffer::construct_5(&raw mut (*this).SurfaceData, "
    "(unsafe { Surface::Logical_Size((this).cast_const()) }));"
)

PLACEMENT_PTR = re.compile(
    r"let mut __p: \*mut Buffer = Box::leak\(Box::new\(std::mem::zeroed\(\)\)\);\s*"
    r"Buffer::construct_6\(\s*__p,\s*"
    r"\(\(unsafe \{ Surface::Get_Buffer\(&raw const \(\*surface\)\) \}\) as \*mut c_char\)\s*"
    r"\.offset\(\s*\(\(y\) \* \(unsafe \{ Surface::Bytes_Per_Line\(&raw const \(\*surface\)\) \}\)\)\s*as isize,\s*\)\s*"
    r"\.offset\(\(x\) as isize\),\s*"
    r"0,\s*\);\s*"
    r"__p",
)
PLACEMENT_PTR_REPL = (
    "Buffer::construct_6(\n"
    "                &raw mut (*this).SurfaceData,\n"
    "                ((unsafe { Surface::Get_Buffer(&raw const (*surface)) }) as *mut c_char)\n"
    "                    .offset(\n"
    "                        ((y) * (unsafe { Surface::Bytes_Per_Line(&raw const (*surface)) }))\n"
    "                            as isize,\n"
    "                    )\n"
    "                    .offset((x) as isize),\n"
    "                0,\n"
    "            );"
)

def make_pub(text: str) -> str:
    for struct in ("Buffer", "Surface"):
        pat = re.compile(
            r"(pub struct " + struct + r" \{)(.*?)(\n\})", re.S)
        m = pat.search(text)
        if not m:
            raise SystemExit(f"patch_surface: struct {struct} not found")
        body = m.group(2)
        body = re.sub(r"(?m)^(\s*)(BufferPtr|Size|IsAllocated|SurfaceData|Width|Height|Pitch):",
                      r"\1pub \2:", body)
        text = text[: m.start()] + m.group(1) + body + m.group(3) + text[m.end():]
    return text

def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    text, n1 = PLACEMENT_OWNED.subn(PLACEMENT_OWNED_REPL, text)
    if n1 != 1:
        raise SystemExit(f"patch_surface: owned placement-new found {n1} times")
    text, n2 = PLACEMENT_PTR.subn(PLACEMENT_PTR_REPL, text)
    if n2 != 1:
        raise SystemExit(f"patch_surface: ptr placement-new found {n2} times")
    for old, new, want in (("Buffer::construct_4(", "Buffer::construct_2(", 2),
                           ("Buffer::construct_5(", "Buffer::construct_1(", 1),
                           ("Buffer::construct_6(", "Buffer::construct_3(", 1)):
        n = text.count(old)
        if n != want:
            raise SystemExit(f"patch_surface: {old} found {n} times, want {want}")
        text = text.replace(old, new)
    old = "(*this).SurfaceData = (*buffer);"
    if text.count(old) != 1:
        raise SystemExit("patch_surface: buffer copy not found once")
    text = text.replace(old, "(*this).SurfaceData = std::ptr::read(buffer);", 1)
    text = make_pub(text)
    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
