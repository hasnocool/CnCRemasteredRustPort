use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
#[repr(C)]

pub struct ByteVector {
    Vector: *mut u8,
    VectorMax: u32,
    IsAllocated: bool,
}
impl ByteVector {
pub unsafe fn construct(this: *mut Self, mut size: u32, mut array: *const u8) {
        (&raw mut (*this).Vector).write(std::ptr::null_mut());
        (&raw mut (*this).VectorMax).write(size);
        (&raw mut (*this).IsAllocated).write(false);
        if (size != 0) {
            if !(array).is_null() {
                (*this).Vector = array as *mut u8;
            } else {
                (*this).Vector =
                    ({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..(size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
                {
                    let mut __tmp_0 = { ((*this).Vector as *mut c_void) };
                    let mut byte_0 = __tmp_0 as *mut u8;
                    for offset in 0..(size as usize) {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_0
                };
                (*this).IsAllocated = true;
            }
        }
    }
pub unsafe fn operator_eq(this: *const Self, vector: *const ByteVector) -> i32 {
        if (((*this).VectorMax) == (unsafe { ByteVector::Length(&raw const (*vector)) })) {
            {
                let mut index: u32 = 0_u32;
                'loop_: while ((index) < ((*this).VectorMax)) {
                    'for_body: {
                        if (((*(*this).Vector.offset((index) as isize)) as i32)
                            != ((*(unsafe {
                                ByteVector::operator_index_7(&raw const (*vector), index)
                            })) as i32))
                        {
                            return (0);
                        }
                    }
                    index.postfix_inc();
                }
            }
            return (1);
        }
        return (0);
    }
pub unsafe fn operator_index_6(this: *mut Self, mut index: u32) -> *mut u8 {
        return &mut (*(*this).Vector.offset((index) as isize));
    }
pub unsafe fn operator_index_7(this: *const Self, mut index: u32) -> *const u8 {
        return &(*(*this).Vector.offset((index) as isize));
    }
pub unsafe fn Length(this: *const Self) -> u32 {
        return (*this).VectorMax;
    }
pub unsafe fn Resize(this: *mut Self, mut newsize: u32, mut array: *const u8) -> i32 {
        if (newsize != 0) {
            let mut newptr: *mut u8 = std::ptr::null_mut();
            if !(!(array).is_null()) {
                newptr = ({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..(newsize as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
                {
                    let mut __tmp_2 = { (newptr as *mut c_void) };
                    let mut byte_0 = __tmp_2 as *mut u8;
                    for offset in 0..(newsize as usize) {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_2
                };
            } else {
                newptr = array as *mut u8;
            }
            if !(!(newptr).is_null()) {
                return (0);
            }
            if !((*this).Vector).is_null() {
                let mut copycount: u32 = if ((newsize) < ((*this).VectorMax)) {
                    newsize
                } else {
                    (*this).VectorMax
                };
                {
                    let mut index: u32 = 0_u32;
                    'loop_: while ((index) < (copycount)) {
                        'for_body: {
                            (*newptr.offset((index) as isize)) =
                                (*(*this).Vector.offset((index) as isize));
                        }
                        index.postfix_inc();
                    }
                }
                if (*this).IsAllocated {
                    {
                        let mut __p = (*this).Vector;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                cnc_malloc_usable_size(__p as *mut c_void)
                                    / ::std::mem::size_of::<u8>(),
                            )))
                        }
                    };
                    (*this).Vector = std::ptr::null_mut();
                }
            }
            (*this).Vector = newptr;
            (*this).VectorMax = newsize;
            (*this).IsAllocated = ((!((*this).Vector).is_null()) && (!(!(array).is_null())));
        } else {
            (unsafe { ByteVector::Clear(this) });
        }
        return (1);
    }
pub unsafe fn Clear(this: *mut Self) {
        if (!((*this).Vector).is_null()) && ((*this).IsAllocated) {
            {
                let mut __p = (*this).Vector;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        cnc_malloc_usable_size(__p as *mut c_void)
                            / ::std::mem::size_of::<u8>(),
                    )))
                }
            };
            (*this).Vector = std::ptr::null_mut();
        }
        (*this).IsAllocated = false;
        (*this).VectorMax = 0_u32;
    }
}

