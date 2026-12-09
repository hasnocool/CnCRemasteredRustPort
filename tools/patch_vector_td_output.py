#!/usr/bin/env python3
"""Apply the closure-specific fixes the TD ``BooleanVectorClass`` translation
needs.

``TIBERIANDAWN/VECTOR.CPP`` measured **77 own live lines**, class set
``['BooleanVectorClass']``. The live class is ``VECTOR.H:327-432`` over
``VectorClass<unsigned char>``; the templates are de-templated to the concrete
``ByteVector`` in ``cpp/extracted/vector_td/vectorstub.h``, and the four
``JSHELL`` bit primitives are spelled in C and Rust.

cpp2rust translates the whole class cleanly; three things still have to be put
back:

1. **The copy constructor, assignment operator and destructor are stripped.**
   The normaliser drops the runtime ``CopyConstructibleUnsafe``,
   ``CopyAssignableUnsafe`` and ``DestructibleUnsafe`` impls. The shipped bodies
   (``VECTOR.CPP:432-436`` copy ctor, ``:455-466`` assignment; ``ByteVector``'s
   destructor is the shipped template body, ``BooleanVectorClass``'s is
   ``Clear``) are re-emitted, for both ``ByteVector`` and
   ``BooleanVectorClass``.
2. **The bit primitives are external calls.** cpp2rust numbers them
   (``Set_Bit_3``); the suffix is removed and the C spelling of ``JSHELL.H``'s
   32-bit primitives is defined here, matching ``vectorstub.cpp``.
3. **The harness needs a view of the private fields.** ``BitCount``,
   ``LastIndex``, ``Copy`` and the packed byte array are exposed through
   ``stub_*`` accessors.

The shape is asserted before any rewrite, so a translation that drifts fails
naming the member instead of publishing a plausible-looking file.

Usage: patch_vector_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


REQUIRED = (
    "pub struct ByteVector",
    "pub struct BooleanVectorClass",
    "BitCount: i32",
    "Copy: bool",
    "LastIndex: i32",
    "BitArray: ByteVector",
    "pub unsafe fn construct(this: *mut Self, mut size: u32, mut array: *mut u8)",
    "pub unsafe fn operator_eq(this: *mut Self, vector: *const BooleanVectorClass)",
    "pub unsafe fn Length(this: *mut Self)",
    "pub unsafe fn operator_index_10",
    "pub unsafe fn operator_index_11",
    "pub unsafe fn Is_True",
    "pub unsafe fn First_False",
    "pub unsafe fn First_True",
    "pub unsafe fn Resize(this: *mut Self, mut size: u32)",
    "pub unsafe fn Clear(this: *mut Self)",
    "pub unsafe fn Reset(this: *mut Self)",
    "pub unsafe fn Set(this: *mut Self)",
    "unsafe fn Fixup",
    "Set_Bit_3",
    "Get_Bit_0",
    "First_False_Bit_1",
    "First_True_Bit_2",
)

APPENDIX = r'''

// ---------------------------------------------------------------------------
// The stripped copy constructor / assignment / destructor, the bit
// primitives, and the harness view. Everything below is re-emitted or stub
// closure; it is not shipped arithmetic.
// ---------------------------------------------------------------------------

impl ByteVector {
    /// The shipped copy constructor (`VECTOR.CPP:147`): default state then
    /// assignment.
    pub unsafe fn copy_construct(this: *mut Self, vector: *const ByteVector) {
        ByteVector::construct(this, 0_u32, std::ptr::null());
        ByteVector::copy_assign(this, vector);
    }

    /// The shipped assignment operator (`VECTOR.CPP:172`).
    pub unsafe fn copy_assign(
        this: *mut Self,
        vector: *const ByteVector,
    ) -> *mut ByteVector {
        if (this.cast_const()) != vector {
            ByteVector::Clear(this);
            (*this).VectorMax = ByteVector::Length(&raw const (*vector));
            if (*this).VectorMax != 0 {
                (*this).Vector = ({
                    let mut __v: ::std::vec::Vec<u8> =
                        ::std::vec::from_elem(0_u8, (0..((*this).VectorMax as usize)).count());
                    let __p = __v.as_mut_ptr();
                    ::std::mem::forget(__v);
                    __p
                });
                {
                    let mut byte_0 = (*this).Vector as *mut u8;
                    for offset in 0..((*this).VectorMax as usize) {
                        *byte_0.offset(offset as isize) = 0_u8;
                    }
                }
                if !(*this).Vector.is_null() {
                    (*this).IsAllocated = true;
                    let mut index: u32 = 0;
                    while index < (*this).VectorMax {
                        *(*this).Vector.offset(index as isize) =
                            *(*vector).Vector.offset(index as isize);
                        index += 1;
                    }
                }
            } else {
                (*this).Vector = std::ptr::null_mut();
                (*this).IsAllocated = false;
            }
        }
        this
    }

    /// The shipped destructor (`VECTOR.CPP:125-128`): `Clear`.
    pub unsafe fn destructor(this: *mut Self) {
        ByteVector::Clear(this);
    }
}

impl BooleanVectorClass {
    /// The shipped copy constructor (`VECTOR.CPP:432-436`): `LastIndex = -1`,
    /// then assignment.
    pub unsafe fn copy_construct(this: *mut Self, vector: *const BooleanVectorClass) {
        (*this).BitCount = 0;
        (*this).Copy = false;
        (*this).LastIndex = 0;
        ByteVector::construct(&raw mut (*this).BitArray, 0_u32, std::ptr::null());
        (*this).LastIndex = -1_i32;
        BooleanVectorClass::copy_assign(this, vector);
    }

    /// The shipped assignment operator (`VECTOR.CPP:455-466`).
    pub unsafe fn copy_assign(
        this: *mut Self,
        vector: *const BooleanVectorClass,
    ) -> *mut BooleanVectorClass {
        BooleanVectorClass::Fixup(this.cast_const(), -1_i32);
        (*this).Copy = (*vector).Copy;
        (*this).LastIndex = (*vector).LastIndex;
        ByteVector::copy_assign(&raw mut (*this).BitArray, &raw const (*vector).BitArray);
        (*this).BitCount = (*vector).BitCount;
        this
    }

    /// The shipped destructor: `Clear()`.
    pub unsafe fn destructor(this: *mut Self) {
        BooleanVectorClass::Clear(this);
    }
}

// --- the harness / unit-test view of the object ---------------------------

impl BooleanVectorClass {
    pub unsafe fn stub_bit_count(this: *mut Self) -> i32 {
        (*this).BitCount
    }

    pub unsafe fn stub_last_index(this: *mut Self) -> i32 {
        (*this).LastIndex
    }

    pub unsafe fn stub_copy(this: *mut Self) -> bool {
        (*this).Copy
    }

    pub unsafe fn stub_array_len(this: *mut Self) -> u32 {
        ByteVector::Length(&raw const (*this).BitArray)
    }

    pub unsafe fn stub_byte(this: *mut Self, index: u32) -> u8 {
        *(*this).BitArray.Vector.offset(index as isize)
    }
}

// --- `JSHELL.H:207-210`'s bit primitives, in C ---------------------------

const BIT_SCAN_WORDS: i32 = 4096;

pub unsafe fn Set_Bit(array: *mut c_void, bit: i32, value: i32) {
    let words = array as *mut u32;
    let mask = 1u32 << (bit & 31);
    if value != 0 {
        *words.offset((bit >> 5) as isize) |= mask;
    } else {
        *words.offset((bit >> 5) as isize) &= !mask;
    }
}

pub unsafe fn Get_Bit(array: *const c_void, bit: i32) -> i32 {
    let words = array as *const u32;
    ((*words.offset((bit >> 5) as isize) >> (bit & 31)) & 1u32) as i32
}

fn first_bit(value: u32) -> i32 {
    for bit in 0..32 {
        if value & (1u32 << bit) != 0 {
            return bit;
        }
    }
    -1
}

pub unsafe fn First_True_Bit(array: *const c_void) -> i32 {
    let words = array as *const u32;
    for word in 0..BIT_SCAN_WORDS {
        let bit = first_bit(*words.offset(word as isize));
        if bit != -1 {
            return word * 32 + bit;
        }
    }
    -1
}

pub unsafe fn First_False_Bit(array: *const c_void) -> i32 {
    let words = array as *const u32;
    for word in 0..BIT_SCAN_WORDS {
        let bit = first_bit(!*words.offset(word as isize));
        if bit != -1 {
            return word * 32 + bit;
        }
    }
    -1
}
'''


def fail(message: str) -> None:
    print("patch_vector_td_output: " + message, file=sys.stderr)
    raise SystemExit(1)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src = Path(sys.argv[1])
    dest = Path(sys.argv[2])
    text = src.read_text()

    for required in REQUIRED:
        if required not in text:
            fail("translation lost %r" % required)
    if "impl DestructibleUnsafe for BooleanVectorClass" in text:
        fail("the destructor impl survived the normaliser")
    if "impl CopyConstructibleUnsafe for BooleanVectorClass" in text:
        fail("the copy-constructor impl survived the normaliser")

    # cpp2rust numbers calls to external functions; the appendix carries the
    # plain ABI names.
    text = re.sub(
        r"\b(Get_Bit|Set_Bit|First_True_Bit|First_False_Bit)_[0-9]+\b",
        r"\1",
        text,
    )
    for name in ("Get_Bit", "Set_Bit", "First_True_Bit", "First_False_Bit"):
        if not re.search(r"\b%s\(" % name, text):
            fail("the translation lost a call to " + name)

    # The de-templated `array` parameter is `unsigned char const *` in the
    # shipped `VectorClass<T>` signature but the stored pointer is mutable.
    if text.count("(*this).Vector = array;") != 1:
        fail("the placement-new pointer store changed shape")
    text = text.replace("(*this).Vector = array;", "(*this).Vector = array as *mut u8;")
    if text.count("newptr = array;") != 1:
        fail("the supplied-buffer store changed shape")
    text = text.replace("newptr = array;", "newptr = array as *mut u8;")

    # `Copy` is a bool; cpp2rust lowers the `((unsigned char&)Copy)` cast of the
    # `Get_Bit` result to `as u8`, which does not type-check.
    if text.count("}) as u8);") != 1:
        fail("the Fixup bit fetch changed shape")
    text = text.replace("}) as u8);", "}) != 0);")

    # `Fixup` is a `const` member in the shipped header and writes `Copy`
    # through a cast; the translator kept the `*const Self` receiver.
    if text.count("((*this).Copy) = (") != 1:
        fail("the Fixup Copy store changed shape")
    text = text.replace(
        "((*this).Copy) = (",
        "(*(&raw const (*this).Copy).cast_mut()) = (",
    )

    text = text.rstrip("\n") + "\n" + APPENDIX

    if text.count("pub struct BooleanVectorClass {") != 1:
        fail("the BooleanVectorClass struct is duplicated")
    if text.count("pub struct ByteVector {") != 1:
        fail("the ByteVector struct is duplicated")
    if "pub unsafe fn copy_construct(this: *mut Self, vector: *const BooleanVectorClass)" not in text:
        fail("the BooleanVectorClass copy constructor was not re-emitted")
    if "pub unsafe fn destructor(this: *mut Self)" not in text:
        fail("a destructor was not re-emitted")
    if text.count("#[no_mangle]") != 0:
        fail("the patch grew an unexpected C ABI")
    depth = text.count("{") - text.count("}")
    if depth != 0:
        fail("braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_vector_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
