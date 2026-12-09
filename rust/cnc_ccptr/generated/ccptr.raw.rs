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
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct FixedIHeapClass {
    Slots: [*mut ::libc::c_void; 64],
    Count: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct NoInitClass {
    pub Dummy: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct CCPtrObject {
    pub ID: i32,
    pub NameBuf: [libc::c_char; 64],
}
impl CCPtrObject {
    pub unsafe fn Name(this: *const Self) -> *const libc::c_char {
        return (*this).NameBuf.as_ptr();
    }
}
impl Default for CCPtrObject {
    fn default() -> Self {
        unsafe {
            CCPtrObject {
                ID: 0_i32,
                NameBuf: [(0 as libc::c_char); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
#[cpp_from(*mut CCPtrObject , construct_2, value)]
#[cpp_into(*mut CCPtrObject , to_pmutCCPtrObject)]
pub struct CCPtr {
    ID: i32,
}
impl CCPtr {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).ID).write(0_i32);
    }
    pub unsafe fn construct_2(this: *mut Self, mut ptr: *mut CCPtrObject) {
        (&raw mut (*this).ID).write(-1_i32);
        if !((ptr).is_null()) {
            (*this).ID = (*ptr).ID;
        }
    }
    pub unsafe fn to_pmutCCPtrObject(this: *const Self) -> *mut CCPtrObject {
        if (((*this).ID) == (-1_i32)) {
            return std::ptr::null_mut();
        }
        assert!(
            (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Heap_0)).is_null()))
                && (((*this).ID)
                    < (unsafe {
                        FixedIHeapClass::Length(
                            &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Heap_0))
                                .cast_const()),
                        )
                    }))
        );
        return ((unsafe {
            FixedIHeapClass::operator_index(
                &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Heap_0))),
                (*this).ID,
            )
        }) as *mut CCPtrObject);
    }
    pub unsafe fn operator_deref(this: *const Self) -> *mut CCPtrObject {
        assert!(
            (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Heap_0)).is_null()))
                && (((*this).ID)
                    < (unsafe {
                        FixedIHeapClass::Length(
                            &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Heap_0))
                                .cast_const()),
                        )
                    }))
        );
        return &mut (*((unsafe {
            FixedIHeapClass::operator_index(
                &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Heap_0))),
                (*this).ID,
            )
        }) as *mut CCPtrObject));
    }
    pub unsafe fn operator_arrow(this: *const Self) -> *mut CCPtrObject {
        if (((*this).ID) == (-1_i32)) {
            return std::ptr::null_mut();
        }
        assert!(
            (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Heap_0)).is_null()))
                && (((*this).ID)
                    < (unsafe {
                        FixedIHeapClass::Length(
                            &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Heap_0))
                                .cast_const()),
                        )
                    }))
        );
        return ((unsafe {
            FixedIHeapClass::operator_index(
                &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Heap_0))),
                (*this).ID,
            )
        }) as *mut CCPtrObject);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (((*this).ID) != (-1_i32));
    }
    pub unsafe fn Raw(this: *const Self) -> i32 {
        return ((*this).ID);
    }
    pub unsafe fn Set_Raw(this: *mut Self, mut value: i32) {
        (*this).ID = value;
    }
    pub unsafe fn Set_Heap(mut heap: *mut FixedIHeapClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Heap_0)) = heap;
    }
}
impl DefaultConstructibleUnsafe for CCPtr {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ID).write(-1_i32);
    }
}
impl LessThanComparableUnsafe for CCPtr {
    unsafe fn less(this: *const Self, rvalue: *const CCPtr) -> bool {
        return ((unsafe {
            WeaklyEqualityComparableWithUnsafe::not_equal(&raw const (*this), rvalue)
        }) && (unsafe {
            PartiallyOrderedWithUnsafe::greater(&raw const (*rvalue), &(*this))
        }));
    }
}
impl Default for CCPtr {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCPtr = <CCPtr>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
static mut Heap_0: std::cell::LazyCell<*mut FixedIHeapClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl CCPtr {}
impl DefaultConstructibleUnsafe for FixedIHeapClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("FixedIHeapClass::default_constructor is never defined")
    }
}
impl DestructibleUnsafe for FixedIHeapClass {
    unsafe fn destroy(this: *mut Self) {
        unreachable!("FixedIHeapClass::destroy is never defined")
    }
}
impl PartiallyOrderedWithUnsafe for CCPtr {
    unsafe fn greater(this: *const Self, rvalue: *const CCPtr) -> bool {
        return ((unsafe {
            let _arg0: *const libc::c_char = (unsafe {
                CCPtrObject::Name(
                    &raw const (*(unsafe { CCPtr::operator_arrow(&raw const (*this)) })
                        .cast_const()),
                )
            });
            let _arg1: *const libc::c_char = (unsafe {
                CCPtrObject::Name(
                    &raw const (*(unsafe { CCPtr::operator_arrow(&raw const (*rvalue)) })
                        .cast_const()),
                )
            });
            cnc_strcasecmp_1(_arg0, _arg1)
        }) > (0));
    }
    unsafe fn less_equal(this: *const Self, rvalue: *const CCPtr) -> bool {
        return (unsafe { PartiallyOrderedWithUnsafe::greater(&raw const (*rvalue), &(*this)) });
    }
    unsafe fn greater_equal(this: *const Self, rvalue: *const CCPtr) -> bool {
        return ((unsafe {
            WeaklyEqualityComparableWithUnsafe::equal(&raw const (*this), rvalue)
        }) || (unsafe {
            PartiallyOrderedWithUnsafe::greater(&raw const (*rvalue), &(*this))
        }));
    }
    unsafe fn less(lhs: *const Self, rhs: *const Self) -> bool {
        <Self as LessThanComparableUnsafe>::less(lhs, rhs)
    }
    unsafe fn greater(this: *const Self, rvalue: *const CCPtr) -> bool {
        return ((unsafe {
            let _arg0: *const libc::c_char = (unsafe {
                CCPtrObject::Name(
                    &raw const (*(unsafe { CCPtr::operator_arrow(&raw const (*this)) })
                        .cast_const()),
                )
            });
            let _arg1: *const libc::c_char = (unsafe {
                CCPtrObject::Name(
                    &raw const (*(unsafe { CCPtr::operator_arrow(&raw const (*rvalue)) })
                        .cast_const()),
                )
            });
            cnc_strcasecmp_1(_arg0, _arg1)
        }) > (0));
    }
}
impl WeaklyEqualityComparableWithUnsafe for CCPtr {
    unsafe fn equal(this: *const Self, rvalue: *const CCPtr) -> bool {
        return (((*this).ID) == ((*rvalue).ID));
    }
    unsafe fn not_equal(this: *const Self, rvalue: *const CCPtr) -> bool {
        return (((*this).ID) != ((*rvalue).ID));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Heap_0);
}
