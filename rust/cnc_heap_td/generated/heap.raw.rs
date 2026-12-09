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
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(u32, construct, value)]
pub struct BooleanVectorClass {
    Flags: [bool; 1024],
    BitCount: i32,
}
impl BooleanVectorClass {
    pub unsafe fn construct(this: *mut Self, mut size: u32) {
        (&raw mut (*this).Flags).write([false; 1024]);
        (&raw mut (*this).BitCount).write(0);
        (unsafe { BooleanVectorClass::Resize(this, size) });
    }
    pub unsafe fn Length(this: *const Self) -> i32 {
        return (*this).BitCount;
    }
    pub unsafe fn Reset(this: *mut Self) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).BitCount)) {
                'for_body: {
                    (*this).Flags[(index) as usize] = false;
                }
                index.postfix_inc();
            }
        }
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).BitCount = 0;
    }
    pub unsafe fn Resize(this: *mut Self, mut size: u32) -> i32 {
        if ((size) > (1024_u32)) {
            return ((false) as i32);
        }
        (*this).BitCount = (size as i32);
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).BitCount)) {
                'for_body: {
                    (*this).Flags[(index) as usize] = false;
                }
                index.postfix_inc();
            }
        }
        return ((true) as i32);
    }
    pub unsafe fn operator_index_6(this: *const Self, mut index: i32) -> *const bool {
        return &((*this).Flags[(index) as usize]);
    }
    pub unsafe fn operator_index_7(this: *mut Self, mut index: i32) -> *mut bool {
        return &mut ((*this).Flags[(index) as usize]);
    }
    pub unsafe fn First_False(this: *const Self) -> i32 {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).BitCount)) {
                'for_body: {
                    if !((*this).Flags[(index) as usize]) {
                        return (index);
                    }
                }
                index.postfix_inc();
            }
        }
        return (-1_i32);
    }
}
impl DefaultConstructibleUnsafe for BooleanVectorClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            BooleanVectorClass::construct(this, 0_u32);
        }
    }
}
impl Default for BooleanVectorClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BooleanVectorClass = <BooleanVectorClass>::zero_init();
                BooleanVectorClass::construct(&raw mut __v, 0_u32);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_void_ptr_ {
    Pointers: [*mut ::libc::c_void; 1024],
    ActiveCount: i32,
}
impl DynamicVectorClass_void_ptr_ {
    pub unsafe fn Resize(this: *mut Self, mut size: u32) -> i32 {
        if ((size) > (1024_u32)) {
            return ((false) as i32);
        }
        (*this).ActiveCount = 0;
        return ((true) as i32);
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
    pub unsafe fn Add(this: *mut Self, object: *const *mut ::libc::c_void) -> i32 {
        if (((*this).ActiveCount) >= (1024)) {
            return ((false) as i32);
        }
        (*this).Pointers[((*this).ActiveCount.postfix_inc()) as usize] = (*object);
        return ((true) as i32);
    }
    pub unsafe fn Delete_6(this: *mut Self, object: *const *mut ::libc::c_void) -> i32 {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).ActiveCount)) {
                'for_body: {
                    if (((*this).Pointers[(index) as usize]) == (*object)) {
                        return (unsafe { DynamicVectorClass_void_ptr_::Delete_7(this, index) });
                    }
                }
                index.postfix_inc();
            }
        }
        return ((false) as i32);
    }
    pub unsafe fn Delete_7(this: *mut Self, mut index: i32) -> i32 {
        if ((index) < (0)) || ((index) >= ((*this).ActiveCount)) {
            return ((false) as i32);
        }
        {
            let mut slot: i32 = index;
            'loop_: while ((slot) < (((*this).ActiveCount) - (1))) {
                'for_body: {
                    (*this).Pointers[(slot) as usize] = (*this).Pointers[((slot) + (1)) as usize];
                }
                slot.postfix_inc();
            }
        }
        (*this).ActiveCount.postfix_dec();
        return ((true) as i32);
    }
    pub unsafe fn Delete_All(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
    pub unsafe fn operator_index_9(this: *mut Self, mut index: i32) -> *mut *mut ::libc::c_void {
        return &mut ((*this).Pointers[(index) as usize]);
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_void_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pointers).write([std::ptr::null_mut(); 1024]);
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for DynamicVectorClass_void_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_void_ptr_ =
                    <DynamicVectorClass_void_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[cpp_from(i32, construct, value)]
pub struct FixedHeapClass {
    IsAllocated: u32,
    Size: i32,
    TotalCount: i32,
    ActiveCount: i32,
    Buffer: *mut ::libc::c_void,
    FreeFlag: BooleanVectorClass,
}
impl FixedHeapClass {
    pub unsafe fn construct(this: *mut Self, mut size: i32) {
        (&raw mut (*this).IsAllocated).write(0_u32);
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).TotalCount).write(0_i32);
        (&raw mut (*this).ActiveCount).write(0_i32);
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        BooleanVectorClass::construct(&raw mut (*this).FreeFlag, 0_u32);
        (*this).Size = size;
        (*this).Buffer = std::ptr::null_mut();
        (*this).IsAllocated = (false as u32);
        (*this).TotalCount = 0;
        (*this).ActiveCount = 0;
    }
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Length(this: *mut Self) -> i32 {
        return (*this).TotalCount;
    }
    pub unsafe fn Avail(this: *mut Self) -> i32 {
        return (((*this).TotalCount) - ((*this).ActiveCount));
    }
    unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut ::libc::c_void {
        return (((*this).Buffer as *mut libc::c_char).offset(((index) * ((*this).Size)) as isize)
            as *mut ::libc::c_void);
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, DefaultConstructibleUnsafe)]
#[cpp_from(i32, construct, value)]
pub struct FixedIHeapClass {
    pub ActivePointers: DynamicVectorClass_void_ptr_,
}
impl FixedIHeapClass {
    pub unsafe fn construct(this: *mut Self, mut size: i32) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).ActivePointers);
    }
}
impl DestructibleUnsafe for FixedIHeapClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl FixedHeapClass {}
impl DestructibleUnsafe for FixedHeapClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { (*this).Clear() });
    }
}
impl FixedHeapClass {
    unsafe fn Set_Heap(&mut self, count: i32, buffer: *mut ::libc::c_void) -> i32 {
        (unsafe { self.Clear() });
        if !(self.Size != 0) {
            return ((false) as i32);
        }
        if !(count != 0) {
            return ((true) as i32);
        }
        if ((unsafe { BooleanVectorClass::Resize(&raw mut self.FreeFlag, (count as u32)) }) != 0) {
            if !(!(buffer).is_null()) {
                buffer = (Box::leak(
                    (0..(((count) * (self.Size)) as usize))
                        .map(|_| (0 as libc::c_char))
                        .collect::<Box<[libc::c_char]>>(),
                ) as *mut ::libc::c_void);
                if !(!(buffer).is_null()) {
                    (unsafe { BooleanVectorClass::Clear(&raw mut self.FreeFlag) });
                    return ((false) as i32);
                }
                self.IsAllocated = (true as u32);
            }
            self.Buffer = buffer;
            self.TotalCount = count;
            {
                let mut __tmp_0 = { ((self.Buffer as *mut u8) as *mut ::libc::c_void) };
                let byte_0 = __tmp_0 as *mut u8;
                for offset in 0..(((count) * (self.Size)) as usize) {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_0
            };
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl FixedHeapClass {
    unsafe fn Allocate(&mut self) -> *mut ::libc::c_void {
        if ((self.ActiveCount) < (self.TotalCount)) {
            let index: i32 = (unsafe { BooleanVectorClass::First_False(&raw const self.FreeFlag) });
            if ((index) != (-1_i32)) {
                self.ActiveCount.postfix_inc();
                (*(unsafe {
                    BooleanVectorClass::operator_index_7(&raw mut self.FreeFlag, index)
                })) = true;
                return (unsafe {
                    FixedHeapClass::operator_index(&raw mut (*(self as *mut FixedHeapClass)), index)
                });
            }
        }
        return std::ptr::null_mut();
    }
}
impl FixedHeapClass {
    unsafe fn Free(&mut self, pointer: *mut ::libc::c_void) -> i32 {
        if (!(pointer).is_null()) && (self.ActiveCount != 0) {
            let index: i32 = (unsafe {
                FixedHeapClass::ID((self as *mut FixedHeapClass), (pointer).cast_const())
            });
            if ((index) < (self.TotalCount)) {
                if (*(unsafe {
                    BooleanVectorClass::operator_index_7(&raw mut self.FreeFlag, index)
                })) {
                    self.ActiveCount.postfix_dec();
                    (*(unsafe {
                        BooleanVectorClass::operator_index_7(&raw mut self.FreeFlag, index)
                    })) = false;
                    return ((true) as i32);
                }
            }
        }
        return ((false) as i32);
    }
}
impl FixedHeapClass {
    pub unsafe fn ID(this: *mut Self, mut pointer: *const ::libc::c_void) -> i32 {
        if (!(pointer).is_null()) && ((*this).Size != 0) {
            return ((((((pointer as *mut libc::c_char) as usize
                - ((*this).Buffer as *mut libc::c_char) as usize)
                / ::std::mem::size_of::<libc::c_char>()) as i64)
                / ((*this).Size as i64)) as i32);
        }
        return (-1_i32);
    }
}
impl FixedHeapClass {
    unsafe fn Clear(&mut self) {
        if (!(self.Buffer).is_null()) && (self.IsAllocated != 0) {
            {
                let __p = self.Buffer;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<()>(),
                    )))
                }
            };
        }
        self.Buffer = std::ptr::null_mut();
        self.IsAllocated = (false as u32);
        self.ActiveCount = 0;
        self.TotalCount = 0;
        (unsafe { BooleanVectorClass::Clear(&raw mut self.FreeFlag) });
    }
}
impl FixedHeapClass {
    unsafe fn Free_All(&mut self) -> i32 {
        self.ActiveCount = 0;
        (unsafe { BooleanVectorClass::Reset(&raw mut self.FreeFlag) });
        return ((true) as i32);
    }
}
impl CopyAssignableUnsafe for FixedHeapClass {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("FixedHeapClass::copy_assign is never defined")
    }
}
impl CopyConstructibleUnsafe for FixedHeapClass {
    unsafe fn copy_constructor(this: *mut Self, _: *const Self) {
        unreachable!("FixedHeapClass::copy_constructor is never defined")
    }
}
unsafe impl FixedHeapClass for FixedIHeapClass {
    unsafe fn Set_Heap(&mut self, count: i32, buffer: *mut ::libc::c_void) -> i32 {
        (unsafe { self.Clear() });
        if ((unsafe { self.Set_Heap(count, buffer) }) != 0) {
            (unsafe {
                DynamicVectorClass_void_ptr_::Resize(&raw mut self.ActivePointers, (count as u32))
            });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Allocate(&mut self) -> *mut ::libc::c_void {
        let ptr: *mut ::libc::c_void = (unsafe { self.Allocate() });
        if !(ptr).is_null() {
            (unsafe { DynamicVectorClass_void_ptr_::Add(&raw mut self.ActivePointers, &ptr) });
            {
                let byte_0 = ptr as *mut u8;
                for offset in 0..(self.Size as usize) {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                ptr
            };
        }
        return (ptr);
    }
    unsafe fn Clear(&mut self) {
        (unsafe { self.Clear() });
        (unsafe { DynamicVectorClass_void_ptr_::Clear(&raw mut self.ActivePointers) });
    }
    unsafe fn Free(&mut self, pointer: *mut ::libc::c_void) -> i32 {
        if ((unsafe { self.Free(pointer) }) != 0) {
            (unsafe {
                DynamicVectorClass_void_ptr_::Delete_6(&raw mut self.ActivePointers, &pointer)
            });
        }
        return ((false) as i32);
    }
    unsafe fn Free_All(&mut self) -> i32 {
        (unsafe { DynamicVectorClass_void_ptr_::Delete_All(&raw mut self.ActivePointers) });
        return (unsafe { self.Free_All() });
    }
    unsafe fn Active_Ptr(&mut self, index: i32) -> *mut ::libc::c_void {
        return (*(unsafe {
            DynamicVectorClass_void_ptr_::operator_index_9(&raw mut self.ActivePointers, index)
        }));
    }
    unsafe fn Free_All(&mut self) -> i32 {
        (unsafe { DynamicVectorClass_void_ptr_::Delete_All(&raw mut self.ActivePointers) });
        return (unsafe { self.Free_All() });
    }
    unsafe fn Clear(&mut self) {
        (unsafe { self.Clear() });
        (unsafe { DynamicVectorClass_void_ptr_::Clear(&raw mut self.ActivePointers) });
    }
    unsafe fn Set_Heap(&mut self, count: i32, buffer: *mut ::libc::c_void) -> i32 {
        (unsafe { self.Clear() });
        if ((unsafe { self.Set_Heap(count, buffer) }) != 0) {
            (unsafe {
                DynamicVectorClass_void_ptr_::Resize(&raw mut self.ActivePointers, (count as u32))
            });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Allocate(&mut self) -> *mut ::libc::c_void {
        let ptr: *mut ::libc::c_void = (unsafe { self.Allocate() });
        if !(ptr).is_null() {
            (unsafe { DynamicVectorClass_void_ptr_::Add(&raw mut self.ActivePointers, &ptr) });
            {
                let byte_0 = ptr as *mut u8;
                for offset in 0..(self.Size as usize) {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                ptr
            };
        }
        return (ptr);
    }
    unsafe fn Free(&mut self, pointer: *mut ::libc::c_void) -> i32 {
        if ((unsafe { self.Free(pointer) }) != 0) {
            (unsafe {
                DynamicVectorClass_void_ptr_::Delete_6(&raw mut self.ActivePointers, &pointer)
            });
        }
        return ((false) as i32);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
