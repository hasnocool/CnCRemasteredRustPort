use std::ffi::{c_char, c_void};
#[repr(C)]
#[derive(Clone)]
pub struct FixedIHeapClass {
    Slots: [*mut c_void; 64],
    Count: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {
    pub Dummy: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCPtrObject {
    pub ID: i32,
    pub NameBuf: [c_char; 64],
}
impl CCPtrObject {
    pub unsafe fn Name(this: *const Self) -> *const c_char {
        return (*this).NameBuf.as_ptr();
    }
}
impl Default for CCPtrObject {
    fn default() -> Self {
        unsafe {
            CCPtrObject {
                ID: 0_i32,
                NameBuf: [(0 as c_char); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
            (!((*Heap_0_get_mut()).is_null()))
                && (((*this).ID)
                    < (unsafe {
                        FixedIHeapClass::Length(
                            &raw const (*(*Heap_0_get_mut())
                                .cast_const()),
                        )
                    }))
        );
        return ((unsafe {
            FixedIHeapClass::operator_index(
                &raw const (*(*Heap_0_get_mut())),
                (*this).ID,
            )
        }) as *mut CCPtrObject);
    }
    pub unsafe fn operator_deref(this: *const Self) -> *mut CCPtrObject {
        assert!(
            (!((*Heap_0_get_mut()).is_null()))
                && (((*this).ID)
                    < (unsafe {
                        FixedIHeapClass::Length(
                            &raw const (*(*Heap_0_get_mut())
                                .cast_const()),
                        )
                    }))
        );
        return &mut (*((unsafe {
            FixedIHeapClass::operator_index(
                &raw const (*(*Heap_0_get_mut())),
                (*this).ID,
            )
        }) as *mut CCPtrObject));
    }
    pub unsafe fn operator_arrow(this: *const Self) -> *mut CCPtrObject {
        if (((*this).ID) == (-1_i32)) {
            return std::ptr::null_mut();
        }
        assert!(
            (!((*Heap_0_get_mut()).is_null()))
                && (((*this).ID)
                    < (unsafe {
                        FixedIHeapClass::Length(
                            &raw const (*(*Heap_0_get_mut())
                                .cast_const()),
                        )
                    }))
        );
        return ((unsafe {
            FixedIHeapClass::operator_index(
                &raw const (*(*Heap_0_get_mut())),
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
        (*Heap_0_get_mut()) = heap;
    }
}
impl Default for CCPtr {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCPtr = CCPtr { ID: -1 }; // the shipped `CCPtr(void) : ID(-1)`
                
                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Heap_0_SyncCell<T>(T);
impl<T> std::ops::Deref for Heap_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Heap_0_SyncCell<T> {}
unsafe impl<T> Send for Heap_0_SyncCell<T> {}

unsafe fn __static_init_Heap_0() -> Heap_0_SyncCell<*mut FixedIHeapClass> {
    Heap_0_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static Heap_0: std::sync::OnceLock<Heap_0_SyncCell<*mut FixedIHeapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Heap_0_get() -> &'static *mut FixedIHeapClass {
    &Heap_0.get_or_init(|| unsafe { __static_init_Heap_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Heap_0_get_mut() -> &'static mut *mut FixedIHeapClass {
    let cell = Heap_0.get_or_init(|| unsafe { __static_init_Heap_0() });
    &mut (*(cell as *const Heap_0_SyncCell<*mut FixedIHeapClass> as *mut Heap_0_SyncCell<*mut FixedIHeapClass>)).0
}
pub unsafe fn __cpp2rust_init_globals() {
    *Heap_0_get();
}


// ---------------------------------------------------------------------------
// The heap and the unit's one comparison, re-emitted here because the
// normaliser strips the runtime trait impls that carried them.
// ---------------------------------------------------------------------------

impl FixedIHeapClass {
    /// `FixedIHeapClass::Length` -- the shipped bound on every handle.
    pub unsafe fn Length(this: *const Self) -> i32 {
        (*this).Count
    }

    /// `FixedIHeapClass::operator []` -- the shipped slot lookup.
    pub unsafe fn operator_index(this: *const Self, index: i32) -> *mut c_void {
        if index < 0 || (index as usize) >= 64 {
            return std::ptr::null_mut();
        }
        (*this).Slots[index as usize]
    }

    /// `FixedIHeapClass::Set`, the harness-side fill (the stub's `Set`).
    pub unsafe fn Set(this: *mut Self, index: i32, object: *mut c_void) {
        if index < 0 || (index as usize) >= 64 {
            return;
        }
        (*this).Slots[index as usize] = object;
        if (*this).Count < index + 1 {
            (*this).Count = index + 1;
        }
    }

    /// `FixedIHeapClass::Reset`, the harness-side clear (the stub's `Reset`).
    pub unsafe fn Reset(this: *mut Self) {
        (*this).Count = 0;
        for slot in (*this).Slots.iter_mut() {
            *slot = std::ptr::null_mut();
        }
    }
}

impl CCPtr {
    /// `CCPtr<T>::operator >` -- the shipped body (`CCPTR.CPP:107-111`):
    ///
    /// ```text
    /// return (stricmp((*this)->Name(), rvalue->Name()) > 0);
    /// ```
    ///
    /// `(*this)` is the pointer conversion and `->Name()` is the object's name;
    /// both go through `operator_arrow`, which resolves the ID through the heap
    /// and applies the shipped `Length()` bound. `stricmp` is the same
    /// `cnc_strcasecmp` the C++ side calls, so the harness compares two
    /// callers of one function rather than two implementations of it.
    pub unsafe fn operator_gt(this: *const Self, rvalue: *const CCPtr) -> bool {
        return (cnc_strcasecmp(
            CCPtrObject::Name(CCPtr::to_pmutCCPtrObject(this)),
            CCPtrObject::Name(CCPtr::to_pmutCCPtrObject(rvalue)),
        ) > (0));
    }
}
