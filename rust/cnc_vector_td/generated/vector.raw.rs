extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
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
                (*this).Vector = array;
            } else {
                (*this).Vector =
                    Box::leak((0..(size as usize)).map(|_| 0_u8).collect::<Box<[u8]>>());
                {
                    let mut __tmp_0 = { ((*this).Vector as *mut ::libc::c_void) };
                    let byte_0 = __tmp_0 as *mut u8;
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
}
impl CopyConstructibleUnsafe for ByteVector {
    unsafe fn copy_constructor(this: *mut Self, vector: *const ByteVector) {
        (&raw mut (*this).Vector).write(std::ptr::null_mut());
        (&raw mut (*this).VectorMax).write(0_u32);
        (&raw mut (*this).IsAllocated).write(false);
        assign_unsafe!((*this) = (*vector));
    }
}
impl DefaultConstructibleUnsafe for ByteVector {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            ByteVector::construct(this, 0_u32, std::ptr::null());
        }
    }
}
impl ByteVector {}
impl DestructibleUnsafe for ByteVector {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { ByteVector::Clear(this) });
    }
}
impl CopyAssignableUnsafe for ByteVector {
    unsafe fn copy_assign(this: *mut Self, vector: *const ByteVector) -> *mut ByteVector {
        if (((this).cast_const()) != (vector)) {
            (unsafe { ByteVector::Clear(this) });
            (*this).VectorMax = (unsafe { ByteVector::Length(&raw const (*vector)) });
            if ((*this).VectorMax != 0) {
                (*this).Vector = Box::leak(
                    (0..((*this).VectorMax as usize))
                        .map(|_| 0_u8)
                        .collect::<Box<[u8]>>(),
                );
                {
                    let mut __tmp_1 = { ((*this).Vector as *mut ::libc::c_void) };
                    let byte_0 = __tmp_1 as *mut u8;
                    for offset in 0..((*this).VectorMax as usize) {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_1
                };
                if !((*this).Vector).is_null() {
                    (*this).IsAllocated = true;
                    {
                        let mut index: u32 = 0_u32;
                        'loop_: while ((index) < ((*this).VectorMax)) {
                            'for_body: {
                                (*(*this).Vector.offset((index) as isize)) = (*(unsafe {
                                    ByteVector::operator_index_7(&raw const (*vector), index)
                                }));
                            }
                            index.postfix_inc();
                        }
                    }
                }
            } else {
                (*this).Vector = std::ptr::null_mut();
                (*this).IsAllocated = false;
            }
        }
        return &mut (*this);
    }
}
impl ByteVector {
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
}
impl ByteVector {
    pub unsafe fn Resize(this: *mut Self, mut newsize: u32, mut array: *const u8) -> i32 {
        if (newsize != 0) {
            let mut newptr: *mut u8 = std::ptr::null_mut();
            if !(!(array).is_null()) {
                newptr = Box::leak((0..(newsize as usize)).map(|_| 0_u8).collect::<Box<[u8]>>());
                {
                    let mut __tmp_2 = { (newptr as *mut ::libc::c_void) };
                    let byte_0 = __tmp_2 as *mut u8;
                    for offset in 0..(newsize as usize) {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_2
                };
            } else {
                newptr = array;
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
                        let __p = (*this).Vector;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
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
}
impl ByteVector {
    pub unsafe fn Clear(this: *mut Self) {
        if (!((*this).Vector).is_null()) && ((*this).IsAllocated) {
            {
                let __p = (*this).Vector;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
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
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
pub struct BooleanVectorClass {
    BitCount: i32,
    Copy: bool,
    LastIndex: i32,
    #[destroy]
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
            Get_Bit_0(
                ((&(*(unsafe { ByteVector::operator_index_7(&raw const (*this).BitArray, 0_u32) }))
                    as *const u8) as *const ::libc::c_void),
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
            First_False_Bit_1(
                ((&(*(unsafe { ByteVector::operator_index_7(&raw const (*this).BitArray, 0_u32) }))
                    as *const u8) as *const ::libc::c_void),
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
            First_True_Bit_2(
                ((&(*(unsafe { ByteVector::operator_index_7(&raw const (*this).BitArray, 0_u32) }))
                    as *const u8) as *const ::libc::c_void),
            )
        });
        if ((retval) < ((*this).BitCount)) {
            return (retval);
        }
        return (-1_i32);
    }
}
impl CopyConstructibleUnsafe for BooleanVectorClass {
    unsafe fn copy_constructor(this: *mut Self, vector: *const BooleanVectorClass) {
        (&raw mut (*this).BitCount).write(0_i32);
        (&raw mut (*this).Copy).write(false);
        (&raw mut (*this).LastIndex).write(0_i32);
        ByteVector::construct(&raw mut (*this).BitArray, 0_u32, std::ptr::null());
        (*this).LastIndex = -1_i32;
        assign_unsafe!((*this) = (*vector));
    }
}
impl DefaultConstructibleUnsafe for BooleanVectorClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            BooleanVectorClass::construct(this, 0_u32, std::ptr::null_mut());
        }
    }
}
impl BooleanVectorClass {}
impl CopyAssignableUnsafe for BooleanVectorClass {
    unsafe fn copy_assign(
        this: *mut Self,
        vector: *const BooleanVectorClass,
    ) -> *mut BooleanVectorClass {
        (unsafe { BooleanVectorClass::Fixup((this).cast_const(), -1_i32) });
        (*this).Copy = (*vector).Copy;
        (*this).LastIndex = (*vector).LastIndex;
        (unsafe {
            let _vector: *const ByteVector = &(*vector).BitArray;
            assign_unsafe!((*this).BitArray = *_vector)
        });
        (*this).BitCount = (*vector).BitCount;
        return &mut (*this);
    }
}
impl BooleanVectorClass {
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
}
impl BooleanVectorClass {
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
}
impl BooleanVectorClass {
    pub unsafe fn Clear(this: *mut Self) {
        (unsafe { BooleanVectorClass::Fixup((this).cast_const(), -1_i32) });
        (*this).BitCount = 0;
        (unsafe { ByteVector::Clear(&raw mut (*this).BitArray) });
    }
}
impl BooleanVectorClass {
    pub unsafe fn Reset(this: *mut Self) {
        (*this).LastIndex = -1_i32;
        if ((unsafe { ByteVector::Length(&raw const (*this).BitArray) }) != 0) {
            {
                let mut __tmp_3 = {
                    ((&mut (*(unsafe {
                        ByteVector::operator_index_6(&raw mut (*this).BitArray, 0_u32)
                    })) as *mut u8) as *mut ::libc::c_void)
                };
                let byte_0 = __tmp_3 as *mut u8;
                for offset in
                    0..((unsafe { ByteVector::Length(&raw const (*this).BitArray) }) as usize)
                {
                    *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
                }
                __tmp_3
            };
        }
    }
}
impl BooleanVectorClass {
    pub unsafe fn Set(this: *mut Self) {
        (*this).LastIndex = -1_i32;
        if ((unsafe { ByteVector::Length(&raw const (*this).BitArray) }) != 0) {
            {
                let mut __tmp_4 = {
                    ((&mut (*(unsafe {
                        ByteVector::operator_index_6(&raw mut (*this).BitArray, 0_u32)
                    })) as *mut u8) as *mut ::libc::c_void)
                };
                let byte_0 = __tmp_4 as *mut u8;
                for offset in
                    0..((unsafe { ByteVector::Length(&raw const (*this).BitArray) }) as usize)
                {
                    *byte_0.offset(offset as isize) = ((b'\xff' as libc::c_char) as i32) as u8;
                }
                __tmp_4
            };
        }
    }
}
impl BooleanVectorClass {
    unsafe fn Fixup(this: *const Self, mut index: i32) {
        if ((index) >= ((*this).BitCount)) {
            index = -1_i32;
        }
        if ((index) != ((*this).LastIndex)) {
            if (((*this).LastIndex) != (-1_i32)) {
                (unsafe {
                    let _array: *mut ::libc::c_void = ((&(*(unsafe {
                        ByteVector::operator_index_7(&raw const (*this).BitArray, 0_u32)
                    })) as *const u8)
                        as *mut ::libc::c_void);
                    let _bit: i32 = (*this).LastIndex;
                    let _value: i32 = ((*this).Copy as i32);
                    Set_Bit_3(_array, _bit, _value)
                });
            }
            if ((index) != (-1_i32)) {
                ((*this).Copy) = ((unsafe {
                    Get_Bit_0(
                        ((&(*(unsafe {
                            ByteVector::operator_index_7(&raw const (*this).BitArray, 0_u32)
                        })) as *const u8) as *const ::libc::c_void),
                        index,
                    )
                }) as u8);
            }
            (*(&raw const (*this).LastIndex).cast_mut()) = index;
        }
    }
}
impl WeaklyEqualityComparableWithUnsafe for BooleanVectorClass {
    unsafe fn equal(this: *const Self, vector: *const Self) -> bool {
        ((BooleanVectorClass::operator_eq(this.cast_mut(), vector)) != 0)
    }
}
impl WeaklyEqualityComparableWithUnsafe for ByteVector {
    unsafe fn equal(this: *const Self, vector: *const Self) -> bool {
        ((ByteVector::operator_eq(this, vector)) != 0)
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
