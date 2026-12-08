#!/usr/bin/env python3
"""Apply the closure-specific fixes the `Buffer` translation needs.

`Buffer` (from `REDALERT/BUFF.CPP`) is the storage the whole stream layer
allocates through: `BufferStraw` holds one, `BufferPipe` holds one, and
`INIClass::Get_UUBlock` builds one around a caller's block. Two things need
fixing after cpp2rust, and both are the *same* bug in two places:

1. **`new char[size]` and `delete[]` do not match.** cpp2rust lowers the
   self-allocating constructor (`construct_1`) as
   `Box::leak((0..size).map(|_| 0).collect::<Box<[c_char]>>())` -- that is a
   **Rust** allocation of exactly `size` bytes -- and both frees (`Reset` and
   the copy assignment's `delete[]`) as
   `Box::from_raw(slice::from_raw_parts_mut(p, malloc_usable_size(p)/1))`, which
   is a **libc** shape whose length is the C heap's rounded-up size. Dropping
   that hands the Rust allocator a layout it did not make; the harness aborts
   with `free(): invalid pointer`. The count the allocation was made with is the
   buffer's own `Size` field at both sites, so both frees are spelled as the
   `Box<[c_char]>` they are.

2. **The `Reset` the destructor calls must stay reachable.** cpp2rust lowers
   `~Buffer` as `DestructibleUnsafe::destroy`, which the normaliser strips; the
   wrapper re-emits the destructor as a `Drop` impl that calls `Reset`, so the
   two are kept together by the patch that fixes the frees.

The patch asserts on every step, so a re-translation whose shape changed fails
loudly instead of silently reintroducing the mismatch.

Usage: patch_buff_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The `delete[]` spelling the normaliser leaves behind: the count is the C
# heap's rounded-up usable size, which is the wrong count for an allocation the
# Rust allocator made. Both sites carry the same shape.
DELETE_SHAPES = (
    """::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        cnc_malloc_usable_size(__p as *mut c_void)
                            / ::std::mem::size_of::<()>(),
                    )))""",
    """::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        cnc_malloc_usable_size(__p as *mut c_void)
                            / ::std::mem::size_of::<()>(),
                    )))""",
)

# The free spelled as the allocation the constructor made: a `Box<[c_char]>` of
# the buffer's own `Size`.
DELETE_REPLACEMENT = (
    "drop(Box::from_raw(::std::slice::from_raw_parts_mut(\n"
    "                            __p as *mut c_char,\n"
    "                            ((*this).Size as usize),\n"
    "                        )))"
)


def fix_delete_array(text: str) -> str:
    """Free the buffer with the count it was allocated with."""
    rewritten = 0
    for shape in DELETE_SHAPES:
        rewritten += text.count(shape)
        text = text.replace(shape, DELETE_REPLACEMENT)
    if rewritten != 1:
        raise SystemExit(
            f"patch_buff_output: rewrote {rewritten} delete[] sites, expected 1"
        )
    if "malloc_usable_size" in text:
        raise SystemExit("patch_buff_output: a malloc_usable_size free survived")
    return text


# `operator =`, which the normaliser strips along with the `CopyAssignableUnsafe`
# impl that carried it. The original:
#
#   Buffer & Buffer::operator = (Buffer const & buffer) {
#       if (buffer != this) {
#           if (IsAllocated) delete [] BufferPtr;
#           IsAllocated = false;
#           BufferPtr = buffer.BufferPtr;
#           Size = buffer.Size;
#       }
#       return(*this);
#   }
#
# `buffer != this` compares the *pointer* through `operator void *`, not the
# contents, and the assignment borrows the other buffer's memory rather than
# owning it -- both are behaviour the wrapper and the harness pin.
ASSIGN_BODY = """pub unsafe fn copy_assign(this: *mut Self, buffer: *const Self) -> *mut Self {
        if ((unsafe { Buffer::to_pmutlibcc_void(&raw const (*buffer)) })
            != (this as *mut c_void))
        {
            if (*this).IsAllocated {
                {
                    let mut __p = (*this).BufferPtr;
                    if !__p.is_null() {
                        drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p as *mut c_char,
                            ((*this).Size as usize),
                        )))
                    }
                };
            }
            (*this).IsAllocated = false;
            (*this).BufferPtr = (*buffer).BufferPtr;
            (*this).Size = (*buffer).Size;
        }
        return &mut (*this);
    }
"""


def restore_assignment(text: str) -> str:
    """Re-emit `operator =`, which the normaliser's trait strip removes."""
    if "fn copy_assign" in text:
        raise SystemExit("patch_buff_output: copy_assign already present")
    anchor = "pub unsafe fn Reset(this: *mut Self) {"
    if anchor not in text:
        raise SystemExit("patch_buff_output: Reset not found to anchor assignment")
    text = text.replace(anchor, ASSIGN_BODY + anchor, 1)
    return text


def publish_api(text: str) -> str:
    """Make the class's surface reachable from the wrapper module."""
    for name in ("Buffer",):
        if f"pub struct {name}" not in text:
            raise SystemExit(f"patch_buff_output: struct {name} not found")
    # Every method cpp2rust leaves private; publish the ones the wrapper drives
    # and the struct itself.
    # The normaliser already leaves the methods public; nothing to republish.
    # The struct's own fields stay private, because the wrapper never touches
    # them -- everything goes through the constructors and accessors.
    text = text.replace("pub struct Buffer {", "pub struct Buffer {", 1)
    if not re.search(r"\nimpl Buffer \{", text):
        raise SystemExit("patch_buff_output: the Buffer impl block is gone")
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    text = fix_delete_array(text)
    text = restore_assignment(text)
    text = publish_api(text)

    if "malloc_usable_size" in text:
        raise SystemExit("patch_buff_output: a libc-sized free survived")

    dest.write_text(text)
    print(f"patch_buff_output: {len(text)} bytes written to {dest}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())