const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Error_9_SyncCell<T>(T);
impl<T> std::ops::Deref for Error_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Error_9_SyncCell<T> {}
unsafe impl<T> Send for Error_9_SyncCell<T> {}

unsafe fn __static_init_Error_9() -> Error_9_SyncCell<i32> {
    Error_9_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Error_9: std::sync::OnceLock<Error_9_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Error_9_get() -> &'static i32 {
    &Error_9.get_or_init(|| unsafe { __static_init_Error_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Error_9_get_mut() -> &'static mut i32 {
    let cell = Error_9.get_or_init(|| unsafe { __static_init_Error_9() });
    &mut (*(cell as *const Error_9_SyncCell<i32> as *mut Error_9_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Carry_10_SyncCell<T>(T);
impl<T> std::ops::Deref for Carry_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Carry_10_SyncCell<T> {}
unsafe impl<T> Send for Carry_10_SyncCell<T> {}

unsafe fn __static_init_Carry_10() -> Carry_10_SyncCell<bool> {
    Carry_10_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static Carry_10: std::sync::OnceLock<Carry_10_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Carry_10_get() -> &'static bool {
    &Carry_10.get_or_init(|| unsafe { __static_init_Carry_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Carry_10_get_mut() -> &'static mut bool {
    let cell = Carry_10.get_or_init(|| unsafe { __static_init_Carry_10() });
    &mut (*(cell as *const Carry_10_SyncCell<bool> as *mut Carry_10_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Borrow_11_SyncCell<T>(T);
impl<T> std::ops::Deref for Borrow_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Borrow_11_SyncCell<T> {}
unsafe impl<T> Send for Borrow_11_SyncCell<T> {}

unsafe fn __static_init_Borrow_11() -> Borrow_11_SyncCell<bool> {
    Borrow_11_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static Borrow_11: std::sync::OnceLock<Borrow_11_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Borrow_11_get() -> &'static bool {
    &Borrow_11.get_or_init(|| unsafe { __static_init_Borrow_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Borrow_11_get_mut() -> &'static mut bool {
    let cell = Borrow_11.get_or_init(|| unsafe { __static_init_Borrow_11() });
    &mut (*(cell as *const Borrow_11_SyncCell<bool> as *mut Borrow_11_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Remainder_12_SyncCell<T>(T);
impl<T> std::ops::Deref for Remainder_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Remainder_12_SyncCell<T> {}
unsafe impl<T> Send for Remainder_12_SyncCell<T> {}

unsafe fn __static_init_Remainder_12() -> Remainder_12_SyncCell<Int_64_> {
    Remainder_12_SyncCell(unsafe {
    {
        let mut __v: Int_64_ = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Remainder_12: std::sync::OnceLock<Remainder_12_SyncCell<Int_64_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Remainder_12_get() -> &'static Int_64_ {
    &Remainder_12.get_or_init(|| unsafe { __static_init_Remainder_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Remainder_12_get_mut() -> &'static mut Int_64_ {
    let cell = Remainder_12.get_or_init(|| unsafe { __static_init_Remainder_12() });
    &mut (*(cell as *const Remainder_12_SyncCell<Int_64_> as *mut Remainder_12_SyncCell<Int_64_>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Int_64_ {
    reg: [u32; 64],
}
impl Default for Int_64_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Int_64_ = std::mem::zeroed();

                __v
            }
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    *Error_9_get();
    *Carry_10_get();
    *Borrow_11_get();
    *Remainder_12_get();
}
