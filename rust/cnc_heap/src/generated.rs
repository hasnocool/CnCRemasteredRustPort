use std::ffi::{c_char, c_void};
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for BooleanVectorClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BooleanVectorClass = std::mem::zeroed();
                BooleanVectorClass::construct(&raw mut __v, 0_u32);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_void_ptr_ {
    Pointers: [*mut c_void; 1024],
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
    pub unsafe fn Add(this: *mut Self, object: *const *mut c_void) -> i32 {
        if (((*this).ActiveCount) >= (1024)) {
            return ((false) as i32);
        }
        (*this).Pointers[((*this).ActiveCount.postfix_inc()) as usize] = (*object);
        return ((true) as i32);
    }
    pub unsafe fn Delete_6(this: *mut Self, object: *const *mut c_void) -> i32 {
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
    pub unsafe fn operator_index_9(this: *mut Self, mut index: i32) -> *mut *mut c_void {
        return &mut ((*this).Pointers[(index) as usize]);
    }
    pub unsafe fn operator_index_10(
        this: *const Self,
        mut index: i32,
    ) -> *const *mut c_void {
        return &((*this).Pointers[(index) as usize]);
    }
}
impl Default for DynamicVectorClass_void_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_void_ptr_ =
                    std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {
    pub Dummy: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Pipe {
    pub Buffer: [u8; 65536],
    pub Length: i32,
}
impl Pipe {
    pub unsafe fn Put(this: *mut Self, mut source: *const c_void, mut length: i32) -> i32 {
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
impl Default for Pipe {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Pipe = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Straw {
    pub Buffer: [u8; 65536],
    pub Offset: i32,
    pub Length: i32,
}
impl Straw {
    pub unsafe fn Get(this: *mut Self, mut source: *mut c_void, mut slength: i32) -> i32 {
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
impl Default for Straw {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Straw = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HeapRecord {
    pub Bytes: [u8; 16],
}
impl HeapRecord {
    pub unsafe fn construct_1(_this: *mut Self, _a0: *const NoInitClass) {}
    pub unsafe fn Code_Pointers(this: *mut Self) {}
    pub unsafe fn Decode_Pointers(this: *mut Self) {}
}
impl Default for HeapRecord {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapRecord = std::mem::zeroed();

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

pub struct FixedHeapClass {
    /// Packed bitfields: IsAllocated bits 0..1.
    Bits: u32,
    Size: i32,
    TotalCount: i32,
    ActiveCount: i32,
    Buffer: *mut c_void,
    FreeFlag: BooleanVectorClass,
}
impl FixedHeapClass {
    #[inline]
    pub fn get_IsAllocated(&self) -> u32 {
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAllocated(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl FixedHeapClass {
pub unsafe fn construct(this: *mut Self, mut size: i32) {
        (*this).set_IsAllocated((false as u32));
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
pub unsafe fn operator_index_12(this: *mut Self, mut index: i32) -> *mut c_void {
        return (((*this).Buffer as *mut c_char).offset(((index) * ((*this).Size)) as isize)
            as *mut c_void);
    }
pub unsafe fn operator_index_13(this: *const Self, mut index: i32) -> *const c_void {
        return (((*this).Buffer as *mut c_char).offset(((index) * ((*this).Size)) as isize)
            as *const c_void);
    }
pub unsafe fn Set_Heap(&mut self, count: i32, mut buffer: *mut c_void) -> i32 {
        (unsafe { self.Clear() });
        if !(self.Size != 0) {
            return ((false) as i32);
        }
        if !(count != 0) {
            return ((true) as i32);
        }
        if ((unsafe { BooleanVectorClass::Resize(&raw mut self.FreeFlag, (count as u32)) }) != 0) {
            if !(!(buffer).is_null()) {
                buffer = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(((count) * (self.Size)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
                if !(!(buffer).is_null()) {
                    (unsafe { BooleanVectorClass::Clear(&raw mut self.FreeFlag) });
                    return ((false) as i32);
                }
                self.set_IsAllocated( (true as u32));
            }
            self.Buffer = buffer;
            self.TotalCount = count;
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Allocate(&mut self) -> *mut c_void {
        if ((self.ActiveCount) < (self.TotalCount)) {
            let mut index: i32 = (unsafe { BooleanVectorClass::First_False(&raw const self.FreeFlag) });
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
pub unsafe fn Free(&mut self, pointer: *mut c_void) -> i32 {
        if (!(pointer).is_null()) && (self.ActiveCount != 0) {
            let mut index: i32 = (unsafe { self.ID((pointer).cast_const()) });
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
pub unsafe fn ID(&self, pointer: *const c_void) -> i32 {
        if (!(pointer).is_null()) && (self.Size != 0) {
            return ((((((pointer as *mut c_char) as usize
                - (self.Buffer as *mut c_char) as usize)
                / ::std::mem::size_of::<c_char>()) as i64)
                / (self.Size as i64)) as i32);
        }
        return (-1_i32);
    }
pub unsafe fn Clear(&mut self) {
        if (!(self.Buffer).is_null()) && (self.get_IsAllocated() != 0) {
            {
                let mut __p = self.Buffer;
                if !__p.is_null() {
                    let __n = ((self.TotalCount * self.Size) as usize);
                    ::std::mem::drop(::std::vec::Vec::from_raw_parts(
                        __p as *mut c_char,
                        __n,
                        __n,
                    ))
                }
            };
        }
        self.Buffer = std::ptr::null_mut();
        self.set_IsAllocated( (false as u32));
        self.ActiveCount = 0;
        self.TotalCount = 0;
        (unsafe { BooleanVectorClass::Clear(&raw mut self.FreeFlag) });
    }
pub unsafe fn Free_All(&mut self) -> i32 {
        self.ActiveCount = 0;
        (unsafe { BooleanVectorClass::Reset(&raw mut self.FreeFlag) });
        return ((true) as i32);
    }
}
#[repr(C)]

pub struct FixedIHeapClass {
    Bits: u32,
    Size: i32,
    TotalCount: i32,
    ActiveCount: i32,
    Buffer: *mut c_void,
    FreeFlag: BooleanVectorClass,

    pub ActivePointers: DynamicVectorClass_void_ptr_,
}
impl FixedIHeapClass {
    /// The flattened base. cpp2rust emits the base fields inline in the
    /// derived struct, in shipped order, so the leading prefix is the base.
    fn base(this: &mut Self) -> &mut FixedHeapClass {
        unsafe { &mut *((this as *mut Self) as *mut FixedHeapClass) }
    }
pub unsafe fn construct(this: *mut Self, mut size: i32) {
        FixedHeapClass::construct(this as *mut FixedHeapClass, size);
        (&raw mut (*this).ActivePointers)
            .write(DynamicVectorClass_void_ptr_::default());
    }

pub unsafe fn Logical_ID_8(&self, pointer: *const c_void) -> i32 {
        if !((pointer).is_null()) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe { FixedHeapClass::Count((self as *const FixedIHeapClass as *const FixedHeapClass)) }))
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
pub unsafe fn Set_Heap(&mut self, count: i32, mut buffer: *mut c_void) -> i32 {
        (unsafe { Self::base(self).Clear() });
        if ((unsafe { Self::base(self).Set_Heap(count, buffer) }) != 0) {
            (unsafe {
                DynamicVectorClass_void_ptr_::Resize(&raw mut self.ActivePointers, (count as u32))
            });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Allocate(&mut self) -> *mut c_void {
        let mut ptr: *mut c_void = (unsafe { Self::base(self).Allocate() });
        if !(ptr).is_null() {
            (unsafe { DynamicVectorClass_void_ptr_::Add(&raw mut self.ActivePointers, &ptr) });
            {
                let mut byte_0 = ptr as *mut u8;
                for offset in 0..(self.Size as usize) {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                ptr
            };
        }
        return (ptr);
    }
pub unsafe fn Clear(&mut self) {
        (unsafe { Self::base(self).Clear() });
        (unsafe { DynamicVectorClass_void_ptr_::Clear(&raw mut self.ActivePointers) });
    }
pub unsafe fn Free(&mut self, pointer: *mut c_void) -> i32 {
        if ((unsafe { Self::base(self).Free(pointer) }) != 0) {
            (unsafe {
                DynamicVectorClass_void_ptr_::Delete_6(&raw mut self.ActivePointers, &pointer)
            });
        }
        return ((false) as i32);
    }
pub unsafe fn Free_All(&mut self) -> i32 {
        (unsafe { DynamicVectorClass_void_ptr_::Delete_All(&raw mut self.ActivePointers) });
        return (unsafe { Self::base(self).Free_All() });
    }
pub unsafe fn Logical_ID_9(&self, id: i32) -> i32 {
        return (unsafe {
            let _pointer: *const c_void = (unsafe {
                FixedHeapClass::operator_index_13(
                    (self as *const FixedIHeapClass as *const FixedHeapClass),
                    id,
                )
            });
            self.Logical_ID_8(_pointer)
        });
    }
pub unsafe fn Active_Ptr_10(&mut self, mut index: i32) -> *mut c_void {
        return (*(unsafe {
            DynamicVectorClass_void_ptr_::operator_index_9(&raw mut self.ActivePointers, index)
        }));
    }
pub unsafe fn Active_Ptr_11(&self, mut index: i32) -> *const c_void {
        return (*(unsafe {
            DynamicVectorClass_void_ptr_::operator_index_10(&raw const self.ActivePointers, index)
        }))
        .cast_const();
    }
}
#[repr(C)]

pub struct TFixedIHeapClass {
    Bits: u32,
    Size: i32,
    TotalCount: i32,
    ActiveCount: i32,
    Buffer: *mut c_void,
    FreeFlag: BooleanVectorClass,

    pub ActivePointers: DynamicVectorClass_void_ptr_,
}

impl TFixedIHeapClass {
    /// The flattened base. The struct's leading prefix is `FixedIHeapClass`.
    fn base(this: &mut Self) -> &mut FixedIHeapClass {
        unsafe { &mut *((this as *mut Self) as *mut FixedIHeapClass) }
    }
pub unsafe fn construct(this: *mut Self) {
        FixedIHeapClass::construct(
            this as *mut FixedIHeapClass,
            (::std::mem::size_of::<HeapRecord>()) as i32,
        );
    }
pub unsafe fn Save(&self, file: *mut Pipe) -> i32 {
        (unsafe {
            let _source: *const c_void =
                ((&self.ActiveCount as *const i32) as *const c_void);
            let _length: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _source, _length)
        });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (self.ActiveCount)) {
                'for_body: {
                    let mut idx: i32 = (unsafe {
                        let _pointer: *const HeapRecord = (unsafe { self.Ptr(i) }).cast_const();
                        self.ID(_pointer)
                    });
                    (unsafe {
                        let _source: *const c_void =
                            ((&mut idx as *mut i32) as *const c_void);
                        let _length: i32 = (::std::mem::size_of::<i32>() as i32);
                        Pipe::Put(&raw mut (*file), _source, _length)
                    });
                    (unsafe {
                        Pipe::Put(
                            &raw mut (*file),
                            ((unsafe { self.Ptr(i) }) as *const c_void),
                            (::std::mem::size_of::<HeapRecord>() as i32),
                        )
                    });
                }
                i.postfix_inc();
            }
        }
        return ((true) as i32);
    }
pub unsafe fn Load(&mut self, file: *mut Straw) -> i32 {
        let mut i: i32 = 0_i32;
        let mut idx: i32 = 0_i32;
        let mut ptr: *mut HeapRecord = std::ptr::null_mut();
        let mut a_count: i32 = 0_i32;
        if (((unsafe {
            let _source: *mut c_void = ((&mut a_count as *mut i32) as *mut c_void);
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
                    let _source: *mut c_void =
                        ((&mut idx as *mut i32) as *mut c_void);
                    let _slength: i32 = (::std::mem::size_of::<i32>() as i32);
                    Straw::Get(&raw mut (*file), _source, _slength)
                }) as usize)
                    != (::std::mem::size_of::<i32>()))
                {
                    return ((false) as i32);
                }
                ptr = ((unsafe {
                    FixedHeapClass::operator_index_12(
                        Self::base(self) as *mut FixedIHeapClass as *mut FixedHeapClass,
                        idx,
                    )
                }) as *mut HeapRecord);
                (*(unsafe { BooleanVectorClass::operator_index_7(&raw mut self.FreeFlag, idx) })) =
                    true;
                self.ActiveCount.postfix_inc();
                (unsafe {
                    let mut _object: *mut c_void = (ptr as *mut c_void);
                    DynamicVectorClass_void_ptr_::Add(&raw mut self.ActivePointers, &mut _object)
                });
                (unsafe {
                    Straw::Get(
                        &raw mut (*file),
                        (ptr as *mut c_void),
                        (::std::mem::size_of::<HeapRecord>() as i32),
                    )
                });
                {
                    let mut __tmp_0: NoInitClass = <NoInitClass>::default();
                    HeapRecord::construct_1(ptr, &mut __tmp_0);
                };
            }
            i.postfix_inc();
        }
        return ((true) as i32);
    }
pub unsafe fn Code_Pointers(&mut self) {
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < (self.ActiveCount)) {
            'for_body: {
                (unsafe { HeapRecord::Code_Pointers(&raw mut (*(unsafe { self.Ptr(i) }))) });
            }
            i.postfix_inc();
        }
    }
pub unsafe fn Decode_Pointers(&mut self) {
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < (self.ActiveCount)) {
            'for_body: {
                (unsafe { HeapRecord::Decode_Pointers(&raw mut (*(unsafe { self.Ptr(i) }))) });
            }
            i.postfix_inc();
        }
    }
pub unsafe fn ID(&self, pointer: *const HeapRecord) -> i32 {
        return (unsafe {
            FixedHeapClass::ID(
                &*((self as *const TFixedIHeapClass) as *const FixedHeapClass),
                pointer as *const c_void,
            )
        });
    }
pub unsafe fn Logical_ID_4(&self, pointer: *const HeapRecord) -> i32 {
        return (unsafe {
            FixedIHeapClass::Logical_ID_8(
                &*((self as *const TFixedIHeapClass) as *const FixedIHeapClass),
                pointer as *const c_void,
            )
        });
    }
pub unsafe fn Logical_ID_5(&self, id: i32) -> i32 {
        return (unsafe {
            FixedIHeapClass::Logical_ID_9(
                &*((self as *const TFixedIHeapClass) as *const FixedIHeapClass),
                id,
            )
        });
    }
pub unsafe fn Alloc(&mut self) -> *mut HeapRecord {
        return (FixedIHeapClass::Allocate(Self::base(self)) as *mut HeapRecord);
    }
pub unsafe fn Free_7(&mut self, pointer: *mut HeapRecord) -> i32 {
        return (FixedIHeapClass::Free(Self::base(self), pointer as *mut c_void));
    }
pub unsafe fn Free_8(&mut self, pointer: *mut c_void) -> i32 {
        return (FixedIHeapClass::Free(Self::base(self), pointer));
    }
pub unsafe fn Ptr(&self, mut index: i32) -> *mut HeapRecord {
        return ((*(unsafe {
            DynamicVectorClass_void_ptr_::operator_index_10(&raw const self.ActivePointers, index)
        })) as *mut HeapRecord);
    }
pub unsafe fn Raw_Ptr(&mut self, mut index: i32) -> *mut HeapRecord {
        return if (((index) >= (0))
            && ((index) < (unsafe { FixedHeapClass::Length(Self::base(self) as *mut FixedIHeapClass as *const FixedHeapClass) })))
        {
            ((unsafe {
                FixedHeapClass::operator_index_12(
                    Self::base(self) as *mut FixedIHeapClass as *mut FixedHeapClass,
                    index,
                )
            }) as *mut HeapRecord)
        } else {
            std::ptr::null_mut()
        };
    }
}

impl FixedHeapClass {
    /// `~FixedHeapClass` (`HEAP.CPP:141-144`): `Clear()`.
    pub unsafe fn destroy(this: *mut Self) {
        FixedHeapClass::Clear(&mut *this);
    }
}

impl TFixedIHeapClass {
    /// The shipped derived destructors are empty; the base one is `Clear()`.
    pub unsafe fn destroy(this: *mut Self) {
        FixedHeapClass::Clear(&mut *(this as *mut FixedHeapClass));
    }
}

pub unsafe fn __cpp2rust_init_globals() {}
