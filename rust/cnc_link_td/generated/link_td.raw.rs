extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe)]
pub struct LinkClass {
    Next: *mut LinkClass,
    Prev: *mut LinkClass,
}
impl LinkClass {
    pub unsafe fn copy_from(this: *mut Self, link: *mut LinkClass) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (unsafe { (*this).Zap() });
        (unsafe { (*this).Add(link) });
    }
}
impl DefaultConstructibleUnsafe for LinkClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (unsafe { (*this).Zap() });
    }
}
impl LinkClass {}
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
impl LinkClass {
    pub unsafe fn copy_assign(this: *mut Self, link: *mut LinkClass) -> *mut LinkClass {
        (unsafe { (*this).Remove() });
        (unsafe { (*this).Add(link) });
        return &mut (*link);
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
    unsafe fn Head_Of_List_8(&self) -> *const LinkClass {
        let link: *const LinkClass = (self as *const LinkClass);
        'loop_: while !((*link).Prev).is_null() {
            link = ((*link).Prev).cast_const();
            if ((link) == (self as *const LinkClass)) {
                break;
            }
        }
        return &(*link);
    }
}
impl LinkClass {
    unsafe fn Tail_Of_List_10(&self) -> *const LinkClass {
        let link: *const LinkClass = (self as *const LinkClass);
        'loop_: while !((*link).Next).is_null() {
            link = ((*link).Next).cast_const();
            if ((link) == (self as *const LinkClass)) {
                break;
            }
        }
        return &(*link);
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
        return &mut (*(unsafe { self.Head_Of_List_9() }));
    }
}
impl LinkClass {
    unsafe fn Add_Head(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        let ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (unsafe { (*list).Head_Of_List_9() });
        (*ptr).Prev = (self as *mut LinkClass);
        self.Next = ptr;
        self.Prev = std::ptr::null_mut();
        return &mut (*(self as *mut LinkClass));
    }
}
impl LinkClass {
    unsafe fn Add_Tail(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        let ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (unsafe { (*list).Tail_Of_List_11() });
        (*ptr).Next = (self as *mut LinkClass);
        self.Prev = ptr;
        self.Next = std::ptr::null_mut();
        return &mut (*(unsafe { self.Head_Of_List_9() }));
    }
}
impl LinkClass {
    unsafe fn Remove(&mut self) -> *mut LinkClass {
        let head: *mut LinkClass = (unsafe { self.Head_Of_List_9() });
        let tail: *mut LinkClass = (unsafe { self.Tail_Of_List_11() });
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
            return (unsafe { (*tail).Head_Of_List_9() });
        }
        return (head);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
