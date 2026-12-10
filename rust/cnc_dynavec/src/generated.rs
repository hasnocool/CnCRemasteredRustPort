use std::ffi::{c_void};
#[repr(C)]

pub struct VectorClass {
    pub Vector: *mut u8,
    pub VectorMax: u32,
    pub IsAllocated: bool,
}
impl VectorClass {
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
                    for offset in
                        0..(size as usize).wrapping_mul((::std::mem::size_of::<u8>() as usize))
                    {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_0
                };
                (*this).IsAllocated = true;
            }
        }
    }
pub unsafe fn operator_eq(this: *const Self, vector: *const VectorClass) -> i32 {
        if (((*this).VectorMax) == (unsafe { VectorClass::Length(&raw const (*vector)) })) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < ((*this).VectorMax as i32)) {
                    'for_body: {
                        if (((*(*this).Vector.offset((index) as isize)) as i32)
                            != ((*(unsafe {
                                VectorClass::operator_index_7(&raw const (*vector), (index as u32))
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
pub unsafe fn ID_11(this: *mut Self, mut ptr: *const u8) -> i32 {
        return ((((ptr as u64).wrapping_sub(
            ((&mut (*(unsafe { VectorClass::operator_index_6(&raw mut (*this), 0_u32) }))
                as *mut u8) as *mut u8 as u64),
        ))
        .wrapping_div((::std::mem::size_of::<u8>() as u64))) as i32);
    }
pub unsafe fn ID_12(this: *mut Self, object: *const u8) -> i32 {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).VectorMax as i32)) {
                'for_body: {
                    if (((*(unsafe {
                        VectorClass::operator_index_6(&raw mut (*this), (index as u32))
                    })) as i32)
                        == ((*object) as i32))
                    {
                        return (index);
                    }
                }
                index.postfix_inc();
            }
        }
        return (-1_i32);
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
pub unsafe fn Resize(this: *mut Self, mut newsize: u32, mut array: *const u8) -> i32 {
        if (newsize != 0) {
            let mut newptr: *mut u8 = std::ptr::null_mut();
            if !(!(array).is_null()) {
                newptr = ({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..(newsize as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
                {
                    let mut __tmp_2 = { (newptr as *mut c_void) };
                    let mut byte_0 = __tmp_2 as *mut u8;
                    for offset in
                        0..(newsize as usize).wrapping_mul((::std::mem::size_of::<u8>() as usize))
                    {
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
                let mut copycount: i32 = if ((newsize) < ((*this).VectorMax)) {
                    (newsize as i32)
                } else {
                    ((*this).VectorMax as i32)
                };
                {
                    let mut index: i32 = 0;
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
            (unsafe { VectorClass::Clear(this) });
        }
        return (1);
    }
}

#[repr(C)]

pub struct DynamicVectorClass {
    pub Vector: *mut u8,
    pub VectorMax: u32,
    pub IsAllocated: bool,
    pub ActiveCount: i32,
    pub GrowthStep: i32,
}
impl DynamicVectorClass {
pub unsafe fn construct(this: *mut Self, mut size: u32, mut array: *const u8) {
        VectorClass::construct(this.cast::<VectorClass>(), size, array);
        (&raw mut (*this).ActiveCount).write(0_i32);
        (&raw mut (*this).GrowthStep).write(0_i32);
        (*this).GrowthStep = 10;
        (*this).ActiveCount = 0;
    }
pub unsafe fn Clear(this: *mut Self) {
        (*this).ActiveCount = 0;
        (unsafe { VectorClass::Clear(this.cast::<VectorClass>()) });
    }
pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
pub unsafe fn Delete_All(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
pub unsafe fn Set_Growth_Step(this: *mut Self, mut step: i32) -> i32 {
        return ({
            (*this).GrowthStep = step;
            (*this).GrowthStep
        });
    }
pub unsafe fn Growth_Step(this: *mut Self) -> i32 {
        return (*this).GrowthStep;
    }
pub unsafe fn ID_12(this: *mut Self, mut ptr: *const u8) -> i32 {
        return (unsafe { VectorClass::ID_11(this.cast::<VectorClass>(), ptr) });
    }
pub unsafe fn Resize(this: *mut Self, mut newsize: u32, mut array: *const u8) -> i32 {
        if ((unsafe { VectorClass::Resize(this.cast::<VectorClass>(), newsize, array) }) != 0) {
            if ((unsafe { VectorClass::Length(this.cast::<VectorClass>()) }) < ((*this).ActiveCount as u32)) {
                (*this).ActiveCount = ((unsafe { VectorClass::Length(this.cast::<VectorClass>()) }) as i32);
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn ID_13(this: *mut Self, object: *const u8) -> i32 {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (unsafe { DynamicVectorClass::Count((this).cast_const()) })) {
                'for_body: {
                    if (((*(unsafe {
                        VectorClass::operator_index_6((&raw mut (*this)).cast::<VectorClass>(), (index as u32))
                    })) as i32)
                        == ((*object) as i32))
                    {
                        return (index);
                    }
                }
                index.postfix_inc();
            }
        }
        return (-1_i32);
    }
pub unsafe fn Add(this: *mut Self, object: *const u8) -> i32 {
        if (((*this).ActiveCount as u32) >= (unsafe { VectorClass::Length(this.cast::<VectorClass>()) })) {
            if (((*this).IsAllocated) || (!((*this).VectorMax != 0)))
                && (((*this).GrowthStep) > (0))
            {
                if !((unsafe {
                    let _newsize: u32 = (unsafe { VectorClass::Length(this.cast::<VectorClass>()) })
                        .wrapping_add(((*this).GrowthStep as u32));
                    DynamicVectorClass::Resize(this, _newsize, std::ptr::null())
                }) != 0)
                {
                    return ((false) as i32);
                }
            } else {
                return ((false) as i32);
            }
        }
        (*(unsafe {
            let _index: u32 = ((*this).ActiveCount.postfix_inc() as u32);
            VectorClass::operator_index_6((&raw mut (*this)).cast::<VectorClass>(), _index)
        })) = (*object);
        return ((true) as i32);
    }
pub unsafe fn Add_Head(this: *mut Self, object: *const u8) -> i32 {
        if (((*this).ActiveCount as u32) >= (unsafe { VectorClass::Length(this.cast::<VectorClass>()) })) {
            if (((*this).IsAllocated) || (!((*this).VectorMax != 0)))
                && (((*this).GrowthStep) > (0))
            {
                if !((unsafe {
                    let _newsize: u32 = (unsafe { VectorClass::Length(this.cast::<VectorClass>()) })
                        .wrapping_add(((*this).GrowthStep as u32));
                    DynamicVectorClass::Resize(this, _newsize, std::ptr::null())
                }) != 0)
                {
                    return ((false) as i32);
                }
            } else {
                return ((false) as i32);
            }
        }
        if ((*this).ActiveCount != 0) {
            {
                let mut __tmp_3 = {
                    ((&mut (*(unsafe { VectorClass::operator_index_6((&raw mut (*this)).cast::<VectorClass>(), 1_u32) }))
                        as *mut u8) as *mut c_void)
                };
                let mut __tmp_4 = {
                    ((&mut (*(unsafe { VectorClass::operator_index_6((&raw mut (*this)).cast::<VectorClass>(), 0_u32) }))
                        as *mut u8) as *const c_void)
                };
                let mut __tmp_5 = {
                    ((*this).ActiveCount as usize)
                        .wrapping_mul((::std::mem::size_of::<u8>() as usize))
                };
                if __tmp_5 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_4, __tmp_3, __tmp_5)
                }
                __tmp_3
            };
        }
        (*(unsafe { VectorClass::operator_index_6((&raw mut (*this)).cast::<VectorClass>(), 0_u32) })) = (*object);
        (*this).ActiveCount.postfix_inc();
        return ((true) as i32);
    }
pub unsafe fn Delete_7(this: *mut Self, object: *const u8) -> i32 {
        return (unsafe {
            let _index: i32 = (unsafe { DynamicVectorClass::ID_13(this, object) });
            DynamicVectorClass::Delete_8(this, _index)
        });
    }
pub unsafe fn Delete_8(this: *mut Self, mut index: i32) -> i32 {
        if ((index as u32) < ((*this).ActiveCount as u32)) {
            (*this).ActiveCount.postfix_dec();
            {
                let mut i: i32 = index;
                'loop_: while ((i) < ((*this).ActiveCount)) {
                    'for_body: {
                        (*(unsafe {
                            VectorClass::operator_index_6((&raw mut (*this)).cast::<VectorClass>(), (i as u32))
                        })) = (*(unsafe {
                            VectorClass::operator_index_6((&raw mut (*this)).cast::<VectorClass>(), (((i) + (1)) as u32))
                        }));
                    }
                    i.postfix_inc();
                }
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl Default for DynamicVectorClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass = std::mem::zeroed();
                DynamicVectorClass::construct(&raw mut __v, 0_u32, std::ptr::null());
                __v
            }
        }
    }
}

pub unsafe fn __cpp2rust_init_globals() {}
