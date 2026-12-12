#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``heap`` translation needs.

``REDALERT/HEAP.CPP`` measured **213 own live lines**, class set
``['FixedHeapClass', 'FixedIHeapClass', 'TFixedIHeapClass', ...31 game
classes]``. cpp2rust translates the arithmetic faithfully, but this unit is
richer than the TD twin and needs more repairs:

1. **`TFixedIHeapClass` lost its base.** cpp2rust flattens a two-level
   hierarchy only one level deep: ``FixedIHeapClass`` keeps the
   ``FixedHeapClass`` prefix, but ``TFixedIHeapClass`` (which derives from
   ``FixedIHeapClass``) arrives as a struct holding only ``ActivePointers``
   -- while its four save/load bodies read ``ActiveCount``, ``TotalCount`` and
   ``FreeFlag``. The shipped prefix is re-inserted, in shipped field order
   (``HEAP.H:65-107,157``), so the layout is the flattened
   ``FixedIHeapClass``.

2. **The derived constructors are empty.** ``FixedIHeapClass(int size) :
   FixedHeapClass(size) {}`` loses the base initialiser and the
   ``ActivePointers`` default construction; ``TFixedIHeapClass(void) :
   FixedIHeapClass(sizeof(T)) {}`` is not emitted at all. Both are restored,
   the outer one delegating to the inner with the pinned record width.

3. **Base calls inside the derived methods rebound to themselves.** cpp2rust
   emits ``self.Clear()``, ``self.Set_Heap(...)``, ``self.Allocate()``,
   ``self.Free(...)`` and ``self.Free_All()`` in ``impl FixedIHeapClass``, and
   ``self.ID(...)``, ``self.Logical_ID_8(...)``, ``self.Allocate()`` and
   ``self.Free(...)`` in ``impl TFixedIHeapClass`` -- all infinite recursion.
   Each is rebound through a ``base()`` cast helper. The shipped quirk is kept:
   ``FixedIHeapClass::Free`` calls the base free and still returns ``false``
   (``HEAP.CPP:473-479``).

4. **The destructor is dropped.** The normaliser removes
   ``DestructibleUnsafe``; the shipped ``~FixedHeapClass`` is ``Clear()``
   (``HEAP.CPP:141-144``), so it is restored as ``destroy`` on both derived
   types (the two shipped derived destructors are empty).

5. **The placement new in ``Load`` is wrong.** The shipped
   ``new(ptr) T(NoInitClass())`` (``HEAP.CPP:611``) constructs the loaded
   record *in place*; cpp2rust lowers it to ``Box::leak(Box::new(zeroed()))``
   and constructs a fresh leaked box, discarding it. It is respelled as the
   in-place construct the source wrote.

6. **`new char[]` and `delete[]` do not match.** cpp2rust lowers the
   ``Set_Heap`` allocation as a Rust ``Vec<c_char>`` of ``count * Size`` bytes
   (leaked), and ``Clear``'s ``delete[]`` as a libc ``malloc_usable_size``
   shape. Dropping that hands the Rust allocator a layout it did not make.
   The free is spelled as the ``Vec<c_char>`` of ``TotalCount * Size`` it is.
   (Same defect and fix as ``tools/patch_buff_output.py``.)

The patch asserts every step, so a re-translation whose shape changed fails
loudly.

Usage: patch_heap_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

BASE_FIELDS = ("Bits: u32,", "Size: i32,", "TotalCount: i32,",
               "ActiveCount: i32,", "Buffer: *mut c_void,",
               "FreeFlag: BooleanVectorClass,")

# The base prefix `TFixedIHeapClass` lost, in shipped field order.
TFIXED_FIELDS = """    Bits: u32,
    Size: i32,
    TotalCount: i32,
    ActiveCount: i32,
    Buffer: *mut c_void,
    FreeFlag: BooleanVectorClass,
"""

FIXED_BASE_HELPER = """impl FixedIHeapClass {
    /// The flattened base. cpp2rust emits the base fields inline in the
    /// derived struct, in shipped order, so the leading prefix is the base.
    fn base(this: &mut Self) -> &mut FixedHeapClass {
        unsafe { &mut *((this as *mut Self) as *mut FixedHeapClass) }
    }
"""

TFIXED_BASE_HELPER = """impl TFixedIHeapClass {
    /// The flattened base. The struct's leading prefix is `FixedIHeapClass`.
    fn base(this: &mut Self) -> &mut FixedIHeapClass {
        unsafe { &mut *((this as *mut Self) as *mut FixedIHeapClass) }
    }
"""

