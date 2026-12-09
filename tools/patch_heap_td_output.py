#!/usr/bin/env python3
"""Apply the closure-specific fixes the TD ``FixedHeap`` translation needs.

``TIBERIANDAWN/HEAP.CPP`` measured **118 own live lines**, class set
``['FixedHeapClass', 'FixedIHeapClass']``. cpp2rust translates the arithmetic
faithfully and flattens the base fields into the derived struct, but four things
need fixing:

1. **The derived constructor is empty.** ``FixedIHeapClass(int size) :
   FixedHeapClass(size) {}`` loses both halves: the base initialiser and the
   ``ActivePointers`` default construction. The restored body constructs the
   base (the derived struct's leading prefix, shipped order) and default
   constructs the vector.

2. **Base calls inside the derived methods rebound to themselves.** cpp2rust
   emits ``self.Clear()``, ``self.Set_Heap(...)``, ``self.Allocate()``,
   ``self.Free(...)`` and ``self.Free_All()``, which in ``impl
   FixedIHeapClass`` are infinite recursion, not calls to
   ``FixedHeapClass::``. Each is rebound through a ``base()`` helper that casts
   the derived pointer to the base prefix. The shipped quirk is kept:
   ``FixedIHeapClass::Free`` calls the base free and still returns ``false``
   (``HEAP.CPP:387-393``).

3. **The destructor is dropped.** The normaliser removes
   ``DestructibleUnsafe``; the shipped ``~FixedHeapClass`` is ``Clear()``
   (``HEAP.CPP:102-105``), so it is restored as ``destroy``. The derived
   destructor is empty and needs nothing.

4. **`new char[]` and `delete[]` do not match.** cpp2rust lowers the
   ``Set_Heap`` allocation as a Rust ``Vec<c_char>`` of ``count * Size`` bytes
   (leaked), and ``Clear``'s ``delete[]`` as a libc ``malloc_usable_size``
   shape. Dropping that hands the Rust allocator a layout it did not make.
   The free is spelled as the ``Vec<c_char>`` of ``TotalCount * Size`` it is.
   (Same defect and fix as ``tools/patch_buff_output.py``.)

The patch asserts every step, so a re-translation whose shape changed fails
loudly.

Usage: patch_heap_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

HELPER = """impl FixedIHeapClass {
    /// The flattened base. cpp2rust emits the base fields inline in the
    /// derived struct, in shipped order, so the leading prefix is the base.
    fn base(this: &mut Self) -> &mut FixedHeapClass {
        unsafe { &mut *((this as *mut Self) as *mut FixedHeapClass) }
    }
"""

DERIVED_CTOR = """pub unsafe fn construct(this: *mut Self, mut size: i32) {
        FixedHeapClass::construct(this as *mut FixedHeapClass, size);
        (&raw mut (*this).ActivePointers)
            .write(DynamicVectorClass_void_ptr_::default());
    }
"""

BASE_CALLS = (
    ("        (unsafe { self.Clear() });\n"
     "        if ((unsafe { self.Set_Heap(count, buffer) }) != 0) {",
     "        (unsafe { Self::base(self).Clear() });\n"
     "        if ((unsafe { Self::base(self).Set_Heap(count, buffer) }) != 0) {"),
    ("let ptr: *mut c_void = (unsafe { self.Allocate() });",
     "let ptr: *mut c_void = (unsafe { Self::base(self).Allocate() });"),
    ("        (unsafe { self.Clear() });\n"
     "        (unsafe { DynamicVectorClass_void_ptr_::Clear(&raw mut self.ActivePointers) });",
     "        (unsafe { Self::base(self).Clear() });\n"
     "        (unsafe { DynamicVectorClass_void_ptr_::Clear(&raw mut self.ActivePointers) });"),
    ("if ((unsafe { self.Free(pointer) }) != 0) {",
     "if ((unsafe { Self::base(self).Free(pointer) }) != 0) {"),
    ("return (unsafe { self.Free_All() });",
     "return (unsafe { Self::base(self).Free_All() });"),
)

FREE_OLD = """                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        cnc_malloc_usable_size(__p as *mut c_void)
                            / ::std::mem::size_of::<()>(),
                    )))"""

FREE_NEW = """                    let __n = ((self.TotalCount * self.Size) as usize);
                    ::std::mem::drop(::std::vec::Vec::from_raw_parts(
                        __p as *mut c_char,
                        __n,
                        __n,
                    ))"""

DESTROY = """impl FixedHeapClass {
    /// `~FixedHeapClass` (`HEAP.CPP:102-105`): `Clear()`.
    pub unsafe fn destroy(this: *mut Self) {
        FixedHeapClass::Clear(&mut *this);
    }
}