#[repr(C)]

pub struct BooleanVectorClass {
    BitCount: i32,
    Copy: bool,
    LastIndex: i32,
    BitArray: ByteVector,
}
impl BooleanVectorClass {
pub unsafe fn construct(this: *mut Self, mut size: u32, mut array: *mut u8) {
        (&raw mut (*this).BitCount).write(0_i32);
        (&raw mut (*this).Copy).write(false);
        (&raw mut (*this).LastIndex).write(0_i32);
        ByteVector::construct(&raw mut (*this).BitArray, 0_u32, std::ptr::null());
        (unsafe {
            ByteVector::Resize(
                &raw mut (*this).BitArray,
                (((size).wrapping_add((((8) - (1)) as u32))).wrapping_div(8_u32)),
                (array).cast_const(),
            )
        });
        (*this).LastIndex = -1_i32;
        (*this).BitCount = (size as i32);
    }
pub unsafe fn operator_eq(this: *mut Self, vector: *const BooleanVectorClass) -> i32 {
        (unsafe {
            let _index: i32 = (*this).LastIndex;
            BooleanVectorClass::Fixup((this).cast_const(), _index)
        });
        return (((((*this).BitCount) == ((*vector).BitCount))
            && ((unsafe {
                let _vector: *const ByteVector = &(*vector).BitArray;
                ByteVector::operator_eq(&raw const (*this).BitArray, _vector)
            }) != 0)) as i32);
    }
pub unsafe fn Length(this: *mut Self) -> i32 {
        return (*this).BitCount;
    }
pub unsafe fn operator_index_10(this: *const Self, mut index: i32) -> *const bool {
        if (((*this).LastIndex) != (index)) {
            (unsafe { BooleanVectorClass::Fixup(this, index) });
        }
        return &((*this).Copy);
    }
pub unsafe fn operator_index_11(this: *mut Self, mut index: i32) -> *mut bool {
        if (((*this).LastIndex) != (index)) {
            (unsafe { BooleanVectorClass::Fixup((this).cast_const(), index) });
        }
        return &mut ((*this).Copy);
    }
pub unsafe fn Is_True(this: *const Self, mut index: i32) -> bool {
        if ((index) == ((*this).LastIndex)) {
            return ((*this).Copy);
        }
        return (if ((unsafe {
            Get_Bit(
                ((&(*(unsafe { ByteVector::operator_index_7(&raw const (*this).BitArray, 0_u32) }))
                    as *const u8) as *const c_void),
                index,
            )
        }) != 0)
        {
            true
        } else {
            false
        });
    }
pub unsafe fn First_False(this: *const Self) -> i32 {
        if (((*this).LastIndex) != (-1_i32)) {
            (unsafe { BooleanVectorClass::Fixup(this, -1_i32) });
        }
        let mut retval: i32 = (unsafe {
            First_False_Bit(
                ((&(*(unsafe { ByteVector::operator_index_7(&raw const (*this).BitArray, 0_u32) }))
                    as *const u8) as *const c_void),
            )
        });
        if ((retval) < ((*this).BitCount)) {
            return (retval);
        }
        return (-1_i32);
    }
pub unsafe fn First_True(this: *const Self) -> i32 {
        if (((*this).LastIndex) != (-1_i32)) {
            (unsafe { BooleanVectorClass::Fixup(this, -1_i32) });
        }
        let mut retval: i32 = (unsafe {
            First_True_Bit(
                ((&(*(unsafe { ByteVector::operator_index_7(&raw const (*this).BitArray, 0_u32) }))
                    as *const u8) as *const c_void),
            )
        });
        if ((retval) < ((*this).BitCount)) {
            return (retval);
        }
        return (-1_i32);
    }
pub unsafe fn Resize(this: *mut Self, mut size: u32) -> i32 {
        (unsafe { BooleanVectorClass::Fixup((this).cast_const(), -1_i32) });
        if (size != 0) {
            let mut oldsize: i32 = (*this).BitCount;
            let mut success: i32 = (unsafe {
                ByteVector::Resize(
                    &raw mut (*this).BitArray,
                    (((size).wrapping_add((((8) - (1)) as u32))).wrapping_div(8_u32)),
                    std::ptr::null(),
                )
            });
            (*this).BitCount = (size as i32);
            if (success != 0) && ((oldsize) < (size as i32)) {
                {
                    let mut index: i32 = oldsize;
                    'loop_: while ((index) < (size as i32)) {
                        'for_body: {
                            (*(unsafe {
                                BooleanVectorClass::operator_index_11(&raw mut (*this), index)
                            })) = false;
                        }
                        index.postfix_inc();
                    }
                }
            }
            return (success);
        }
        (unsafe { BooleanVectorClass::Clear(this) });
        return ((true) as i32);
    }