DERIVED_CTOR = """pub unsafe fn construct(this: *mut Self, mut size: i32) {
        FixedHeapClass::construct(this as *mut FixedHeapClass, size);
        (&raw mut (*this).ActivePointers)
            .write(DynamicVectorClass_void_ptr_::default());
    }
"""

TFIXED_CTOR = """pub unsafe fn construct(this: *mut Self) {
        FixedIHeapClass::construct(
            this as *mut FixedIHeapClass,
            (::std::mem::size_of::<HeapRecord>()) as i32,
        );
    }
"""

# `FixedIHeapClass`: the six calls that are really `FixedHeapClass::`.
BASE_CALLS = (
    ("        (unsafe { self.Clear() });\n"
     "        if ((unsafe { self.Set_Heap(count, buffer) }) != 0) {",
     "        (unsafe { Self::base(self).Clear() });\n"
     "        if ((unsafe { Self::base(self).Set_Heap(count, buffer) }) != 0) {"),
    ("let mut ptr: *mut c_void = (unsafe { self.Allocate() });",
     "let mut ptr: *mut c_void = (unsafe { Self::base(self).Allocate() });"),
    ("        (unsafe { self.Clear() });\n"
     "        (unsafe { DynamicVectorClass_void_ptr_::Clear(&raw mut self.ActivePointers) });",
     "        (unsafe { Self::base(self).Clear() });\n"
     "        (unsafe { DynamicVectorClass_void_ptr_::Clear(&raw mut self.ActivePointers) });"),
    ("if ((unsafe { self.Free(pointer) }) != 0) {",
     "if ((unsafe { Self::base(self).Free(pointer) }) != 0) {"),
    ("return (unsafe { self.Free_All() });",
     "return (unsafe { Self::base(self).Free_All() });"),
)

# `TFixedIHeapClass`: the calls that are really on one of the two bases, and
# the two pointer-arithmetic calls that cast `self` to the wrong type.
TFIXED_CALLS = (
    ("return (unsafe { self.ID((pointer as *const c_void)) });",
     "return (unsafe {\n            FixedHeapClass::ID(\n"
     "                &*((self as *const TFixedIHeapClass) as *const FixedHeapClass),\n"
     "                pointer as *const c_void,\n            )\n        });", 1),
    ("return (unsafe { self.Logical_ID_8((pointer as *const c_void)) });",
     "return (unsafe {\n            FixedIHeapClass::Logical_ID_8(\n"
     "                &*((self as *const TFixedIHeapClass) as *const FixedIHeapClass),\n"
     "                pointer as *const c_void,\n            )\n        });", 1),
    ("return ((unsafe { self.Allocate() }) as *mut HeapRecord);",
     "return (FixedIHeapClass::Allocate(Self::base(self)) as *mut HeapRecord);", 1),
    ("return (unsafe { self.Free((pointer as *mut c_void)) });",
     "return (FixedIHeapClass::Free(Self::base(self), pointer as *mut c_void));", 1),
    ("return (unsafe { self.Free(pointer) });",
     "return (FixedIHeapClass::Free(Self::base(self), pointer));", 1),
    ("FixedHeapClass::Length((self as *mut TFixedIHeapClass))",
     "FixedHeapClass::Length(Self::base(self) as *mut FixedIHeapClass as *const FixedHeapClass)", 1),
    ("return (unsafe { self.Logical_ID_9(id) });",
     "return (unsafe {\n            FixedIHeapClass::Logical_ID_9(\n"
     "                &*((self as *const TFixedIHeapClass) as *const FixedIHeapClass),\n"
     "                id,\n            )\n        });", 1),
    ("&raw mut (*(self as *mut TFixedIHeapClass))",
     "Self::base(self) as *mut FixedIHeapClass as *mut FixedHeapClass", 2),
)

# `FixedIHeapClass`'s own inline body casts `self` to the derived type while
# calling the flattened base; the cast has to name the base as well.
FIXEDIH_CASTS = (
    ("FixedHeapClass::Count((self as *const FixedIHeapClass))",
     "FixedHeapClass::Count((self as *const FixedIHeapClass as *const FixedHeapClass))", 1),
    ("&raw const (*(self as *const FixedIHeapClass))",
     "(self as *const FixedIHeapClass as *const FixedHeapClass)", 1),
)

