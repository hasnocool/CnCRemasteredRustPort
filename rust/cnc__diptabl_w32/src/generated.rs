use std::ffi::{c_char};
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Common_SyncCell<T>(T);
impl<T> std::ops::Deref for Common_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Common_SyncCell<T> {}
unsafe impl<T> Send for Common_SyncCell<T> {}

unsafe fn __static_init_Common_0() -> Common_SyncCell<[c_char; 16]> {
    Common_SyncCell(unsafe { 
        [
            (' ' as c_char),
            ('e' as c_char),
            ('t' as c_char),
            ('a' as c_char),
            ('i' as c_char),
            ('n' as c_char),
            ('o' as c_char),
            ('s' as c_char),
            ('r' as c_char),
            ('l' as c_char),
            ('h' as c_char),
            ('c' as c_char),
            ('d' as c_char),
            ('u' as c_char),
            ('p' as c_char),
            ('m' as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Common: std::sync::OnceLock<Common_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Common_get() -> &'static [c_char; 16] {
    &Common.get_or_init(|| unsafe { __static_init_Common_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Common_get_mut() -> &'static mut [c_char; 16] {
    let cell = Common.get_or_init(|| unsafe { __static_init_Common_0() });
    &mut (*(cell as *const Common_SyncCell<[c_char; 16]> as *mut Common_SyncCell<[c_char; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Dipthong_SyncCell<T>(T);
impl<T> std::ops::Deref for Dipthong_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Dipthong_SyncCell<T> {}
unsafe impl<T> Send for Dipthong_SyncCell<T> {}

unsafe fn __static_init_Dipthong_1() -> Dipthong_SyncCell<[[c_char; 8]; 16]> {
    Dipthong_SyncCell(unsafe { 
        [
            [
                ('t' as c_char),
                ('a' as c_char),
                ('s' as c_char),
                ('i' as c_char),
                ('o' as c_char),
                (' ' as c_char),
                ('w' as c_char),
                ('b' as c_char),
            ],
            [
                (' ' as c_char),
                ('r' as c_char),
                ('n' as c_char),
                ('s' as c_char),
                ('d' as c_char),
                ('a' as c_char),
                ('l' as c_char),
                ('m' as c_char),
            ],
            [
                ('h' as c_char),
                (' ' as c_char),
                ('i' as c_char),
                ('e' as c_char),
                ('o' as c_char),
                ('r' as c_char),
                ('a' as c_char),
                ('s' as c_char),
            ],
            [
                ('n' as c_char),
                ('r' as c_char),
                ('t' as c_char),
                ('l' as c_char),
                ('c' as c_char),
                (' ' as c_char),
                ('s' as c_char),
                ('y' as c_char),
            ],
            [
                ('n' as c_char),
                ('s' as c_char),
                ('t' as c_char),
                ('c' as c_char),
                ('l' as c_char),
                ('o' as c_char),
                ('e' as c_char),
                ('r' as c_char),
            ],
            [
                (' ' as c_char),
                ('d' as c_char),
                ('t' as c_char),
                ('g' as c_char),
                ('e' as c_char),
                ('s' as c_char),
                ('i' as c_char),
                ('o' as c_char),
            ],
            [
                ('n' as c_char),
                ('r' as c_char),
                (' ' as c_char),
                ('u' as c_char),
                ('f' as c_char),
                ('m' as c_char),
                ('s' as c_char),
                ('w' as c_char),
            ],
            [
                (' ' as c_char),
                ('t' as c_char),
                ('e' as c_char),
                ('p' as c_char),
                ('.' as c_char),
                ('i' as c_char),
                ('c' as c_char),
                ('a' as c_char),
            ],
            [
                ('e' as c_char),
                (' ' as c_char),
                ('o' as c_char),
                ('i' as c_char),
                ('a' as c_char),
                ('d' as c_char),
                ('u' as c_char),
                ('r' as c_char),
            ],
            [
                (' ' as c_char),
                ('l' as c_char),
                ('a' as c_char),
                ('e' as c_char),
                ('i' as c_char),
                ('y' as c_char),
                ('o' as c_char),
                ('d' as c_char),
            ],
            [
                ('e' as c_char),
                ('i' as c_char),
                ('a' as c_char),
                (' ' as c_char),
                ('o' as c_char),
                ('t' as c_char),
                ('r' as c_char),
                ('u' as c_char),
            ],
            [
                ('e' as c_char),
                ('t' as c_char),
                ('o' as c_char),
                ('a' as c_char),
                ('k' as c_char),
                ('h' as c_char),
                ('l' as c_char),
                ('r' as c_char),
            ],
            [
                (' ' as c_char),
                ('e' as c_char),
                ('i' as c_char),
                ('u' as c_char),
                (',' as c_char),
                ('.' as c_char),
                ('o' as c_char),
                ('a' as c_char),
            ],
            [
                ('n' as c_char),
                ('s' as c_char),
                ('r' as c_char),
                ('c' as c_char),
                ('t' as c_char),
                ('l' as c_char),
                ('a' as c_char),
                ('i' as c_char),
            ],
            [
                ('l' as c_char),
                ('e' as c_char),
                ('o' as c_char),
                ('i' as c_char),
                ('r' as c_char),
                ('a' as c_char),
                ('t' as c_char),
                ('p' as c_char),
            ],
            [
                ('e' as c_char),
                ('a' as c_char),
                ('o' as c_char),
                ('i' as c_char),
                ('p' as c_char),
                (' ' as c_char),
                ('b' as c_char),
                ('m' as c_char),
            ],
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Dipthong: std::sync::OnceLock<Dipthong_SyncCell<[[c_char; 8]; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Dipthong_get() -> &'static [[c_char; 8]; 16] {
    &Dipthong.get_or_init(|| unsafe { __static_init_Dipthong_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Dipthong_get_mut() -> &'static mut [[c_char; 8]; 16] {
    let cell = Dipthong.get_or_init(|| unsafe { __static_init_Dipthong_1() });
    &mut (*(cell as *const Dipthong_SyncCell<[[c_char; 8]; 16]> as *mut Dipthong_SyncCell<[[c_char; 8]; 16]>)).0
}
pub unsafe fn __cpp2rust_init_globals() {
    *Common_get();
    *Dipthong_get();
}
