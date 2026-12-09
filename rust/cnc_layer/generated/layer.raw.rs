extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign, move_assign)]
pub struct ObjectClass {
    pub Coord: u32,
}
impl ObjectClass {
    pub unsafe fn operator_lt(this: *const Self, object: *const ObjectClass) -> i32 {
        return (((unsafe { (*this).Sort_Y() }) < (unsafe { (*object).Sort_Y() })) as i32);
    }
    pub unsafe fn operator_gt(this: *const Self, object: *const ObjectClass) -> i32 {
        return (((unsafe { (*this).Sort_Y() }) > (unsafe { (*object).Sort_Y() })) as i32);
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Coord).write(0_u32);
        (*this).Coord = 0_u32;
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
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct DynamicVectorClass {
    Vector: *mut *mut ObjectClass,
    VectorMax: u32,
    IsAllocated: u32,
    ActiveCount: i32,
    GrowthStep: i32,
}
impl DynamicVectorClass {
    pub unsafe fn construct(this: *mut Self, mut size: u32, mut array: *const *mut ObjectClass) {
        (&raw mut (*this).Vector).write(std::ptr::null_mut());
        (&raw mut (*this).VectorMax).write(size);
        (&raw mut (*this).IsAllocated).write((false as u32));
        (&raw mut (*this).ActiveCount).write(0_i32);
        (&raw mut (*this).GrowthStep).write(0_i32);
        if (size != 0) {
            if !(array).is_null() {
                (*this).Vector = Box::leak(
                    (0..(size as usize))
                        .map(|_| std::ptr::null_mut())
                        .collect::<Box<[*mut ObjectClass]>>(),
                );
            } else {
                (*this).Vector = Box::leak(
                    (0..(size as usize))
                        .map(|_| std::ptr::null_mut())
                        .collect::<Box<[*mut ObjectClass]>>(),
                );
                (*this).IsAllocated = (true as u32);
            }
        }
        (*this).GrowthStep = 10;
        (*this).ActiveCount = 0;
    }
    pub unsafe fn operator_index_3(this: *mut Self, mut index: u32) -> *mut *mut ObjectClass {
        return &mut (*(*this).Vector.offset((index) as isize));
    }
    pub unsafe fn operator_index_4(this: *const Self, mut index: u32) -> *const *mut ObjectClass {
        return &(*(*this).Vector.offset((index) as isize));
    }
    pub unsafe fn Length(this: *const Self) -> u32 {
        return (*this).VectorMax;
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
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
}
impl DefaultConstructibleUnsafe for DynamicVectorClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            DynamicVectorClass::construct(this, 0_u32, std::ptr::null());
        }
    }
}
impl DynamicVectorClass {}
impl DestructibleUnsafe for DynamicVectorClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { (*this).Clear() });
    }
}
impl DynamicVectorClass {
    unsafe fn Clear(&mut self) {
        if (!(self.Vector).is_null()) && (self.IsAllocated != 0) {
            {
                let __p = self.Vector;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<*mut ObjectClass>(),
                    )))
                }
            };
            self.Vector = std::ptr::null_mut();
        }
        self.IsAllocated = (false as u32);
        self.VectorMax = 0_u32;
        self.ActiveCount = 0;
    }
}
impl DynamicVectorClass {
    unsafe fn Resize(&mut self, newsize: u32, array: *const *mut ObjectClass) -> i32 {
        if (newsize != 0) {
            let newptr: *mut *mut ObjectClass = std::ptr::null_mut();
            if !(!(array).is_null()) {
                newptr = Box::leak(
                    (0..(newsize as usize))
                        .map(|_| std::ptr::null_mut())
                        .collect::<Box<[*mut ObjectClass]>>(),
                );
            } else {
                newptr = Box::leak(
                    (0..(newsize as usize))
                        .map(|_| std::ptr::null_mut())
                        .collect::<Box<[*mut ObjectClass]>>(),
                );
            }
            if !(!(newptr).is_null()) {
                return ((false) as i32);
            }
            if !(self.Vector).is_null() {
                let copycount: i32 = (if ((newsize) < (self.VectorMax)) {
                    newsize
                } else {
                    self.VectorMax
                } as i32);
                {
                    let index: i32 = 0;
                    'loop_: while ((index) < (copycount)) {
                        'for_body: {
                            (*newptr.offset((index) as isize)) =
                                (*self.Vector.offset((index) as isize));
                        }
                        index.postfix_inc();
                    }
                }
                if (self.IsAllocated != 0) {
                    {
                        let __p = self.Vector;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                    / ::std::mem::size_of::<*mut ObjectClass>(),
                            )))
                        }
                    };
                    self.Vector = std::ptr::null_mut();
                }
            }
            self.Vector = newptr;
            self.VectorMax = newsize;
            self.IsAllocated = (((!(self.Vector).is_null()) && (!(!(array).is_null()))) as u32);
        } else {
            (unsafe { self.Clear() });
        }
        if ((unsafe { DynamicVectorClass::Length((self as *mut DynamicVectorClass).cast_const()) })
            < (self.ActiveCount as u32))
        {
            self.ActiveCount = ((unsafe {
                DynamicVectorClass::Length((self as *mut DynamicVectorClass).cast_const())
            }) as i32);
        }
        return ((true) as i32);
    }
}
impl DynamicVectorClass {
    pub unsafe fn Add(this: *mut Self, object: *const *mut ObjectClass) -> i32 {
        if (((*this).ActiveCount)
            >= ((unsafe { DynamicVectorClass::Length((this).cast_const()) }) as i32))
        {
            if (((*this).IsAllocated != 0) || (!((*this).VectorMax != 0)))
                && (((*this).GrowthStep) > (0))
            {
                if !((unsafe {
                    let _newsize: u32 =
                        (unsafe { DynamicVectorClass::Length((this).cast_const()) })
                            .wrapping_add(((*this).GrowthStep as u32));
                    (*this).Resize(_newsize, std::ptr::null())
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
            DynamicVectorClass::operator_index_3(&raw mut (*this), _index)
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
                            DynamicVectorClass::operator_index_3(&raw mut (*this), (index as u32))
                        })));
                        ObjectClass::operator_lt(
                            &raw const (*(*(unsafe {
                                DynamicVectorClass::operator_index_3(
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
                            DynamicVectorClass::operator_index_3(
                                &raw mut (*this),
                                (((index) + (1)) as u32),
                            )
                        }));
                        (*(unsafe {
                            DynamicVectorClass::operator_index_3(
                                &raw mut (*this),
                                (((index) + (1)) as u32),
                            )
                        })) = (*(unsafe {
                            DynamicVectorClass::operator_index_3(&raw mut (*this), (index as u32))
                        }));
                        (*(unsafe {
                            DynamicVectorClass::operator_index_3(&raw mut (*this), (index as u32))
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
        if (((*this).ActiveCount as u32) >= (unsafe { DynamicVectorClass::Length(this) })) {
            if (((*this).IsAllocated != 0) || (!((*this).VectorMax != 0)))
                && (((*this).GrowthStep) > (0))
            {
                if !((unsafe {
                    let _newsize: u32 = (unsafe { DynamicVectorClass::Length(this) })
                        .wrapping_add(((*this).GrowthStep as u32));
                    (*this).Resize(_newsize, std::ptr::null())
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
                            DynamicVectorClass::operator_index_3(&raw mut (*this), (index as u32))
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
                        DynamicVectorClass::operator_index_3(&raw mut (*this), (((i) + (1)) as u32))
                    })) = (*(unsafe {
                        DynamicVectorClass::operator_index_3(&raw mut (*this), (i as u32))
                    }));
                }
                i.postfix_dec();
            }
        }
        (*(unsafe { DynamicVectorClass::operator_index_3(&raw mut (*this), (index as u32)) })) =
            (object as *mut ObjectClass);
        (*this).ActiveCount.postfix_inc();
        return ((true) as i32);
    }
}
unsafe impl DynamicVectorClass for LayerClass {
    unsafe fn Init(&mut self) {
        (unsafe { self.Clear() });
    }
    unsafe fn One_Time(&mut self) {}
}
pub unsafe fn __cpp2rust_init_globals() {}
