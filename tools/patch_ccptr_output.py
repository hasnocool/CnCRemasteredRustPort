#!/usr/bin/env python3
"""Apply the closure-specific fixes the `CCPtr` translation needs.

`REDALERT/CCPTR.CPP` is the save/load-safe smart pointer. `cpp2rust` has no
template support (measured: translating the shipped file exits with
`ERROR: empty output file`), so `cpp/extracted/ccptr/ccptr_translate.cpp` is the
same class over the stub's one concrete object shape and the two shipped
out-of-line bodies. `tools/prepare_ccptr.py` proves that split.

What the translation still needs is small but exact:

1. **The comparison body is stripped.** `operator >` is lowered into
   `PartiallyOrderedWithUnsafe::greater` (twice, in fact), and
   `normalize_cpp2rust.py` removes comparison-helper impls. It is the unit's
   only arithmetic, so it is re-emitted as `CCPtr::operator_gt` with the
   shipped shape: `(*this)->Name()` and `rvalue->Name()` through
   `operator_arrow`, then `stricmp` -- here the same `cnc_strcasecmp` symbol the
   C++ side calls.
2. **The heap's two used members have no definition.** `FixedIHeapClass`
   arrives as a bare struct; `Length()` and `operator[]` are declared in the
   stub and called by every pointer accessor. They are spelled here over the
   translated `Slots`/`Count`, plus the harness's `Set`/`Reset`.
3. **The shipped default constructor is lowered as zeroed storage.** The
   shipped `CCPtr(void) : ID(-1)` initialises the handle to `-1`; the runtime
   impl that said so is stripped by the normaliser, leaving `mem::zeroed()`.

The shape is asserted before any rewrite, so a translation that drifts fails
naming the member instead of publishing a plausible-looking file.

Usage: patch_ccptr_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


# The shape the translation must still have before the patch runs.
MEMBERS = (
    "pub struct FixedIHeapClass",
    "Slots: [*mut c_void; 64]",
    "Count: i32",
    "pub struct CCPtrObject",
    "pub struct CCPtr",
    "pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass)",
    "pub unsafe fn construct_2(this: *mut Self, mut ptr: *mut CCPtrObject)",
    "pub unsafe fn operator_arrow(this: *const Self) -> *mut CCPtrObject",
    "pub unsafe fn to_pmutCCPtrObject(this: *const Self) -> *mut CCPtrObject",
    "pub unsafe fn Is_Valid(this: *const Self) -> bool",
    "pub unsafe fn Raw(this: *const Self) -> i32",
    "pub unsafe fn Set_Raw(this: *mut Self, mut value: i32)",
    "pub unsafe fn Set_Heap(mut heap: *mut FixedIHeapClass)",
    "pub unsafe fn Heap_0_get_mut()",
)

# The shipped widths and sentinels. A translation that widened `ID` or moved a
# boundary would still compile.
SHIPPED = (
    # `CCPtr<T>::ID` is `int`; the handle is a 32-bit index.
    ("ID: i32", "the handle is the shipped 32-bit `int`"),
    # The constructor's null branch writes the sentinel.
    ("(&raw mut (*this).ID).write(-1_i32);", "the sentinel is -1"),
    # `ptr->ID` is copied, not the pointer itself.
    ("(*this).ID = (*ptr).ID;", "the constructor copies `ptr->ID`"),
    # `long Raw` is Win32's 32-bit width, pinned to int32_t.
    ("pub unsafe fn Raw(this: *const Self) -> i32", "Raw is 32 bits"),
    # `FixedIHeapClass` bounds the handle with `Length()`.
    ("< (unsafe {", "the pointer access is bounded by Length()"),
)

# The heap's translated storage is 64 slots in the stub; keep the published
# bound the same number.
HEAP_AND_COMPARISON = '''

// ---------------------------------------------------------------------------
// The heap and the unit's one comparison, re-emitted here because the
// normaliser strips the runtime trait impls that carried them.
// ---------------------------------------------------------------------------

impl FixedIHeapClass {
    /// `FixedIHeapClass::Length` -- the shipped bound on every handle.
    pub unsafe fn Length(this: *const Self) -> i32 {
        (*this).Count
    }

    /// `FixedIHeapClass::operator []` -- the shipped slot lookup.
    pub unsafe fn operator_index(this: *const Self, index: i32) -> *mut c_void {
        if index < 0 || (index as usize) >= 64 {
            return std::ptr::null_mut();
        }
        (*this).Slots[index as usize]
    }

    /// `FixedIHeapClass::Set`, the harness-side fill (the stub's `Set`).
    pub unsafe fn Set(this: *mut Self, index: i32, object: *mut c_void) {
        if index < 0 || (index as usize) >= 64 {
            return;
        }
        (*this).Slots[index as usize] = object;
        if (*this).Count < index + 1 {
            (*this).Count = index + 1;
        }
    }

    /// `FixedIHeapClass::Reset`, the harness-side clear (the stub's `Reset`).
    pub unsafe fn Reset(this: *mut Self) {
        (*this).Count = 0;
        for slot in (*this).Slots.iter_mut() {
            *slot = std::ptr::null_mut();
        }
    }
}

impl CCPtr {
    /// `CCPtr<T>::operator >` -- the shipped body (`CCPTR.CPP:107-111`):
    ///
    /// ```text
    /// return (stricmp((*this)->Name(), rvalue->Name()) > 0);
    /// ```
    ///
    /// `(*this)` is the pointer conversion and `->Name()` is the object's name;
    /// both go through `operator_arrow`, which resolves the ID through the heap
    /// and applies the shipped `Length()` bound. `stricmp` is the same
    /// `cnc_strcasecmp` the C++ side calls, so the harness compares two
    /// callers of one function rather than two implementations of it.
    pub unsafe fn operator_gt(this: *const Self, rvalue: *const CCPtr) -> bool {
        return (cnc_strcasecmp(
            CCPtrObject::Name(CCPtr::to_pmutCCPtrObject(this)),
            CCPtrObject::Name(CCPtr::to_pmutCCPtrObject(rvalue)),
        ) > (0));
    }
}
'''

DEFAULT_BODY_OLD = "let mut __v: CCPtr = std::mem::zeroed();"
DEFAULT_BODY_NEW = (
    "let mut __v: CCPtr = CCPtr { ID: -1 }; "
    "// the shipped `CCPtr(void) : ID(-1)`"
)


def assert_shape(text: str) -> None:
    for marker in MEMBERS:
        if marker not in text:
            raise SystemExit(
                "patch_ccptr_output: the translation lost %r" % marker)
    for marker, why in SHIPPED:
        if marker not in text:
            raise SystemExit(
                "patch_ccptr_output: %s is not the shipped shape (%r missing)"
                % (why, marker))
    # The normaliser strips the comparison helper; a surviving one means the
    # input is not the translated shape this patch was written against.
    if "PartiallyOrderedWithUnsafe" in text or "greater(this" in text:
        raise SystemExit(
            "patch_ccptr_output: the comparison helper was not stripped; "
            "re-derive the patch against the new normaliser")
    for bad in ("libc::", "libcc2rs::", "CppFromUnsafe", "unreachable!"):
        if bad in text:
            raise SystemExit(
                "patch_ccptr_output: an unnormalised spelling survived (%r)"
                % bad)
    # Exactly one default constructor, and it is the one being rewritten.
    if text.count(DEFAULT_BODY_OLD) != 1:
        raise SystemExit(
            "patch_ccptr_output: expected one zeroed default constructor, found %d"
            % text.count(DEFAULT_BODY_OLD))
    if "impl FixedIHeapClass {" in text:
        raise SystemExit(
            "patch_ccptr_output: FixedIHeapClass already has an impl")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src = Path(sys.argv[1])
    dst = Path(sys.argv[2])
    text = src.read_text()
    assert_shape(text)

    text = text.replace(DEFAULT_BODY_OLD, DEFAULT_BODY_NEW)
    text = text.rstrip() + "\n" + HEAP_AND_COMPARISON

    # The patched file still has to satisfy the normalised-shape invariants:
    # no libc routing, balanced braces, and the two new impls exactly once.
    if text.count("impl FixedIHeapClass {") != 1:
        raise SystemExit("patch_ccptr_output: the heap impl was not emitted once")
    if text.count("pub unsafe fn operator_gt(") != 1:
        raise SystemExit("patch_ccptr_output: operator_gt was not emitted once")
    if text.count(DEFAULT_BODY_NEW) != 1:
        raise SystemExit("patch_ccptr_output: the default constructor was not rewritten")
    if text.count("{") != text.count("}"):
        raise SystemExit(
            "patch_ccptr_output: unbalanced braces (%d open, %d close)"
            % (text.count("{"), text.count("}")))
    if "libc::" in text:
        raise SystemExit("patch_ccptr_output: a libc path survived")

    dst.write_text(text)
    print("patch_ccptr_output: re-emitted operator_gt and the heap; "
          "default constructor is ID(-1)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
