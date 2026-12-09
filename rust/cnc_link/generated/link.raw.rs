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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct LinkClass {
    Next: *mut LinkClass,
    Prev: *mut LinkClass,
}
impl LinkClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
    }
}
impl DefaultConstructibleUnsafe for LinkClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
    }
}
impl CopyConstructibleUnsafe for LinkClass {
    unsafe fn copy_constructor(this: *mut Self, link: *const LinkClass) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (unsafe { (*this).Add((link).cast_mut()) });
    }
}
impl DestructibleUnsafe for LinkClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { (*this).Remove() });
    }
}
impl LinkClass {
    unsafe fn Zap(&mut self) {
        self.Next = std::ptr::null_mut();
        self.Prev = std::ptr::null_mut();
    }
}
impl CopyAssignableUnsafe for LinkClass {
    unsafe fn copy_assign(this: *mut Self, link: *const LinkClass) -> *mut LinkClass {
        if ((link) == ((this).cast_const())) {
            return &mut (*this);
        }
        (unsafe { (*this).Remove() });
        (unsafe { (*this).Add((link).cast_mut()) });
        return &mut (*this);
    }
}
impl LinkClass {
    unsafe fn Get_Next(&self) -> *mut LinkClass {
        return (self.Next);
    }
}
impl LinkClass {
    unsafe fn Get_Prev(&self) -> *mut LinkClass {
        return (self.Prev);
    }
}
impl LinkClass {
    unsafe fn Head_Of_List(&mut self) -> *mut LinkClass {
        let link: *mut LinkClass = (self as *mut LinkClass);
        'loop_: while !((*link).Prev).is_null() {
            link = (*link).Prev;
            if ((link) == (self as *mut LinkClass)) {
                break;
            }
        }
        return &mut (*link);
    }
}
impl LinkClass {
    unsafe fn Tail_Of_List(&mut self) -> *mut LinkClass {
        let link: *mut LinkClass = (self as *mut LinkClass);
        'loop_: while !((*link).Next).is_null() {
            link = (*link).Next;
            if ((link) == (self as *mut LinkClass)) {
                break;
            }
        }
        return &mut (*link);
    }
}
impl LinkClass {
    unsafe fn Add(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        let ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (*list).Next;
        (*list).Next = (self as *mut LinkClass);
        self.Prev = (list);
        self.Next = ptr;
        if !(ptr).is_null() {
            (*ptr).Prev = (self as *mut LinkClass);
        }
        return &mut (*(unsafe { self.Head_Of_List() }));
    }
}
impl LinkClass {
    unsafe fn Add_Head(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        let ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (unsafe { (*list).Head_Of_List() });
        (*ptr).Prev = (self as *mut LinkClass);
        self.Next = ptr;
        self.Prev = std::ptr::null_mut();
        return &mut (*(self as *mut LinkClass));
    }
}
impl LinkClass {
    unsafe fn Add_Tail(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        let ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (unsafe { (*list).Tail_Of_List() });
        (*ptr).Next = (self as *mut LinkClass);
        self.Prev = ptr;
        self.Next = std::ptr::null_mut();
        return &mut (*(unsafe { self.Head_Of_List() }));
    }
}
impl LinkClass {
    unsafe fn Remove(&mut self) -> *mut LinkClass {
        let head: *mut LinkClass = (unsafe { self.Head_Of_List() });
        let tail: *mut LinkClass = (unsafe { self.Tail_Of_List() });
        if !(self.Prev).is_null() {
            (*self.Prev).Next = self.Next;
        }
        if !(self.Next).is_null() {
            (*self.Next).Prev = self.Prev;
        }
        self.Prev = std::ptr::null_mut();
        self.Next = std::ptr::null_mut();
        if ((head) == (self as *mut LinkClass)) {
            if ((tail) == (self as *mut LinkClass)) {
                return std::ptr::null_mut();
            }
            return (unsafe { (*tail).Head_Of_List() });
        }
        return (head);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
