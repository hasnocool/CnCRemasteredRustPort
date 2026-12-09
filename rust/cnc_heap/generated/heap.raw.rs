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
    pub unsafe fn operator_index_10(
        this: *const Self,
        mut index: i32,
    ) -> *const *mut ::libc::c_void {
        return &((*this).Pointers[(index) as usize]);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Pipe {
    pub Buffer: [u8; 65536],
    pub Length: i32,
}
impl Pipe {
    pub unsafe fn Put(this: *mut Self, mut source: *const ::libc::c_void, mut length: i32) -> i32 {
        if ((length) < (0)) || ((((*this).Length) + (length)) > (65536)) {
            return (0);
        }
        let mut bytes: *const u8 = (source as *const u8);
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (length)) {
                'for_body: {
                    (*this).Buffer[(((*this).Length) + (index)) as usize] =
                        (*bytes.offset((index) as isize));
                }
                index.postfix_inc();
            }
        }
        (*this).Length += length;
        return (length);
    }
    pub unsafe fn Reset(this: *mut Self) {
        (*this).Length = 0;
    }
}
impl DefaultConstructibleUnsafe for Pipe {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Buffer).write([0_u8; 65536]);
        (&raw mut (*this).Length).write(0);
    }
}
impl Default for Pipe {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Pipe = <Pipe>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Straw {
    pub Buffer: [u8; 65536],
    pub Offset: i32,
    pub Length: i32,
}
impl Straw {
    pub unsafe fn Get(this: *mut Self, mut source: *mut ::libc::c_void, mut slength: i32) -> i32 {
        if ((slength) < (0)) {
            return (0);
        }
        let mut avail: i32 = (((*this).Length) - ((*this).Offset));
        if ((avail) < (0)) {
            avail = 0;
        }
        let mut count: i32 = if ((slength) < (avail)) {
            slength
        } else {
            avail
        };
        let mut bytes: *mut u8 = (source as *mut u8);
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (count)) {
                'for_body: {
                    (*bytes.offset((index) as isize)) =
                        (*this).Buffer[(((*this).Offset) + (index)) as usize];
                }
                index.postfix_inc();
            }
        }
        (*this).Offset += count;
        return (count);
    }
    pub unsafe fn Fill(this: *mut Self, mut source: *const u8, mut slength: i32) {
        (*this).Offset = 0;
        (*this).Length = if ((slength) < (65536)) {
            slength
        } else {
            65536
        };
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).Length)) {
                'for_body: {
                    (*this).Buffer[(index) as usize] = (*source.offset((index) as isize));
                }
                index.postfix_inc();
            }
        }
    }
}
impl DefaultConstructibleUnsafe for Straw {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Buffer).write([0_u8; 65536]);
        (&raw mut (*this).Offset).write(0);
        (&raw mut (*this).Length).write(0);
    }
}
impl Default for Straw {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Straw = <Straw>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct HeapRecord {
    pub Bytes: [u8; 16],
}
impl HeapRecord {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Bytes).write([0_u8; 16]);
    }
    pub unsafe fn Code_Pointers(this: *mut Self) {}
    pub unsafe fn Decode_Pointers(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for HeapRecord {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Bytes).write([0_u8; 16]);
    }
}
impl Default for HeapRecord {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapRecord = <HeapRecord>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<HeapRecord>()) == (16_usize)),
    "sizeof(HeapRecord) == CNC_HEAP_RECORD_BYTES"
);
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
        (&raw mut (*this).IsAllocated).write((false as u32));
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).TotalCount).write(0);
        (&raw mut (*this).ActiveCount).write(0);
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        BooleanVectorClass::construct(&raw mut (*this).FreeFlag, 0_u32);
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Length(this: *const Self) -> i32 {
        return (*this).TotalCount;
    }
    pub unsafe fn Avail(this: *const Self) -> i32 {
        return (((*this).TotalCount) - ((*this).ActiveCount));
    }
    pub unsafe fn operator_index_12(this: *mut Self, mut index: i32) -> *mut ::libc::c_void {
        return (((*this).Buffer as *mut libc::c_char).offset(((index) * ((*this).Size)) as isize)
            as *mut ::libc::c_void);
    }
    pub unsafe fn operator_index_13(this: *const Self, mut index: i32) -> *const ::libc::c_void {
        return (((*this).Buffer as *mut libc::c_char).offset(((index) * ((*this).Size)) as isize)
            as *const ::libc::c_void);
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
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe)]
pub struct TFixedIHeapClass {}
impl DefaultConstructibleUnsafe for TFixedIHeapClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl DestructibleUnsafe for TFixedIHeapClass {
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
                    FixedHeapClass::operator_index_12(
                        &raw mut (*(self as *mut FixedHeapClass)),
                        index,
                    )
                });
            }
        }
        return std::ptr::null_mut();
    }
}
impl FixedHeapClass {
    unsafe fn Free(&mut self, pointer: *mut ::libc::c_void) -> i32 {
        if (!(pointer).is_null()) && (self.ActiveCount != 0) {
            let index: i32 = (unsafe { self.ID((pointer).cast_const()) });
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
    unsafe fn ID(&self, pointer: *const ::libc::c_void) -> i32 {
        if (!(pointer).is_null()) && (self.Size != 0) {
            return ((((((pointer as *mut libc::c_char) as usize
                - (self.Buffer as *mut libc::c_char) as usize)
                / ::std::mem::size_of::<libc::c_char>()) as i64)
                / (self.Size as i64)) as i32);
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
impl FixedIHeapClass {
    unsafe fn Logical_ID_8(&self, pointer: *const ::libc::c_void) -> i32 {
        if !((pointer).is_null()) {
            {
                let index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe { FixedHeapClass::Count((self as *const FixedIHeapClass)) }))
                {
                    'for_body: {
                        if ((unsafe { self.Active_Ptr_11(index) }) == (pointer)) {
                            return (index);
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        return (-1_i32);
    }
}
impl TFixedIHeapClass {
    unsafe fn Save(&self, file: *mut Pipe) -> i32 {
        (unsafe {
            let _source: *const ::libc::c_void =
                ((&self.ActiveCount as *const i32) as *const ::libc::c_void);
            let _length: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _source, _length)
        });
        {
            let i: i32 = 0;
            'loop_: while ((i) < (self.ActiveCount)) {
                'for_body: {
                    let idx: i32 = (unsafe {
                        let _pointer: *const HeapRecord = (unsafe { self.Ptr(i) }).cast_const();
                        self.ID(_pointer)
                    });
                    (unsafe {
                        let _source: *const ::libc::c_void =
                            ((&mut idx as *mut i32) as *const ::libc::c_void);
                        let _length: i32 = (::std::mem::size_of::<i32>() as i32);
                        Pipe::Put(&raw mut (*file), _source, _length)
                    });
                    (unsafe {
                        Pipe::Put(
                            &raw mut (*file),
                            ((unsafe { self.Ptr(i) }) as *const ::libc::c_void),
                            (::std::mem::size_of::<HeapRecord>() as i32),
                        )
                    });
                }
                i.postfix_inc();
            }
        }
        return ((true) as i32);
    }
}
impl TFixedIHeapClass {
    unsafe fn Load(&mut self, file: *mut Straw) -> i32 {
        let i: i32 = 0_i32;
        let idx: i32 = 0_i32;
        let ptr: *mut HeapRecord = std::ptr::null_mut();
        let a_count: i32 = 0_i32;
        if (((unsafe {
            let _source: *mut ::libc::c_void = ((&mut a_count as *mut i32) as *mut ::libc::c_void);
            let _slength: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _source, _slength)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return ((false) as i32);
        }
        if ((a_count) > (self.TotalCount)) {
            return ((false) as i32);
        }
        i = 0;
        'loop_: while ((i) < (a_count)) {
            'for_body: {
                if (((unsafe {
                    let _source: *mut ::libc::c_void =
                        ((&mut idx as *mut i32) as *mut ::libc::c_void);
                    let _slength: i32 = (::std::mem::size_of::<i32>() as i32);
                    Straw::Get(&raw mut (*file), _source, _slength)
                }) as usize)
                    != (::std::mem::size_of::<i32>()))
                {
                    return ((false) as i32);
                }
                ptr = ((unsafe {
                    FixedHeapClass::operator_index_12(
                        &raw mut (*(self as *mut TFixedIHeapClass)),
                        idx,
                    )
                }) as *mut HeapRecord);
                (*(unsafe { BooleanVectorClass::operator_index_7(&raw mut self.FreeFlag, idx) })) =
                    true;
                self.ActiveCount.postfix_inc();
                (unsafe {
                    let mut _object: *mut ::libc::c_void = (ptr as *mut ::libc::c_void);
                    DynamicVectorClass_void_ptr_::Add(&raw mut self.ActivePointers, &mut _object)
                });
                (unsafe {
                    Straw::Get(
                        &raw mut (*file),
                        (ptr as *mut ::libc::c_void),
                        (::std::mem::size_of::<HeapRecord>() as i32),
                    )
                });
                {
                    let __p: *mut HeapRecord = Box::leak(Box::new(<HeapRecord>::zero_init()));
                    {
                        let mut __tmp_1: NoInitClass = <NoInitClass>::default();
                        HeapRecord::construct_1(__p, &mut __tmp_1)
                    };
                    __p
                };
            }
            i.postfix_inc();
        }
        return ((true) as i32);
    }
}
impl TFixedIHeapClass {
    unsafe fn Code_Pointers(&mut self) {
        let i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < (self.ActiveCount)) {
            'for_body: {
                (unsafe { HeapRecord::Code_Pointers(&raw mut (*(unsafe { self.Ptr(i) }))) });
            }
            i.postfix_inc();
        }
    }
}
impl TFixedIHeapClass {
    unsafe fn Decode_Pointers(&mut self) {
        let i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < (self.ActiveCount)) {
            'for_body: {
                (unsafe { HeapRecord::Decode_Pointers(&raw mut (*(unsafe { self.Ptr(i) }))) });
            }
            i.postfix_inc();
        }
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
    unsafe fn Logical_ID_8(&self, pointer: *const ::libc::c_void) -> i32 {
        if !((pointer).is_null()) {
            {
                let index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe { FixedHeapClass::Count((self as *const FixedIHeapClass)) }))
                {
                    'for_body: {
                        if ((unsafe { self.Active_Ptr_11(index) }) == (pointer)) {
                            return (index);
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        return (-1_i32);
    }
    unsafe fn Logical_ID_9(&self, id: i32) -> i32 {
        return (unsafe {
            let _pointer: *const ::libc::c_void = (unsafe {
                FixedHeapClass::operator_index_13(
                    &raw const (*(self as *const FixedIHeapClass)),
                    id,
                )
            });
            self.Logical_ID_8(_pointer)
        });
    }
    unsafe fn Active_Ptr_10(&mut self, index: i32) -> *mut ::libc::c_void {
        return (*(unsafe {
            DynamicVectorClass_void_ptr_::operator_index_9(&raw mut self.ActivePointers, index)
        }));
    }
    unsafe fn Active_Ptr_11(&self, index: i32) -> *const ::libc::c_void {
        return (*(unsafe {
            DynamicVectorClass_void_ptr_::operator_index_10(&raw const self.ActivePointers, index)
        }))
        .cast_const();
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
unsafe impl FixedIHeapClass for TFixedIHeapClass {
    unsafe fn ID(&self, pointer: *const HeapRecord) -> i32 {
        return (unsafe { self.ID((pointer as *const ::libc::c_void)) });
    }
    unsafe fn Logical_ID_4(&self, pointer: *const HeapRecord) -> i32 {
        return (unsafe { self.Logical_ID_8((pointer as *const ::libc::c_void)) });
    }
    unsafe fn Logical_ID_5(&self, id: i32) -> i32 {
        return (unsafe { self.Logical_ID_9(id) });
    }
    unsafe fn Alloc(&mut self) -> *mut HeapRecord {
        return ((unsafe { self.Allocate() }) as *mut HeapRecord);
    }
    unsafe fn Free_7(&mut self, pointer: *mut HeapRecord) -> i32 {
        return (unsafe { self.Free((pointer as *mut ::libc::c_void)) });
    }
    unsafe fn Free_8(&mut self, pointer: *mut ::libc::c_void) -> i32 {
        return (unsafe { self.Free(pointer) });
    }
    unsafe fn Save(&self, file: *mut Pipe) -> i32 {
        (unsafe {
            let _source: *const ::libc::c_void =
                ((&self.ActiveCount as *const i32) as *const ::libc::c_void);
            let _length: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _source, _length)
        });
        {
            let i: i32 = 0;
            'loop_: while ((i) < (self.ActiveCount)) {
                'for_body: {
                    let idx: i32 = (unsafe {
                        let _pointer: *const HeapRecord = (unsafe { self.Ptr(i) }).cast_const();
                        self.ID(_pointer)
                    });
                    (unsafe {
                        let _source: *const ::libc::c_void =
                            ((&mut idx as *mut i32) as *const ::libc::c_void);
                        let _length: i32 = (::std::mem::size_of::<i32>() as i32);
                        Pipe::Put(&raw mut (*file), _source, _length)
                    });
                    (unsafe {
                        Pipe::Put(
                            &raw mut (*file),
                            ((unsafe { self.Ptr(i) }) as *const ::libc::c_void),
                            (::std::mem::size_of::<HeapRecord>() as i32),
                        )
                    });
                }
                i.postfix_inc();
            }
        }
        return ((true) as i32);
    }
    unsafe fn Load(&mut self, file: *mut Straw) -> i32 {
        let i: i32 = 0_i32;
        let idx: i32 = 0_i32;
        let ptr: *mut HeapRecord = std::ptr::null_mut();
        let a_count: i32 = 0_i32;
        if (((unsafe {
            let _source: *mut ::libc::c_void = ((&mut a_count as *mut i32) as *mut ::libc::c_void);
            let _slength: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _source, _slength)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return ((false) as i32);
        }
        if ((a_count) > (self.TotalCount)) {
            return ((false) as i32);
        }
        i = 0;
        'loop_: while ((i) < (a_count)) {
            'for_body: {
                if (((unsafe {
                    let _source: *mut ::libc::c_void =
                        ((&mut idx as *mut i32) as *mut ::libc::c_void);
                    let _slength: i32 = (::std::mem::size_of::<i32>() as i32);
                    Straw::Get(&raw mut (*file), _source, _slength)
                }) as usize)
                    != (::std::mem::size_of::<i32>()))
                {
                    return ((false) as i32);
                }
                ptr = ((unsafe {
                    FixedHeapClass::operator_index_12(
                        &raw mut (*(self as *mut TFixedIHeapClass)),
                        idx,
                    )
                }) as *mut HeapRecord);
                (*(unsafe { BooleanVectorClass::operator_index_7(&raw mut self.FreeFlag, idx) })) =
                    true;
                self.ActiveCount.postfix_inc();
                (unsafe {
                    let mut _object: *mut ::libc::c_void = (ptr as *mut ::libc::c_void);
                    DynamicVectorClass_void_ptr_::Add(&raw mut self.ActivePointers, &mut _object)
                });
                (unsafe {
                    Straw::Get(
                        &raw mut (*file),
                        (ptr as *mut ::libc::c_void),
                        (::std::mem::size_of::<HeapRecord>() as i32),
                    )
                });
                {
                    let __p: *mut HeapRecord = Box::leak(Box::new(<HeapRecord>::zero_init()));
                    {
                        let mut __tmp_0: NoInitClass = <NoInitClass>::default();
                        HeapRecord::construct_1(__p, &mut __tmp_0)
                    };
                    __p
                };
            }
            i.postfix_inc();
        }
        return ((true) as i32);
    }
    unsafe fn Code_Pointers(&mut self) {
        let i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < (self.ActiveCount)) {
            'for_body: {
                (unsafe { HeapRecord::Code_Pointers(&raw mut (*(unsafe { self.Ptr(i) }))) });
            }
            i.postfix_inc();
        }
    }
    unsafe fn Decode_Pointers(&mut self) {
        let i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < (self.ActiveCount)) {
            'for_body: {
                (unsafe { HeapRecord::Decode_Pointers(&raw mut (*(unsafe { self.Ptr(i) }))) });
            }
            i.postfix_inc();
        }
    }
    unsafe fn Ptr(&self, index: i32) -> *mut HeapRecord {
        return ((*(unsafe {
            DynamicVectorClass_void_ptr_::operator_index_10(&raw const self.ActivePointers, index)
        })) as *mut HeapRecord);
    }
    unsafe fn Raw_Ptr(&mut self, index: i32) -> *mut HeapRecord {
        return if (((index) >= (0))
            && ((index) < (unsafe { FixedHeapClass::Length((self as *mut TFixedIHeapClass)) })))
        {
            ((unsafe {
                FixedHeapClass::operator_index_12(
                    &raw mut (*(self as *mut TFixedIHeapClass)),
                    index,
                )
            }) as *mut HeapRecord)
        } else {
            std::ptr::null_mut()
        };
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
