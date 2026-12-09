extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectClass {
    pub SortY: u32,
}
impl ObjectClass {
    pub unsafe fn operator_lt(this: *const Self, object: *const ObjectClass) -> i32 {
        return (((unsafe { ObjectClass::Sort_Y(this) })
            < (unsafe { ObjectClass::Sort_Y(&raw const (*object)) })) as i32);
    }
    pub unsafe fn operator_gt(this: *const Self, object: *const ObjectClass) -> i32 {
        return (((unsafe { ObjectClass::Sort_Y(this) })
            > (unsafe { ObjectClass::Sort_Y(&raw const (*object)) })) as i32);
    }
    pub unsafe fn Sort_Y(this: *const Self) -> u32 {
        return (*this).SortY;
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SortY).write(0_u32);
    }
}
impl LessThanComparableUnsafe for ObjectClass {
    unsafe fn less(this: *const Self, object: *const Self) -> bool {
        ((ObjectClass::operator_lt(this, object)) != 0)
    }
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = <ObjectClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type anon_0 = u32;
pub const anon_0_LAYER_VECTOR_CAPACITY: anon_0 = 256;
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(u32, construct, value)]
pub struct DynamicVectorClass {
    Vector: [*mut ObjectClass; 256],
    VectorMax: u32,
    IsAllocated: u32,
    ActiveCount: i32,
    GrowthStep: i32,
}
impl DynamicVectorClass {
    pub unsafe fn construct(this: *mut Self, mut size: u32) {
        (&raw mut (*this).Vector).write([std::ptr::null_mut(); 256]);
        (&raw mut (*this).VectorMax).write(0_u32);
        (&raw mut (*this).IsAllocated).write(0_u32);
        (&raw mut (*this).ActiveCount).write(0_i32);
        (&raw mut (*this).GrowthStep).write(0_i32);
        (*this).VectorMax = size;
        (*this).IsAllocated = (false as u32);
        (*this).ActiveCount = 0;
        (*this).GrowthStep = 10;
        if (size != 0) {
            if ((size) > (anon_0_LAYER_VECTOR_CAPACITY as u32)) {
                (*this).VectorMax = 0_u32;
                return;
            }
            {
                let mut index: u32 = 0_u32;
                'loop_: while ((index) < (size)) {
                    'for_body: {
                        (*this).Vector[(index) as usize] = std::ptr::null_mut();
                    }
                    index.postfix_inc();
                }
            }
            (*this).IsAllocated = (true as u32);
        }
    }
    pub unsafe fn operator_index_2(this: *mut Self, mut index: u32) -> *mut *mut ObjectClass {
        return &mut ((*this).Vector[(index) as usize]);
    }
    pub unsafe fn operator_index_3(this: *const Self, mut index: u32) -> *const *mut ObjectClass {
        return &((*this).Vector[(index) as usize]);
    }
    pub unsafe fn Length(this: *const Self) -> u32 {
        return (*this).VectorMax;
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            DynamicVectorClass::construct(this, 0_u32);
        }
    }
}
impl Default for DynamicVectorClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass = <DynamicVectorClass>::zero_init();
                DynamicVectorClass::construct(&raw mut __v, 0_u32);
                __v
            }
        }
    }
}
impl DynamicVectorClass {}
impl DynamicVectorClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ActiveCount = 0;
        (*this).VectorMax = 0_u32;
        (*this).IsAllocated = (false as u32);
    }
}
impl DynamicVectorClass {
    pub unsafe fn Resize(this: *mut Self, mut newsize: u32) -> i32 {
        if (newsize != 0) {
            if ((newsize) > (anon_0_LAYER_VECTOR_CAPACITY as u32)) {
                return ((false) as i32);
            }
            let mut copycount: i32 = (if ((newsize) < ((*this).VectorMax)) {
                newsize
            } else {
                (*this).VectorMax
            } as i32);
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < (copycount)) {
                    'for_body: {
                        (*this).Vector[(index) as usize] = (*this).Vector[(index) as usize];
                    }
                    index.postfix_inc();
                }
            }
            {
                let mut index: u32 = (copycount as u32);
                'loop_: while ((index) < (newsize)) {
                    'for_body: {
                        (*this).Vector[(index) as usize] = std::ptr::null_mut();
                    }
                    index.postfix_inc();
                }
            }
            (*this).VectorMax = newsize;
            (*this).IsAllocated = (true as u32);
        } else {
            (unsafe { DynamicVectorClass::Clear(this) });
        }
        if ((unsafe { DynamicVectorClass::Length((this).cast_const()) })
            < ((*this).ActiveCount as u32))
        {
            (*this).ActiveCount =
                ((unsafe { DynamicVectorClass::Length((this).cast_const()) }) as i32);
        }
        return ((true) as i32);
    }
}
impl DynamicVectorClass {
    pub unsafe fn Add(this: *mut Self, object: *const *mut ObjectClass) -> i32 {
        if (((*this).ActiveCount as u32)
            >= (unsafe { DynamicVectorClass::Length((this).cast_const()) }))
        {
            if (((*this).IsAllocated != 0) || (!((*this).VectorMax != 0)))
                && (((*this).GrowthStep) > (0))
            {
                if !((unsafe {
                    let _newsize: u32 =
                        (unsafe { DynamicVectorClass::Length((this).cast_const()) })
                            .wrapping_add(((*this).GrowthStep as u32));
                    DynamicVectorClass::Resize(this, _newsize)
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
            DynamicVectorClass::operator_index_2(&raw mut (*this), _index)
        })) = (*object);
        return ((true) as i32);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct LayerClass {}
impl LayerClass {
    pub unsafe fn Submit(this: *mut Self, mut object: *const ObjectClass, mut sort: bool) -> bool {
        if sort {
            return ((unsafe { LayerClass::Sorted_Add(this, object) }) != 0);
        }
        return ((unsafe {
            let mut _object: *mut ObjectClass = (object as *mut ObjectClass);
            DynamicVectorClass::Add(this, &mut _object)
        }) != 0);
    }
}
impl LayerClass {
    pub unsafe fn Sort(this: *mut Self) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((unsafe { DynamicVectorClass::Count(this) }) - (1))) {
                'for_body: {
                    if ((unsafe {
                        let _object: *const ObjectClass = &(*(*(unsafe {
                            DynamicVectorClass::operator_index_2(&raw mut (*this), (index as u32))
                        })));
                        ObjectClass::operator_lt(
                            &raw const (*(*(unsafe {
                                DynamicVectorClass::operator_index_2(
                                    &raw mut (*this),
                                    (((index) + (1)) as u32),
                                )
                            }))),
                            _object,
                        )
                    }) != 0)
                    {
                        let mut temp: *mut ObjectClass = std::ptr::null_mut();
                        temp = (*(unsafe {
                            DynamicVectorClass::operator_index_2(
                                &raw mut (*this),
                                (((index) + (1)) as u32),
                            )
                        }));
                        (*(unsafe {
                            DynamicVectorClass::operator_index_2(
                                &raw mut (*this),
                                (((index) + (1)) as u32),
                            )
                        })) = (*(unsafe {
                            DynamicVectorClass::operator_index_2(&raw mut (*this), (index as u32))
                        }));
                        (*(unsafe {
                            DynamicVectorClass::operator_index_2(&raw mut (*this), (index as u32))
                        })) = temp;
                    }
                }
                index.postfix_inc();
            }
        }
    }
}
impl LayerClass {
    pub unsafe fn Sorted_Add(this: *mut Self, object: *const ObjectClass) -> i32 {
        if (((*this).ActiveCount) >= ((unsafe { DynamicVectorClass::Length(this) }) as i32)) {
            if (((*this).IsAllocated != 0) || (!((*this).VectorMax != 0)))
                && (((*this).GrowthStep) > (0))
            {
                if !((unsafe {
                    let _newsize: u32 = (unsafe { DynamicVectorClass::Length(this) })
                        .wrapping_add(((*this).GrowthStep as u32));
                    DynamicVectorClass::Resize(this, _newsize)
                }) != 0)
                {
                    return ((false) as i32);
                }
            } else {
                return ((false) as i32);
            }
        }
        let mut index: i32 = 0_i32;
        index = 0;
        'loop_: while ((index) < ((*this).ActiveCount)) {
            'for_body: {
                if ((unsafe {
                    ObjectClass::operator_gt(
                        &raw const (*(*(unsafe {
                            DynamicVectorClass::operator_index_2(&raw mut (*this), (index as u32))
                        }))),
                        &(*object),
                    )
                }) != 0)
                {
                    break 'loop_;
                }
            }
            index.postfix_inc();
        }
        {
            let mut i: i32 = (((*this).ActiveCount) - (1));
            'loop_: while ((i) >= (index)) {
                'for_body: {
                    (*(unsafe {
                        DynamicVectorClass::operator_index_2(&raw mut (*this), (((i) + (1)) as u32))
                    })) = (*(unsafe {
                        DynamicVectorClass::operator_index_2(&raw mut (*this), (i as u32))
                    }));
                }
                i.postfix_dec();
            }
        }
        (*(unsafe { DynamicVectorClass::operator_index_2(&raw mut (*this), (index as u32)) })) =
            (object as *mut ObjectClass);
        (*this).ActiveCount.postfix_inc();
        return ((true) as i32);
    }
}
unsafe impl DynamicVectorClass for LayerClass {
    unsafe fn Init(&mut self) {
        (unsafe { DynamicVectorClass::Clear((self as *mut LayerClass)) });
    }
    unsafe fn One_Time(&mut self) {}
}
pub unsafe fn __cpp2rust_init_globals() {}