pub unsafe fn Clear(this: *mut Self) {
        (unsafe { BooleanVectorClass::Fixup((this).cast_const(), -1_i32) });
        (*this).BitCount = 0;
        (unsafe { ByteVector::Clear(&raw mut (*this).BitArray) });
    }
pub unsafe fn Reset(this: *mut Self) {
        (*this).LastIndex = -1_i32;
        if ((unsafe { ByteVector::Length(&raw const (*this).BitArray) }) != 0) {
            {
                let mut __tmp_3 = {
                    ((&mut (*(unsafe {
                        ByteVector::operator_index_6(&raw mut (*this).BitArray, 0_u32)
                    })) as *mut u8) as *mut c_void)
                };
                let mut byte_0 = __tmp_3 as *mut u8;
                for offset in
                    0..((unsafe { ByteVector::Length(&raw const (*this).BitArray) }) as usize)
                {
                    *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
                }
                __tmp_3
            };
        }
    }
pub unsafe fn Set(this: *mut Self) {
        (*this).LastIndex = -1_i32;
        if ((unsafe { ByteVector::Length(&raw const (*this).BitArray) }) != 0) {
            {
                let mut __tmp_4 = {
                    ((&mut (*(unsafe {
                        ByteVector::operator_index_6(&raw mut (*this).BitArray, 0_u32)
                    })) as *mut u8) as *mut c_void)
                };
                let mut byte_0 = __tmp_4 as *mut u8;
                for offset in
                    0..((unsafe { ByteVector::Length(&raw const (*this).BitArray) }) as usize)
                {
                    *byte_0.offset(offset as isize) = ((b'\xff' as c_char) as i32) as u8;
                }
                __tmp_4
            };
        }
    }
unsafe fn Fixup(this: *const Self, mut index: i32) {
        if ((index) >= ((*this).BitCount)) {
            index = -1_i32;
        }
        if ((index) != ((*this).LastIndex)) {
            if (((*this).LastIndex) != (-1_i32)) {
                (unsafe {
                    let _array: *mut c_void = ((&(*(unsafe {
                        ByteVector::operator_index_7(&raw const (*this).BitArray, 0_u32)
                    })) as *const u8)
                        as *mut c_void);
                    let _bit: i32 = (*this).LastIndex;
                    let _value: i32 = ((*this).Copy as i32);
                    Set_Bit(_array, _bit, _value)
                });
            }
            if ((index) != (-1_i32)) {
                (*(&raw const (*this).Copy).cast_mut()) = ((unsafe {
                    Get_Bit(
                        ((&(*(unsafe {
                            ByteVector::operator_index_7(&raw const (*this).BitArray, 0_u32)
                        })) as *const u8) as *const c_void),
                        index,
                    )
                }) != 0);
            }
            (*(&raw const (*this).LastIndex).cast_mut()) = index;
        }
    }
}

pub unsafe fn __cpp2rust_init_globals() {}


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