PLACEMENT_OLD = """                {
                    let mut __p: *mut HeapRecord = Box::leak(Box::new(std::mem::zeroed()));
                    {
                        let mut __tmp_0: NoInitClass = <NoInitClass>::default();
                        HeapRecord::construct_1(__p, &mut __tmp_0)
                    };
                    __p
                };"""

PLACEMENT_NEW = """                {
                    let mut __tmp_0: NoInitClass = <NoInitClass>::default();
                    HeapRecord::construct_1(ptr, &mut __tmp_0);
                };"""

# The shipped `T(NoInitClass const &) {}` (`heapstub.h`) is a tag constructor:
# it initialises nothing, so the bytes `Load` just read out of the straw
# survive. cpp2rust fills the array with zeros.
TAG_OLD = """    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Bytes).write([0_u8; 16]);
    }"""

TAG_NEW = """    pub unsafe fn construct_1(_this: *mut Self, _a0: *const NoInitClass) {}"""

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
    /// `~FixedHeapClass` (`HEAP.CPP:141-144`): `Clear()`.
    pub unsafe fn destroy(this: *mut Self) {
        FixedHeapClass::Clear(&mut *this);
    }
}

impl TFixedIHeapClass {
    /// The shipped derived destructors are empty; the base one is `Clear()`.
    pub unsafe fn destroy(this: *mut Self) {
        FixedHeapClass::Clear(&mut *(this as *mut FixedHeapClass));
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
    # `HEAP.H:72`'s `IsAllocated:1` lives in the packed `Bits` word (see
    # the --bitfields manifest in prepare_heap.py). The normaliser packs
    # only `FixedHeapClass`'s own declaration; `FixedIHeapClass` carries
    # a flattened copy of the base field, renamed here to the same word.
    fixedi_old = "pub struct FixedIHeapClass {\n    IsAllocated: u32,"
    fixedi_new = "pub struct FixedIHeapClass {\n    Bits: u32,"
    if text.count(fixedi_old) != 1:
        raise SystemExit(
            "patch_heap_output: FixedIHeapClass does not carry the flattened "
            "IsAllocated field")
    text = text.replace(fixedi_old, fixedi_new, 1)
    if "pub Bits: u32," not in text and "    Bits: u32," not in text:
        raise SystemExit(
            "patch_heap_output: FixedHeapClass does not carry the packed Bits word")
    for acc in ("get_IsAllocated", "set_IsAllocated"):
        if not re.search(r"pub fn %s\(&(?:mut )?self[,)]" % acc, text):
            raise SystemExit(
                "patch_heap_output: the bitfield accessor %s is missing" % acc)
    if re.search(r"\.IsAllocated\b", text):
        raise SystemExit(
            "patch_heap_output: an unpacked HEAP.H bitfield access survived")
    for name in ("FixedHeapClass", "FixedIHeapClass"):
        marker = "pub struct %s {" % name
        if text.count(marker) != 1:
            raise SystemExit("patch_heap_output: %s is not declared once" % name)
        start = text.index(marker)
        block = text[start:text.index("\n}", start)]
        for field in BASE_FIELDS:
            if field not in block:
                raise SystemExit(
                    "patch_heap_output: %s lost base field `%s`" % (name, field))
    if "pub ActivePointers: DynamicVectorClass_void_ptr_," not in text:
        raise SystemExit("patch_heap_output: the derived struct lost ActivePointers")

    # 1. Restore the base prefix `TFixedIHeapClass` lost. Older cpp2rust
    # emitted it bare (only `ActivePointers`); current cpp2rust already
    # flattens the base prefix in. Accept either shape, renaming the
    # flattened `IsAllocated` copy to the packed `Bits` word.
    old_struct = ("pub struct TFixedIHeapClass {\n"
                  "    pub ActivePointers: DynamicVectorClass_void_ptr_,\n"
                  "}")
    flat_old = ("pub struct TFixedIHeapClass {\n"
                "    IsAllocated: u32,\n")
    flat_new = "pub struct TFixedIHeapClass {\n    Bits: u32,\n"
    if text.count(old_struct) == 1:
        text = text.replace(
            old_struct,
            "pub struct TFixedIHeapClass {\n" + TFIXED_FIELDS +
            "    pub ActivePointers: DynamicVectorClass_void_ptr_,\n}", 1)
    elif text.count(flat_old) == 1:
        text = text.replace(flat_old, flat_new, 1)
    else:
        raise SystemExit(
            "patch_heap_output: TFixedIHeapClass is neither the bare "
            "ActivePointers struct nor the flattened base prefix")

    # Publish the members the wrapper drives (the normaliser leaves private
    # `unsafe fn`; the wrapper is a sibling module and cannot see them).
    if text.count("\nunsafe fn ") != 27:
        raise SystemExit(
            "patch_heap_output: expected 27 private methods, found %d"
            % text.count("\nunsafe fn "))
    text = text.replace("\nunsafe fn ", "\npub unsafe fn ")

    # 2. Restore the derived constructors.
    old_ctor = ("pub unsafe fn construct(this: *mut Self, mut size: i32) {\n"
                "\n"
                "    }")
    if text.count(old_ctor) != 1:
        raise SystemExit(
            "patch_heap_output: the empty derived constructor is not unique")
    text = text.replace(old_ctor, DERIVED_CTOR, 1)

    anchor = "impl TFixedIHeapClass {\npub unsafe fn Save"
    if text.count(anchor) != 1:
        raise SystemExit(
            "patch_heap_output: the concrete class's impl is not unique")
    text = text.replace(anchor, TFIXED_BASE_HELPER + TFIXED_CTOR + "pub unsafe fn Save", 1)

    # 3. Rebind the base calls through the flattened prefix.
    for old, new in BASE_CALLS:
        if text.count(old) != 1:
            raise SystemExit(
                "patch_heap_output: base call %r is not unique" % old)
        text = text.replace(old, new, 1)
    for old, new, expected in TFIXED_CALLS:
        if text.count(old) != expected:
            raise SystemExit(
                "patch_heap_output: concrete base call %r is not unique "
                "(found %d, expected %d)" % (old, text.count(old), expected))
        text = text.replace(old, new)

    for old, new, expected in FIXEDIH_CASTS:
        if text.count(old) != expected:
            raise SystemExit(
                "patch_heap_output: base cast %r is not unique (found %d, "
                "expected %d)" % (old, text.count(old), expected))
        text = text.replace(old, new)

    anchor = "impl FixedIHeapClass {\n"
    if text.count(anchor) != 1:
        raise SystemExit("patch_heap_output: the derived impl is not unique")
    text = text.replace(anchor, FIXED_BASE_HELPER, 1)

    # 4. Restore the destructors.
    init = "pub unsafe fn __cpp2rust_init_globals() {}"
    if text.count(init) != 1:
        raise SystemExit("patch_heap_output: the global initialiser is gone")
    text = text.replace(init, DESTROY + init, 1)

    # 5. Construct the loaded record in place.
    if text.count(PLACEMENT_OLD) != 1:
        raise SystemExit(
            "patch_heap_output: the leaked placement-new is not unique")
    text = text.replace(PLACEMENT_OLD, PLACEMENT_NEW, 1)

    # 6. The tag constructor initialises nothing.
    if text.count(TAG_OLD) != 1:
        raise SystemExit(
            "patch_heap_output: the zeroing NoInit constructor is not unique")
    text = text.replace(TAG_OLD, TAG_NEW, 1)

    # 7. Free the allocation the constructor made.
    if text.count(FREE_OLD) != 1:
        raise SystemExit(
            "patch_heap_output: the libc-sized free is not unique")
    text = text.replace(FREE_OLD, FREE_NEW, 1)

    # Post-conditions.
    if "malloc_usable_size" in text:
        raise SystemExit("patch_heap_output: a libc-sized free survived")
    if "[0_u8; 16]" in text:
        raise SystemExit(
            "patch_heap_output: the tag constructor still zeroes the record")
    if "Box::leak" in text:
        raise SystemExit("patch_heap_output: the leaked placement-new survived")
    if "::std::vec::from_elem" not in text:
        raise SystemExit("patch_heap_output: the Rust allocation is gone")
    if text.count("Self::base(self)") != 12:
        raise SystemExit(
            "patch_heap_output: expected 12 rebound base uses, found %d"
            % text.count("Self::base(self)"))
    for bad in ("libc::", "libcc2rs::", "extern crate", "LazyCell",
                "BooleanVectorClass::operator ="):
        if bad in text:
            raise SystemExit("patch_heap_output: %s survived" % bad)
    if text.count("{") != text.count("}"):
        raise SystemExit("patch_heap_output: braces are unbalanced")

    dest.write_text(text)
    print("patch_heap_output: base prefix, both constructors, 12 base rebinds, "
          "two destructors, in-place load and the Vec-sized free restored -> %s"
          % dest)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