"""


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # The flattened structs, in shipped field order.
    base_fields = ("IsAllocated: u32,", "Size: i32,", "TotalCount: i32,",
                   "ActiveCount: i32,", "Buffer: *mut c_void,",
                   "FreeFlag: BooleanVectorClass,")
    for name in ("FixedHeapClass", "FixedIHeapClass"):
        marker = "pub struct %s {" % name
        if text.count(marker) != 1:
            raise SystemExit("patch_heap_td_output: %s is not declared once" % name)
        start = text.index(marker)
        block = text[start:text.index("\n}", start)]
        for field in base_fields:
            if field not in block:
                raise SystemExit(
                    "patch_heap_td_output: %s lost base field `%s`" % (name, field))
    if "pub ActivePointers: DynamicVectorClass_void_ptr_," not in text:
        raise SystemExit("patch_heap_td_output: the derived struct lost ActivePointers")

    # Publish the members the wrapper drives (the normaliser leaves private
    # `unsafe fn`; the wrapper is a sibling module and cannot see them).
    if text.count("\nunsafe fn ") != 12:
        raise SystemExit(
            "patch_heap_td_output: expected 12 private methods, found %d"
            % text.count("\nunsafe fn "))
    text = text.replace("\nunsafe fn ", "\npub unsafe fn ")

    # 1. Restore the derived constructor.
    old_ctor = ("pub unsafe fn construct(this: *mut Self, mut size: i32) {\n"
                "        \n"
                "    }")
    if text.count(old_ctor) != 1:
        raise SystemExit(
            "patch_heap_td_output: the empty derived constructor is not unique")
    text = text.replace(old_ctor, DERIVED_CTOR, 1)

    # 2. Rebind the base calls through the flattened prefix.
    for old, new in BASE_CALLS:
        if text.count(old) != 1:
            raise SystemExit(
                "patch_heap_td_output: base call %r is not unique" % old)
        text = text.replace(old, new, 1)

    anchor = "impl FixedIHeapClass {\n"
    if text.count(anchor) != 1:
        raise SystemExit("patch_heap_td_output: the derived impl is not unique")
    text = text.replace(anchor, HELPER, 1)

    # 3. Restore the destructor.
    init = "pub unsafe fn __cpp2rust_init_globals() {}"
    if text.count(init) != 1:
        raise SystemExit("patch_heap_td_output: the global initialiser is gone")
    text = text.replace(init, DESTROY + init, 1)

    # 4. Free the allocation the constructor made.
    if text.count(FREE_OLD) != 1:
        raise SystemExit(
            "patch_heap_td_output: the libc-sized free is not unique")
    text = text.replace(FREE_OLD, FREE_NEW, 1)

    # Post-conditions.
    if "malloc_usable_size" in text:
        raise SystemExit("patch_heap_td_output: a libc-sized free survived")
    if "::std::vec::from_elem" not in text:
        raise SystemExit("patch_heap_td_output: the Rust allocation is gone")
    if text.count("Self::base(self)") != 6:
        raise SystemExit(
            "patch_heap_td_output: expected 6 rebound base calls, found %d"
            % text.count("Self::base(self)"))
    for bad in ("libc::", "libcc2rs::", "extern crate", "LazyCell",
                "BooleanVectorClass::operator ="):
        if bad in text:
            raise SystemExit("patch_heap_td_output: %s survived" % bad)
    if text.count("{") != text.count("}"):
        raise SystemExit("patch_heap_td_output: braces are unbalanced")

    dest.write_text(text)
    print("patch_heap_td_output: derived ctor, 6 base rebinds, destructor and "
          "Vec-sized free restored -> %s" % dest)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
