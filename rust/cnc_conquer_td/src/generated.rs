use std::ffi::{c_char, c_void};
pub type anon_0 = u32;
pub const anon_0_WINDOWX: anon_0 = 0;
pub const anon_0_WINDOWY: anon_0 = 1;
pub const anon_0_WINDOWWIDTH: anon_0 = 2;
pub const anon_0_WINDOWHEIGHT: anon_0 = 3;
pub type anon_1 = u32;
pub const anon_1_NET_QUERY_GAME: anon_1 = 0;
pub const anon_1_NET_SIGN_OFF: anon_1 = 10;
pub const anon_1_NET_MESSAGE: anon_1 = 12;
pub unsafe fn stricmp_2(mut a: *const c_char, mut b: *const c_char) -> i32 {
    if (!(!(a).is_null())) || (!(!(b).is_null())) {
        return if ((a) == (b)) {
            0
        } else {
            (if !(a).is_null() { 1 } else { -1_i32 })
        };
    }
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { cnc_tolower((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { cnc_tolower((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((unsafe { cnc_tolower((((*a) as u8) as i32)) })
        - (unsafe { cnc_tolower((((*b) as u8) as i32)) }));
}
pub unsafe fn _makepath_4(
    mut buf: *mut c_char,
    mut drive: *const c_char,
    mut dir: *const c_char,
    mut name: *const c_char,
    mut ext: *const c_char,
) {
    (*buf.offset((0) as isize)) = ('\0' as c_char);
    if !(name).is_null() {
        (unsafe { cnc_strcat(buf, name) });
    }
    if !(ext).is_null() {
        (unsafe { cnc_strcat(buf, ext) });
    }
}
pub type anon_6 = u32;
pub const anon_6_WWKEY_SHIFT_BIT: anon_6 = 256;
pub const anon_6_WWKEY_CTRL_BIT: anon_6 = 512;
pub const anon_6_WWKEY_ALT_BIT: anon_6 = 1024;
pub const anon_6_WWKEY_RLS_BIT: anon_6 = 2048;
pub const anon_6_WWKEY_VK_BIT: anon_6 = 4096;
pub const anon_6_WWKEY_DBL_BIT: anon_6 = 8192;
pub const anon_6_WWKEY_BTN_BIT: anon_6 = 32768;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_NONE_7_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_NONE_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_NONE_7_SyncCell<T> {}
unsafe impl<T> Send for KN_NONE_7_SyncCell<T> {}

unsafe fn __static_init_KN_NONE_7() -> KN_NONE_7_SyncCell<i32> {
    KN_NONE_7_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static KN_NONE_7: std::sync::OnceLock<KN_NONE_7_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_NONE_7_get() -> &'static i32 {
    &KN_NONE_7.get_or_init(|| unsafe { __static_init_KN_NONE_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_NONE_7_get_mut() -> &'static mut i32 {
    let cell = KN_NONE_7.get_or_init(|| unsafe { __static_init_KN_NONE_7() });
    &mut (*(cell as *const KN_NONE_7_SyncCell<i32> as *mut KN_NONE_7_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_0_8_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_0_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_0_8_SyncCell<T> {}
unsafe impl<T> Send for KN_0_8_SyncCell<T> {}

unsafe fn __static_init_KN_0_8() -> KN_0_8_SyncCell<i32> {
    KN_0_8_SyncCell(unsafe {  (('0' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_0_8: std::sync::OnceLock<KN_0_8_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_0_8_get() -> &'static i32 {
    &KN_0_8.get_or_init(|| unsafe { __static_init_KN_0_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_0_8_get_mut() -> &'static mut i32 {
    let cell = KN_0_8.get_or_init(|| unsafe { __static_init_KN_0_8() });
    &mut (*(cell as *const KN_0_8_SyncCell<i32> as *mut KN_0_8_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_1_9_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_1_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_1_9_SyncCell<T> {}
unsafe impl<T> Send for KN_1_9_SyncCell<T> {}

unsafe fn __static_init_KN_1_9() -> KN_1_9_SyncCell<i32> {
    KN_1_9_SyncCell(unsafe {  (('1' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_1_9: std::sync::OnceLock<KN_1_9_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_1_9_get() -> &'static i32 {
    &KN_1_9.get_or_init(|| unsafe { __static_init_KN_1_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_1_9_get_mut() -> &'static mut i32 {
    let cell = KN_1_9.get_or_init(|| unsafe { __static_init_KN_1_9() });
    &mut (*(cell as *const KN_1_9_SyncCell<i32> as *mut KN_1_9_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_2_10_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_2_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_2_10_SyncCell<T> {}
unsafe impl<T> Send for KN_2_10_SyncCell<T> {}

unsafe fn __static_init_KN_2_10() -> KN_2_10_SyncCell<i32> {
    KN_2_10_SyncCell(unsafe {  (('2' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_2_10: std::sync::OnceLock<KN_2_10_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_2_10_get() -> &'static i32 {
    &KN_2_10.get_or_init(|| unsafe { __static_init_KN_2_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_2_10_get_mut() -> &'static mut i32 {
    let cell = KN_2_10.get_or_init(|| unsafe { __static_init_KN_2_10() });
    &mut (*(cell as *const KN_2_10_SyncCell<i32> as *mut KN_2_10_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_3_11_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_3_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_3_11_SyncCell<T> {}
unsafe impl<T> Send for KN_3_11_SyncCell<T> {}

unsafe fn __static_init_KN_3_11() -> KN_3_11_SyncCell<i32> {
    KN_3_11_SyncCell(unsafe {  (('3' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_3_11: std::sync::OnceLock<KN_3_11_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_3_11_get() -> &'static i32 {
    &KN_3_11.get_or_init(|| unsafe { __static_init_KN_3_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_3_11_get_mut() -> &'static mut i32 {
    let cell = KN_3_11.get_or_init(|| unsafe { __static_init_KN_3_11() });
    &mut (*(cell as *const KN_3_11_SyncCell<i32> as *mut KN_3_11_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_4_12_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_4_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_4_12_SyncCell<T> {}
unsafe impl<T> Send for KN_4_12_SyncCell<T> {}

unsafe fn __static_init_KN_4_12() -> KN_4_12_SyncCell<i32> {
    KN_4_12_SyncCell(unsafe {  (('4' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_4_12: std::sync::OnceLock<KN_4_12_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_4_12_get() -> &'static i32 {
    &KN_4_12.get_or_init(|| unsafe { __static_init_KN_4_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_4_12_get_mut() -> &'static mut i32 {
    let cell = KN_4_12.get_or_init(|| unsafe { __static_init_KN_4_12() });
    &mut (*(cell as *const KN_4_12_SyncCell<i32> as *mut KN_4_12_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_5_13_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_5_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_5_13_SyncCell<T> {}
unsafe impl<T> Send for KN_5_13_SyncCell<T> {}

unsafe fn __static_init_KN_5_13() -> KN_5_13_SyncCell<i32> {
    KN_5_13_SyncCell(unsafe {  (('5' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_5_13: std::sync::OnceLock<KN_5_13_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_5_13_get() -> &'static i32 {
    &KN_5_13.get_or_init(|| unsafe { __static_init_KN_5_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_5_13_get_mut() -> &'static mut i32 {
    let cell = KN_5_13.get_or_init(|| unsafe { __static_init_KN_5_13() });
    &mut (*(cell as *const KN_5_13_SyncCell<i32> as *mut KN_5_13_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_6_14_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_6_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_6_14_SyncCell<T> {}
unsafe impl<T> Send for KN_6_14_SyncCell<T> {}

unsafe fn __static_init_KN_6_14() -> KN_6_14_SyncCell<i32> {
    KN_6_14_SyncCell(unsafe {  (('6' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_6_14: std::sync::OnceLock<KN_6_14_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_6_14_get() -> &'static i32 {
    &KN_6_14.get_or_init(|| unsafe { __static_init_KN_6_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_6_14_get_mut() -> &'static mut i32 {
    let cell = KN_6_14.get_or_init(|| unsafe { __static_init_KN_6_14() });
    &mut (*(cell as *const KN_6_14_SyncCell<i32> as *mut KN_6_14_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_7_15_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_7_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_7_15_SyncCell<T> {}
unsafe impl<T> Send for KN_7_15_SyncCell<T> {}

unsafe fn __static_init_KN_7_15() -> KN_7_15_SyncCell<i32> {
    KN_7_15_SyncCell(unsafe {  (('7' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_7_15: std::sync::OnceLock<KN_7_15_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_7_15_get() -> &'static i32 {
    &KN_7_15.get_or_init(|| unsafe { __static_init_KN_7_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_7_15_get_mut() -> &'static mut i32 {
    let cell = KN_7_15.get_or_init(|| unsafe { __static_init_KN_7_15() });
    &mut (*(cell as *const KN_7_15_SyncCell<i32> as *mut KN_7_15_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_8_16_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_8_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_8_16_SyncCell<T> {}
unsafe impl<T> Send for KN_8_16_SyncCell<T> {}

unsafe fn __static_init_KN_8_16() -> KN_8_16_SyncCell<i32> {
    KN_8_16_SyncCell(unsafe {  (('8' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_8_16: std::sync::OnceLock<KN_8_16_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_8_16_get() -> &'static i32 {
    &KN_8_16.get_or_init(|| unsafe { __static_init_KN_8_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_8_16_get_mut() -> &'static mut i32 {
    let cell = KN_8_16.get_or_init(|| unsafe { __static_init_KN_8_16() });
    &mut (*(cell as *const KN_8_16_SyncCell<i32> as *mut KN_8_16_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_9_17_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_9_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_9_17_SyncCell<T> {}
unsafe impl<T> Send for KN_9_17_SyncCell<T> {}

unsafe fn __static_init_KN_9_17() -> KN_9_17_SyncCell<i32> {
    KN_9_17_SyncCell(unsafe {  (('9' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_9_17: std::sync::OnceLock<KN_9_17_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_9_17_get() -> &'static i32 {
    &KN_9_17.get_or_init(|| unsafe { __static_init_KN_9_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_9_17_get_mut() -> &'static mut i32 {
    let cell = KN_9_17.get_or_init(|| unsafe { __static_init_KN_9_17() });
    &mut (*(cell as *const KN_9_17_SyncCell<i32> as *mut KN_9_17_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_A_18_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_A_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_A_18_SyncCell<T> {}
unsafe impl<T> Send for KN_A_18_SyncCell<T> {}

unsafe fn __static_init_KN_A_18() -> KN_A_18_SyncCell<i32> {
    KN_A_18_SyncCell(unsafe {  (('A' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_A_18: std::sync::OnceLock<KN_A_18_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_A_18_get() -> &'static i32 {
    &KN_A_18.get_or_init(|| unsafe { __static_init_KN_A_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_A_18_get_mut() -> &'static mut i32 {
    let cell = KN_A_18.get_or_init(|| unsafe { __static_init_KN_A_18() });
    &mut (*(cell as *const KN_A_18_SyncCell<i32> as *mut KN_A_18_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_B_19_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_B_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_B_19_SyncCell<T> {}
unsafe impl<T> Send for KN_B_19_SyncCell<T> {}

unsafe fn __static_init_KN_B_19() -> KN_B_19_SyncCell<i32> {
    KN_B_19_SyncCell(unsafe {  (('B' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_B_19: std::sync::OnceLock<KN_B_19_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_B_19_get() -> &'static i32 {
    &KN_B_19.get_or_init(|| unsafe { __static_init_KN_B_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_B_19_get_mut() -> &'static mut i32 {
    let cell = KN_B_19.get_or_init(|| unsafe { __static_init_KN_B_19() });
    &mut (*(cell as *const KN_B_19_SyncCell<i32> as *mut KN_B_19_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_C_20_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_C_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_C_20_SyncCell<T> {}
unsafe impl<T> Send for KN_C_20_SyncCell<T> {}

unsafe fn __static_init_KN_C_20() -> KN_C_20_SyncCell<i32> {
    KN_C_20_SyncCell(unsafe {  (('C' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_C_20: std::sync::OnceLock<KN_C_20_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_C_20_get() -> &'static i32 {
    &KN_C_20.get_or_init(|| unsafe { __static_init_KN_C_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_C_20_get_mut() -> &'static mut i32 {
    let cell = KN_C_20.get_or_init(|| unsafe { __static_init_KN_C_20() });
    &mut (*(cell as *const KN_C_20_SyncCell<i32> as *mut KN_C_20_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_D_21_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_D_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_D_21_SyncCell<T> {}
unsafe impl<T> Send for KN_D_21_SyncCell<T> {}

unsafe fn __static_init_KN_D_21() -> KN_D_21_SyncCell<i32> {
    KN_D_21_SyncCell(unsafe {  (('D' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_D_21: std::sync::OnceLock<KN_D_21_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_D_21_get() -> &'static i32 {
    &KN_D_21.get_or_init(|| unsafe { __static_init_KN_D_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_D_21_get_mut() -> &'static mut i32 {
    let cell = KN_D_21.get_or_init(|| unsafe { __static_init_KN_D_21() });
    &mut (*(cell as *const KN_D_21_SyncCell<i32> as *mut KN_D_21_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_E_22_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_E_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_E_22_SyncCell<T> {}
unsafe impl<T> Send for KN_E_22_SyncCell<T> {}

unsafe fn __static_init_KN_E_22() -> KN_E_22_SyncCell<i32> {
    KN_E_22_SyncCell(unsafe {  (('E' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_E_22: std::sync::OnceLock<KN_E_22_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_E_22_get() -> &'static i32 {
    &KN_E_22.get_or_init(|| unsafe { __static_init_KN_E_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_E_22_get_mut() -> &'static mut i32 {
    let cell = KN_E_22.get_or_init(|| unsafe { __static_init_KN_E_22() });
    &mut (*(cell as *const KN_E_22_SyncCell<i32> as *mut KN_E_22_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_F_23_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_F_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_F_23_SyncCell<T> {}
unsafe impl<T> Send for KN_F_23_SyncCell<T> {}

unsafe fn __static_init_KN_F_23() -> KN_F_23_SyncCell<i32> {
    KN_F_23_SyncCell(unsafe {  (('F' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_F_23: std::sync::OnceLock<KN_F_23_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_F_23_get() -> &'static i32 {
    &KN_F_23.get_or_init(|| unsafe { __static_init_KN_F_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_F_23_get_mut() -> &'static mut i32 {
    let cell = KN_F_23.get_or_init(|| unsafe { __static_init_KN_F_23() });
    &mut (*(cell as *const KN_F_23_SyncCell<i32> as *mut KN_F_23_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_G_24_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_G_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_G_24_SyncCell<T> {}
unsafe impl<T> Send for KN_G_24_SyncCell<T> {}

unsafe fn __static_init_KN_G_24() -> KN_G_24_SyncCell<i32> {
    KN_G_24_SyncCell(unsafe {  (('G' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_G_24: std::sync::OnceLock<KN_G_24_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_G_24_get() -> &'static i32 {
    &KN_G_24.get_or_init(|| unsafe { __static_init_KN_G_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_G_24_get_mut() -> &'static mut i32 {
    let cell = KN_G_24.get_or_init(|| unsafe { __static_init_KN_G_24() });
    &mut (*(cell as *const KN_G_24_SyncCell<i32> as *mut KN_G_24_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_H_25_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_H_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_H_25_SyncCell<T> {}
unsafe impl<T> Send for KN_H_25_SyncCell<T> {}

unsafe fn __static_init_KN_H_25() -> KN_H_25_SyncCell<i32> {
    KN_H_25_SyncCell(unsafe {  (('H' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_H_25: std::sync::OnceLock<KN_H_25_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_H_25_get() -> &'static i32 {
    &KN_H_25.get_or_init(|| unsafe { __static_init_KN_H_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_H_25_get_mut() -> &'static mut i32 {
    let cell = KN_H_25.get_or_init(|| unsafe { __static_init_KN_H_25() });
    &mut (*(cell as *const KN_H_25_SyncCell<i32> as *mut KN_H_25_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_I_26_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_I_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_I_26_SyncCell<T> {}
unsafe impl<T> Send for KN_I_26_SyncCell<T> {}

unsafe fn __static_init_KN_I_26() -> KN_I_26_SyncCell<i32> {
    KN_I_26_SyncCell(unsafe {  (('I' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_I_26: std::sync::OnceLock<KN_I_26_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_I_26_get() -> &'static i32 {
    &KN_I_26.get_or_init(|| unsafe { __static_init_KN_I_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_I_26_get_mut() -> &'static mut i32 {
    let cell = KN_I_26.get_or_init(|| unsafe { __static_init_KN_I_26() });
    &mut (*(cell as *const KN_I_26_SyncCell<i32> as *mut KN_I_26_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_J_27_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_J_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_J_27_SyncCell<T> {}
unsafe impl<T> Send for KN_J_27_SyncCell<T> {}

unsafe fn __static_init_KN_J_27() -> KN_J_27_SyncCell<i32> {
    KN_J_27_SyncCell(unsafe {  (('J' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_J_27: std::sync::OnceLock<KN_J_27_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_J_27_get() -> &'static i32 {
    &KN_J_27.get_or_init(|| unsafe { __static_init_KN_J_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_J_27_get_mut() -> &'static mut i32 {
    let cell = KN_J_27.get_or_init(|| unsafe { __static_init_KN_J_27() });
    &mut (*(cell as *const KN_J_27_SyncCell<i32> as *mut KN_J_27_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_K_28_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_K_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_K_28_SyncCell<T> {}
unsafe impl<T> Send for KN_K_28_SyncCell<T> {}

unsafe fn __static_init_KN_K_28() -> KN_K_28_SyncCell<i32> {
    KN_K_28_SyncCell(unsafe {  (('K' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_K_28: std::sync::OnceLock<KN_K_28_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_K_28_get() -> &'static i32 {
    &KN_K_28.get_or_init(|| unsafe { __static_init_KN_K_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_K_28_get_mut() -> &'static mut i32 {
    let cell = KN_K_28.get_or_init(|| unsafe { __static_init_KN_K_28() });
    &mut (*(cell as *const KN_K_28_SyncCell<i32> as *mut KN_K_28_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_L_29_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_L_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_L_29_SyncCell<T> {}
unsafe impl<T> Send for KN_L_29_SyncCell<T> {}

unsafe fn __static_init_KN_L_29() -> KN_L_29_SyncCell<i32> {
    KN_L_29_SyncCell(unsafe {  (('L' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_L_29: std::sync::OnceLock<KN_L_29_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_L_29_get() -> &'static i32 {
    &KN_L_29.get_or_init(|| unsafe { __static_init_KN_L_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_L_29_get_mut() -> &'static mut i32 {
    let cell = KN_L_29.get_or_init(|| unsafe { __static_init_KN_L_29() });
    &mut (*(cell as *const KN_L_29_SyncCell<i32> as *mut KN_L_29_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_M_30_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_M_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_M_30_SyncCell<T> {}
unsafe impl<T> Send for KN_M_30_SyncCell<T> {}

unsafe fn __static_init_KN_M_30() -> KN_M_30_SyncCell<i32> {
    KN_M_30_SyncCell(unsafe {  (('M' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_M_30: std::sync::OnceLock<KN_M_30_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_M_30_get() -> &'static i32 {
    &KN_M_30.get_or_init(|| unsafe { __static_init_KN_M_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_M_30_get_mut() -> &'static mut i32 {
    let cell = KN_M_30.get_or_init(|| unsafe { __static_init_KN_M_30() });
    &mut (*(cell as *const KN_M_30_SyncCell<i32> as *mut KN_M_30_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_N_31_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_N_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_N_31_SyncCell<T> {}
unsafe impl<T> Send for KN_N_31_SyncCell<T> {}

unsafe fn __static_init_KN_N_31() -> KN_N_31_SyncCell<i32> {
    KN_N_31_SyncCell(unsafe {  (('N' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_N_31: std::sync::OnceLock<KN_N_31_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_N_31_get() -> &'static i32 {
    &KN_N_31.get_or_init(|| unsafe { __static_init_KN_N_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_N_31_get_mut() -> &'static mut i32 {
    let cell = KN_N_31.get_or_init(|| unsafe { __static_init_KN_N_31() });
    &mut (*(cell as *const KN_N_31_SyncCell<i32> as *mut KN_N_31_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_O_32_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_O_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_O_32_SyncCell<T> {}
unsafe impl<T> Send for KN_O_32_SyncCell<T> {}

unsafe fn __static_init_KN_O_32() -> KN_O_32_SyncCell<i32> {
    KN_O_32_SyncCell(unsafe {  (('O' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_O_32: std::sync::OnceLock<KN_O_32_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_O_32_get() -> &'static i32 {
    &KN_O_32.get_or_init(|| unsafe { __static_init_KN_O_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_O_32_get_mut() -> &'static mut i32 {
    let cell = KN_O_32.get_or_init(|| unsafe { __static_init_KN_O_32() });
    &mut (*(cell as *const KN_O_32_SyncCell<i32> as *mut KN_O_32_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_P_33_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_P_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_P_33_SyncCell<T> {}
unsafe impl<T> Send for KN_P_33_SyncCell<T> {}

unsafe fn __static_init_KN_P_33() -> KN_P_33_SyncCell<i32> {
    KN_P_33_SyncCell(unsafe {  (('P' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_P_33: std::sync::OnceLock<KN_P_33_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_P_33_get() -> &'static i32 {
    &KN_P_33.get_or_init(|| unsafe { __static_init_KN_P_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_P_33_get_mut() -> &'static mut i32 {
    let cell = KN_P_33.get_or_init(|| unsafe { __static_init_KN_P_33() });
    &mut (*(cell as *const KN_P_33_SyncCell<i32> as *mut KN_P_33_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_Q_34_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_Q_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_Q_34_SyncCell<T> {}
unsafe impl<T> Send for KN_Q_34_SyncCell<T> {}

unsafe fn __static_init_KN_Q_34() -> KN_Q_34_SyncCell<i32> {
    KN_Q_34_SyncCell(unsafe {  (('Q' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_Q_34: std::sync::OnceLock<KN_Q_34_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_Q_34_get() -> &'static i32 {
    &KN_Q_34.get_or_init(|| unsafe { __static_init_KN_Q_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_Q_34_get_mut() -> &'static mut i32 {
    let cell = KN_Q_34.get_or_init(|| unsafe { __static_init_KN_Q_34() });
    &mut (*(cell as *const KN_Q_34_SyncCell<i32> as *mut KN_Q_34_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_R_35_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_R_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_R_35_SyncCell<T> {}
unsafe impl<T> Send for KN_R_35_SyncCell<T> {}

unsafe fn __static_init_KN_R_35() -> KN_R_35_SyncCell<i32> {
    KN_R_35_SyncCell(unsafe {  (('R' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_R_35: std::sync::OnceLock<KN_R_35_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_R_35_get() -> &'static i32 {
    &KN_R_35.get_or_init(|| unsafe { __static_init_KN_R_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_R_35_get_mut() -> &'static mut i32 {
    let cell = KN_R_35.get_or_init(|| unsafe { __static_init_KN_R_35() });
    &mut (*(cell as *const KN_R_35_SyncCell<i32> as *mut KN_R_35_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_S_36_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_S_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_S_36_SyncCell<T> {}
unsafe impl<T> Send for KN_S_36_SyncCell<T> {}

unsafe fn __static_init_KN_S_36() -> KN_S_36_SyncCell<i32> {
    KN_S_36_SyncCell(unsafe {  (('S' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_S_36: std::sync::OnceLock<KN_S_36_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_S_36_get() -> &'static i32 {
    &KN_S_36.get_or_init(|| unsafe { __static_init_KN_S_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_S_36_get_mut() -> &'static mut i32 {
    let cell = KN_S_36.get_or_init(|| unsafe { __static_init_KN_S_36() });
    &mut (*(cell as *const KN_S_36_SyncCell<i32> as *mut KN_S_36_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_T_37_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_T_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_T_37_SyncCell<T> {}
unsafe impl<T> Send for KN_T_37_SyncCell<T> {}

unsafe fn __static_init_KN_T_37() -> KN_T_37_SyncCell<i32> {
    KN_T_37_SyncCell(unsafe {  (('T' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_T_37: std::sync::OnceLock<KN_T_37_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_T_37_get() -> &'static i32 {
    &KN_T_37.get_or_init(|| unsafe { __static_init_KN_T_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_T_37_get_mut() -> &'static mut i32 {
    let cell = KN_T_37.get_or_init(|| unsafe { __static_init_KN_T_37() });
    &mut (*(cell as *const KN_T_37_SyncCell<i32> as *mut KN_T_37_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_U_38_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_U_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_U_38_SyncCell<T> {}
unsafe impl<T> Send for KN_U_38_SyncCell<T> {}

unsafe fn __static_init_KN_U_38() -> KN_U_38_SyncCell<i32> {
    KN_U_38_SyncCell(unsafe {  (('U' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_U_38: std::sync::OnceLock<KN_U_38_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_U_38_get() -> &'static i32 {
    &KN_U_38.get_or_init(|| unsafe { __static_init_KN_U_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_U_38_get_mut() -> &'static mut i32 {
    let cell = KN_U_38.get_or_init(|| unsafe { __static_init_KN_U_38() });
    &mut (*(cell as *const KN_U_38_SyncCell<i32> as *mut KN_U_38_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_V_39_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_V_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_V_39_SyncCell<T> {}
unsafe impl<T> Send for KN_V_39_SyncCell<T> {}

unsafe fn __static_init_KN_V_39() -> KN_V_39_SyncCell<i32> {
    KN_V_39_SyncCell(unsafe {  (('V' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_V_39: std::sync::OnceLock<KN_V_39_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_V_39_get() -> &'static i32 {
    &KN_V_39.get_or_init(|| unsafe { __static_init_KN_V_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_V_39_get_mut() -> &'static mut i32 {
    let cell = KN_V_39.get_or_init(|| unsafe { __static_init_KN_V_39() });
    &mut (*(cell as *const KN_V_39_SyncCell<i32> as *mut KN_V_39_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_W_40_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_W_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_W_40_SyncCell<T> {}
unsafe impl<T> Send for KN_W_40_SyncCell<T> {}

unsafe fn __static_init_KN_W_40() -> KN_W_40_SyncCell<i32> {
    KN_W_40_SyncCell(unsafe {  (('W' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_W_40: std::sync::OnceLock<KN_W_40_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_W_40_get() -> &'static i32 {
    &KN_W_40.get_or_init(|| unsafe { __static_init_KN_W_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_W_40_get_mut() -> &'static mut i32 {
    let cell = KN_W_40.get_or_init(|| unsafe { __static_init_KN_W_40() });
    &mut (*(cell as *const KN_W_40_SyncCell<i32> as *mut KN_W_40_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_X_41_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_X_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_X_41_SyncCell<T> {}
unsafe impl<T> Send for KN_X_41_SyncCell<T> {}

unsafe fn __static_init_KN_X_41() -> KN_X_41_SyncCell<i32> {
    KN_X_41_SyncCell(unsafe {  (('X' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_X_41: std::sync::OnceLock<KN_X_41_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_X_41_get() -> &'static i32 {
    &KN_X_41.get_or_init(|| unsafe { __static_init_KN_X_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_X_41_get_mut() -> &'static mut i32 {
    let cell = KN_X_41.get_or_init(|| unsafe { __static_init_KN_X_41() });
    &mut (*(cell as *const KN_X_41_SyncCell<i32> as *mut KN_X_41_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_Y_42_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_Y_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_Y_42_SyncCell<T> {}
unsafe impl<T> Send for KN_Y_42_SyncCell<T> {}

unsafe fn __static_init_KN_Y_42() -> KN_Y_42_SyncCell<i32> {
    KN_Y_42_SyncCell(unsafe {  (('Y' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_Y_42: std::sync::OnceLock<KN_Y_42_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_Y_42_get() -> &'static i32 {
    &KN_Y_42.get_or_init(|| unsafe { __static_init_KN_Y_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_Y_42_get_mut() -> &'static mut i32 {
    let cell = KN_Y_42.get_or_init(|| unsafe { __static_init_KN_Y_42() });
    &mut (*(cell as *const KN_Y_42_SyncCell<i32> as *mut KN_Y_42_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_Z_43_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_Z_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_Z_43_SyncCell<T> {}
unsafe impl<T> Send for KN_Z_43_SyncCell<T> {}

unsafe fn __static_init_KN_Z_43() -> KN_Z_43_SyncCell<i32> {
    KN_Z_43_SyncCell(unsafe {  (('Z' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_Z_43: std::sync::OnceLock<KN_Z_43_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_Z_43_get() -> &'static i32 {
    &KN_Z_43.get_or_init(|| unsafe { __static_init_KN_Z_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_Z_43_get_mut() -> &'static mut i32 {
    let cell = KN_Z_43.get_or_init(|| unsafe { __static_init_KN_Z_43() });
    &mut (*(cell as *const KN_Z_43_SyncCell<i32> as *mut KN_Z_43_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_SLASH_44_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_SLASH_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_SLASH_44_SyncCell<T> {}
unsafe impl<T> Send for KN_SLASH_44_SyncCell<T> {}

unsafe fn __static_init_KN_SLASH_44() -> KN_SLASH_44_SyncCell<i32> {
    KN_SLASH_44_SyncCell(unsafe {  (('/' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_SLASH_44: std::sync::OnceLock<KN_SLASH_44_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_SLASH_44_get() -> &'static i32 {
    &KN_SLASH_44.get_or_init(|| unsafe { __static_init_KN_SLASH_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_SLASH_44_get_mut() -> &'static mut i32 {
    let cell = KN_SLASH_44.get_or_init(|| unsafe { __static_init_KN_SLASH_44() });
    &mut (*(cell as *const KN_SLASH_44_SyncCell<i32> as *mut KN_SLASH_44_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_SPACE_45_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_SPACE_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_SPACE_45_SyncCell<T> {}
unsafe impl<T> Send for KN_SPACE_45_SyncCell<T> {}

unsafe fn __static_init_KN_SPACE_45() -> KN_SPACE_45_SyncCell<i32> {
    KN_SPACE_45_SyncCell(unsafe {  ((' ' as c_char) as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_SPACE_45: std::sync::OnceLock<KN_SPACE_45_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_SPACE_45_get() -> &'static i32 {
    &KN_SPACE_45.get_or_init(|| unsafe { __static_init_KN_SPACE_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_SPACE_45_get_mut() -> &'static mut i32 {
    let cell = KN_SPACE_45.get_or_init(|| unsafe { __static_init_KN_SPACE_45() });
    &mut (*(cell as *const KN_SPACE_45_SyncCell<i32> as *mut KN_SPACE_45_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_ESC_46_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_ESC_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_ESC_46_SyncCell<T> {}
unsafe impl<T> Send for KN_ESC_46_SyncCell<T> {}

unsafe fn __static_init_KN_ESC_46() -> KN_ESC_46_SyncCell<i32> {
    KN_ESC_46_SyncCell(unsafe {  ((27) | (anon_6_WWKEY_VK_BIT as i32)) 
    })
}

/// The static, initialised exactly once.
pub static KN_ESC_46: std::sync::OnceLock<KN_ESC_46_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_ESC_46_get() -> &'static i32 {
    &KN_ESC_46.get_or_init(|| unsafe { __static_init_KN_ESC_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_ESC_46_get_mut() -> &'static mut i32 {
    let cell = KN_ESC_46.get_or_init(|| unsafe { __static_init_KN_ESC_46() });
    &mut (*(cell as *const KN_ESC_46_SyncCell<i32> as *mut KN_ESC_46_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_F1_47_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_F1_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_F1_47_SyncCell<T> {}
unsafe impl<T> Send for KN_F1_47_SyncCell<T> {}

unsafe fn __static_init_KN_F1_47() -> KN_F1_47_SyncCell<i32> {
    KN_F1_47_SyncCell(unsafe {  ((112) | (anon_6_WWKEY_VK_BIT as i32)) 
    })
}

/// The static, initialised exactly once.
pub static KN_F1_47: std::sync::OnceLock<KN_F1_47_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_F1_47_get() -> &'static i32 {
    &KN_F1_47.get_or_init(|| unsafe { __static_init_KN_F1_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_F1_47_get_mut() -> &'static mut i32 {
    let cell = KN_F1_47.get_or_init(|| unsafe { __static_init_KN_F1_47() });
    &mut (*(cell as *const KN_F1_47_SyncCell<i32> as *mut KN_F1_47_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_F2_48_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_F2_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_F2_48_SyncCell<T> {}
unsafe impl<T> Send for KN_F2_48_SyncCell<T> {}

unsafe fn __static_init_KN_F2_48() -> KN_F2_48_SyncCell<i32> {
    KN_F2_48_SyncCell(unsafe {  (((112) + (1)) | (anon_6_WWKEY_VK_BIT as i32)) 
    })
}

/// The static, initialised exactly once.
pub static KN_F2_48: std::sync::OnceLock<KN_F2_48_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_F2_48_get() -> &'static i32 {
    &KN_F2_48.get_or_init(|| unsafe { __static_init_KN_F2_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_F2_48_get_mut() -> &'static mut i32 {
    let cell = KN_F2_48.get_or_init(|| unsafe { __static_init_KN_F2_48() });
    &mut (*(cell as *const KN_F2_48_SyncCell<i32> as *mut KN_F2_48_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_F3_49_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_F3_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_F3_49_SyncCell<T> {}
unsafe impl<T> Send for KN_F3_49_SyncCell<T> {}

unsafe fn __static_init_KN_F3_49() -> KN_F3_49_SyncCell<i32> {
    KN_F3_49_SyncCell(unsafe {  (((112) + (2)) | (anon_6_WWKEY_VK_BIT as i32)) 
    })
}

/// The static, initialised exactly once.
pub static KN_F3_49: std::sync::OnceLock<KN_F3_49_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_F3_49_get() -> &'static i32 {
    &KN_F3_49.get_or_init(|| unsafe { __static_init_KN_F3_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_F3_49_get_mut() -> &'static mut i32 {
    let cell = KN_F3_49.get_or_init(|| unsafe { __static_init_KN_F3_49() });
    &mut (*(cell as *const KN_F3_49_SyncCell<i32> as *mut KN_F3_49_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_F4_50_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_F4_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_F4_50_SyncCell<T> {}
unsafe impl<T> Send for KN_F4_50_SyncCell<T> {}

unsafe fn __static_init_KN_F4_50() -> KN_F4_50_SyncCell<i32> {
    KN_F4_50_SyncCell(unsafe {  (((112) + (3)) | (anon_6_WWKEY_VK_BIT as i32)) 
    })
}

/// The static, initialised exactly once.
pub static KN_F4_50: std::sync::OnceLock<KN_F4_50_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_F4_50_get() -> &'static i32 {
    &KN_F4_50.get_or_init(|| unsafe { __static_init_KN_F4_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_F4_50_get_mut() -> &'static mut i32 {
    let cell = KN_F4_50.get_or_init(|| unsafe { __static_init_KN_F4_50() });
    &mut (*(cell as *const KN_F4_50_SyncCell<i32> as *mut KN_F4_50_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_F5_51_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_F5_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_F5_51_SyncCell<T> {}
unsafe impl<T> Send for KN_F5_51_SyncCell<T> {}

unsafe fn __static_init_KN_F5_51() -> KN_F5_51_SyncCell<i32> {
    KN_F5_51_SyncCell(unsafe {  (((112) + (4)) | (anon_6_WWKEY_VK_BIT as i32)) 
    })
}

/// The static, initialised exactly once.
pub static KN_F5_51: std::sync::OnceLock<KN_F5_51_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_F5_51_get() -> &'static i32 {
    &KN_F5_51.get_or_init(|| unsafe { __static_init_KN_F5_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_F5_51_get_mut() -> &'static mut i32 {
    let cell = KN_F5_51.get_or_init(|| unsafe { __static_init_KN_F5_51() });
    &mut (*(cell as *const KN_F5_51_SyncCell<i32> as *mut KN_F5_51_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_F6_52_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_F6_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_F6_52_SyncCell<T> {}
unsafe impl<T> Send for KN_F6_52_SyncCell<T> {}

unsafe fn __static_init_KN_F6_52() -> KN_F6_52_SyncCell<i32> {
    KN_F6_52_SyncCell(unsafe {  (((112) + (5)) | (anon_6_WWKEY_VK_BIT as i32)) 
    })
}

/// The static, initialised exactly once.
pub static KN_F6_52: std::sync::OnceLock<KN_F6_52_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_F6_52_get() -> &'static i32 {
    &KN_F6_52.get_or_init(|| unsafe { __static_init_KN_F6_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_F6_52_get_mut() -> &'static mut i32 {
    let cell = KN_F6_52.get_or_init(|| unsafe { __static_init_KN_F6_52() });
    &mut (*(cell as *const KN_F6_52_SyncCell<i32> as *mut KN_F6_52_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_F7_53_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_F7_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_F7_53_SyncCell<T> {}
unsafe impl<T> Send for KN_F7_53_SyncCell<T> {}

unsafe fn __static_init_KN_F7_53() -> KN_F7_53_SyncCell<i32> {
    KN_F7_53_SyncCell(unsafe {  ((118) | (anon_6_WWKEY_VK_BIT as i32)) 
    })
}

/// The static, initialised exactly once.
pub static KN_F7_53: std::sync::OnceLock<KN_F7_53_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_F7_53_get() -> &'static i32 {
    &KN_F7_53.get_or_init(|| unsafe { __static_init_KN_F7_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_F7_53_get_mut() -> &'static mut i32 {
    let cell = KN_F7_53.get_or_init(|| unsafe { __static_init_KN_F7_53() });
    &mut (*(cell as *const KN_F7_53_SyncCell<i32> as *mut KN_F7_53_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_F8_54_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_F8_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_F8_54_SyncCell<T> {}
unsafe impl<T> Send for KN_F8_54_SyncCell<T> {}

unsafe fn __static_init_KN_F8_54() -> KN_F8_54_SyncCell<i32> {
    KN_F8_54_SyncCell(unsafe {  ((119) | (anon_6_WWKEY_VK_BIT as i32)) 
    })
}

/// The static, initialised exactly once.
pub static KN_F8_54: std::sync::OnceLock<KN_F8_54_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_F8_54_get() -> &'static i32 {
    &KN_F8_54.get_or_init(|| unsafe { __static_init_KN_F8_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_F8_54_get_mut() -> &'static mut i32 {
    let cell = KN_F8_54.get_or_init(|| unsafe { __static_init_KN_F8_54() });
    &mut (*(cell as *const KN_F8_54_SyncCell<i32> as *mut KN_F8_54_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_F9_55_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_F9_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_F9_55_SyncCell<T> {}
unsafe impl<T> Send for KN_F9_55_SyncCell<T> {}

unsafe fn __static_init_KN_F9_55() -> KN_F9_55_SyncCell<i32> {
    KN_F9_55_SyncCell(unsafe {  ((120) | (anon_6_WWKEY_VK_BIT as i32)) 
    })
}

/// The static, initialised exactly once.
pub static KN_F9_55: std::sync::OnceLock<KN_F9_55_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_F9_55_get() -> &'static i32 {
    &KN_F9_55.get_or_init(|| unsafe { __static_init_KN_F9_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_F9_55_get_mut() -> &'static mut i32 {
    let cell = KN_F9_55.get_or_init(|| unsafe { __static_init_KN_F9_55() });
    &mut (*(cell as *const KN_F9_55_SyncCell<i32> as *mut KN_F9_55_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_F10_56_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_F10_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_F10_56_SyncCell<T> {}
unsafe impl<T> Send for KN_F10_56_SyncCell<T> {}

unsafe fn __static_init_KN_F10_56() -> KN_F10_56_SyncCell<i32> {
    KN_F10_56_SyncCell(unsafe {  ((121) | (anon_6_WWKEY_VK_BIT as i32)) 
    })
}

/// The static, initialised exactly once.
pub static KN_F10_56: std::sync::OnceLock<KN_F10_56_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_F10_56_get() -> &'static i32 {
    &KN_F10_56.get_or_init(|| unsafe { __static_init_KN_F10_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_F10_56_get_mut() -> &'static mut i32 {
    let cell = KN_F10_56.get_or_init(|| unsafe { __static_init_KN_F10_56() });
    &mut (*(cell as *const KN_F10_56_SyncCell<i32> as *mut KN_F10_56_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_F11_57_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_F11_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_F11_57_SyncCell<T> {}
unsafe impl<T> Send for KN_F11_57_SyncCell<T> {}

unsafe fn __static_init_KN_F11_57() -> KN_F11_57_SyncCell<i32> {
    KN_F11_57_SyncCell(unsafe {  (((112) + (10)) | (anon_6_WWKEY_VK_BIT as i32)) 
    })
}

/// The static, initialised exactly once.
pub static KN_F11_57: std::sync::OnceLock<KN_F11_57_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_F11_57_get() -> &'static i32 {
    &KN_F11_57.get_or_init(|| unsafe { __static_init_KN_F11_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_F11_57_get_mut() -> &'static mut i32 {
    let cell = KN_F11_57.get_or_init(|| unsafe { __static_init_KN_F11_57() });
    &mut (*(cell as *const KN_F11_57_SyncCell<i32> as *mut KN_F11_57_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_F12_58_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_F12_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_F12_58_SyncCell<T> {}
unsafe impl<T> Send for KN_F12_58_SyncCell<T> {}

unsafe fn __static_init_KN_F12_58() -> KN_F12_58_SyncCell<i32> {
    KN_F12_58_SyncCell(unsafe {  (((112) + (11)) | (anon_6_WWKEY_VK_BIT as i32)) 
    })
}

/// The static, initialised exactly once.
pub static KN_F12_58: std::sync::OnceLock<KN_F12_58_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_F12_58_get() -> &'static i32 {
    &KN_F12_58.get_or_init(|| unsafe { __static_init_KN_F12_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_F12_58_get_mut() -> &'static mut i32 {
    let cell = KN_F12_58.get_or_init(|| unsafe { __static_init_KN_F12_58() });
    &mut (*(cell as *const KN_F12_58_SyncCell<i32> as *mut KN_F12_58_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_HOME_59_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_HOME_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_HOME_59_SyncCell<T> {}
unsafe impl<T> Send for KN_HOME_59_SyncCell<T> {}

unsafe fn __static_init_KN_HOME_59() -> KN_HOME_59_SyncCell<i32> {
    KN_HOME_59_SyncCell(unsafe {  ((36) | (anon_6_WWKEY_VK_BIT as i32)) 
    })
}

/// The static, initialised exactly once.
pub static KN_HOME_59: std::sync::OnceLock<KN_HOME_59_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_HOME_59_get() -> &'static i32 {
    &KN_HOME_59.get_or_init(|| unsafe { __static_init_KN_HOME_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_HOME_59_get_mut() -> &'static mut i32 {
    let cell = KN_HOME_59.get_or_init(|| unsafe { __static_init_KN_HOME_59() });
    &mut (*(cell as *const KN_HOME_59_SyncCell<i32> as *mut KN_HOME_59_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_LEFT_60_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_LEFT_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_LEFT_60_SyncCell<T> {}
unsafe impl<T> Send for KN_LEFT_60_SyncCell<T> {}

unsafe fn __static_init_KN_LEFT_60() -> KN_LEFT_60_SyncCell<i32> {
    KN_LEFT_60_SyncCell(unsafe {  ((37) | (anon_6_WWKEY_VK_BIT as i32)) 
    })
}

/// The static, initialised exactly once.
pub static KN_LEFT_60: std::sync::OnceLock<KN_LEFT_60_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_LEFT_60_get() -> &'static i32 {
    &KN_LEFT_60.get_or_init(|| unsafe { __static_init_KN_LEFT_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_LEFT_60_get_mut() -> &'static mut i32 {
    let cell = KN_LEFT_60.get_or_init(|| unsafe { __static_init_KN_LEFT_60() });
    &mut (*(cell as *const KN_LEFT_60_SyncCell<i32> as *mut KN_LEFT_60_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_UP_61_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_UP_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_UP_61_SyncCell<T> {}
unsafe impl<T> Send for KN_UP_61_SyncCell<T> {}

unsafe fn __static_init_KN_UP_61() -> KN_UP_61_SyncCell<i32> {
    KN_UP_61_SyncCell(unsafe {  ((38) | (anon_6_WWKEY_VK_BIT as i32)) 
    })
}

/// The static, initialised exactly once.
pub static KN_UP_61: std::sync::OnceLock<KN_UP_61_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_UP_61_get() -> &'static i32 {
    &KN_UP_61.get_or_init(|| unsafe { __static_init_KN_UP_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_UP_61_get_mut() -> &'static mut i32 {
    let cell = KN_UP_61.get_or_init(|| unsafe { __static_init_KN_UP_61() });
    &mut (*(cell as *const KN_UP_61_SyncCell<i32> as *mut KN_UP_61_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_RIGHT_62_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_RIGHT_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_RIGHT_62_SyncCell<T> {}
unsafe impl<T> Send for KN_RIGHT_62_SyncCell<T> {}

unsafe fn __static_init_KN_RIGHT_62() -> KN_RIGHT_62_SyncCell<i32> {
    KN_RIGHT_62_SyncCell(unsafe {  ((39) | (anon_6_WWKEY_VK_BIT as i32)) 
    })
}

/// The static, initialised exactly once.
pub static KN_RIGHT_62: std::sync::OnceLock<KN_RIGHT_62_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_RIGHT_62_get() -> &'static i32 {
    &KN_RIGHT_62.get_or_init(|| unsafe { __static_init_KN_RIGHT_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_RIGHT_62_get_mut() -> &'static mut i32 {
    let cell = KN_RIGHT_62.get_or_init(|| unsafe { __static_init_KN_RIGHT_62() });
    &mut (*(cell as *const KN_RIGHT_62_SyncCell<i32> as *mut KN_RIGHT_62_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_DOWN_63_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_DOWN_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_DOWN_63_SyncCell<T> {}
unsafe impl<T> Send for KN_DOWN_63_SyncCell<T> {}

unsafe fn __static_init_KN_DOWN_63() -> KN_DOWN_63_SyncCell<i32> {
    KN_DOWN_63_SyncCell(unsafe {  ((40) | (anon_6_WWKEY_VK_BIT as i32)) 
    })
}

/// The static, initialised exactly once.
pub static KN_DOWN_63: std::sync::OnceLock<KN_DOWN_63_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_DOWN_63_get() -> &'static i32 {
    &KN_DOWN_63.get_or_init(|| unsafe { __static_init_KN_DOWN_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_DOWN_63_get_mut() -> &'static mut i32 {
    let cell = KN_DOWN_63.get_or_init(|| unsafe { __static_init_KN_DOWN_63() });
    &mut (*(cell as *const KN_DOWN_63_SyncCell<i32> as *mut KN_DOWN_63_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_UPLEFT_64_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_UPLEFT_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_UPLEFT_64_SyncCell<T> {}
unsafe impl<T> Send for KN_UPLEFT_64_SyncCell<T> {}

unsafe fn __static_init_KN_UPLEFT_64() -> KN_UPLEFT_64_SyncCell<i32> {
    KN_UPLEFT_64_SyncCell(unsafe {  ((36) | (anon_6_WWKEY_VK_BIT as i32)) 
    })
}

/// The static, initialised exactly once.
pub static KN_UPLEFT_64: std::sync::OnceLock<KN_UPLEFT_64_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_UPLEFT_64_get() -> &'static i32 {
    &KN_UPLEFT_64.get_or_init(|| unsafe { __static_init_KN_UPLEFT_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_UPLEFT_64_get_mut() -> &'static mut i32 {
    let cell = KN_UPLEFT_64.get_or_init(|| unsafe { __static_init_KN_UPLEFT_64() });
    &mut (*(cell as *const KN_UPLEFT_64_SyncCell<i32> as *mut KN_UPLEFT_64_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_UPRIGHT_65_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_UPRIGHT_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_UPRIGHT_65_SyncCell<T> {}
unsafe impl<T> Send for KN_UPRIGHT_65_SyncCell<T> {}

unsafe fn __static_init_KN_UPRIGHT_65() -> KN_UPRIGHT_65_SyncCell<i32> {
    KN_UPRIGHT_65_SyncCell(unsafe {  ((33) | (anon_6_WWKEY_VK_BIT as i32)) 
    })
}

/// The static, initialised exactly once.
pub static KN_UPRIGHT_65: std::sync::OnceLock<KN_UPRIGHT_65_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_UPRIGHT_65_get() -> &'static i32 {
    &KN_UPRIGHT_65.get_or_init(|| unsafe { __static_init_KN_UPRIGHT_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_UPRIGHT_65_get_mut() -> &'static mut i32 {
    let cell = KN_UPRIGHT_65.get_or_init(|| unsafe { __static_init_KN_UPRIGHT_65() });
    &mut (*(cell as *const KN_UPRIGHT_65_SyncCell<i32> as *mut KN_UPRIGHT_65_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_DOWNLEFT_66_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_DOWNLEFT_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_DOWNLEFT_66_SyncCell<T> {}
unsafe impl<T> Send for KN_DOWNLEFT_66_SyncCell<T> {}

unsafe fn __static_init_KN_DOWNLEFT_66() -> KN_DOWNLEFT_66_SyncCell<i32> {
    KN_DOWNLEFT_66_SyncCell(unsafe {  ((35) | (anon_6_WWKEY_VK_BIT as i32)) 
    })
}

/// The static, initialised exactly once.
pub static KN_DOWNLEFT_66: std::sync::OnceLock<KN_DOWNLEFT_66_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_DOWNLEFT_66_get() -> &'static i32 {
    &KN_DOWNLEFT_66.get_or_init(|| unsafe { __static_init_KN_DOWNLEFT_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_DOWNLEFT_66_get_mut() -> &'static mut i32 {
    let cell = KN_DOWNLEFT_66.get_or_init(|| unsafe { __static_init_KN_DOWNLEFT_66() });
    &mut (*(cell as *const KN_DOWNLEFT_66_SyncCell<i32> as *mut KN_DOWNLEFT_66_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_DOWNRIGHT_67_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_DOWNRIGHT_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_DOWNRIGHT_67_SyncCell<T> {}
unsafe impl<T> Send for KN_DOWNRIGHT_67_SyncCell<T> {}

unsafe fn __static_init_KN_DOWNRIGHT_67() -> KN_DOWNRIGHT_67_SyncCell<i32> {
    KN_DOWNRIGHT_67_SyncCell(unsafe {  ((34) | (anon_6_WWKEY_VK_BIT as i32)) 
    })
}

/// The static, initialised exactly once.
pub static KN_DOWNRIGHT_67: std::sync::OnceLock<KN_DOWNRIGHT_67_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_DOWNRIGHT_67_get() -> &'static i32 {
    &KN_DOWNRIGHT_67.get_or_init(|| unsafe { __static_init_KN_DOWNRIGHT_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_DOWNRIGHT_67_get_mut() -> &'static mut i32 {
    let cell = KN_DOWNRIGHT_67.get_or_init(|| unsafe { __static_init_KN_DOWNRIGHT_67() });
    &mut (*(cell as *const KN_DOWNRIGHT_67_SyncCell<i32> as *mut KN_DOWNRIGHT_67_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_SHIFT_BIT_68_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_SHIFT_BIT_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_SHIFT_BIT_68_SyncCell<T> {}
unsafe impl<T> Send for KN_SHIFT_BIT_68_SyncCell<T> {}

unsafe fn __static_init_KN_SHIFT_BIT_68() -> KN_SHIFT_BIT_68_SyncCell<i32> {
    KN_SHIFT_BIT_68_SyncCell(unsafe {  (anon_6_WWKEY_SHIFT_BIT as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_SHIFT_BIT_68: std::sync::OnceLock<KN_SHIFT_BIT_68_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_SHIFT_BIT_68_get() -> &'static i32 {
    &KN_SHIFT_BIT_68.get_or_init(|| unsafe { __static_init_KN_SHIFT_BIT_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_SHIFT_BIT_68_get_mut() -> &'static mut i32 {
    let cell = KN_SHIFT_BIT_68.get_or_init(|| unsafe { __static_init_KN_SHIFT_BIT_68() });
    &mut (*(cell as *const KN_SHIFT_BIT_68_SyncCell<i32> as *mut KN_SHIFT_BIT_68_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_CTRL_BIT_69_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_CTRL_BIT_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_CTRL_BIT_69_SyncCell<T> {}
unsafe impl<T> Send for KN_CTRL_BIT_69_SyncCell<T> {}

unsafe fn __static_init_KN_CTRL_BIT_69() -> KN_CTRL_BIT_69_SyncCell<i32> {
    KN_CTRL_BIT_69_SyncCell(unsafe {  (anon_6_WWKEY_CTRL_BIT as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_CTRL_BIT_69: std::sync::OnceLock<KN_CTRL_BIT_69_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_CTRL_BIT_69_get() -> &'static i32 {
    &KN_CTRL_BIT_69.get_or_init(|| unsafe { __static_init_KN_CTRL_BIT_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_CTRL_BIT_69_get_mut() -> &'static mut i32 {
    let cell = KN_CTRL_BIT_69.get_or_init(|| unsafe { __static_init_KN_CTRL_BIT_69() });
    &mut (*(cell as *const KN_CTRL_BIT_69_SyncCell<i32> as *mut KN_CTRL_BIT_69_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_ALT_BIT_70_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_ALT_BIT_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_ALT_BIT_70_SyncCell<T> {}
unsafe impl<T> Send for KN_ALT_BIT_70_SyncCell<T> {}

unsafe fn __static_init_KN_ALT_BIT_70() -> KN_ALT_BIT_70_SyncCell<i32> {
    KN_ALT_BIT_70_SyncCell(unsafe {  (anon_6_WWKEY_ALT_BIT as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_ALT_BIT_70: std::sync::OnceLock<KN_ALT_BIT_70_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_ALT_BIT_70_get() -> &'static i32 {
    &KN_ALT_BIT_70.get_or_init(|| unsafe { __static_init_KN_ALT_BIT_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_ALT_BIT_70_get_mut() -> &'static mut i32 {
    let cell = KN_ALT_BIT_70.get_or_init(|| unsafe { __static_init_KN_ALT_BIT_70() });
    &mut (*(cell as *const KN_ALT_BIT_70_SyncCell<i32> as *mut KN_ALT_BIT_70_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_RLSE_BIT_71_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_RLSE_BIT_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_RLSE_BIT_71_SyncCell<T> {}
unsafe impl<T> Send for KN_RLSE_BIT_71_SyncCell<T> {}

unsafe fn __static_init_KN_RLSE_BIT_71() -> KN_RLSE_BIT_71_SyncCell<i32> {
    KN_RLSE_BIT_71_SyncCell(unsafe {  (anon_6_WWKEY_RLS_BIT as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_RLSE_BIT_71: std::sync::OnceLock<KN_RLSE_BIT_71_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_RLSE_BIT_71_get() -> &'static i32 {
    &KN_RLSE_BIT_71.get_or_init(|| unsafe { __static_init_KN_RLSE_BIT_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_RLSE_BIT_71_get_mut() -> &'static mut i32 {
    let cell = KN_RLSE_BIT_71.get_or_init(|| unsafe { __static_init_KN_RLSE_BIT_71() });
    &mut (*(cell as *const KN_RLSE_BIT_71_SyncCell<i32> as *mut KN_RLSE_BIT_71_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KN_BUTTON_72_SyncCell<T>(T);
impl<T> std::ops::Deref for KN_BUTTON_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KN_BUTTON_72_SyncCell<T> {}
unsafe impl<T> Send for KN_BUTTON_72_SyncCell<T> {}

unsafe fn __static_init_KN_BUTTON_72() -> KN_BUTTON_72_SyncCell<i32> {
    KN_BUTTON_72_SyncCell(unsafe {  (anon_6_WWKEY_BTN_BIT as i32) 
    })
}

/// The static, initialised exactly once.
pub static KN_BUTTON_72: std::sync::OnceLock<KN_BUTTON_72_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KN_BUTTON_72_get() -> &'static i32 {
    &KN_BUTTON_72.get_or_init(|| unsafe { __static_init_KN_BUTTON_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KN_BUTTON_72_get_mut() -> &'static mut i32 {
    let cell = KN_BUTTON_72.get_or_init(|| unsafe { __static_init_KN_BUTTON_72() });
    &mut (*(cell as *const KN_BUTTON_72_SyncCell<i32> as *mut KN_BUTTON_72_SyncCell<i32>)).0
}
pub unsafe fn KN_To_VK_73(mut key: i32) -> i32 {
    if (((key) & (anon_6_WWKEY_RLS_BIT as i32)) != 0) {
        return 0;
    }
    return ((key) & (!(anon_6_WWKEY_VK_BIT as i32)));
}
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 1;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 2;
pub const RTTIType_RTTI_UNIT: RTTIType = 3;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 4;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 5;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BUILDING: RTTIType = 7;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 8;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 9;
pub const RTTIType_RTTI_ABSTRACTTYPE: RTTIType = 10;
pub const RTTIType_RTTI_ANIM: RTTIType = 11;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 12;
pub const RTTIType_RTTI_BULLET: RTTIType = 13;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 14;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 15;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;
pub const RTTIType_RTTI_SMUDGE: RTTIType = 17;
pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 18;
pub const RTTIType_RTTI_TEAM: RTTIType = 19;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 20;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 21;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 22;
pub const RTTIType_RTTI_OBJECT: RTTIType = 23;
pub const RTTIType_RTTI_SPECIAL: RTTIType = 24;
pub const RTTIType_RTTI_COUNT: RTTIType = 25;
pub type HousesType = c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_GOOD: HousesType = 0;
pub const HousesType_HOUSE_BAD: HousesType = 1;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 2;
pub const HousesType_HOUSE_JP: HousesType = 3;
pub const HousesType_HOUSE_MULTI1: HousesType = 4;
pub const HousesType_HOUSE_MULTI2: HousesType = 5;
pub const HousesType_HOUSE_MULTI3: HousesType = 6;
pub const HousesType_HOUSE_MULTI4: HousesType = 7;
pub const HousesType_HOUSE_MULTI5: HousesType = 8;
pub const HousesType_HOUSE_MULTI6: HousesType = 9;
pub const HousesType_HOUSE_COUNT: HousesType = 10;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type InfantryType = c_char;
pub const InfantryType_INFANTRY_NONE: InfantryType = -1;
pub const InfantryType_INFANTRY_E1: InfantryType = 0;
pub const InfantryType_INFANTRY_E2: InfantryType = 1;
pub const InfantryType_INFANTRY_E3: InfantryType = 2;
pub const InfantryType_INFANTRY_E4: InfantryType = 3;
pub const InfantryType_INFANTRY_E5: InfantryType = 4;
pub const InfantryType_INFANTRY_E7: InfantryType = 5;
pub const InfantryType_INFANTRY_RAMBO: InfantryType = 6;
pub const InfantryType_INFANTRY_C1: InfantryType = 7;
pub const InfantryType_INFANTRY_C2: InfantryType = 8;
pub const InfantryType_INFANTRY_C3: InfantryType = 9;
pub const InfantryType_INFANTRY_C4: InfantryType = 10;
pub const InfantryType_INFANTRY_C5: InfantryType = 11;
pub const InfantryType_INFANTRY_C6: InfantryType = 12;
pub const InfantryType_INFANTRY_C7: InfantryType = 13;
pub const InfantryType_INFANTRY_C8: InfantryType = 14;
pub const InfantryType_INFANTRY_C9: InfantryType = 15;
pub const InfantryType_INFANTRY_C10: InfantryType = 16;
pub const InfantryType_INFANTRY_MOEBIUS: InfantryType = 17;
pub const InfantryType_INFANTRY_DELPHI: InfantryType = 18;
pub const InfantryType_INFANTRY_CHAN: InfantryType = 19;
pub const InfantryType_INFANTRY_COUNT: InfantryType = 20;
pub const InfantryType_INFANTRY_FIRST: InfantryType = 0;
pub type UnitType = c_char;
pub const UnitType_UNIT_NONE: UnitType = -1;
pub const UnitType_UNIT_HTANK: UnitType = 0;
pub const UnitType_UNIT_MTANK: UnitType = 1;
pub const UnitType_UNIT_LTANK: UnitType = 2;
pub const UnitType_UNIT_STANK: UnitType = 3;
pub const UnitType_UNIT_FTANK: UnitType = 4;
pub const UnitType_UNIT_VICE: UnitType = 5;
pub const UnitType_UNIT_APC: UnitType = 6;
pub const UnitType_UNIT_MLRS: UnitType = 7;
pub const UnitType_UNIT_JEEP: UnitType = 8;
pub const UnitType_UNIT_BUGGY: UnitType = 9;
pub const UnitType_UNIT_HARVESTER: UnitType = 10;
pub const UnitType_UNIT_ARTY: UnitType = 11;
pub const UnitType_UNIT_MSAM: UnitType = 12;
pub const UnitType_UNIT_HOVER: UnitType = 13;
pub const UnitType_UNIT_MHQ: UnitType = 14;
pub const UnitType_UNIT_GUNBOAT: UnitType = 15;
pub const UnitType_UNIT_MCV: UnitType = 16;
pub const UnitType_UNIT_BIKE: UnitType = 17;
pub const UnitType_UNIT_TRIC: UnitType = 18;
pub const UnitType_UNIT_TREX: UnitType = 19;
pub const UnitType_UNIT_RAPT: UnitType = 20;
pub const UnitType_UNIT_STEG: UnitType = 21;
pub const UnitType_UNIT_COUNT: UnitType = 22;
pub const UnitType_UNIT_FIRST: UnitType = 0;
pub type AircraftType = c_char;
pub const AircraftType_AIRCRAFT_TRANSPORT: AircraftType = 0;
pub const AircraftType_AIRCRAFT_A10: AircraftType = 1;
pub const AircraftType_AIRCRAFT_HELICOPTER: AircraftType = 2;
pub const AircraftType_AIRCRAFT_CARGO: AircraftType = 3;
pub const AircraftType_AIRCRAFT_ORCA: AircraftType = 4;
pub const AircraftType_AIRCRAFT_COUNT: AircraftType = 5;
pub const AircraftType_AIRCRAFT_NONE: AircraftType = -1;
pub const AircraftType_AIRCRAFT_FIRST: AircraftType = 0;
pub type StructType = i32;
pub const StructType_STRUCT_NONE: StructType = -1;
pub const StructType_STRUCT_WEAP: StructType = 0;
pub const StructType_STRUCT_GTOWER: StructType = 1;
pub const StructType_STRUCT_ATOWER: StructType = 2;
pub const StructType_STRUCT_OBELISK: StructType = 3;
pub const StructType_STRUCT_RADAR: StructType = 4;
pub const StructType_STRUCT_TURRET: StructType = 5;
pub const StructType_STRUCT_CONST: StructType = 6;
pub const StructType_STRUCT_REFINERY: StructType = 7;
pub const StructType_STRUCT_STORAGE: StructType = 8;
pub const StructType_STRUCT_HELIPAD: StructType = 9;
pub const StructType_STRUCT_SAM: StructType = 10;
pub const StructType_STRUCT_AIRSTRIP: StructType = 11;
pub const StructType_STRUCT_POWER: StructType = 12;
pub const StructType_STRUCT_ADVANCED_POWER: StructType = 13;
pub const StructType_STRUCT_HOSPITAL: StructType = 14;
pub const StructType_STRUCT_BARRACKS: StructType = 15;
pub const StructType_STRUCT_TANKER: StructType = 16;
pub const StructType_STRUCT_REPAIR: StructType = 17;
pub const StructType_STRUCT_BIO_LAB: StructType = 18;
pub const StructType_STRUCT_HAND: StructType = 19;
pub const StructType_STRUCT_TEMPLE: StructType = 20;
pub const StructType_STRUCT_EYE: StructType = 21;
pub const StructType_STRUCT_MISSION: StructType = 22;
pub const StructType_STRUCT_V01: StructType = 23;
pub const StructType_STRUCT_V02: StructType = 24;
pub const StructType_STRUCT_V03: StructType = 25;
pub const StructType_STRUCT_V04: StructType = 26;
pub const StructType_STRUCT_V05: StructType = 27;
pub const StructType_STRUCT_V06: StructType = 28;
pub const StructType_STRUCT_V07: StructType = 29;
pub const StructType_STRUCT_V08: StructType = 30;
pub const StructType_STRUCT_V09: StructType = 31;
pub const StructType_STRUCT_V10: StructType = 32;
pub const StructType_STRUCT_V11: StructType = 33;
pub const StructType_STRUCT_V12: StructType = 34;
pub const StructType_STRUCT_V13: StructType = 35;
pub const StructType_STRUCT_V14: StructType = 36;
pub const StructType_STRUCT_V15: StructType = 37;
pub const StructType_STRUCT_V16: StructType = 38;
pub const StructType_STRUCT_V17: StructType = 39;
pub const StructType_STRUCT_V18: StructType = 40;
pub const StructType_STRUCT_PUMP: StructType = 41;
pub const StructType_STRUCT_V20: StructType = 42;
pub const StructType_STRUCT_V21: StructType = 43;
pub const StructType_STRUCT_V22: StructType = 44;
pub const StructType_STRUCT_V23: StructType = 45;
pub const StructType_STRUCT_V24: StructType = 46;
pub const StructType_STRUCT_V25: StructType = 47;
pub const StructType_STRUCT_V26: StructType = 48;
pub const StructType_STRUCT_V27: StructType = 49;
pub const StructType_STRUCT_V28: StructType = 50;
pub const StructType_STRUCT_V29: StructType = 51;
pub const StructType_STRUCT_V30: StructType = 52;
pub const StructType_STRUCT_V31: StructType = 53;
pub const StructType_STRUCT_V32: StructType = 54;
pub const StructType_STRUCT_V33: StructType = 55;
pub const StructType_STRUCT_V34: StructType = 56;
pub const StructType_STRUCT_V35: StructType = 57;
pub const StructType_STRUCT_V36: StructType = 58;
pub const StructType_STRUCT_V37: StructType = 59;
pub const StructType_STRUCT_CYCLONE_WALL: StructType = 60;
pub const StructType_STRUCT_BRICK_WALL: StructType = 61;
pub const StructType_STRUCT_BARBWIRE_WALL: StructType = 62;
pub const StructType_STRUCT_WOOD_WALL: StructType = 63;
pub const StructType_STRUCT_COUNT: StructType = 64;
pub const StructType_STRUCT_FIRST: StructType = 0;
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub unsafe fn operator_inc_74(t: *mut TheaterType) -> TheaterType {
    (*t) = ((((*t) as i32) + (1)) as TheaterType);
    return (*t);
}
pub unsafe fn operator_post_inc_75(t: *mut TheaterType, mut _a1: i32) -> TheaterType {
    let mut o: TheaterType = (*t);
    (*t) = ((((*t) as i32) + (1)) as TheaterType);
    return o;
}
pub type FacingType = c_char;
pub const FacingType_FACING_NONE: FacingType = -1;
pub const FacingType_FACING_N: FacingType = 0;
pub const FacingType_FACING_NE: FacingType = 1;
pub const FacingType_FACING_E: FacingType = 2;
pub const FacingType_FACING_SE: FacingType = 3;
pub const FacingType_FACING_S: FacingType = 4;
pub const FacingType_FACING_SW: FacingType = 5;
pub const FacingType_FACING_W: FacingType = 6;
pub const FacingType_FACING_NW: FacingType = 7;
pub const FacingType_FACING_COUNT: FacingType = 8;
pub const FacingType_FACING_FIRST: FacingType = 0;
pub type ThemeType = i32;
pub const ThemeType_THEME_PICK_ANOTHER: ThemeType = -2;
pub const ThemeType_THEME_NONE: ThemeType = -1;
pub const ThemeType_THEME_AIRSTRIKE: ThemeType = 0;
pub const ThemeType_THEME_80MX: ThemeType = 1;
pub const ThemeType_THEME_CHRG: ThemeType = 2;
pub const ThemeType_THEME_CREP: ThemeType = 3;
pub const ThemeType_THEME_DRIL: ThemeType = 4;
pub const ThemeType_THEME_DRON: ThemeType = 5;
pub const ThemeType_THEME_FIST: ThemeType = 6;
pub const ThemeType_THEME_RECON: ThemeType = 7;
pub const ThemeType_THEME_VOICE: ThemeType = 8;
pub const ThemeType_THEME_HEAVYG: ThemeType = 9;
pub const ThemeType_THEME_J1: ThemeType = 10;
pub const ThemeType_THEME_JDI_V2: ThemeType = 11;
pub const ThemeType_THEME_RADIO: ThemeType = 12;
pub const ThemeType_THEME_RAIN: ThemeType = 13;
pub const ThemeType_THEME_AOI: ThemeType = 14;
pub const ThemeType_THEME_CCTHANG: ThemeType = 15;
pub const ThemeType_THEME_DIE: ThemeType = 16;
pub const ThemeType_THEME_FWP: ThemeType = 17;
pub const ThemeType_THEME_IND: ThemeType = 18;
pub const ThemeType_THEME_IND2: ThemeType = 19;
pub const ThemeType_THEME_JUSTDOIT: ThemeType = 20;
pub const ThemeType_THEME_LINEFIRE: ThemeType = 21;
pub const ThemeType_THEME_MARCH: ThemeType = 22;
pub const ThemeType_THEME_MECHMAN: ThemeType = 23;
pub const ThemeType_THEME_NOMERCY: ThemeType = 24;
pub const ThemeType_THEME_OTP: ThemeType = 25;
pub const ThemeType_THEME_PRP: ThemeType = 26;
pub const ThemeType_THEME_ROUT: ThemeType = 27;
pub const ThemeType_THEME_HEART: ThemeType = 28;
pub const ThemeType_THEME_STOPTHEM: ThemeType = 29;
pub const ThemeType_THEME_TROUBLE: ThemeType = 30;
pub const ThemeType_THEME_WARFARE: ThemeType = 31;
pub const ThemeType_THEME_BFEARED: ThemeType = 32;
pub const ThemeType_THEME_IAM: ThemeType = 33;
pub const ThemeType_THEME_WIN1: ThemeType = 34;
pub const ThemeType_THEME_MAP1: ThemeType = 35;
pub const ThemeType_THEME_VALKYRIE: ThemeType = 36;
pub const ThemeType_THEME_COUNT: ThemeType = 37;
pub const ThemeType_THEME_LAST: ThemeType = 32;
pub const ThemeType_THEME_FIRST: ThemeType = 0;
pub type MissionType = i32;
pub const MissionType_MISSION_NONE: MissionType = -1;
pub const MissionType_MISSION_SLEEP: MissionType = 0;
pub const MissionType_MISSION_ATTACK: MissionType = 1;
pub const MissionType_MISSION_MOVE: MissionType = 2;
pub const MissionType_MISSION_RETREAT: MissionType = 3;
pub const MissionType_MISSION_GUARD: MissionType = 4;
pub const MissionType_MISSION_STICKY: MissionType = 5;
pub const MissionType_MISSION_ENTER: MissionType = 6;
pub const MissionType_MISSION_CAPTURE: MissionType = 7;
pub const MissionType_MISSION_HARVEST: MissionType = 8;
pub const MissionType_MISSION_GUARD_AREA: MissionType = 9;
pub const MissionType_MISSION_RETURN: MissionType = 10;
pub const MissionType_MISSION_STOP: MissionType = 11;
pub const MissionType_MISSION_AMBUSH: MissionType = 12;
pub const MissionType_MISSION_HUNT: MissionType = 13;
pub const MissionType_MISSION_TIMED_HUNT: MissionType = 14;
pub const MissionType_MISSION_UNLOAD: MissionType = 15;
pub const MissionType_MISSION_SABOTAGE: MissionType = 16;
pub const MissionType_MISSION_CONSTRUCTION: MissionType = 17;
pub const MissionType_MISSION_DECONSTRUCTION: MissionType = 18;
pub const MissionType_MISSION_REPAIR: MissionType = 19;
pub const MissionType_MISSION_RESCUE: MissionType = 20;
pub const MissionType_MISSION_MISSILE: MissionType = 21;
pub const MissionType_MISSION_COUNT: MissionType = 22;
pub const MissionType_MISSION_FIRST: MissionType = 0;
pub type SourceType = c_char;
pub const SourceType_SOURCE_NONE: SourceType = -1;
pub const SourceType_SOURCE_FIRST: SourceType = 0;
pub const SourceType_SOURCE_NORTH: SourceType = 0;
pub const SourceType_SOURCE_EAST: SourceType = 1;
pub const SourceType_SOURCE_SOUTH: SourceType = 2;
pub const SourceType_SOURCE_WEST: SourceType = 3;
pub const SourceType_SOURCE_SHIPPING: SourceType = 4;
pub const SourceType_SOURCE_BEACH: SourceType = 5;
pub const SourceType_SOURCE_AIR: SourceType = 6;
pub const SourceType_SOURCE_VISIBLE: SourceType = 7;
pub const SourceType_SOURCE_ENEMYBASE: SourceType = 8;
pub const SourceType_SOURCE_HOMEBASE: SourceType = 9;
pub const SourceType_SOURCE_OCEAN: SourceType = 10;
pub const SourceType_SOURCE_COUNT: SourceType = 11;
pub unsafe fn operator_inc_76(s: *mut SourceType) -> SourceType {
    (*s) = ((((*s) as i32) + (1)) as SourceType);
    return (*s);
}
pub unsafe fn operator_post_inc_77(s: *mut SourceType, mut _a1: i32) -> SourceType {
    let mut o: SourceType = (*s);
    (*s) = ((((*s) as i32) + (1)) as SourceType);
    return o;
}
pub type GameType = u32;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 5;
pub type SpecialDialogType = u8;
pub const SpecialDialogType_SDLG_NONE: SpecialDialogType = 0;
pub const SpecialDialogType_SDLG_OPTIONS: SpecialDialogType = 1;
pub const SpecialDialogType_SDLG_SURRENDER: SpecialDialogType = 2;
pub const SpecialDialogType_SDLG_SPECIAL: SpecialDialogType = 3;
pub type CommProtocolType = u32;
pub const CommProtocolType_COMM_PROTOCOL_SINGLE_NO_COMP: CommProtocolType = 0;
pub const CommProtocolType_COMM_PROTOCOL_SINGLE_E_COMP: CommProtocolType = 1;
pub const CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP: CommProtocolType = 2;
pub const CommProtocolType_COMM_PROTOCOL_COUNT: CommProtocolType = 3;
pub const CommProtocolType_DEFAULT_COMM_PROTOCOL: CommProtocolType = 2;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub const WindowNumberType_WINDOW_EDITOR: WindowNumberType = 5;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 7;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_NORMAL_78_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_NORMAL_78_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_NORMAL_78_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_NORMAL_78_SyncCell<T> {}

unsafe fn __static_init_SHAPE_NORMAL_78() -> SHAPE_NORMAL_78_SyncCell<i32> {
    SHAPE_NORMAL_78_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static SHAPE_NORMAL_78: std::sync::OnceLock<SHAPE_NORMAL_78_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_NORMAL_78_get() -> &'static i32 {
    &SHAPE_NORMAL_78.get_or_init(|| unsafe { __static_init_SHAPE_NORMAL_78() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_NORMAL_78_get_mut() -> &'static mut i32 {
    let cell = SHAPE_NORMAL_78.get_or_init(|| unsafe { __static_init_SHAPE_NORMAL_78() });
    &mut (*(cell as *const SHAPE_NORMAL_78_SyncCell<i32> as *mut SHAPE_NORMAL_78_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_FADING_79_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_FADING_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_FADING_79_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_FADING_79_SyncCell<T> {}

unsafe fn __static_init_SHAPE_FADING_79() -> SHAPE_FADING_79_SyncCell<i32> {
    SHAPE_FADING_79_SyncCell(unsafe {  256 
    })
}

/// The static, initialised exactly once.
pub static SHAPE_FADING_79: std::sync::OnceLock<SHAPE_FADING_79_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_FADING_79_get() -> &'static i32 {
    &SHAPE_FADING_79.get_or_init(|| unsafe { __static_init_SHAPE_FADING_79() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_FADING_79_get_mut() -> &'static mut i32 {
    let cell = SHAPE_FADING_79.get_or_init(|| unsafe { __static_init_SHAPE_FADING_79() });
    &mut (*(cell as *const SHAPE_FADING_79_SyncCell<i32> as *mut SHAPE_FADING_79_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_PREDATOR_80_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_PREDATOR_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_PREDATOR_80_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_PREDATOR_80_SyncCell<T> {}

unsafe fn __static_init_SHAPE_PREDATOR_80() -> SHAPE_PREDATOR_80_SyncCell<i32> {
    SHAPE_PREDATOR_80_SyncCell(unsafe {  512 
    })
}

/// The static, initialised exactly once.
pub static SHAPE_PREDATOR_80: std::sync::OnceLock<SHAPE_PREDATOR_80_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_PREDATOR_80_get() -> &'static i32 {
    &SHAPE_PREDATOR_80.get_or_init(|| unsafe { __static_init_SHAPE_PREDATOR_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_PREDATOR_80_get_mut() -> &'static mut i32 {
    let cell = SHAPE_PREDATOR_80.get_or_init(|| unsafe { __static_init_SHAPE_PREDATOR_80() });
    &mut (*(cell as *const SHAPE_PREDATOR_80_SyncCell<i32> as *mut SHAPE_PREDATOR_80_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_GHOST_81_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_GHOST_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_GHOST_81_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_GHOST_81_SyncCell<T> {}

unsafe fn __static_init_SHAPE_GHOST_81() -> SHAPE_GHOST_81_SyncCell<i32> {
    SHAPE_GHOST_81_SyncCell(unsafe {  4096 
    })
}

/// The static, initialised exactly once.
pub static SHAPE_GHOST_81: std::sync::OnceLock<SHAPE_GHOST_81_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_GHOST_81_get() -> &'static i32 {
    &SHAPE_GHOST_81.get_or_init(|| unsafe { __static_init_SHAPE_GHOST_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_GHOST_81_get_mut() -> &'static mut i32 {
    let cell = SHAPE_GHOST_81.get_or_init(|| unsafe { __static_init_SHAPE_GHOST_81() });
    &mut (*(cell as *const SHAPE_GHOST_81_SyncCell<i32> as *mut SHAPE_GHOST_81_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MOUSE_NORMAL_82_SyncCell<T>(T);
impl<T> std::ops::Deref for MOUSE_NORMAL_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MOUSE_NORMAL_82_SyncCell<T> {}
unsafe impl<T> Send for MOUSE_NORMAL_82_SyncCell<T> {}

unsafe fn __static_init_MOUSE_NORMAL_82() -> MOUSE_NORMAL_82_SyncCell<i32> {
    MOUSE_NORMAL_82_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MOUSE_NORMAL_82: std::sync::OnceLock<MOUSE_NORMAL_82_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MOUSE_NORMAL_82_get() -> &'static i32 {
    &MOUSE_NORMAL_82.get_or_init(|| unsafe { __static_init_MOUSE_NORMAL_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MOUSE_NORMAL_82_get_mut() -> &'static mut i32 {
    let cell = MOUSE_NORMAL_82.get_or_init(|| unsafe { __static_init_MOUSE_NORMAL_82() });
    &mut (*(cell as *const MOUSE_NORMAL_82_SyncCell<i32> as *mut MOUSE_NORMAL_82_SyncCell<i32>)).0
}
pub type LayerType = c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_SURFACE: LayerType = 0;
pub const LayerType_LAYER_GROUND: LayerType = 1;
pub const LayerType_LAYER_AIR: LayerType = 2;
pub const LayerType_LAYER_TOP: LayerType = 3;
pub const LayerType_LAYER_COUNT: LayerType = 4;
pub const LayerType_LAYER_FIRST: LayerType = 0;
pub type anon_83 = u32;
pub const anon_83_TPF_6PT_GRAD: anon_83 = 6;
pub const anon_83_TPF_FULLSHADOW: anon_83 = 64;
pub const anon_83_TPF_USE_GRAD_PAL: anon_83 = 16384;
pub unsafe fn Cell_X_84(mut cell: i16) -> i32 {
    return ((cell as i32) & (63));
}
pub unsafe fn Cell_Y_85(mut cell: i16) -> i32 {
    return ((((cell as u32) >> (6)) & (63_u32)) as i32);
}
pub unsafe fn XY_Cell_86(mut x: i32, mut y: i32) -> i16 {
    return ((((x) & (63)) | (((y) & (63)) << (6))) as i16);
}
pub unsafe fn XY_Coord_87(mut x: i32, mut y: i32) -> u64 {
    return ((((y as u32) << (16)) | (x as u32)) as u64);
}
pub unsafe fn Coord_Cell_88(mut coord: u64) -> i16 {
    return (unsafe {
        let _x: i32 = ((((coord) >> (8)) & (63_u64)) as i32);
        let _y: i32 = ((((coord) >> (24)) & (63_u64)) as i32);
        XY_Cell_86(_x, _y)
    });
}
pub unsafe fn Cell_Coord_89(mut cell: i16) -> u64 {
    return (((((((unsafe { Cell_Y_85(cell) }) as u32) << (8)) | (128_u32)) << (16))
        | ((((unsafe { Cell_X_84(cell) }) as u32) << (8)) | (128_u32))) as u64);
}
pub unsafe fn Add_Long_To_Pointer_90(
    mut ptr: *mut c_void,
    mut off: i64,
) -> *mut c_void {
    return (((ptr as *mut c_char).offset((off) as isize)) as *mut c_void);
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Rect {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
}
impl Default for Rect {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Rect = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CountDownTimerClass {
    pub Remain: i32,
}
impl CountDownTimerClass {
    pub unsafe fn construct_1(this: *mut Self, mut _a0: i32, mut v: i64) {
        (&raw mut (*this).Remain).write((v as i32));
    }
    pub unsafe fn Set_3(this: *mut Self, mut v: i32) {
        (*this).Remain = v;
    }
    pub unsafe fn Set_4(this: *mut Self, mut v: i32, mut _a1: bool) {
        (*this).Remain = v;
    }
    pub unsafe fn Time(this: *mut Self) -> i32 {
        if (((*this).Remain) > (0)) {
            (*this).Remain.postfix_dec();
        }
        return (*this).Remain;
    }
}
impl Default for CountDownTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CountDownTimerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicBufferClass {
    pub Buffer: *mut u8,
    pub W: i32,
    pub H: i32,
}
impl GraphicBufferClass {
    pub unsafe fn construct_1(this: *mut Self, mut w: i32, mut h: i32, mut b: *mut u8) {
        (&raw mut (*this).Buffer).write(b);
        (&raw mut (*this).W).write(w);
        (&raw mut (*this).H).write(h);
    }
    pub unsafe fn Clear(this: *mut Self) {}
    pub unsafe fn Get_Buffer(this: *mut Self) -> *mut c_void {
        return ((*this).Buffer as *mut c_void);
    }
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return (*this).W;
    }
    pub unsafe fn Blit(this: *mut Self, _a0: *mut GraphicBufferClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_Blit_111)).postfix_inc();
    }
    pub unsafe fn Texture_Fill_Rect(
        this: *mut Self,
        mut _a0: i32,
        mut _a1: i32,
        mut _a2: i32,
        mut _a3: i32,
        mut _a4: *mut u8,
        mut _a5: i32,
        mut _a6: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_TextureFill_112)).postfix_inc();
    }
    pub unsafe fn Draw_Line(
        this: *mut Self,
        mut _a0: i32,
        mut _a1: i32,
        mut _a2: i32,
        mut _a3: i32,
        mut _a4: u8,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_DrawLine_113)).postfix_inc();
    }
    pub unsafe fn Get_Graphic_Buffer(this: *mut Self) -> *mut GraphicBufferClass {
        return this;
    }
    pub unsafe fn Get_XPos(this: *mut Self) -> i32 {
        return 0;
    }
    pub unsafe fn Get_YPos(this: *mut Self) -> i32 {
        return 0;
    }
}
impl Default for GraphicBufferClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicBufferClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {
    pub Page: *mut GraphicBufferClass,
}
impl GraphicViewPortClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut pg: *mut GraphicBufferClass,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).Page).write(pg);
    }
    pub unsafe fn Lock(this: *mut Self) -> bool {
        return true;
    }
    pub unsafe fn Unlock(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoTypeClass {
    pub IniName: [c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,
}
impl TechnoTypeClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).IRTTI;
    }
}
impl Default for TechnoTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct UnitTypeClass {
    pub IniName: [c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,

    pub Type: UnitType,
}
impl Default for UnitTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingTypeClass {
    pub IniName: [c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,

    pub Type: StructType,
}
impl Default for BuildingTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InfantryTypeClass {
    pub IniName: [c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,

    pub Type: InfantryType,
}
impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AircraftTypeClass {
    pub IniName: [c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,

    pub Type: AircraftType,
}
impl Default for AircraftTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut t: UnitType) -> *const UnitTypeClass {
        let mut i: i32 = (t as i32);
        if ((i) < (0)) || ((i) >= (UnitType_UNIT_COUNT as i32)) {
            i = 0;
        }
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_UnitTypeTable_120))
            [(i) as usize];
    }
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut t: StructType) -> *const BuildingTypeClass {
        let mut i: i32 = (t as i32);
        if ((i) < (0)) || ((i) >= (StructType_STRUCT_COUNT as i32)) {
            i = 0;
        }
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_BuildingTypeTable_121))
            [(i) as usize];
    }
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut t: InfantryType) -> *const InfantryTypeClass {
        let mut i: i32 = (t as i32);
        if ((i) < (0)) || ((i) >= (InfantryType_INFANTRY_COUNT as i32)) {
            i = 0;
        }
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_InfantryTypeTable_122))
            [(i) as usize];
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut t: AircraftType) -> *const AircraftTypeClass {
        let mut i: i32 = (t as i32);
        if ((i) < (0)) || ((i) >= (AircraftType_AIRCRAFT_COUNT as i32)) {
            i = 0;
        }
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AircraftTypeTable_123))
            [(i) as usize];
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseTypeClass {
    pub House: HousesType,
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub Blockage: bool,
    pub IsDefeated: bool,
    pub IsActive: bool,
    pub IsHuman: bool,
    pub Class: *mut HouseTypeClass,
    pub ScreenShakeTime: i32,
}
impl HouseClass {
    pub unsafe fn Flag_To_Win(this: *mut Self) {}
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {
    pub IsInLimbo: bool,
    pub IsSelected: bool,
    pub RTTIValue: RTTIType,
    pub House: *mut HouseClass,
    pub Class: *mut TechnoTypeClass,
    pub Group: i32,
    pub TargetValue: i64,
    pub Coord: u64,
}
impl ObjectClass {
pub unsafe fn Can_Player_Move(this: *const Self) -> bool {
        return false;
    }
pub unsafe fn Can_Player_Fire(this: *const Self) -> bool {
        return false;
    }
pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).RTTIValue;
    }
pub unsafe fn Is_Selected_By_Player(this: *const Self) -> bool {
        return (*this).IsSelected;
    }
pub unsafe fn Center_Coord(this: *const Self) -> u64 {
        return (*this).Coord;
    }
pub unsafe fn As_Target(this: *const Self) -> i64 {
        return (*this).TargetValue;
    }
pub unsafe fn Owner(this: *const Self) -> HousesType {
        return if !((*this).House).is_null() {
            (*(*(*this).House).Class).House
        } else {
            HousesType_HOUSE_NONE
        };
    }
pub unsafe fn Select(this: *mut Self) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_Select_91)).postfix_inc();
        if !((*this).IsSelected) {
            (*this).IsSelected = true;
            (unsafe {
                ObjectVector::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
                    this,
                )
            });
        }
        return true;
    }
pub unsafe fn Unselect(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_Unselect_92)).postfix_inc();
        (*this).IsSelected = false;
        (unsafe {
            ObjectVector::Delete(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
                this,
            )
        });
    }
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectVector {
    pub P: [*mut ObjectClass; 128],
    pub N: i32,
}
impl ObjectVector {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn operator_index(this: *const Self, mut i: i32) -> *mut ObjectClass {
        return (*this).P[(i) as usize];
    }
    pub unsafe fn Add(this: *mut Self, mut o: *mut ObjectClass) {
        if (((*this).N) < (128)) {
            (*this).P[((*this).N.postfix_inc()) as usize] = o;
        }
    }
    pub unsafe fn Delete(this: *mut Self, mut o: *mut ObjectClass) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).N)) {
                'for_body: {
                    if (((*this).P[(i) as usize]) == (o)) {
                        {
                            let mut j: i32 = i;
                            'loop__2: while ((j) < (((*this).N) - (1))) {
                                'for_body_2: {
                                    (*this).P[(j) as usize] = (*this).P[((j) + (1)) as usize];
                                }
                                j.postfix_inc();
                            }
                        }
                        (*this).N.postfix_dec();
                        return;
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for ObjectVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectVector = std::mem::zeroed();
                
                __v
            }
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TechnoClass {
    pub IsInLimbo: bool,
    pub IsSelected: bool,
    pub RTTIValue: RTTIType,
    pub House: *mut HouseClass,
    pub Class: *mut TechnoTypeClass,
    pub Group: i32,
    pub TargetValue: i64,
    pub Coord: u64,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FootClass {
    pub IsInLimbo: bool,
    pub IsSelected: bool,
    pub RTTIValue: RTTIType,
    pub House: *mut HouseClass,
    pub Class: *mut TechnoTypeClass,
    pub Group: i32,
    pub TargetValue: i64,
    pub Coord: u64,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingClass {
    pub IsInLimbo: bool,
    pub IsSelected: bool,
    pub RTTIValue: RTTIType,
    pub House: *mut HouseClass,
    pub Class: *mut TechnoTypeClass,
    pub Group: i32,
    pub TargetValue: i64,
    pub Coord: u64,
}
impl BuildingClass {
    pub unsafe fn operator_eq(this: *const Self, mut t: StructType) -> bool {
        return (!((*this).Class).is_null()) && (((*(*this).Class).IType) == (t as i32));
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitClass {
    pub IsInLimbo: bool,
    pub IsSelected: bool,
    pub RTTIValue: RTTIType,
    pub House: *mut HouseClass,
    pub Class: *mut TechnoTypeClass,
    pub Group: i32,
    pub TargetValue: i64,
    pub Coord: u64,
}
impl UnitClass {
    pub unsafe fn operator_eq(this: *const Self, mut t: UnitType) -> bool {
        return (!((*this).Class).is_null()) && (((*(*this).Class).IType) == (t as i32));
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InfantryClass {
    pub IsInLimbo: bool,
    pub IsSelected: bool,
    pub RTTIValue: RTTIType,
    pub House: *mut HouseClass,
    pub Class: *mut TechnoTypeClass,
    pub Group: i32,
    pub TargetValue: i64,
    pub Coord: u64,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftClass {
    pub IsInLimbo: bool,
    pub IsSelected: bool,
    pub RTTIValue: RTTIType,
    pub House: *mut HouseClass,
    pub Class: *mut TechnoTypeClass,
    pub Group: i32,
    pub TargetValue: i64,
    pub Coord: u64,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AnimClass {
    pub IsInLimbo: bool,
    pub IsSelected: bool,
    pub RTTIValue: RTTIType,
    pub House: *mut HouseClass,
    pub Class: *mut TechnoTypeClass,
    pub Group: i32,
    pub TargetValue: i64,
    pub Coord: u64,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BulletClass {
    pub IsInLimbo: bool,
    pub IsSelected: bool,
    pub RTTIValue: RTTIType,
    pub House: *mut HouseClass,
    pub Class: *mut TechnoTypeClass,
    pub Group: i32,
    pub TargetValue: i64,
    pub Coord: u64,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingHeap {
    pub P: [*mut BuildingClass; 64],
    pub ActiveCount: i32,
}
impl BuildingHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut BuildingClass {
        return if (((i) >= (0)) && ((i) < ((*this).ActiveCount))) {
            (*this).P[(i) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
    pub unsafe fn Raw_Ptr(this: *const Self, mut i: i32) -> *mut BuildingClass {
        return (*this).P[(i) as usize];
    }
}
impl Default for BuildingHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingHeap = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct UnitHeap {
    pub P: [*mut UnitClass; 64],
    pub ActiveCount: i32,
}
impl UnitHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut UnitClass {
        return if (((i) >= (0)) && ((i) < ((*this).ActiveCount))) {
            (*this).P[(i) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
    pub unsafe fn Raw_Ptr(this: *const Self, mut i: i32) -> *mut UnitClass {
        return (*this).P[(i) as usize];
    }
}
impl Default for UnitHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitHeap = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InfantryHeap {
    pub P: [*mut InfantryClass; 64],
    pub ActiveCount: i32,
}
impl InfantryHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut InfantryClass {
        return if (((i) >= (0)) && ((i) < ((*this).ActiveCount))) {
            (*this).P[(i) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
    pub unsafe fn Raw_Ptr(this: *const Self, mut i: i32) -> *mut InfantryClass {
        return (*this).P[(i) as usize];
    }
}
impl Default for InfantryHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryHeap = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AircraftHeap {
    pub P: [*mut AircraftClass; 64],
    pub ActiveCount: i32,
}
impl AircraftHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut AircraftClass {
        return if (((i) >= (0)) && ((i) < ((*this).ActiveCount))) {
            (*this).P[(i) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
    pub unsafe fn Raw_Ptr(this: *const Self, mut i: i32) -> *mut AircraftClass {
        return (*this).P[(i) as usize];
    }
}
impl Default for AircraftHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftHeap = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AnimHeap {
    pub P: [*mut AnimClass; 64],
    pub ActiveCount: i32,
}
impl AnimHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut AnimClass {
        return if (((i) >= (0)) && ((i) < ((*this).ActiveCount))) {
            (*this).P[(i) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
    pub unsafe fn Raw_Ptr(this: *const Self, mut i: i32) -> *mut AnimClass {
        return (*this).P[(i) as usize];
    }
}
impl Default for AnimHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimHeap = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BulletHeap {
    pub P: [*mut BulletClass; 64],
    pub ActiveCount: i32,
}
impl BulletHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut BulletClass {
        return if (((i) >= (0)) && ((i) < ((*this).ActiveCount))) {
            (*this).P[(i) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
    pub unsafe fn Raw_Ptr(this: *const Self, mut i: i32) -> *mut BulletClass {
        return (*this).P[(i) as usize];
    }
}
impl Default for BulletHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletHeap = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TrapPtrStruct {
    pub All: *mut c_void,
    pub Aircraft: *mut AircraftClass,
    pub Anim: *mut AnimClass,
    pub Building: *mut BuildingClass,
    pub Bullet: *mut BulletClass,
    pub Infantry: *mut InfantryClass,
    pub Unit: *mut UnitClass,
}
impl Default for TrapPtrStruct {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TrapPtrStruct = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TrapObjectStruct {
    pub Ptr: TrapPtrStruct,
}
pub type EventClass_EventType = u8;
pub const EventClass_EventType_EMPTY: EventClass_EventType = 0;
pub const EventClass_EventType_ALLY: EventClass_EventType = 1;
pub const EventClass_EventType_MEGAMISSION: EventClass_EventType = 2;
pub const EventClass_EventType_IDLE: EventClass_EventType = 3;
pub const EventClass_EventType_SCATTER: EventClass_EventType = 4;
pub const EventClass_EventType_DESTRUCT: EventClass_EventType = 5;
pub const EventClass_EventType_DEPLOY: EventClass_EventType = 6;
pub const EventClass_EventType_PLACE: EventClass_EventType = 7;
pub const EventClass_EventType_OPTIONS: EventClass_EventType = 8;
pub const EventClass_EventType_GAMESPEED: EventClass_EventType = 9;
pub const EventClass_EventType_PRODUCE: EventClass_EventType = 10;
pub const EventClass_EventType_SUSPEND: EventClass_EventType = 11;
pub const EventClass_EventType_ABANDON: EventClass_EventType = 12;
pub const EventClass_EventType_PRIMARY: EventClass_EventType = 13;
pub const EventClass_EventType_SPECIAL_PLACE: EventClass_EventType = 14;
pub const EventClass_EventType_EXIT: EventClass_EventType = 15;
pub const EventClass_EventType_ANIMATION: EventClass_EventType = 16;
pub const EventClass_EventType_REPAIR: EventClass_EventType = 17;
pub const EventClass_EventType_SELL: EventClass_EventType = 18;
pub const EventClass_EventType_SPECIAL: EventClass_EventType = 19;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EventClass {
    pub Type: EventClass_EventType,
    pub Target: i64,
    pub Mission: i32,
    pub House: i32,
}
impl EventClass {
    pub unsafe fn construct_1(this: *mut Self, mut t: EventClass_EventType) {
        (&raw mut (*this).Type).write(t);
        (&raw mut (*this).Target).write(0_i64);
        (&raw mut (*this).Mission).write(0);
        (&raw mut (*this).House).write(0);
    }
    pub unsafe fn construct_2(this: *mut Self, mut t: EventClass_EventType, mut tg: i64) {
        (&raw mut (*this).Type).write(t);
        (&raw mut (*this).Target).write(tg);
        (&raw mut (*this).Mission).write(0);
        (&raw mut (*this).House).write(0);
    }
    pub unsafe fn construct_3(this: *mut Self, mut tg: i64, mut m: MissionType) {
        (&raw mut (*this).Type).write(EventClass_EventType_EMPTY);
        (&raw mut (*this).Target).write(tg);
        (&raw mut (*this).Mission).write((m as i32));
        (&raw mut (*this).House).write(0);
    }
    pub unsafe fn construct_4(this: *mut Self, mut t: EventClass_EventType, mut h: i32) {
        (&raw mut (*this).Type).write(t);
        (&raw mut (*this).Target).write(0_i64);
        (&raw mut (*this).Mission).write(0);
        (&raw mut (*this).House).write(h);
    }
}
impl Default for EventClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EventVector {
    pub P: [EventClass; 128],
    pub N: i32,
}
impl EventVector {
    pub unsafe fn Add(this: *mut Self, e: *const EventClass) {
        if (((*this).N) < (128)) {
            (*this).P[((*this).N.postfix_inc()) as usize] = (*e);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_OutListAdd_95)).postfix_inc();
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn operator_index(this: *mut Self, mut i: i32) -> *mut EventClass {
        return &mut (*this).P[(i) as usize];
    }
}
impl Default for EventVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventVector = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCFileClass {
    pub NameBuf: [c_char; 256],
    pub Available: bool,
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut n: *const c_char) {
        (&raw mut (*this).NameBuf).write([(0 as c_char); 256]);
        (&raw mut (*this).Available).write(false);
        (*this).NameBuf[(0) as usize] = ('\0' as c_char);
        if !(n).is_null() {
            (unsafe { cnc_strncpy((*this).NameBuf.as_mut_ptr(), n, 255_usize) });
        }
    }
    pub unsafe fn Is_Available(this: *const Self) -> bool {
        return (*this).Available;
    }
    pub unsafe fn Set_Name(this: *mut Self, mut n: *const c_char) {
        if !(n).is_null() {
            (unsafe { cnc_strncpy((*this).NameBuf.as_mut_ptr(), n, 255_usize) });
        }
    }
    pub unsafe fn Open(this: *mut Self, mut _a0: i32) {}
    pub unsafe fn Read(this: *mut Self, mut _a0: *mut c_void, mut _a1: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_RecordRead_102)).postfix_inc();
        return 0;
    }
    pub unsafe fn Write(this: *mut Self, mut _a0: *const c_void, mut _a1: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_RecordWrite_101)).postfix_inc();
        return 0;
    }
    pub unsafe fn Close(this: *mut Self) {}
    pub unsafe fn Seek(this: *mut Self, mut _a0: i32, mut _a1: i32) {}
    pub unsafe fn Size(this: *mut Self) -> i32 {
        return 0;
    }
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MessageClass {
    pub EditFlag: bool,
    pub InputResult: i32,
    pub ManageFlag: bool,
}
impl MessageClass {
    pub unsafe fn Get_Edit_Buf(this: *const Self) -> *const c_char {
        return if (*this).EditFlag {
            c"".as_ptr()
        } else {
            std::ptr::null()
        };
    }
    pub unsafe fn Add_Edit(
        this: *mut Self,
        mut _a0: i32,
        mut _a1: i32,
        mut _a2: *const c_char,
        mut _a3: i32,
    ) {
    }
    pub unsafe fn Add_Message(
        this: *mut Self,
        mut _a0: *const c_char,
        mut _a1: i32,
        mut _a2: i32,
        mut _a3: i32,
        mut _a4: u16,
        mut _a5: u16,
    ) {
    }
    pub unsafe fn Input(this: *mut Self, _a0: *mut i32) -> i32 {
        return (*this).InputResult;
    }
    pub unsafe fn Manage(this: *mut Self) -> bool {
        return (*this).ManageFlag;
    }
}
impl Default for MessageClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MessageClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct IPXAddressClass {}
impl Default for IPXAddressClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: IPXAddressClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_140 {
    pub NameCRC: u16,
    pub Buf: [c_char; 28],
    pub ID: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GPacketStruct {
    pub Command: i32,
    pub Name: [c_char; 80],
    pub Message: anon_140,
}
impl Default for GPacketStruct {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GPacketStruct = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type anon_145 = u32;
pub const anon_145_COMMAND_AND_CONQUER: anon_145 = 43521;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct IPXGlobalConnClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct IPXManagerClass {}
impl IPXManagerClass {
    pub unsafe fn Num_Connections(this: *mut Self) -> i32 {
        return 0;
    }
    pub unsafe fn Connection_ID(this: *mut Self, mut _a0: i32) -> i32 {
        return 0;
    }
    pub unsafe fn Connection_Address(this: *mut Self, mut _a0: i32) -> *mut IPXAddressClass {
        return (&raw mut (*a_146_get_mut())
            as *mut IPXAddressClass);
    }
    pub unsafe fn Connection_Name(this: *mut Self, mut _a0: i32) -> *const c_char {
        return c"".as_ptr();
    }
    pub unsafe fn Service(this: *mut Self) {}
    pub unsafe fn Get_Global_Message(
        this: *mut Self,
        mut _a0: *mut GPacketStruct,
        mut _a1: *mut i32,
        mut _a2: *mut IPXAddressClass,
        mut _a3: *mut i32,
    ) -> bool {
        return false;
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct a_146_SyncCell<T>(T);
impl<T> std::ops::Deref for a_146_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for a_146_SyncCell<T> {}
unsafe impl<T> Send for a_146_SyncCell<T> {}

unsafe fn __static_init_a_146() -> a_146_SyncCell<IPXAddressClass> {
    a_146_SyncCell(unsafe { 
    {
        let mut __v: IPXAddressClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static a_146: std::sync::OnceLock<a_146_SyncCell<IPXAddressClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn a_146_get() -> &'static IPXAddressClass {
    &a_146.get_or_init(|| unsafe { __static_init_a_146() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn a_146_get_mut() -> &'static mut IPXAddressClass {
    let cell = a_146.get_or_init(|| unsafe { __static_init_a_146() });
    &mut (*(cell as *const a_146_SyncCell<IPXAddressClass> as *mut a_146_SyncCell<IPXAddressClass>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct LayerClass {}
impl LayerClass {
    pub unsafe fn Sort(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DisplayClass {
    pub IsToRedraw: bool,
    pub TacticalCoord: u64,
    pub DesiredTacticalCoord: u64,
    pub Layer: [LayerClass; 4],
    pub SpecialGhost: *const c_void,
}
impl DisplayClass {
    pub unsafe fn Help_Text(this: *mut Self, mut _a0: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_HelpText_96)).postfix_inc();
    }
    pub unsafe fn Override_Mouse_Shape(this: *mut Self, mut _a0: i32, mut _a1: bool) {}
    pub unsafe fn Revert_Mouse_Shape(this: *mut Self) {}
    pub unsafe fn Prev_Object(this: *mut Self, mut o: *mut ObjectClass) -> *mut ObjectClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_PrevNext_108)).postfix_inc();
        return std::ptr::null_mut();
    }
    pub unsafe fn Next_Object(this: *mut Self, mut o: *mut ObjectClass) -> *mut ObjectClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_PrevNext_108)).postfix_inc();
        return std::ptr::null_mut();
    }
    pub unsafe fn Center_Map(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_CenterMap_93)).postfix_inc();
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut _a0: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_FlagRedraw_94)).postfix_inc();
    }
    pub unsafe fn Input(this: *mut Self, _a0: *mut i32, _a1: *mut i32, _a2: *mut i32) {}
    pub unsafe fn Render(this: *mut Self) {}
    pub unsafe fn Validate(this: *mut Self) -> bool {
        return true;
    }
    pub unsafe fn Set_Tactical_Position(this: *mut Self, mut c: u64) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_SetTactical_107)).postfix_inc();
        (*this).TacticalCoord = c;
        (*this).DesiredTacticalCoord = c;
    }
}
impl Default for DisplayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DisplayClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ThemeClass {}
impl ThemeClass {
    pub unsafe fn AI(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_ThemeAI_98)).postfix_inc();
    }
    pub unsafe fn What_Is_Playing(this: *mut Self) -> ThemeType {
        return ThemeType_THEME_NONE;
    }
    pub unsafe fn Queue_Song(this: *mut Self, mut _a0: ThemeType) {}
    pub unsafe fn Stop(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_ThemeStop_97)).postfix_inc();
    }
    pub unsafe fn Scan() {}
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct OptionsClass {
    pub GameSpeed: i32,
}
impl OptionsClass {
    pub unsafe fn Process(this: *mut Self) {}
}
impl Default for OptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OptionsClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialClass {
    pub IsFromWChat: bool,
}
impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SpecialClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DDEClass {}
impl DDEClass {
    pub unsafe fn Disable(this: *mut Self) {}
    pub unsafe fn Delete_MPlayer_Game_Info(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TcpipManagerClass {}
impl TcpipManagerClass {
    pub unsafe fn Close(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Keyboard {}
impl Keyboard {
    pub unsafe fn Clear() {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WWMouseClass {}
impl WWMouseClass {
    pub unsafe fn Erase_Mouse(this: *mut Self, mut _a0: *mut GraphicBufferClass, mut _a1: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_MouseErase_106)).postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct LogicClass {}
impl LogicClass {
    pub unsafe fn AI(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScoreClass {
    pub ElapsedTime: u64,
}
impl Default for ScoreClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScoreClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MixFileClass {}
impl MixFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut _a0: *const c_char) {}
    pub unsafe fn Retrieve(mut _a0: *const c_char) -> *const c_void {
        return std::ptr::null();
    }
}
impl Default for MixFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MixFileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TheaterDataType {
    pub Name: *const c_char,
    pub Root: *const c_char,
    pub Suffix: *const c_char,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCMessageBox {}
impl CCMessageBox {
    pub unsafe fn Process(
        this: *mut Self,
        mut _a0: *const c_char,
        mut _a1: *const c_char,
        mut _a2: *const c_char,
    ) -> i32 {
        return 0;
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InMainLoop_220_SyncCell<T>(T);
impl<T> std::ops::Deref for InMainLoop_220_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InMainLoop_220_SyncCell<T> {}
unsafe impl<T> Send for InMainLoop_220_SyncCell<T> {}

unsafe fn __static_init_InMainLoop_220() -> InMainLoop_220_SyncCell<bool> {
    InMainLoop_220_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static InMainLoop_220: std::sync::OnceLock<InMainLoop_220_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InMainLoop_220_get() -> &'static bool {
    &InMainLoop_220.get_or_init(|| unsafe { __static_init_InMainLoop_220() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InMainLoop_220_get_mut() -> &'static mut bool {
    let cell = InMainLoop_220.get_or_init(|| unsafe { __static_init_InMainLoop_220() });
    &mut (*(cell as *const InMainLoop_220_SyncCell<bool> as *mut InMainLoop_220_SyncCell<bool>)).0
}
pub unsafe fn Main_Game_221(mut argc: i32, mut argv: *mut *mut c_char) {
    let mut fade: bool = false;
    if !(unsafe { Init_Game_222(argc, argv) }) {
        return;
    }
    (unsafe { CCDebugString_223(c"C&C95 - Game initialisation complete.\n".as_ptr()) });
    'loop_: while (unsafe { Select_Game_224(fade) }) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_168)) {
            return;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_169)) = 0;
        fade = true;
        (unsafe {
            Fade_Palette_To_225(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118)).as_mut_ptr(),
                ((60) / (4)),
                std::ptr::null_mut(),
            )
        });
        (unsafe { Keyboard::Clear() });
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_191)) {
            (unsafe { Hide_Mouse_226() });
        } else {
            (unsafe { Show_Mouse_227() });
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_189)) =
            SpecialDialogType_SDLG_NONE;
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
            == (GameType_GAME_INTERNET as i32))
        {
            (unsafe { Register_Game_Start_Time_228() });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GameStatisticsPacketSent_180)) = false;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PacketLater_181)) =
                std::ptr::null_mut();
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ConnectionLost_182)) = false;
        } else {
            (unsafe {
                DDEClass::Disable(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_152)),
                )
            });
        }
        (*InMainLoop_220_get_mut()) = true;
        'loop__3: while true {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TotalLocks_184)) = 0;
            if (unsafe { Main_Loop_229() }) {
                break;
            }
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_189)) as i32)
                != (SpecialDialogType_SDLG_NONE as i32))
            {
                'switch: {
                    match {
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_189)) as i32)
                    } {
                        __v if __v == (SpecialDialogType_SDLG_SPECIAL as i32) => {
                            (unsafe {
                                DisplayClass::Help_Text(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_148,
                                    )),
                                    0,
                                )
                            });
                            (unsafe {
                                DisplayClass::Override_Mouse_Shape(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_148,
                                    )),
                                    (*MOUSE_NORMAL_82_get_mut()),
                                    false,
                                )
                            });
                            (unsafe { Special_Dialog_230() });
                            (unsafe {
                                DisplayClass::Revert_Mouse_Shape(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_148,
                                    )),
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_189)) =
                                SpecialDialogType_SDLG_NONE;
                            break 'switch;
                        }
                        __v if __v == (SpecialDialogType_SDLG_OPTIONS as i32) => {
                            (unsafe {
                                DisplayClass::Help_Text(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_148,
                                    )),
                                    0,
                                )
                            });
                            (unsafe {
                                DisplayClass::Override_Mouse_Shape(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_148,
                                    )),
                                    (*MOUSE_NORMAL_82_get_mut()),
                                    false,
                                )
                            });
                            (unsafe {
                                OptionsClass::Process(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Options_150,
                                    )),
                                )
                            });
                            (unsafe {
                                DisplayClass::Revert_Mouse_Shape(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_148,
                                    )),
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_189)) =
                                SpecialDialogType_SDLG_NONE;
                            break 'switch;
                        }
                        __v if __v == (SpecialDialogType_SDLG_SURRENDER as i32) => {
                            (unsafe {
                                DisplayClass::Help_Text(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_148,
                                    )),
                                    0,
                                )
                            });
                            (unsafe {
                                DisplayClass::Override_Mouse_Shape(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_148,
                                    )),
                                    (*MOUSE_NORMAL_82_get_mut()),
                                    false,
                                )
                            });
                            if (unsafe { Surrender_Dialog_231() }) {
                                (unsafe {
                                    let mut _e: EventClass = std::mem::zeroed();
                                    EventClass::construct_1(
                                        &raw mut _e,
                                        EventClass_EventType_DESTRUCT,
                                    );
                                    EventVector::Add(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut OutList_136,
                                        )),
                                        &mut _e,
                                    )
                                });
                            }
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_189)) =
                                SpecialDialogType_SDLG_NONE;
                            (unsafe {
                                DisplayClass::Revert_Mouse_Shape(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_148,
                                    )),
                                )
                            });
                            break 'switch;
                        }
                        _ => {
                            break 'switch;
                        }
                    }
                };
            };
        }
        (*InMainLoop_220_get_mut()) = false;
        if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut GameStatisticsPacketSent_180)))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut PacketLater_181)).is_null())
        {
            (unsafe { Send_Statistics_Packet_232() });
        }
        (unsafe {
            Fade_Palette_To_225(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_119)).as_mut_ptr(),
                ((60) / (2)),
                std::ptr::null_mut(),
            )
        });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_163)),
            )
        });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut RecordGame_192))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut SuperRecord_193))))
            || (*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_191))
        {
            (unsafe {
                CCFileClass::Close(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)),
                )
            });
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_191)) {
            'switch: {
                match { ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32) }
                {
                    __v if __v == (GameType_GAME_NULL_MODEM as i32)
                        || __v == (GameType_GAME_MODEM as i32) =>
                    {
                        break 'switch;
                    }
                    __v if __v == (GameType_GAME_IPX as i32) => {
                        (unsafe { Shutdown_Network_233() });
                        break 'switch;
                    }
                    __v if __v == (GameType_GAME_INTERNET as i32) => {
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_191)) {
            (unsafe { Show_Mouse_227() });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) = GameType_GAME_NORMAL;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_191)) = false;
        }
    }
    (unsafe { Free_Scenario_Descriptions_234() });
    (unsafe { Uninit_Game_235() });
}
pub unsafe fn Keyboard_Process_236(mut input: *mut i32) {
    let mut obj: *mut ObjectClass = std::ptr::null_mut();
    let mut index: i32 = 0_i32;
    if ((*input) == (*KN_NONE_7_get_mut())) {
        return;
    }
    (unsafe { Message_Input_237(input) });
    let mut plain: i32 = ((*input)
        & (!(((anon_6_WWKEY_SHIFT_BIT as i32) | (anon_6_WWKEY_ALT_BIT as i32))
            | (anon_6_WWKEY_CTRL_BIT as i32))));
    if ((*input)
        == ((*KN_W_40_get_mut())
            | (*KN_ALT_BIT_70_get_mut())))
    {
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157))).Blockage = false;
        (unsafe {
            HouseClass::Flag_To_Win(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157))),
            )
        });
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_176))
        && ((*input) == (*KN_SLASH_44_get_mut()))
    {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
            != (GameType_GAME_NORMAL as i32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_189)) =
                SpecialDialogType_SDLG_SPECIAL;
            (*input) = (*KN_NONE_7_get_mut());
        } else {
            (unsafe { Special_Dialog_230() });
        }
    }
    if ((*input) == (*KN_SPACE_45_get_mut()))
        || ((*input) == (*KN_ESC_46_get_mut()))
    {
        (unsafe {
            DisplayClass::Help_Text(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                0,
            )
        });
        (unsafe { Queue_Options_238() });
        (*input) = (*KN_NONE_7_get_mut());
    }
    let mut action: i32 = 0;
    if (((*input) & (anon_6_WWKEY_SHIFT_BIT as i32)) != 0) {
        action = 1;
    }
    if (((*input) & (anon_6_WWKEY_ALT_BIT as i32)) != 0) {
        action = 3;
    }
    if (((*input) & (anon_6_WWKEY_CTRL_BIT as i32)) != 0) {
        action = 2;
    }
    'switch: {match (unsafe { KN_To_VK_73(plain,) }) {
        __v if __v == 36 => {
            if ((unsafe {
                ObjectVector::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
                )
            }) != 0)
            {
                (unsafe {
                    DisplayClass::Center_Map(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                    )
                });
                (unsafe {
                    DisplayClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                        true,
                    )
                });
                break 'switch;
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    UnitHeap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_127)),
                    )
                }))
            {
                'for_body: {
                    let mut unit: *mut UnitClass = (unsafe {
                        UnitHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_127)),
                            index,
                        )
                    });
                    if (((!(unit).is_null()) && (!((*unit).IsInLimbo)))
                        && (((*unit).House)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157))))
                        && (unsafe {
                            UnitClass::operator_eq(&raw const (*unit), UnitType_UNIT_MCV)
                        })
                    {
                        (unsafe { Unselect_All_239() });
                        (unsafe { ObjectClass::Select(&raw mut (*unit) as *mut ObjectClass) });
                        break 'loop_;
                    }
                }
                index.postfix_inc();
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    BuildingHeap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_126)),
                    )
                }))
            {
                'for_body: {
                    let mut building: *mut BuildingClass = (unsafe {
                        BuildingHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_126,
                            )),
                            index,
                        )
                    });
                    if (((!(building).is_null()) && (!((*building).IsInLimbo)))
                        && (((*building).House)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157))))
                        && (unsafe {
                            BuildingClass::operator_eq(
                                &raw const (*building),
                                StructType_STRUCT_CONST,
                            )
                        })
                    {
                        (unsafe { Unselect_All_239() });
                        (unsafe { ObjectClass::Select(&raw mut (*building) as *mut ObjectClass) });
                        break 'loop_;
                    }
                }
                index.postfix_inc();
            }
            (unsafe {
                DisplayClass::Center_Map(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                )
            });
            (unsafe {
                DisplayClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                    true,
                )
            });
            break 'switch;
        
        }
        __v if __v == 72 => {
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    UnitHeap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_127)),
                    )
                }))
            {
                'for_body: {
                    let mut unit: *mut UnitClass = (unsafe {
                        UnitHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_127)),
                            index,
                        )
                    });
                    if (((!(unit).is_null()) && (!((*unit).IsInLimbo)))
                        && (((*unit).House)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157))))
                        && (unsafe {
                            UnitClass::operator_eq(&raw const (*unit), UnitType_UNIT_MCV)
                        })
                    {
                        (unsafe { Unselect_All_239() });
                        (unsafe { ObjectClass::Select(&raw mut (*unit) as *mut ObjectClass) });
                        break 'loop_;
                    }
                }
                index.postfix_inc();
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    BuildingHeap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_126)),
                    )
                }))
            {
                'for_body: {
                    let mut building: *mut BuildingClass = (unsafe {
                        BuildingHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_126,
                            )),
                            index,
                        )
                    });
                    if (((!(building).is_null()) && (!((*building).IsInLimbo)))
                        && (((*building).House)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157))))
                        && (unsafe {
                            BuildingClass::operator_eq(
                                &raw const (*building),
                                StructType_STRUCT_CONST,
                            )
                        })
                    {
                        (unsafe { Unselect_All_239() });
                        (unsafe { ObjectClass::Select(&raw mut (*building) as *mut ObjectClass) });
                        break 'loop_;
                    }
                }
                index.postfix_inc();
            }
            (unsafe {
                DisplayClass::Center_Map(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                )
            });
            (unsafe {
                DisplayClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                    true,
                )
            });
            break 'switch;
        }
        __v if __v == 78 => {
            if (action != 0) {
                obj = (unsafe {
                    DisplayClass::Prev_Object(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                        if ((unsafe {
                            ObjectVector::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_125,
                                )),
                            )
                        }) != 0)
                        {
                            (unsafe {
                                ObjectVector::operator_index(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_125,
                                    )),
                                    0,
                                )
                            })
                        } else {
                            std::ptr::null_mut()
                        },
                    )
                });
            } else {
                obj = (unsafe {
                    DisplayClass::Next_Object(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                        if ((unsafe {
                            ObjectVector::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_125,
                                )),
                            )
                        }) != 0)
                        {
                            (unsafe {
                                ObjectVector::operator_index(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_125,
                                    )),
                                    0,
                                )
                            })
                        } else {
                            std::ptr::null_mut()
                        },
                    )
                });
            }
            if !(obj).is_null() {
                (unsafe { Unselect_All_239() });
                (unsafe { ObjectClass::Select(&raw mut (*obj) as *mut ObjectClass) });
                (unsafe {
                    DisplayClass::Center_Map(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                    )
                });
                (unsafe {
                    DisplayClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                        true,
                    )
                });
            }
            break 'switch;
        }
        __v if __v == 82 => {
            if !((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157))).IsDefeated) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_189)) =
                    SpecialDialogType_SDLG_SURRENDER;
                (*input) = (*KN_NONE_7_get_mut());
            }
            break 'switch;
        }
        __v if __v == 65 => {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
                != (GameType_GAME_NORMAL as i32))
                || (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_176))
            {
                if ((unsafe {
                    ObjectVector::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_125,
                        )),
                    )
                }) != 0)
                    && (!((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157)))
                        .IsDefeated))
                {
                    if (((unsafe {
                        ObjectClass::Owner(
                            &raw const (*(unsafe {
                                ObjectVector::operator_index(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_125,
                                    )),
                                    0,
                                )
                            })
                            .cast_const()),
                        )
                    }) as i32)
                        != ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157)))
                            .Class)
                            .House as i32))
                    {
                        (unsafe {
                            let mut _e: EventClass = std::mem::zeroed();
                            EventClass::construct_4(
                                &raw mut _e,
                                EventClass_EventType_ALLY,
                                ((unsafe {
                                    ObjectClass::Owner(
                                        &raw const (*(unsafe {
                                            ObjectVector::operator_index(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut CurrentObject_125,
                                                )),
                                                0,
                                            )
                                        })
                                        .cast_const()),
                                    )
                                }) as i32),
                            );
                            EventVector::Add(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut OutList_136,
                                )),
                                &mut _e,
                            )
                        });
                    }
                }
            }
            break 'switch;
        }
        __v if __v == 118 || __v == 119 || __v == 120 || __v == 121 => {
            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_177)) {
                (unsafe { Handle_View_240(((unsafe { KN_To_VK_73(plain) }) - (118)), action) });
            }
            break 'switch;
        }
        __v if __v == 49
            || __v == 50
            || __v == 51
            || __v == 52
            || __v == 53
            || __v == 54
            || __v == 55
            || __v == 56
            || __v == 57
            || __v == 48 =>
        {
            (unsafe { Handle_Team_241(((unsafe { KN_To_VK_73(plain) }) - (49)), action) });
            break 'switch;
        }
        __v if __v == 83 => {
            if ((unsafe {
                ObjectVector::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
                )
            }) != 0)
            {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            ObjectVector::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_125,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut tech: *const ObjectClass = (unsafe {
                                ObjectVector::operator_index(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_125,
                                    )),
                                    index,
                                )
                            })
                            .cast_const();
                            if (!(tech).is_null())
                                && ((unsafe { ObjectClass::Can_Player_Move(&raw const (*tech) as *const ObjectClass) })
                                    || ((unsafe {
                                        ObjectClass::Can_Player_Fire(&raw const (*tech) as *const ObjectClass)
                                    }) && (((unsafe {
                                        ObjectClass::What_Am_I(&raw const (*tech) as *const ObjectClass)
                                    }) as i32)
                                        != (RTTIType_RTTI_BUILDING as i32))))
                            {
                                (unsafe {
                                    let mut _e: EventClass = std::mem::zeroed();
                                    EventClass::construct_2(
                                        &raw mut _e,
                                        EventClass_EventType_IDLE,
                                        (unsafe { ObjectClass::As_Target(&raw const (*tech) as *const ObjectClass) }),
                                    );
                                    EventVector::Add(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut OutList_136,
                                        )),
                                        &mut _e,
                                    )
                                });
                            }
                        }
                        index.postfix_inc();
                    }
                }
            }
            break 'switch;
        }
        __v if __v == 88 => {
            if ((unsafe {
                ObjectVector::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
                )
            }) != 0)
            {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            ObjectVector::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_125,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut tech: *const ObjectClass = (unsafe {
                                ObjectVector::operator_index(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_125,
                                    )),
                                    index,
                                )
                            })
                            .cast_const();
                            if (!(tech).is_null())
                                && (unsafe { ObjectClass::Can_Player_Move(&raw const (*tech) as *const ObjectClass) })
                            {
                                (unsafe {
                                    let mut _e: EventClass = std::mem::zeroed();
                                    EventClass::construct_2(
                                        &raw mut _e,
                                        EventClass_EventType_SCATTER,
                                        (unsafe { ObjectClass::As_Target(&raw const (*tech) as *const ObjectClass) }),
                                    );
                                    EventVector::Add(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut OutList_136,
                                        )),
                                        &mut _e,
                                    )
                                });
                            }
                        }
                        index.postfix_inc();
                    }
                }
            }
            break 'switch;
        }
        __v if __v == 71 => {
            if ((unsafe {
                ObjectVector::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
                )
            }) != 0)
            {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            ObjectVector::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_125,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut tech: *const ObjectClass = (unsafe {
                                ObjectVector::operator_index(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_125,
                                    )),
                                    index,
                                )
                            })
                            .cast_const();
                            if ((!(tech).is_null())
                                && (unsafe { ObjectClass::Can_Player_Move(&raw const (*tech) as *const ObjectClass) }))
                                && (unsafe { ObjectClass::Can_Player_Fire(&raw const (*tech) as *const ObjectClass) })
                            {
                                (unsafe {
                                    let mut _e: EventClass = std::mem::zeroed();
                                    EventClass::construct_3(
                                        &raw mut _e,
                                        (unsafe { ObjectClass::As_Target(&raw const (*tech) as *const ObjectClass) }),
                                        MissionType_MISSION_GUARD_AREA,
                                    );
                                    EventVector::Add(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut OutList_136,
                                        )),
                                        &mut _e,
                                    )
                                });
                            }
                        }
                        index.postfix_inc();
                    }
                }
            }
            break 'switch;
        }
        _ => {
            break 'switch;
        }
    }};
}
pub unsafe fn Message_Input_237(mut input: *mut i32) {
    let mut rc: i32 = 0_i32;
    let mut txt: [c_char; 96] = [(0 as c_char); 96];
    let mut id: i32 = 0_i32;
    let mut factor: i32 = if ((unsafe {
        GraphicBufferClass::Get_Width(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_161)),
        )
    }) == (320))
    {
        1
    } else {
        2
    };
    if (((*input) >= (*KN_F1_47_get_mut()))
        && ((*input)
            < ((*KN_F1_47_get_mut())
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_195)))))
        && ((unsafe {
            MessageClass::Get_Edit_Buf(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_139)),
            )
        })
        .is_null())
    {
        {
            let mut __tmp_0 = { (txt.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_0 as *mut u8;
            for offset in 0..40_usize {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
            == (GameType_GAME_NULL_MODEM as i32))
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
                == (GameType_GAME_MODEM as i32))
        {
            if ((*input) == (*KN_F1_47_get_mut()))
                || ((*input)
                    == (((*KN_F1_47_get_mut())
                        + (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_195)))
                        - (1)))
            {
                (unsafe { cnc_strcpy(txt.as_mut_ptr(), (unsafe { Text_String_243(295) })) });
                (unsafe {
                    MessageClass::Add_Edit(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_139)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_197))
                            [(*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_196))
                                as usize],
                        (((anon_83_TPF_6PT_GRAD as i32) | (anon_83_TPF_USE_GRAD_PAL as i32))
                            | (anon_83_TPF_FULLSHADOW as i32)),
                        (txt.as_mut_ptr()).cast_const(),
                        ((180) * (factor)),
                    )
                });
                (unsafe {
                    DisplayClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                        false,
                    )
                });
            }
        } else {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
                == (GameType_GAME_IPX as i32))
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
                    == (GameType_GAME_INTERNET as i32))
            {
                if ((*input)
                    == (((*KN_F1_47_get_mut())
                        + (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_195)))
                        - (1)))
                    && ((unsafe {
                        MessageClass::Get_Edit_Buf(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Messages_139,
                            )),
                        )
                    })
                    .is_null())
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MessageAddress_194)) = {
                        let mut __v: IPXAddressClass = std::mem::zeroed();
                        
                        __v
                    };
                    (unsafe { cnc_strcpy(txt.as_mut_ptr(), (unsafe { Text_String_243(294) })) });
                    (unsafe {
                        MessageClass::Add_Edit(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_139)),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_197))
                                [(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut MPlayerColorIdx_196,
                                )) as usize],
                            (((anon_83_TPF_6PT_GRAD as i32) | (anon_83_TPF_USE_GRAD_PAL as i32))
                                | (anon_83_TPF_FULLSHADOW as i32)),
                            (txt.as_mut_ptr()).cast_const(),
                            ((180) * (factor)),
                        )
                    });
                    (unsafe {
                        DisplayClass::Flag_To_Redraw(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                            false,
                        )
                    });
                } else {
                    if (unsafe {
                        MessageClass::Get_Edit_Buf(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Messages_139,
                            )),
                        )
                    })
                    .is_null()
                    {
                        if (((*input) - (*KN_F1_47_get_mut()))
                            < (unsafe {
                                IPXManagerClass::Num_Connections(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Ipx_147,
                                    )),
                                )
                            }))
                            && (!(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MPlayerObiWan_198,
                            )))
                        {
                            id = (unsafe {
                                IPXManagerClass::Connection_ID(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Ipx_147,
                                    )),
                                    ((*input)
                                        - (*KN_F1_47_get_mut())),
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MessageAddress_194)) =
                                (*(unsafe {
                                    IPXManagerClass::Connection_Address(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Ipx_147,
                                        )),
                                        id,
                                    )
                                }));
                            (unsafe {
                                cnc_sprintf(
                                    txt.as_mut_ptr(),
                                    (unsafe { Text_String_243(293) }),
                                    Box::new([cnc_conquer_crt_str(unsafe {
                                        IPXManagerClass::Connection_Name(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Ipx_147,
                                            )),
                                            id,
                                        )
                                    })]),
                                )
                            });
                            (unsafe {
                                MessageClass::Add_Edit(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Messages_139,
                                    )),
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerTColors_197,
                                    ))
                                        [(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut MPlayerColorIdx_196,
                                        )) as usize],
                                    (((anon_83_TPF_6PT_GRAD as i32)
                                        | (anon_83_TPF_USE_GRAD_PAL as i32))
                                        | (anon_83_TPF_FULLSHADOW as i32)),
                                    (txt.as_mut_ptr()).cast_const(),
                                    ((180) * (factor)),
                                )
                            });
                            (unsafe {
                                DisplayClass::Flag_To_Redraw(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_148,
                                    )),
                                    false,
                                )
                            });
                        }
                    }
                }
            }
        }
    }
    if ((*input) >= (*KN_F1_47_get_mut()))
        && ((*input) <= (*KN_F10_56_get_mut()))
    {
        return;
    }
    if ((*input) >= (*KN_F11_57_get_mut()))
        && ((*input) <= (*KN_F12_58_get_mut()))
    {
        return;
    }
    rc = (unsafe {
        MessageClass::Input(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_139)),
            input,
        )
    });
    if ((rc) == (1)) {
        (unsafe {
            DisplayClass::Flag_To_Redraw(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                false,
            )
        });
    }
    if ((rc) == (2)) {
        (unsafe {
            DisplayClass::Flag_To_Redraw(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                false,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)).IsToRedraw = true;
    }
    if ((rc) == (3)) {}
}
pub unsafe fn Color_Cycle_245() -> bool {
    let mut changed: bool = false;
    if !((unsafe {
        CountDownTimerClass::Time(
            &raw mut (*_ftimer_247_get_mut()),
        )
    }) != 0)
    {
        (unsafe {
            CountDownTimerClass::Set_3(
                &raw mut (*_ftimer_247_get_mut()),
                ((60) / (8)),
            )
        });
        if (*_up_248_get_mut()) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(767) as usize] =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(767) as usize]
                    as i32)
                    + 5) as u8;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(766) as usize] =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(766) as usize]
                    as i32)
                    + 5) as u8;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(765) as usize] =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(765) as usize]
                    as i32)
                    + 5) as u8;
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(767) as usize]
                as i32)
                > (63))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(767) as usize] =
                    63_u8;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(766) as usize] =
                    63_u8;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(765) as usize] =
                    63_u8;
                (*_up_248_get_mut()) = false;
            }
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(767) as usize] =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(767) as usize]
                    as i32)
                    - 5) as u8;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(766) as usize] =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(766) as usize]
                    as i32)
                    - 5) as u8;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(765) as usize] =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(765) as usize]
                    as i32)
                    - 5) as u8;
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(767) as usize]
                as u32)
                < (16_u32))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(767) as usize] =
                    16_u8;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(766) as usize] =
                    16_u8;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(765) as usize] =
                    16_u8;
                (*_up_248_get_mut()) = true;
            }
        }
        changed = true;
    }
    if !((unsafe {
        CountDownTimerClass::Time(
            &raw mut (*_timer_246_get_mut()),
        )
    }) != 0)
    {
        let mut colors: [u8; 3] = [0_u8; 3];
        (unsafe {
            CountDownTimerClass::Set_3(
                &raw mut (*_timer_246_get_mut()),
                ((60) / (4)),
            )
        });
        {
            let mut __tmp_1 = { (colors.as_mut_ptr() as *mut c_void) };
            if ::std::mem::size_of::<[u8; 3]>() != 0 {
                ::std::ptr::copy(
                    ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))
                        [((((224) + (32)) - (1)) * (3)) as usize] as *mut u8)
                        as *const c_void),
                    __tmp_1,
                    ::std::mem::size_of::<[u8; 3]>(),
                )
            }
            __tmp_1
        };
        {
            if ((((32) - (1)) * (3)) as usize) != 0 {
                ::std::ptr::copy(
                    ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))
                        [((224) * (3)) as usize] as *mut u8)
                        as *const c_void),
                    ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))
                        [(((224) + (1)) * (3)) as usize] as *mut u8)
                        as *mut c_void),
                    ((((32) - (1)) * (3)) as usize),
                )
            }
            ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))
                [(((224) + (1)) * (3)) as usize] as *mut u8) as *mut c_void)
        };
        {
            let mut __tmp_2 = { (colors.as_mut_ptr() as *const c_void) };
            if ::std::mem::size_of::<[u8; 3]>() != 0 {
                ::std::ptr::copy(
                    __tmp_2,
                    ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))
                        [((224) * (3)) as usize] as *mut u8)
                        as *mut c_void),
                    ::std::mem::size_of::<[u8; 3]>(),
                )
            }
            ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))
                [((224) * (3)) as usize] as *mut u8) as *mut c_void)
        };
        changed = true;
    }
    if changed {
        (unsafe { Wait_Vert_Blank_249() });
        (unsafe {
            Set_Palette_250(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118)).as_mut_ptr(),
            )
        });
        return (true);
    }
    return (false);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _timer_246_SyncCell<T>(T);
impl<T> std::ops::Deref for _timer_246_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _timer_246_SyncCell<T> {}
unsafe impl<T> Send for _timer_246_SyncCell<T> {}

unsafe fn __static_init__timer_246() -> _timer_246_SyncCell<CountDownTimerClass> {
    _timer_246_SyncCell(unsafe { 
        {
            let mut __v: CountDownTimerClass = std::mem::zeroed();
            CountDownTimerClass::construct_1(&raw mut __v, 0, 0_i64);
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static _timer_246: std::sync::OnceLock<_timer_246_SyncCell<CountDownTimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _timer_246_get() -> &'static CountDownTimerClass {
    &_timer_246.get_or_init(|| unsafe { __static_init__timer_246() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _timer_246_get_mut() -> &'static mut CountDownTimerClass {
    let cell = _timer_246.get_or_init(|| unsafe { __static_init__timer_246() });
    &mut (*(cell as *const _timer_246_SyncCell<CountDownTimerClass> as *mut _timer_246_SyncCell<CountDownTimerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _ftimer_247_SyncCell<T>(T);
impl<T> std::ops::Deref for _ftimer_247_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _ftimer_247_SyncCell<T> {}
unsafe impl<T> Send for _ftimer_247_SyncCell<T> {}

unsafe fn __static_init__ftimer_247() -> _ftimer_247_SyncCell<CountDownTimerClass> {
    _ftimer_247_SyncCell(unsafe { 
        {
            let mut __v: CountDownTimerClass = std::mem::zeroed();
            CountDownTimerClass::construct_1(&raw mut __v, 0, 0_i64);
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static _ftimer_247: std::sync::OnceLock<_ftimer_247_SyncCell<CountDownTimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _ftimer_247_get() -> &'static CountDownTimerClass {
    &_ftimer_247.get_or_init(|| unsafe { __static_init__ftimer_247() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _ftimer_247_get_mut() -> &'static mut CountDownTimerClass {
    let cell = _ftimer_247.get_or_init(|| unsafe { __static_init__ftimer_247() });
    &mut (*(cell as *const _ftimer_247_SyncCell<CountDownTimerClass> as *mut _ftimer_247_SyncCell<CountDownTimerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _up_248_SyncCell<T>(T);
impl<T> std::ops::Deref for _up_248_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _up_248_SyncCell<T> {}
unsafe impl<T> Send for _up_248_SyncCell<T> {}

unsafe fn __static_init__up_248() -> _up_248_SyncCell<bool> {
    _up_248_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static _up_248: std::sync::OnceLock<_up_248_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _up_248_get() -> &'static bool {
    &_up_248.get_or_init(|| unsafe { __static_init__up_248() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _up_248_get_mut() -> &'static mut bool {
    let cell = _up_248.get_or_init(|| unsafe { __static_init__up_248() });
    &mut (*(cell as *const _up_248_SyncCell<bool> as *mut _up_248_SyncCell<bool>)).0
}
pub unsafe fn Call_Back_251() {
    let mut i: i32 = 0_i32;
    let mut id: i32 = 0_i32;
    let mut color: i32 = 0_i32;
    let mut magic_number: u16 = 0_u16;
    let mut crc: u16 = 0_u16;
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut SampleType_186)) != 0) {
        (unsafe {
            ThemeClass::AI(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_149)))
        });
        (unsafe { Speak_AI_252() });
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
        == (GameType_GAME_IPX as i32))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
            == (GameType_GAME_INTERNET as i32))
    {
        (unsafe {
            IPXManagerClass::Service(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_147)),
            )
        });
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut NetOpen_209)) {
            if (unsafe {
                IPXManagerClass::Get_Global_Message(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_147)),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_141))
                        as *mut GPacketStruct),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacketlen_142))
                        as *mut i32),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GAddress_143))
                        as *mut IPXAddressClass),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GProductID_144))
                        as *mut i32),
                )
            }) {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GProductID_144))
                    == (anon_145_COMMAND_AND_CONQUER as i32))
                {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_141)).Command)
                        == (anon_1_NET_SIGN_OFF as i32))
                    {
                        i = 0;
                        'loop_: while ((i)
                            < (unsafe {
                                IPXManagerClass::Num_Connections(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Ipx_147,
                                    )),
                                )
                            }))
                        {
                            'for_body: {
                                id = (unsafe {
                                    IPXManagerClass::Connection_ID(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Ipx_147,
                                        )),
                                        i,
                                    )
                                });
                                if (!(cnc_strcmp(
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_141))
                                        .Name
                                        .as_mut_ptr())
                                    .cast_const(),
                                    (unsafe {
                                        IPXManagerClass::Connection_Name(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Ipx_147,
                                            )),
                                            id,
                                        )
                                    }),
                                ) != 0))
                                    && (unsafe {
                                        ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut GAddress_143,
                                            ))) == ((*(unsafe {
                                                IPXManagerClass::Connection_Address(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Ipx_147,
                                                    )),
                                                    id,
                                                )
                                            })))
                                    })
                                {
                                    (unsafe {
                                        CCDebugString_223(
                                            c"C&C95 = Destroying connection due to sign off\n"
                                                .as_ptr(),
                                        )
                                    });
                                    (unsafe { Destroy_Connection_253(id, 0) });
                                }
                            }
                            i.postfix_inc();
                        }
                    } else {
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_141)).Command)
                            == (anon_1_NET_MESSAGE as i32))
                        {
                            let mut msg_ok: bool = false;
                            let mut txt: [c_char; 80] = [(0 as c_char); 80];
                            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut NetProtect_210)) {
                                msg_ok = true;
                            } else {
                                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_141))
                                    .Message
                                    .NameCRC as i32)
                                    == ((unsafe {
                                        Compute_Name_CRC_254(
                                            ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut MPlayerGameName_200,
                                            ))
                                            .as_mut_ptr())
                                            .cast_const(),
                                        )
                                    }) as i32))
                                {
                                    msg_ok = true;
                                } else {
                                    msg_ok = false;
                                }
                            }
                            if msg_ok {
                                (unsafe {
                                    cnc_sprintf(
                                        txt.as_mut_ptr(),
                                        (unsafe { Text_String_243(337) }),
                                        Box::new([
                                            cnc_conquer_crt_str(((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_141)).Name.as_mut_ptr() as *const c_char)),
                                            cnc_conquer_crt_str(((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_141)).Message.Buf.as_mut_ptr() as *const c_char)),
                                        ]),
                                    )
                                });
                                magic_number = (*(((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut GPacket_141,
                                ))
                                .Message
                                .Buf
                                .as_mut_ptr()
                                .offset((28) as isize)
                                .offset(-((4) as isize)))
                                    as *mut u16));
                                crc = (*(((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut GPacket_141,
                                ))
                                .Message
                                .Buf
                                .as_mut_ptr()
                                .offset((28) as isize)
                                .offset(-((2) as isize)))
                                    as *mut u16));
                                color = (unsafe {
                                    MPlayerID_To_ColorIndex_255(
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut GPacket_141,
                                        ))
                                        .Message
                                        .ID,
                                    )
                                });
                                (unsafe {
                                    MessageClass::Add_Message(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Messages_139,
                                        )),
                                        (txt.as_mut_ptr()).cast_const(),
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut MPlayerTColors_197,
                                        ))[(color) as usize],
                                        (((anon_83_TPF_6PT_GRAD as i32)
                                            | (anon_83_TPF_USE_GRAD_PAL as i32))
                                            | (anon_83_TPF_FULLSHADOW as i32)),
                                        600,
                                        magic_number,
                                        crc,
                                    )
                                });
                                (unsafe {
                                    DisplayClass::Flag_To_Redraw(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_148,
                                        )),
                                        false,
                                    )
                                });
                                if (cnc_strlen(
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_141))
                                        .Message
                                        .Buf
                                        .as_mut_ptr())
                                    .cast_const(),
                                ) != 0)
                                {
                                    (unsafe {
                                        cnc_strcpy(
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut LastMessage_211,
                                            ))
                                            .as_mut_ptr(),
                                            ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut GPacket_141,
                                            ))
                                            .Message
                                            .Buf
                                            .as_mut_ptr())
                                            .cast_const(),
                                        )
                                    });
                                }
                            }
                        } else {
                            (unsafe {
                                Process_Global_Packet_256(
                                    (&raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GPacket_141,
                                    )) as *mut GPacketStruct),
                                    (&raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GAddress_143,
                                    ))
                                        as *mut IPXAddressClass),
                                )
                            });
                        }
                    }
                }
            }
        }
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
        == (GameType_GAME_NULL_MODEM as i32))
        || ((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
            == (GameType_GAME_MODEM as i32))
            && (*std::cell::LazyCell::force_mut(&mut *&raw mut ModemService_201)))
    {}
}
pub unsafe fn Language_Name_257(mut basename: *const c_char) -> *const c_char {
    if !(!(basename).is_null()) {
        return std::ptr::null();
    }
    (unsafe {
        cnc_sprintf(
            (*_fullname_258_get_mut()).as_mut_ptr(),
            c"%s.ENG".as_ptr(),
            Box::new([cnc_conquer_crt_str(basename)]),
        )
    });
    return ((*_fullname_258_get_mut()).as_mut_ptr())
        .cast_const();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _fullname_258_SyncCell<T>(T);
impl<T> std::ops::Deref for _fullname_258_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _fullname_258_SyncCell<T> {}
unsafe impl<T> Send for _fullname_258_SyncCell<T> {}

unsafe fn __static_init__fullname_258() -> _fullname_258_SyncCell<[c_char; 512]> {
    _fullname_258_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static _fullname_258: std::sync::OnceLock<_fullname_258_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _fullname_258_get() -> &'static [c_char; 512] {
    &_fullname_258.get_or_init(|| unsafe { __static_init__fullname_258() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _fullname_258_get_mut() -> &'static mut [c_char; 512] {
    let cell = _fullname_258.get_or_init(|| unsafe { __static_init__fullname_258() });
    &mut (*(cell as *const _fullname_258_SyncCell<[c_char; 512]> as *mut _fullname_258_SyncCell<[c_char; 512]>)).0
}
pub unsafe fn Source_From_Name_259(mut name: *const c_char) -> SourceType {
    if !(name).is_null() {
        {
            let mut source: SourceType = SourceType_SOURCE_FIRST;
            'loop_: while ((source as i32) < (SourceType_SOURCE_COUNT as i32)) {
                'for_body: {
                    if ((unsafe {
                        stricmp_2(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut SourceName_218))
                                [(source) as usize],
                            name,
                        )
                    }) == (0))
                    {
                        return (source);
                    }
                }
                (unsafe {
                    let _s: *mut SourceType = &mut source;
                    operator_post_inc_77(_s, 0)
                });
            }
        }
    }
    return (SourceType_SOURCE_NONE);
}
pub unsafe fn Name_From_Source_260(mut source: SourceType) -> *const c_char {
    if ((source as u32) < (SourceType_SOURCE_COUNT as u32)) {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut SourceName_218))
            [(source) as usize]);
    }
    return (c"None").as_ptr();
}
pub unsafe fn Theater_From_Name_261(mut name: *const c_char) -> TheaterType {
    let mut index: TheaterType = (0 as c_char);
    if !(name).is_null() {
        index = TheaterType_THEATER_FIRST;
        'loop_: while ((index as i32) < (TheaterType_THEATER_COUNT as i32)) {
            'for_body: {
                if ((unsafe {
                    stricmp_2(
                        name,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_217))
                            [(index) as usize]
                            .Name,
                    )
                }) == (0))
                {
                    return (index);
                }
            }
            (unsafe {
                let _t: *mut TheaterType = &mut index;
                operator_post_inc_75(_t, 0)
            });
        }
    }
    return (TheaterType_THEATER_NONE);
}
pub unsafe fn KN_To_Facing_262(mut input: i32) -> FacingType {
    input &= !(((*KN_ALT_BIT_70_get_mut())
        | (*KN_SHIFT_BIT_68_get_mut()))
        | (*KN_CTRL_BIT_69_get_mut()));
    'switch: {
        match { input } {
            __v if __v == (*KN_LEFT_60_get_mut()) => {
                return (FacingType_FACING_W);
            }
            __v if __v == (*KN_RIGHT_62_get_mut()) => {
                return (FacingType_FACING_E);
            }
            __v if __v == (*KN_UP_61_get_mut()) => {
                return (FacingType_FACING_N);
            }
            __v if __v == (*KN_DOWN_63_get_mut()) => {
                return (FacingType_FACING_S);
            }
            __v if __v == (*KN_UPLEFT_64_get_mut()) => {
                return (FacingType_FACING_NW);
            }
            __v if __v == (*KN_UPRIGHT_65_get_mut()) => {
                return (FacingType_FACING_NE);
            }
            __v if __v == (*KN_DOWNLEFT_66_get_mut()) => {
                return (FacingType_FACING_SW);
            }
            __v if __v == (*KN_DOWNRIGHT_67_get_mut()) => {
                return (FacingType_FACING_SE);
            }
            _ => {}
        }
    };
    return (FacingType_FACING_NONE);
}
pub unsafe fn Sync_Delay_263() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpareTicks_188)) += (unsafe {
        CountDownTimerClass::Time(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FrameTimer_212)),
        )
    });
    'loop_: while ((unsafe {
        CountDownTimerClass::Time(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FrameTimer_212)),
        )
    }) != 0)
    {
        (unsafe { Color_Cycle_245() });
        (unsafe { Call_Back_251() });
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_189)) as i32)
            == (SpecialDialogType_SDLG_NONE as i32))
        {
            (unsafe {
                WWMouseClass::Erase_Mouse(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_154))),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_159))
                        as *mut GraphicBufferClass),
                    1,
                )
            });
            let mut input: i32 = (*KN_NONE_7_get_mut());
            let mut x: i32 = 0_i32;
            let mut y: i32 = 0_i32;
            (unsafe {
                WWMouseClass::Erase_Mouse(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_154))),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_159))
                        as *mut GraphicBufferClass),
                    1,
                )
            });
            (unsafe {
                DisplayClass::Input(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                    &mut input,
                    &mut x,
                    &mut y,
                )
            });
            if (input != 0) {
                (unsafe { Keyboard_Process_236(&mut input) });
            }
            (unsafe {
                DisplayClass::Render(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                )
            });
        }
    }
    (unsafe { Color_Cycle_245() });
    (unsafe { Call_Back_251() });
}
pub unsafe fn Main_Loop_229() -> bool {
    let mut input: i32 = 0_i32;
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    let mut framedelay: i32 = 0_i32;
    if (unsafe { Get_Mouse_State_264() }) {
        (unsafe { Show_Mouse_227() });
    }
    (unsafe { Check_For_Focus_Loss_265() });
    (unsafe { Reallocate_Big_Shape_Buffer_266() });
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_187))
        >= (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapFrame_204)))
    {
        (unsafe { Trap_Object_267() });
    }
    (unsafe {
        CountDownTimerClass::Set_4(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ProcessTimer_213)),
            0,
            true,
        )
    });
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCheckHeap_205)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Trap_Check_Heap_179)) = true;
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut SampleType_186)) != 0)
        && (((unsafe {
            ThemeClass::What_Is_Playing(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_149)),
            )
        }) as i32)
            == (ThemeType_THEME_NONE as i32))
    {
        (unsafe {
            ThemeClass::Queue_Song(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_149)),
                ThemeType_THEME_PICK_ANOTHER,
            )
        });
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
        != (GameType_GAME_NORMAL as i32))
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut CommProtocol_202))
            == (CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP as i32))
    {
        framedelay =
            ((60) / (*std::cell::LazyCell::force_mut(&mut *&raw mut DesiredFrameRate_203)));
        (unsafe {
            CountDownTimerClass::Set_3(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FrameTimer_212)),
                framedelay,
            )
        });
    } else {
        (unsafe {
            CountDownTimerClass::Set_3(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FrameTimer_212)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_150)).GameSpeed,
            )
        });
    }
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_191)) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_189)) as i32)
            == (SpecialDialogType_SDLG_NONE as i32))
            && (*std::cell::LazyCell::force_mut(&mut *&raw mut GameInFocus_171))
        {
            (unsafe {
                WWMouseClass::Erase_Mouse(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_154))),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_159))
                        as *mut GraphicBufferClass),
                    1,
                )
            });
            (unsafe {
                DisplayClass::Input(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                    &mut input,
                    &mut x,
                    &mut y,
                )
            });
            if (input != 0) {
                (unsafe { Keyboard_Process_236(&mut input) });
            }
            (unsafe {
                DisplayClass::Render(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                )
            });
        }
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordGame_192))
        || (*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_191))
    {
        (unsafe { Do_Record_Playback_268() });
    }
    (unsafe {
        LayerClass::Sort(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)).Layer
                [(LayerType_LAYER_GROUND) as usize],
        )
    });
    (unsafe {
        LogicClass::AI(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_155)))
    });
    if (unsafe {
        MessageClass::Manage(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_139)),
        )
    }) {
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_160)),
            )
        });
        (unsafe {
            DisplayClass::Flag_To_Redraw(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                true,
            )
        });
    }
    {
        let mut __tmp_3 = ((unsafe {
            CountDownTimerClass::Time(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ProcessTimer_213)),
            )
        }) as u64);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ProcessTicks_206)) =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ProcessTicks_206)).wrapping_add(__tmp_3)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ProcessFrames_207)).postfix_inc();
    (unsafe { Queue_AI_269() });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Score_156)).ElapsedTime =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Score_156)).ElapsedTime)
            .wrapping_add((((60) / (15)) as u64));
    (unsafe { Call_Back_251() });
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut EndCountDown_208)) != 0) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut EndCountDown_208)).postfix_dec();
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_172)) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
            == (GameType_GAME_INTERNET as i32))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut GameStatisticsPacketSent_180)))
        {
            (unsafe { Register_Game_End_Time_270() });
            (unsafe { Send_Statistics_Packet_232() });
        }
        (unsafe {
            WWMouseClass::Erase_Mouse(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_154))),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_159))
                    as *mut GraphicBufferClass),
                1,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_173)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_172)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerRestarts_174)) = false;
        (unsafe {
            DisplayClass::Help_Text(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                0,
            )
        });
        (unsafe { Do_Win_271() });
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_173)) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
            == (GameType_GAME_INTERNET as i32))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut GameStatisticsPacketSent_180)))
        {
            (unsafe { Register_Game_End_Time_270() });
            (unsafe { Send_Statistics_Packet_232() });
        }
        (unsafe {
            WWMouseClass::Erase_Mouse(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_154))),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_159))
                    as *mut GraphicBufferClass),
                1,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_172)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_173)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerRestarts_174)) = false;
        (unsafe {
            DisplayClass::Help_Text(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                0,
            )
        });
        (unsafe { Do_Lose_272() });
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerRestarts_174)) {
        (unsafe {
            WWMouseClass::Erase_Mouse(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_154))),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_159))
                    as *mut GraphicBufferClass),
                1,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_172)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_173)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerRestarts_174)) = false;
        (unsafe {
            DisplayClass::Help_Text(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                0,
            )
        });
        (unsafe { Do_Restart_273() });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_187)).postfix_inc();
    if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
        != (GameType_GAME_NORMAL as i32))
        && (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGhosts_199)))
        && ((unsafe { IRandom_274(0, 10000) }) == (1))
    {
        (unsafe { Computer_Message_275() });
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Check_Map_178)) {
        if !(unsafe {
            DisplayClass::Validate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
            )
        }) {
            if ((unsafe {
                CCMessageBox::Process(
                    &mut <CCMessageBox>::default(),
                    c"Map Error!".as_ptr(),
                    c"Stop".as_ptr(),
                    c"Continue".as_ptr(),
                )
            }) == (0))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_170)) = false;
            }
            (unsafe {
                DisplayClass::Validate(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                )
            });
        }
    }
    (unsafe { Sync_Delay_263() });
    return (!(*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_170)));
}
pub unsafe fn MixFileHandler_276(
    mut vqa: *mut *mut c_void,
    mut action: i64,
    mut buffer: *mut c_void,
    mut nbytes: i64,
) -> i64 {
    return 0_i64;
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Rebuild_Interpolated_Palette_277(mut interpal: *mut u8) {
    {
        let mut y: i32 = 0;
        'loop_: while ((y) < (255)) {
            'for_body: {
                {
                    let mut x: i32 = ((y) + (1));
                    'loop__4: while ((x) < (256)) {
                        'for_body_3: {
                            (*(interpal.offset((((y) * (256)) + (x)) as isize))) =
                                (*(interpal.offset((((x) * (256)) + (y)) as isize)));
                        }
                        x.postfix_inc();
                    }
                }
            }
            y.postfix_inc();
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InterpolatedPalettes_278_SyncCell<T>(T);
impl<T> std::ops::Deref for InterpolatedPalettes_278_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InterpolatedPalettes_278_SyncCell<T> {}
unsafe impl<T> Send for InterpolatedPalettes_278_SyncCell<T> {}

unsafe fn __static_init_InterpolatedPalettes_278() -> InterpolatedPalettes_278_SyncCell<[*mut u8; 100]> {
    InterpolatedPalettes_278_SyncCell(unsafe {  [std::ptr::null_mut(); 100] 
    })
}

/// The static, initialised exactly once.
pub static InterpolatedPalettes_278: std::sync::OnceLock<InterpolatedPalettes_278_SyncCell<[*mut u8; 100]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InterpolatedPalettes_278_get() -> &'static [*mut u8; 100] {
    &InterpolatedPalettes_278.get_or_init(|| unsafe { __static_init_InterpolatedPalettes_278() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InterpolatedPalettes_278_get_mut() -> &'static mut [*mut u8; 100] {
    let cell = InterpolatedPalettes_278.get_or_init(|| unsafe { __static_init_InterpolatedPalettes_278() });
    &mut (*(cell as *const InterpolatedPalettes_278_SyncCell<[*mut u8; 100]> as *mut InterpolatedPalettes_278_SyncCell<[*mut u8; 100]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PalettesRead_279_SyncCell<T>(T);
impl<T> std::ops::Deref for PalettesRead_279_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PalettesRead_279_SyncCell<T> {}
unsafe impl<T> Send for PalettesRead_279_SyncCell<T> {}

unsafe fn __static_init_PalettesRead_279() -> PalettesRead_279_SyncCell<i32> {
    PalettesRead_279_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static PalettesRead_279: std::sync::OnceLock<PalettesRead_279_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PalettesRead_279_get() -> &'static i32 {
    &PalettesRead_279.get_or_init(|| unsafe { __static_init_PalettesRead_279() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PalettesRead_279_get_mut() -> &'static mut i32 {
    let cell = PalettesRead_279.get_or_init(|| unsafe { __static_init_PalettesRead_279() });
    &mut (*(cell as *const PalettesRead_279_SyncCell<i32> as *mut PalettesRead_279_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PaletteCounter_280_SyncCell<T>(T);
impl<T> std::ops::Deref for PaletteCounter_280_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PaletteCounter_280_SyncCell<T> {}
unsafe impl<T> Send for PaletteCounter_280_SyncCell<T> {}

unsafe fn __static_init_PaletteCounter_280() -> PaletteCounter_280_SyncCell<u32> {
    PaletteCounter_280_SyncCell(unsafe {  0_u32 
    })
}

/// The static, initialised exactly once.
pub static PaletteCounter_280: std::sync::OnceLock<PaletteCounter_280_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PaletteCounter_280_get() -> &'static u32 {
    &PaletteCounter_280.get_or_init(|| unsafe { __static_init_PaletteCounter_280() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PaletteCounter_280_get_mut() -> &'static mut u32 {
    let cell = PaletteCounter_280.get_or_init(|| unsafe { __static_init_PaletteCounter_280() });
    &mut (*(cell as *const PaletteCounter_280_SyncCell<u32> as *mut PaletteCounter_280_SyncCell<u32>)).0
}
pub unsafe fn Load_Interpolated_Palettes_281(
    mut filename: *const c_char,
    mut add: i32,
) -> i32 {
    let mut num_palettes: i32 = 0;
    let mut i: i32 = 0_i32;
    let mut start_palette: i32 = 0_i32;
    (*PalettesRead_279_get_mut()) = 0;
    let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut file, filename);
    if !(add != 0) {
        i = 0;
        'loop_: while ((i as usize)
            < ((::std::mem::size_of::<[*mut u8; 100]>() as usize)
                .wrapping_div((::std::mem::size_of::<*mut u8>() as usize))))
        {
            'for_body: {
                (*InterpolatedPalettes_278_get_mut())
                    [(i) as usize] = std::ptr::null_mut();
            }
            i.postfix_inc();
        }
        start_palette = 0;
    } else {
        start_palette = 0;
        'loop_: while ((start_palette as usize)
            < ((::std::mem::size_of::<[*mut u8; 100]>() as usize)
                .wrapping_div((::std::mem::size_of::<*mut u8>() as usize))))
        {
            'for_body: {
                if !(!((*InterpolatedPalettes_278_get_mut())
                    [(start_palette) as usize])
                    .is_null())
                {
                    break 'loop_;
                }
            }
            start_palette.postfix_inc();
        }
    }
    (unsafe { CCFileClass::Open(&raw mut file, 0) });
    (unsafe {
        CCFileClass::Read(
            &raw mut file,
            ((&mut num_palettes as *mut i32) as *mut c_void),
            4,
        )
    });
    i = 0;
    'loop_: while ((i) < (num_palettes)) {
        'for_body: {
            (*InterpolatedPalettes_278_get_mut())
                [((i) + (start_palette)) as usize] =
                ((malloc_unsafe(65536_usize)) as *mut u8);
            {
                let mut __tmp_4 = {
                    ((*InterpolatedPalettes_278_get_mut())
                        [((i) + (start_palette)) as usize]
                        as *mut c_void)
                };
                let mut byte_0 = __tmp_4 as *mut u8;
                for offset in 0..65536_usize {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_4
            };
            {
                let mut y: i32 = 0;
                'loop__5: while ((y) < (256)) {
                    'for_body_4: {
                        (unsafe {
                            let _arg0: *mut c_void = ((*InterpolatedPalettes_278_get_mut())[((i) + (start_palette)) as usize]
                                .offset(((y) * (256)) as isize)
                                as *mut c_void);
                            let _arg1: i32 = ((y) + (1));
                            CCFileClass::Read(&raw mut file, _arg0, _arg1)
                        });
                    }
                    y.postfix_inc();
                }
            }
            (unsafe {
                Rebuild_Interpolated_Palette_277(
                    (*InterpolatedPalettes_278_get_mut())
                        [((i) + (start_palette)) as usize],
                )
            });
        }
        i.postfix_inc();
    }
    (*PalettesRead_279_get_mut()) = 1;
    (unsafe { CCFileClass::Close(&raw mut file) });
    (*PaletteCounter_280_get_mut()) = 0_u32;
    return (num_palettes);
}
pub unsafe fn Free_Interpolated_Palettes_282() {
    {
        let mut i: i32 = 0;
        'loop_: while ((i as usize)
            < ((::std::mem::size_of::<[*mut u8; 100]>() as usize)
                .wrapping_div((::std::mem::size_of::<*mut u8>() as usize))))
        {
            'for_body: {
                if !((*InterpolatedPalettes_278_get_mut())
                    [(i) as usize])
                    .is_null()
                {
                    free_unsafe(
                        ((*InterpolatedPalettes_278_get_mut())
                            [(i) as usize] as *mut c_void),
                    );
                    (*InterpolatedPalettes_278_get_mut())
                        [(i) as usize] = std::ptr::null_mut();
                }
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn Play_Movie_285(
    mut name: *const c_char,
    mut theme: ThemeType,
    mut clrscrn: bool,
) {
    if ((cnc_strcmp(name, c"x".as_ptr())) == (0)) || ((cnc_strcmp(name, c"X".as_ptr())) == (0))
    {
        return;
    }
    (unsafe { Play_Movie_GlyphX_286(name, theme) });
    return;
}
pub unsafe fn Unselect_All_239() {
    'loop_: while ((unsafe {
        ObjectVector::Count(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
        )
    }) != 0)
    {
        let mut count_before: i32 = (unsafe {
            ObjectVector::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
            )
        });
        (unsafe {
            ObjectClass::Unselect(
                &raw mut (*(unsafe {
                    ObjectVector::operator_index(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_125,
                        )),
                        0,
                    )
                })),
            )
        });
        if ((count_before)
            <= (unsafe {
                ObjectVector::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
                )
            }))
        {
            (unsafe {
                GlyphX_Debug_Print_287(c"Unselect_All failed to remove an object".as_ptr())
            });
            (unsafe {
                let _o: *mut ObjectClass = (unsafe {
                    ObjectVector::operator_index(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_125,
                        )),
                        0,
                    )
                });
                ObjectVector::Delete(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
                    _o,
                )
            });
        }
    }
}
pub unsafe fn Unselect_All_Except_288(mut object: *mut ObjectClass) {
    let mut index: i32 = 0;
    'loop_: while ((index)
        < (unsafe {
            ObjectVector::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
            )
        }))
    {
        if ((unsafe {
            ObjectVector::operator_index(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
                index,
            )
        }) == (object))
        {
            index.postfix_inc();
            continue 'loop_;
        }
        let mut count_before: i32 = (unsafe {
            ObjectVector::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
            )
        });
        (unsafe {
            ObjectClass::Unselect(
                &raw mut (*(unsafe {
                    ObjectVector::operator_index(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_125,
                        )),
                        index,
                    )
                })),
            )
        });
        if ((count_before)
            <= (unsafe {
                ObjectVector::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
                )
            }))
        {
            (unsafe {
                GlyphX_Debug_Print_287(c"Unselect_All failed to remove an object".as_ptr())
            });
            (unsafe {
                let _o: *mut ObjectClass = (unsafe {
                    ObjectVector::operator_index(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_125,
                        )),
                        index,
                    )
                });
                ObjectVector::Delete(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
                    _o,
                )
            });
        }
    }
}
pub unsafe fn Fading_Table_Name_289(
    mut base: *const c_char,
    mut theater: TheaterType,
) -> *const c_char {
    let mut root: [c_char; 256] = [(0 as c_char); 256];
    (unsafe {
        cnc_sprintf(
            root.as_mut_ptr(),
            c"%1.1s%s".as_ptr(),
            Box::new([
                cnc_conquer_crt_str(((*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_217))[(theater) as usize].Root)),
                cnc_conquer_crt_str(base),
            ]),
        )
    });
    (unsafe {
        _makepath_4(
            (*_buffer_290_get_mut()).as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            (root.as_mut_ptr()).cast_const(),
            c".MRF".as_ptr(),
        )
    });
    return ((*_buffer_290_get_mut()).as_mut_ptr())
        .cast_const();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _buffer_290_SyncCell<T>(T);
impl<T> std::ops::Deref for _buffer_290_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _buffer_290_SyncCell<T> {}
unsafe impl<T> Send for _buffer_290_SyncCell<T> {}

unsafe fn __static_init__buffer_290() -> _buffer_290_SyncCell<[c_char; 512]> {
    _buffer_290_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static _buffer_290: std::sync::OnceLock<_buffer_290_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _buffer_290_get() -> &'static [c_char; 512] {
    &_buffer_290.get_or_init(|| unsafe { __static_init__buffer_290() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _buffer_290_get_mut() -> &'static mut [c_char; 512] {
    let cell = _buffer_290.get_or_init(|| unsafe { __static_init__buffer_290() });
    &mut (*(cell as *const _buffer_290_SyncCell<[c_char; 512]> as *mut _buffer_290_SyncCell<[c_char; 512]>)).0
}
pub unsafe fn Get_Radar_Icon_291(
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut frames: i32,
    mut zoomfactor: i32,
) -> *const c_void {
    let mut lp: i32 = 0_i32;
    let mut framelp: i32 = 0_i32;
    let mut pixel: c_char = (0 as c_char);
    let mut retval: *mut c_char = std::ptr::null_mut();
    let mut buffer: *mut c_char = std::ptr::null_mut();
    let mut ptr: *mut c_void = std::ptr::null_mut();
    if !(!(shapefile).is_null()) {
        return std::ptr::null();
    }
    let mut pixel_width: i32 = (unsafe { Get_Build_Frame_Width_294(shapefile) });
    let mut pixel_height: i32 = (unsafe { Get_Build_Frame_Height_295(shapefile) });
    let mut icon_width: i32 = (((pixel_width) + (12)) / (24));
    let mut icon_height: i32 = (((pixel_height) + (12)) / (24));
    if ((frames) == (-1_i32)) {
        frames = (unsafe { Get_Build_Frame_Count_296(shapefile) });
    }
    buffer = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..((((((icon_width) * (icon_height)) * (9)) * (frames)) + (2)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
    if !(!(buffer).is_null()) {
        return std::ptr::null();
    }
    retval = buffer;
    (*buffer.postfix_inc()) = (icon_width as c_char);
    (*buffer.postfix_inc()) = (icon_height as c_char);
    let mut val: i32 = ((24) / (zoomfactor));
    framelp = 0;
    'loop_: while ((framelp) < (frames)) {
        'for_body: {
            if !(({
                ptr = ((unsafe {
                    Build_Frame_297(
                        shapefile,
                        ((shapenum) + (framelp)),
                        (unsafe {
                            GraphicBufferClass::Get_Buffer(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut SysMemPage_162,
                                )),
                            )
                        }),
                    )
                }) as *mut c_void);
                ptr
            })
            .is_null())
            {
                ptr = (unsafe { Get_Shape_Header_Data_298(ptr) });
                {
                    let mut icony: i32 = 0;
                    'loop__6: while ((icony) < (icon_height)) {
                        'for_body_5: {
                            {
                                let mut iconx: i32 = 0;
                                'loop__7: while ((iconx) < (icon_width)) {
                                    'for_body_6: {
                                        {
                                            let mut y: i32 = 0;
                                            'loop__8: while ((y) < (zoomfactor)) {
                                                'for_body_7: {
                                                    {
                                                        let mut x: i32 = 0;
                                                        'loop__9: while ((x) < (zoomfactor)) {
                                                            'for_body_8: {
                                                                let mut getx: i32 = ((((iconx)
                                                                    * (24))
                                                                    + ((x) * (val)))
                                                                    + ((zoomfactor) / (2)));
                                                                let mut gety: i32 = ((((icony)
                                                                    * (24))
                                                                    + ((y) * (val)))
                                                                    + ((zoomfactor) / (2)));
                                                                if ((getx) < (pixel_width))
                                                                    && ((gety) < (pixel_height))
                                                                {
                                                                    lp = 0;
                                                                    'loop__10: while ((lp) < (9)) {
                                                                        'for_body_9: {
                                                                            pixel = ( * ( ( ( ( unsafe { Add_Long_To_Pointer_90 ( ptr , ( ( ( ( ( ( ( ( ( ( ( ( gety ) - ( (*_offy_293_get_mut()) [ ( lp ) as usize ] ) ) ) ) * ( pixel_width ) ) ) ) + ( getx ) ) ) - ( (*_offx_292_get_mut()) [ ( lp ) as usize ] ) ) ) as i64 ) , ) } ) ) as *mut c_char ) ) ) ;
                                                                            if ((pixel as i32)
                                                                                == (4))
                                                                            {
                                                                                pixel = (0 as c_char) ;
                                                                            }
                                                                            if (pixel != 0) {
                                                                                break 'loop__10;
                                                                            }
                                                                        }
                                                                        lp.postfix_inc();
                                                                    }
                                                                    (*buffer.postfix_inc()) = pixel;
                                                                } else {
                                                                    (*buffer.postfix_inc()) =
                                                                        (0 as c_char);
                                                                }
                                                            }
                                                            x.postfix_inc();
                                                        }
                                                    }
                                                }
                                                y.postfix_inc();
                                            }
                                        }
                                    }
                                    iconx.postfix_inc();
                                }
                            }
                        }
                        icony.postfix_inc();
                    }
                }
            } else {
                buffer = (buffer).wrapping_add((((icon_width) * (icon_height)) * (9)) as usize);
            }
        }
        framelp.postfix_inc();
    }
    return ((retval) as *const c_void);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _offx_292_SyncCell<T>(T);
impl<T> std::ops::Deref for _offx_292_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _offx_292_SyncCell<T> {}
unsafe impl<T> Send for _offx_292_SyncCell<T> {}

unsafe fn __static_init__offx_292() -> _offx_292_SyncCell<[i32; 9]> {
    _offx_292_SyncCell(unsafe {  [0, 0, -1_i32, 1, 0, -1_i32, 1, -1_i32, 1] 
    })
}

/// The static, initialised exactly once.
pub static _offx_292: std::sync::OnceLock<_offx_292_SyncCell<[i32; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _offx_292_get() -> &'static [i32; 9] {
    &_offx_292.get_or_init(|| unsafe { __static_init__offx_292() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _offx_292_get_mut() -> &'static mut [i32; 9] {
    let cell = _offx_292.get_or_init(|| unsafe { __static_init__offx_292() });
    &mut (*(cell as *const _offx_292_SyncCell<[i32; 9]> as *mut _offx_292_SyncCell<[i32; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _offy_293_SyncCell<T>(T);
impl<T> std::ops::Deref for _offy_293_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _offy_293_SyncCell<T> {}
unsafe impl<T> Send for _offy_293_SyncCell<T> {}

unsafe fn __static_init__offy_293() -> _offy_293_SyncCell<[i32; 9]> {
    _offy_293_SyncCell(unsafe {  [0, 0, -1_i32, 1, 0, -1_i32, 1, -1_i32, 1] 
    })
}

/// The static, initialised exactly once.
pub static _offy_293: std::sync::OnceLock<_offy_293_SyncCell<[i32; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _offy_293_get() -> &'static [i32; 9] {
    &_offy_293.get_or_init(|| unsafe { __static_init__offy_293() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _offy_293_get_mut() -> &'static mut [i32; 9] {
    let cell = _offy_293.get_or_init(|| unsafe { __static_init__offy_293() });
    &mut (*(cell as *const _offy_293_SyncCell<[i32; 9]> as *mut _offy_293_SyncCell<[i32; 9]>)).0
}
pub unsafe fn CC_Texture_Fill_299(
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut xpos: i32,
    mut ypos: i32,
    mut width: i32,
    mut height: i32,
) {
    let mut shape_pointer: *mut u8 = std::ptr::null_mut();
    let mut shape_size: u64 = 0_u64;
    if (!(shapefile).is_null()) && ((shapenum) != (-1_i32)) {
        shape_size = (unsafe {
            Build_Frame_297(
                shapefile,
                shapenum,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_164))
                    as *mut c_void),
            )
        });
        if (((unsafe { Get_Last_Frame_Length_300() }) as u64)
            > (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_165)))
        {
            (unsafe {
                Mono_Printf_301(
                    c"Attempt to use shape buffer for size %d buffer is only size %d".as_ptr(),
                    Box::new([
                        (shape_size).into(),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_165))
                            .into(),
                    ]),
                )
            });
            (unsafe { Get_Key_302() });
        }
        if (shape_size != 0) {
            shape_pointer =
                ((unsafe { Get_Shape_Header_Data_298((shape_size as *mut c_void)) })
                    as *mut u8);
            let mut source_width: i32 = (unsafe { Get_Build_Frame_Width_294(shapefile) });
            let mut source_height: i32 = (unsafe { Get_Build_Frame_Height_295(shapefile) });
            (unsafe {
                GraphicBufferClass::Texture_Fill_Rect(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_158))),
                    xpos,
                    ypos,
                    width,
                    height,
                    shape_pointer,
                    source_width,
                    source_height,
                )
            });
        }
    }
}
pub unsafe fn CC_Draw_Shape_303(
    mut object: *mut ObjectClass,
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut fadingdata: *const c_void,
    mut ghostdata: *const c_void,
    mut scale: i32,
    mut width: i32,
    mut height: i32,
) {
    if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32)) {
        if ((width) == (0)) {
            width = (unsafe { Get_Build_Frame_Width_294(shapefile) });
        }
        if ((height) == (0)) {
            height = (unsafe { Get_Build_Frame_Height_295(shapefile) });
        }
        (unsafe {
            DLL_Draw_Intercept_304(
                shapenum,
                x,
                y,
                width,
                height,
                (flags as i32),
                object,
                std::ptr::null(),
                (-1_i32 as c_char),
                scale,
            )
        });
        return;
    }
    (unsafe {
        CC_Draw_Shape_305(
            shapefile, shapenum, x, y, window, flags, fadingdata, ghostdata,
        )
    });
}
pub unsafe fn CC_Draw_Shape_306(
    mut object: *mut ObjectClass,
    mut shape_file_name: *const c_char,
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut fadingdata: *const c_void,
    mut ghostdata: *const c_void,
    mut override_owner: c_char,
) {
    if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32)) {
        let mut width: i32 = (unsafe { Get_Build_Frame_Width_294(shapefile) });
        let mut height: i32 = (unsafe { Get_Build_Frame_Height_295(shapefile) });
        (unsafe {
            DLL_Draw_Intercept_304(
                shapenum,
                x,
                y,
                width,
                height,
                (flags as i32),
                object,
                shape_file_name,
                override_owner,
                256,
            )
        });
        return;
    }
    (unsafe {
        CC_Draw_Shape_305(
            shapefile, shapenum, x, y, window, flags, fadingdata, ghostdata,
        )
    });
}
pub unsafe fn CC_Draw_Pip_307(
    mut object: *mut ObjectClass,
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut fadingdata: *const c_void,
    mut ghostdata: *const c_void,
) {
    if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32)) {
        (unsafe { DLL_Draw_Pip_Intercept_308((object).cast_const(), shapenum) });
        return;
    }
    (unsafe {
        CC_Draw_Shape_305(
            shapefile, shapenum, x, y, window, flags, fadingdata, ghostdata,
        )
    });
}
pub unsafe fn CC_Draw_Line_309(
    mut x: i32,
    mut y: i32,
    mut x1: i32,
    mut y1: i32,
    mut color: u8,
    mut frame: i32,
    mut window: WindowNumberType,
) {
    if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32)) {
        (unsafe { DLL_Draw_Line_Intercept_310(x, y, x1, y1, color, frame) });
        return;
    }
    (unsafe {
        GraphicBufferClass::Draw_Line(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_158))),
            x,
            y,
            x1,
            y1,
            color,
        )
    });
}
pub unsafe fn CC_Draw_Shape_305(
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut fadingdata: *const c_void,
    mut ghostdata: *const c_void,
) {
    let mut predoffset: i32 = 0_i32;
    let mut shape_pointer: *mut c_char = std::ptr::null_mut();
    let mut shape_size: u64 = 0_u64;
    if (!(shapefile).is_null()) && ((shapenum) != (-1_i32)) {
        shape_size = (unsafe {
            Build_Frame_297(
                shapefile,
                shapenum,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_164))
                    as *mut c_void),
            )
        });
        if (((unsafe { Get_Last_Frame_Length_300() }) as u64)
            > (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_165)))
        {
            (unsafe {
                Mono_Printf_301(
                    c"Attempt to use shape buffer for size %d buffer is only size %d".as_ptr(),
                    Box::new([
                        (shape_size).into(),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_165))
                            .into(),
                    ]),
                )
            });
            (unsafe { Get_Key_302() });
        }
        if (shape_size != 0) {
            let mut draw_window: GraphicViewPortClass = std::mem::zeroed();
    GraphicViewPortClass::construct(&raw mut draw_window, 
                    (unsafe {
                        GraphicBufferClass::Get_Graphic_Buffer(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_158,
                            ))),
                        )
                    }),
                    ((((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_166))
                        [(window) as usize][(anon_0_WINDOWX) as usize])
                        << (3))
                        + (unsafe {
                            GraphicBufferClass::Get_XPos(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_158,
                                ))),
                            )
                        })),
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_166))
                        [(window) as usize][(anon_0_WINDOWY) as usize])
                        + (unsafe {
                            GraphicBufferClass::Get_YPos(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_158,
                                ))),
                            )
                        })),
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_166))
                        [(window) as usize][(anon_0_WINDOWWIDTH) as usize])
                        << (3)),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_166))
                        [(window) as usize][(anon_0_WINDOWHEIGHT) as usize]
                );
            shape_pointer = (shape_size as *mut c_char);
            if (((flags)
                & ((*SHAPE_FADING_79_get_mut())
                    | (*SHAPE_PREDATOR_80_get_mut())))
                == ((*SHAPE_FADING_79_get_mut())
                    | (*SHAPE_PREDATOR_80_get_mut())))
            {
                flags = ((flags)
                    & (!((*SHAPE_FADING_79_get_mut())
                        | (*SHAPE_PREDATOR_80_get_mut()))));
                flags =
                    ((flags) | (*SHAPE_GHOST_81_get_mut()));
                ghostdata = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)).SpecialGhost;
            }
            predoffset = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_187)) as i32);
            if ((x)
                > (((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_166))
                    [(window) as usize][(anon_0_WINDOWWIDTH) as usize])
                    << (2)))
            {
                predoffset = -predoffset;
            }
            if (unsafe { GraphicViewPortClass::Lock(&raw mut draw_window) }) {
                if (((flags)
                    & ((*SHAPE_GHOST_81_get_mut())
                        | (*SHAPE_FADING_79_get_mut())))
                    == ((*SHAPE_GHOST_81_get_mut())
                        | (*SHAPE_FADING_79_get_mut())))
                {
                    (unsafe {
                        let _width: i32 = (unsafe { Get_Build_Frame_Width_294(shapefile) });
                        let _height: i32 = (unsafe { Get_Build_Frame_Height_295(shapefile) });
                        Buffer_Frame_To_Page_311(
                            x,
                            y,
                            _width,
                            _height,
                            shape_pointer,
                            &mut draw_window,
                            ((flags) | (64)),
                            ghostdata,
                            fadingdata,
                            1,
                            predoffset,
                        )
                    });
                } else {
                    if (((flags)
                        & (*SHAPE_FADING_79_get_mut()))
                        != 0)
                    {
                        (unsafe {
                            let _width: i32 = (unsafe { Get_Build_Frame_Width_294(shapefile) });
                            let _height: i32 = (unsafe { Get_Build_Frame_Height_295(shapefile) });
                            Buffer_Frame_To_Page_312(
                                x,
                                y,
                                _width,
                                _height,
                                shape_pointer,
                                &mut draw_window,
                                ((flags) | (64)),
                                fadingdata,
                                1,
                                predoffset,
                            )
                        });
                    } else {
                        if (((flags)
                            & (*SHAPE_PREDATOR_80_get_mut()))
                            != 0)
                        {
                            (unsafe {
                                let _width: i32 = (unsafe { Get_Build_Frame_Width_294(shapefile) });
                                let _height: i32 =
                                    (unsafe { Get_Build_Frame_Height_295(shapefile) });
                                Buffer_Frame_To_Page_313(
                                    x,
                                    y,
                                    _width,
                                    _height,
                                    shape_pointer,
                                    &mut draw_window,
                                    ((flags) | (64)),
                                    predoffset,
                                )
                            });
                        } else {
                            (unsafe {
                                let _width: i32 = (unsafe { Get_Build_Frame_Width_294(shapefile) });
                                let _height: i32 =
                                    (unsafe { Get_Build_Frame_Height_295(shapefile) });
                                Buffer_Frame_To_Page_314(
                                    x,
                                    y,
                                    _width,
                                    _height,
                                    shape_pointer,
                                    &mut draw_window,
                                    ((flags) | (64)),
                                    ghostdata,
                                    predoffset,
                                )
                            });
                        }
                    }
                }
            }
            (unsafe { GraphicViewPortClass::Unlock(&raw mut draw_window) });
        }
    }
}
pub unsafe fn Fetch_Techno_Type_315(mut type_: RTTIType, mut id: i32) -> *const TechnoTypeClass {
    'switch: {
        match { (type_ as i32) } {
            __v if __v == (RTTIType_RTTI_UNITTYPE as i32) || __v == (RTTIType_RTTI_UNIT as i32) => {
                return (unsafe { UnitTypeClass::As_Reference(((id) as UnitType)) as *const TechnoTypeClass });
            }
            __v if __v == (RTTIType_RTTI_BUILDINGTYPE as i32)
                || __v == (RTTIType_RTTI_BUILDING as i32) =>
            {
                return (unsafe { BuildingTypeClass::As_Reference(((id) as StructType)) as *const TechnoTypeClass });
            }
            __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32)
                || __v == (RTTIType_RTTI_INFANTRY as i32) =>
            {
                return (unsafe { InfantryTypeClass::As_Reference(((id) as InfantryType)) as *const TechnoTypeClass });
            }
            __v if __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32)
                || __v == (RTTIType_RTTI_AIRCRAFT as i32) =>
            {
                return (unsafe { AircraftTypeClass::As_Reference(((id) as AircraftType)) as *const TechnoTypeClass });
            }
            _ => {}
        }
    };
    return std::ptr::null();
}
pub unsafe fn Trap_Object_267() {
    let mut i: i32 = 0_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
        .Ptr
        .All = std::ptr::null_mut();
    'switch: {
        match ((*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObjType_133)) as i32) {
            __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        AircraftHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Aircraft_129,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            AircraftHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Aircraft_129,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                AircraftHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Aircraft_129,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )) as *mut AircraftClass)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Aircraft = (unsafe {
                                AircraftHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Aircraft_129,
                                    )),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
                break 'switch;
            }
            __v if __v == (RTTIType_RTTI_ANIM as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        AnimHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_130)),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            AnimHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Anims_130,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                AnimHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Anims_130,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )) as *mut AnimClass)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Anim = (unsafe {
                                AnimHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Anims_130,
                                    )),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
                break 'switch;
            }
            __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        BuildingHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_126,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            BuildingHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_126,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                BuildingHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_126,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )) as *mut BuildingClass)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Building = (unsafe {
                                BuildingHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_126,
                                    )),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
                break 'switch;
            }
            __v if __v == (RTTIType_RTTI_BULLET as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        BulletHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Bullets_131,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            BulletHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Bullets_131,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                BulletHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Bullets_131,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )) as *mut BulletClass)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Bullet = (unsafe {
                                BulletHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Bullets_131,
                                    )),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
                break 'switch;
            }
            __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        InfantryHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Infantry_128,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            InfantryHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_128,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                InfantryHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Infantry_128,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )) as *mut InfantryClass)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Infantry = (unsafe {
                                InfantryHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Infantry_128,
                                    )),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
                break 'switch;
            }
            __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        UnitHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_127)),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            UnitHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Units_127,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                UnitHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Units_127,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )) as *mut UnitClass)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Unit = (unsafe {
                                UnitHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Units_127,
                                    )),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
                break 'switch;
            }
            __v if __v == (RTTIType_RTTI_NONE as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        AircraftHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Aircraft_129,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            AircraftHeap::Raw_Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Aircraft_129,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                AircraftHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Aircraft_129,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )) as *mut AircraftClass)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Aircraft = (unsafe {
                                AircraftHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Aircraft_129,
                                    )),
                                    i,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObjType_133)) =
                                RTTIType_RTTI_AIRCRAFT;
                            return;
                        }
                    }
                    i.postfix_inc();
                }
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        AnimHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_130)),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            AnimHeap::Raw_Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Anims_130,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                AnimHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Anims_130,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )) as *mut AnimClass)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Anim = (unsafe {
                                AnimHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Anims_130,
                                    )),
                                    i,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObjType_133)) =
                                RTTIType_RTTI_ANIM;
                            return;
                        }
                    }
                    i.postfix_inc();
                }
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        BuildingHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_126,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            BuildingHeap::Raw_Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_126,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                BuildingHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_126,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )) as *mut BuildingClass)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Building = (unsafe {
                                BuildingHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_126,
                                    )),
                                    i,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObjType_133)) =
                                RTTIType_RTTI_BUILDING;
                            return;
                        }
                    }
                    i.postfix_inc();
                }
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        BulletHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Bullets_131,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            BulletHeap::Raw_Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Bullets_131,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                BulletHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Bullets_131,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )) as *mut BulletClass)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Bullet = (unsafe {
                                BulletHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Bullets_131,
                                    )),
                                    i,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObjType_133)) =
                                RTTIType_RTTI_BULLET;
                            return;
                        }
                    }
                    i.postfix_inc();
                }
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        InfantryHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Infantry_128,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            InfantryHeap::Raw_Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_128,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                InfantryHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Infantry_128,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )) as *mut InfantryClass)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Infantry = (unsafe {
                                InfantryHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Infantry_128,
                                    )),
                                    i,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObjType_133)) =
                                RTTIType_RTTI_INFANTRY;
                            return;
                        }
                    }
                    i.postfix_inc();
                }
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        UnitHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_127)),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            UnitHeap::Raw_Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Units_127,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                UnitHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Units_127,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )) as *mut UnitClass)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Unit = (unsafe {
                                UnitHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Units_127,
                                    )),
                                    i,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObjType_133)) =
                                RTTIType_RTTI_UNIT;
                            return;
                        }
                    }
                    i.postfix_inc();
                }
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn VQA_PauseAudio_316() {}
pub unsafe fn VQ_Call_Back_317(mut _a0: *mut u8, mut _a1: i64) -> i64 {
    return ((false) as i64);
}
pub unsafe fn Handle_Team_241(mut team: i32, mut action: i32) {
    let mut index: i32 = 0_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175)) = true;
    'switch: {
        match { action } {
            __v if __v == 3 || __v == 0 => {
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        ObjectVector::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_125,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut ObjectClass = (unsafe {
                            ObjectVector::operator_index(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_125,
                                )),
                                index,
                            )
                        });
                        if ((((unsafe { ObjectClass::What_Am_I(&raw const (*(obj).cast_const())) })
                            as i32)
                            == (RTTIType_RTTI_UNIT as i32))
                            || (((unsafe {
                                ObjectClass::What_Am_I(&raw const (*(obj).cast_const()))
                            }) as i32)
                                == (RTTIType_RTTI_INFANTRY as i32)))
                            || (((unsafe {
                                ObjectClass::What_Am_I(&raw const (*(obj).cast_const()))
                            }) as i32)
                                == (RTTIType_RTTI_AIRCRAFT as i32))
                        {
                            if (((*(obj as *mut FootClass)).Group) != (team)) {
                                (unsafe { Unselect_All_239() });
                                break 'loop_;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        UnitHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_127)),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut UnitClass = (unsafe {
                            UnitHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Units_127,
                                )),
                                index,
                            )
                        });
                        if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).Group) == (team)))
                            && (((*obj).House)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157)))
                        {
                            if !(unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) }) {
                                (unsafe { ObjectClass::Select(&raw mut (*obj) as *mut ObjectClass) });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175)) =
                                    false;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        InfantryHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Infantry_128,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut InfantryClass = (unsafe {
                            InfantryHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_128,
                                )),
                                index,
                            )
                        });
                        if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).Group) == (team)))
                            && (((*obj).House)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157)))
                        {
                            if !(unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) }) {
                                (unsafe { ObjectClass::Select(&raw mut (*obj) as *mut ObjectClass) });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175)) =
                                    false;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        AircraftHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Aircraft_129,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut AircraftClass = (unsafe {
                            AircraftHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Aircraft_129,
                                )),
                                index,
                            )
                        });
                        if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).Group) == (team)))
                            && (((*obj).House)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157)))
                        {
                            if !(unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) }) {
                                (unsafe { ObjectClass::Select(&raw mut (*obj) as *mut ObjectClass) });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175)) =
                                    false;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                if ((action) == (3)) {
                    (unsafe {
                        DisplayClass::Center_Map(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                        )
                    });
                    (unsafe {
                        DisplayClass::Flag_To_Redraw(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                            true,
                        )
                    });
                }
                break 'switch;
            }
            __v if __v == 1 => {
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        UnitHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_127)),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut UnitClass = (unsafe {
                            UnitHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Units_127,
                                )),
                                index,
                            )
                        });
                        if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).Group) == (team)))
                            && (((*obj).House)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157)))
                        {
                            if !(unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) }) {
                                (unsafe { ObjectClass::Select(&raw mut (*obj) as *mut ObjectClass) });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175)) =
                                    false;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        InfantryHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Infantry_128,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut InfantryClass = (unsafe {
                            InfantryHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_128,
                                )),
                                index,
                            )
                        });
                        if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).Group) == (team)))
                            && (((*obj).House)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157)))
                        {
                            if !(unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) }) {
                                (unsafe { ObjectClass::Select(&raw mut (*obj) as *mut ObjectClass) });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175)) =
                                    false;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        AircraftHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Aircraft_129,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut AircraftClass = (unsafe {
                            AircraftHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Aircraft_129,
                                )),
                                index,
                            )
                        });
                        if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).Group) == (team)))
                            && (((*obj).House)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157)))
                        {
                            if !(unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) }) {
                                (unsafe { ObjectClass::Select(&raw mut (*obj) as *mut ObjectClass) });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175)) =
                                    false;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                break 'switch;
            }
            __v if __v == 2 => {
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        UnitHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_127)),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut UnitClass = (unsafe {
                            UnitHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Units_127,
                                )),
                                index,
                            )
                        });
                        if ((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).House)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157)))
                        {
                            if (((*obj).Group) == (team)) {
                                (*obj).Group = -1_i32;
                            }
                            if (unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) }) {
                                (*obj).Group = team;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        InfantryHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Infantry_128,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut InfantryClass = (unsafe {
                            InfantryHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_128,
                                )),
                                index,
                            )
                        });
                        if ((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).House)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157)))
                        {
                            if (((*obj).Group) == (team)) {
                                (*obj).Group = -1_i32;
                            }
                            if (unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) }) {
                                (*obj).Group = team;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        AircraftHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Aircraft_129,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut AircraftClass = (unsafe {
                            AircraftHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Aircraft_129,
                                )),
                                index,
                            )
                        });
                        if ((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).House)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157)))
                        {
                            if (((*obj).Group) == (team)) {
                                (*obj).Group = -1_i32;
                            }
                            if (unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj) as *const ObjectClass) }) {
                                (*obj).Group = team;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                break 'switch;
            }
            _ => {}
        }
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175)) = true;
}
pub unsafe fn Handle_View_240(mut view: i32, mut action: i32) {
    if (((view as u32) as usize)
        < ((::std::mem::size_of::<[u64; 4]>() as usize)
            .wrapping_div((::std::mem::size_of::<u64>() as usize))))
    {
        if ((action) == (0)) {
            (unsafe {
                DisplayClass::Set_Tactical_Position(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                    ((unsafe {
                        Cell_Coord_89(
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Views_167))
                                [(view) as usize] as i16),
                        )
                    }) & (4278255360_u64)),
                )
            });
            (unsafe {
                DisplayClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                    true,
                )
            });
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Views_167))[(view) as usize] = ((unsafe {
                Coord_Cell_88(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)).TacticalCoord,
                )
            })
                as u64);
        }
    }
}
pub unsafe fn Get_CD_Index_318(mut cd_drive: i32, mut timeout: i32) -> i32 {
    let mut volume_name: [c_char; 128] = [(0 as c_char); 128];
    let mut filename_length: u32 = 0_u32;
    let mut misc_dword: u32 = 0_u32;
    let mut count: i32 = 0;
    let mut timer: CountDownTimerClass = std::mem::zeroed();
    let mut buffer: [c_char; 128] = [(0 as c_char); 128];
    (unsafe { CountDownTimerClass::Set_3(&raw mut timer, timeout) });
    let mut __do_while = true;
    'loop_: while __do_while || (true) {
        __do_while = false;
        (unsafe {
            cnc_sprintf(
                buffer.as_mut_ptr(),
                c"%c:\\".as_ptr(),
                Box::new([((('A' as c_char) as i32) + (cd_drive)).into()]),
            )
        });
        if ((unsafe {
            GetVolumeInformation_321(
                (buffer.as_mut_ptr() as *const c_char),
                (&mut volume_name[(0) as usize] as *mut c_char),
                128_u64,
                std::ptr::null_mut(),
                ((&mut filename_length as *mut u32) as *mut u64),
                ((&mut misc_dword as *mut u32) as *mut u64),
                std::ptr::null_mut(),
                0_u64,
            )
        }) != 0)
        {
            (unsafe {
                cnc_sprintf(
                    buffer.as_mut_ptr(),
                    c"%c:\\movies.mix".as_ptr(),
                    Box::new([((('A' as c_char) as i32) + (cd_drive)).into()]),
                )
            });
            let mut handle: *mut c_void = (unsafe {
                CreateFile_322(
                    (buffer.as_mut_ptr()).cast_const(),
                    2147483648_u64,
                    1_u64,
                    std::ptr::null_mut(),
                    3_u64,
                    128_u64,
                    std::ptr::null_mut(),
                )
            });
            if ((handle) != (-1_i32 as *mut c_void)) {
                (unsafe { CloseHandle_323(handle) });
                {
                    let mut i: i32 = 0;
                    'loop__11: while ((i)
                        < (*num_volumes_320_get_mut()))
                    {
                        'for_body: {
                            if !((unsafe {
                                stricmp_2(
                                    ((*_volid_319_get_mut())
                                        [(i) as usize])
                                        .cast_const(),
                                    (volume_name.as_mut_ptr()).cast_const(),
                                )
                            }) != 0)
                            {
                                return (i);
                            }
                        }
                        i.postfix_inc();
                    }
                }
            } else {
                if (count.postfix_inc() != 0) {
                    return (-1_i32);
                }
            }
        } else {
            if ((unsafe { GetLastError_324() }) != (21_u64))
                || (!((unsafe { CountDownTimerClass::Time(&raw mut timer) }) != 0))
            {
                return (-1_i32);
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _volid_319_SyncCell<T>(T);
impl<T> std::ops::Deref for _volid_319_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _volid_319_SyncCell<T> {}
unsafe impl<T> Send for _volid_319_SyncCell<T> {}

unsafe fn __static_init__volid_319() -> _volid_319_SyncCell<[*mut c_char; 3]> {
    _volid_319_SyncCell(unsafe { 
        [
            (c"GDI95".as_ptr()).cast_mut(),
            (c"NOD95".as_ptr()).cast_mut(),
            (c"COVERT".as_ptr()).cast_mut(),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _volid_319: std::sync::OnceLock<_volid_319_SyncCell<[*mut c_char; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _volid_319_get() -> &'static [*mut c_char; 3] {
    &_volid_319.get_or_init(|| unsafe { __static_init__volid_319() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _volid_319_get_mut() -> &'static mut [*mut c_char; 3] {
    let cell = _volid_319.get_or_init(|| unsafe { __static_init__volid_319() });
    &mut (*(cell as *const _volid_319_SyncCell<[*mut c_char; 3]> as *mut _volid_319_SyncCell<[*mut c_char; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct num_volumes_320_SyncCell<T>(T);
impl<T> std::ops::Deref for num_volumes_320_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for num_volumes_320_SyncCell<T> {}
unsafe impl<T> Send for num_volumes_320_SyncCell<T> {}

unsafe fn __static_init_num_volumes_320() -> num_volumes_320_SyncCell<i32> {
    num_volumes_320_SyncCell(unsafe {  3 
    })
}

/// The static, initialised exactly once.
pub static num_volumes_320: std::sync::OnceLock<num_volumes_320_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn num_volumes_320_get() -> &'static i32 {
    &num_volumes_320.get_or_init(|| unsafe { __static_init_num_volumes_320() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn num_volumes_320_get_mut() -> &'static mut i32 {
    let cell = num_volumes_320.get_or_init(|| unsafe { __static_init_num_volumes_320() });
    &mut (*(cell as *const num_volumes_320_SyncCell<i32> as *mut num_volumes_320_SyncCell<i32>)).0
}
pub unsafe fn Force_CD_Available_325(mut cd: i32) -> bool {
    if ((*_last_326_get_mut()) != (cd)) {
        (*_last_326_get_mut()) = cd;
        (unsafe {
            ThemeClass::Stop(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_149)))
        });
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut MoviesMix_214)).is_null() {
            {
                let mut __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut MoviesMix_214));
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MoviesMix_214)) = std::ptr::null_mut();
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut GeneralMix_215)).is_null() {
            {
                let mut __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut GeneralMix_215));
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GeneralMix_215)) = std::ptr::null_mut();
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreMix_216)).is_null() {
            {
                let mut __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreMix_216));
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreMix_216)) = std::ptr::null_mut();
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MoviesMix_214)) = {
            let mut __p: *mut MixFileClass = Box::leak(Box::new(std::mem::zeroed()));
            MixFileClass::construct_1(__p, c"MOVIES.MIX".as_ptr());
            __p
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GeneralMix_215)) = {
            let mut __p: *mut MixFileClass = Box::leak(Box::new(std::mem::zeroed()));
            MixFileClass::construct_1(__p, c"GENERAL.MIX".as_ptr());
            __p
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreMix_216)) = {
            let mut __p: *mut MixFileClass = Box::leak(Box::new(std::mem::zeroed()));
            MixFileClass::construct_1(__p, c"SCORES.MIX".as_ptr());
            __p
        };
        (unsafe { ThemeClass::Scan() });
    }
    return true;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _last_326_SyncCell<T>(T);
impl<T> std::ops::Deref for _last_326_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _last_326_SyncCell<T> {}
unsafe impl<T> Send for _last_326_SyncCell<T> {}

unsafe fn __static_init__last_326() -> _last_326_SyncCell<i32> {
    _last_326_SyncCell(unsafe {  -1_i32 
    })
}

/// The static, initialised exactly once.
pub static _last_326: std::sync::OnceLock<_last_326_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _last_326_get() -> &'static i32 {
    &_last_326.get_or_init(|| unsafe { __static_init__last_326() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _last_326_get_mut() -> &'static mut i32 {
    let cell = _last_326.get_or_init(|| unsafe { __static_init__last_326() });
    &mut (*(cell as *const _last_326_SyncCell<i32> as *mut _last_326_SyncCell<i32>)).0
}
pub unsafe fn Disk_Space_Available_327() -> u64 {
    return 2147483647_u64;
}
pub unsafe fn Validate_Error_328(mut name: *mut c_char) {
    (unsafe { GlyphX_Debug_Print_287(c"Validate_Error".as_ptr()) });
    (unsafe { GlyphX_Debug_Print_287((name).cast_const()) });
    name = name;
}
pub unsafe fn Do_Record_Playback_268() {
    let mut count: i32 = 0_i32;
    let mut tgt: i64 = 0_i64;
    let mut i: i32 = 0_i32;
    let mut coord: u64 = 0_u64;
    let mut obj: *mut ObjectClass = std::ptr::null_mut();
    let mut sum: u64 = 0_u64;
    let mut sum2: u64 = 0_u64;
    let mut ltgt: u64 = 0_u64;
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordGame_192)) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut SuperRecord_193)) {
            (unsafe {
                CCFileClass::Open(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)),
                    ((0) | (1)),
                )
            });
            (unsafe {
                CCFileClass::Seek(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)),
                    0,
                    2,
                )
            });
        }
        (unsafe {
            let _arg0: *const c_void =
                ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148))
                    .DesiredTacticalCoord as *mut u64) as *const c_void);
            let _arg1: i32 = (::std::mem::size_of::<u64>() as i32);
            CCFileClass::Write(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)),
                _arg0,
                _arg1,
            )
        });
        count = (unsafe {
            ObjectVector::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
            )
        });
        (unsafe {
            let _arg0: *const c_void = ((&mut count as *mut i32) as *const c_void);
            let _arg1: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)),
                _arg0,
                _arg1,
            )
        });
        sum = 0_u64;
        i = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                ltgt = ((unsafe {
                    ObjectClass::As_Target(
                        &raw const (*(unsafe {
                            ObjectVector::operator_index(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_125,
                                )),
                                i,
                            )
                        })
                        .cast_const()),
                    )
                }) as u64);
                sum = (sum).wrapping_add(ltgt);
            }
            i.postfix_inc();
        }
        (unsafe {
            let _arg0: *const c_void = ((&mut sum as *mut u64) as *const c_void);
            let _arg1: i32 = (::std::mem::size_of::<u64>() as i32);
            CCFileClass::Write(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)),
                _arg0,
                _arg1,
            )
        });
        i = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                tgt = (unsafe {
                    ObjectClass::As_Target(
                        &raw const (*(unsafe {
                            ObjectVector::operator_index(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_125,
                                )),
                                i,
                            )
                        })
                        .cast_const()),
                    )
                });
                (unsafe {
                    let _arg0: *const c_void =
                        ((&mut tgt as *mut i64) as *const c_void);
                    let _arg1: i32 = (::std::mem::size_of::<i64>() as i32);
                    CCFileClass::Write(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)),
                        _arg0,
                        _arg1,
                    )
                });
            }
            i.postfix_inc();
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut SuperRecord_193)) {
            (unsafe {
                CCFileClass::Close(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)),
                )
            });
        }
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_191)) {
        if (((unsafe {
            let _arg0: *mut c_void = ((&mut coord as *mut u64) as *mut c_void);
            let _arg1: i32 = (::std::mem::size_of::<u64>() as i32);
            CCFileClass::Read(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)),
                _arg0,
                _arg1,
            )
        }) as usize)
            == (::std::mem::size_of::<u64>()))
        {
            if ((coord)
                != ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)).DesiredTacticalCoord))
            {
                (unsafe {
                    DisplayClass::Set_Tactical_Position(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                        coord,
                    )
                });
            }
        }
        if (((unsafe {
            let _arg0: *mut c_void = ((&mut count as *mut i32) as *mut c_void);
            let _arg1: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)),
                _arg0,
                _arg1,
            )
        }) as usize)
            == (::std::mem::size_of::<i32>()))
        {
            sum = 0_u64;
            i = 0;
            'loop_: while ((i)
                < (unsafe {
                    ObjectVector::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_125,
                        )),
                    )
                }))
            {
                'for_body: {
                    ltgt = ((unsafe {
                        ObjectClass::As_Target(
                            &raw const (*(unsafe {
                                ObjectVector::operator_index(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_125,
                                    )),
                                    i,
                                )
                            })
                            .cast_const()),
                        )
                    }) as u64);
                    sum = (sum).wrapping_add(ltgt);
                }
                i.postfix_inc();
            }
            (unsafe {
                let _arg0: *mut c_void = ((&mut sum2 as *mut u64) as *mut c_void);
                let _arg1: i32 = (::std::mem::size_of::<u64>() as i32);
                CCFileClass::Read(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)),
                    _arg0,
                    _arg1,
                )
            });
            if ((sum2) != (sum)) {
                (unsafe { Unselect_All_239() });
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175)) = true;
            i = 0;
            'loop_: while ((i) < (count)) {
                'for_body: {
                    if (((unsafe {
                        let _arg0: *mut c_void =
                            ((&mut tgt as *mut i64) as *mut c_void);
                        let _arg1: i32 = (::std::mem::size_of::<i64>() as i32);
                        CCFileClass::Read(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut RecordFile_138,
                            )),
                            _arg0,
                            _arg1,
                        )
                    }) as usize)
                        == (::std::mem::size_of::<i64>()))
                    {
                        obj = (unsafe { As_Object_329(tgt) });
                        if (!(obj).is_null()) && ((sum2) != (sum)) {
                            (unsafe { ObjectClass::Select(&raw mut (*obj) as *mut ObjectClass) });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175)) =
                                false;
                        }
                    }
                }
                i.postfix_inc();
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175)) = true;
        }
        (unsafe {
            DisplayClass::Render(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)))
        });
    }
}
pub unsafe fn Hires_Retrieve_330(mut name: *mut c_char) -> *const c_void {
    let mut filename: [c_char; 30] = [(0 as c_char); 30];
    if ((unsafe {
        GraphicBufferClass::Get_Width(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_161)),
        )
    }) != (320))
    {
        (unsafe {
            cnc_sprintf(
                filename.as_mut_ptr(),
                c"H%s".as_ptr(),
                Box::new([cnc_conquer_crt_str(name as *const c_char)]),
            )
        });
    } else {
        (unsafe { cnc_strcpy(filename.as_mut_ptr(), (name).cast_const()) });
    }
    return (unsafe { MixFileClass::Retrieve((filename.as_mut_ptr()).cast_const()) });
}
pub unsafe fn Get_Resolution_Factor_331() -> i32 {
    return (if ((unsafe {
        GraphicBufferClass::Get_Width(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_161)),
        )
    }) == (320))
    {
        0
    } else {
        1
    });
}
pub unsafe fn Blit_Hid_Page_To_Seen_Buff_332() {
    (unsafe {
        GraphicBufferClass::Blit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_159)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_161)),
        )
    });
}
pub unsafe fn Shake_The_Screen_333(mut shakes: i32, mut house: HousesType) {
    {
        let mut h: c_char = (HousesType_HOUSE_FIRST as c_char);
        'loop_: while ((h as i32) < (HousesType_HOUSE_COUNT as i32)) {
            'for_body: {
                if ((house as i32) != (HousesType_HOUSE_NONE as i32))
                    && ((h as i32) != (house as i32))
                {
                    break 'for_body;
                }
                let mut hptr: *mut HouseClass =
                    (unsafe { HouseClass::As_Pointer(((h) as HousesType)) });
                if ((!((hptr).is_null())) && ((*hptr).IsActive)) && ((*hptr).IsHuman) {
                    (*hptr).ScreenShakeTime = ((((*hptr).ScreenShakeTime) + (shakes)) + (shakes));
                }
            }
            h.prefix_inc();
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    *KN_NONE_7_get();
    *KN_0_8_get();
    *KN_1_9_get();
    *KN_2_10_get();
    *KN_3_11_get();
    *KN_4_12_get();
    *KN_5_13_get();
    *KN_6_14_get();
    *KN_7_15_get();
    *KN_8_16_get();
    *KN_9_17_get();
    *KN_A_18_get();
    *KN_B_19_get();
    *KN_C_20_get();
    *KN_D_21_get();
    *KN_E_22_get();
    *KN_F_23_get();
    *KN_G_24_get();
    *KN_H_25_get();
    *KN_I_26_get();
    *KN_J_27_get();
    *KN_K_28_get();
    *KN_L_29_get();
    *KN_M_30_get();
    *KN_N_31_get();
    *KN_O_32_get();
    *KN_P_33_get();
    *KN_Q_34_get();
    *KN_R_35_get();
    *KN_S_36_get();
    *KN_T_37_get();
    *KN_U_38_get();
    *KN_V_39_get();
    *KN_W_40_get();
    *KN_X_41_get();
    *KN_Y_42_get();
    *KN_Z_43_get();
    *KN_SLASH_44_get();
    *KN_SPACE_45_get();
    *KN_ESC_46_get();
    *KN_F1_47_get();
    *KN_F2_48_get();
    *KN_F3_49_get();
    *KN_F4_50_get();
    *KN_F5_51_get();
    *KN_F6_52_get();
    *KN_F7_53_get();
    *KN_F8_54_get();
    *KN_F9_55_get();
    *KN_F10_56_get();
    *KN_F11_57_get();
    *KN_F12_58_get();
    *KN_HOME_59_get();
    *KN_LEFT_60_get();
    *KN_UP_61_get();
    *KN_RIGHT_62_get();
    *KN_DOWN_63_get();
    *KN_UPLEFT_64_get();
    *KN_UPRIGHT_65_get();
    *KN_DOWNLEFT_66_get();
    *KN_DOWNRIGHT_67_get();
    *KN_SHIFT_BIT_68_get();
    *KN_CTRL_BIT_69_get();
    *KN_ALT_BIT_70_get();
    *KN_RLSE_BIT_71_get();
    *KN_BUTTON_72_get();
    *SHAPE_NORMAL_78_get();
    *SHAPE_FADING_79_get();
    *SHAPE_PREDATOR_80_get();
    *SHAPE_GHOST_81_get();
    *MOUSE_NORMAL_82_get();
    *InMainLoop_220_get();
    *InterpolatedPalettes_278_get();
    *PalettesRead_279_get();
    *PaletteCounter_280_get();
}
// ---- globals storage, tables, stub-TU free functions (patch-restored) ----
pub static mut CNC_InitGame_Result: i32 = 1;
pub static mut CNC_SelectGame_Count: i32 = 0;
pub static mut CNC_Rec_QueueAI_Plain: i32 = 0;
pub static mut CNC_Rec_SpeakAI_Plain: i32 = 0;
pub static mut CNC_Rec_PlayMovieGlyphX_Plain: i32 = 0;
pub static mut CNC_Rec_DLLDraw_Plain: i32 = 0;
pub static mut CNC_Rec_GlyphDebug_Plain: i32 = 0;
pub static mut CNC_Rec_PaletteSet_Plain: i32 = 0;
pub static mut CNC_Rec_FadePalette_Plain: i32 = 0;
pub static mut CNC_Rec_CCDebug_Plain: i32 = 0;
pub static mut CNC_Rec_ShutdownNetwork_Plain: i32 = 0;
pub static mut CNC_Rec_UninitGame_Plain: i32 = 0;
pub static mut CNC_Rec_FreeScen_Plain: i32 = 0;
pub static mut CNC_HouseTypeTable_Rust: std::cell::LazyCell<[HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| std::array::from_fn(|_| unsafe { std::mem::zeroed::<HouseTypeClass>() }));
macro_rules! cnc_lazy_zeroed { ($name:ident, $t:ty) => {
    pub static mut $name: std::cell::LazyCell<$t> =
        std::cell::LazyCell::new(|| unsafe { std::mem::zeroed::<$t>() });
} }
cnc_lazy_zeroed!(Aircraft_129, AircraftHeap);
cnc_lazy_zeroed!(Anims_130, AnimHeap);
cnc_lazy_zeroed!(BlackPalette_119, [u8; 768]);
cnc_lazy_zeroed!(Buildings_126, BuildingHeap);
cnc_lazy_zeroed!(Bullets_131, BulletHeap);
cnc_lazy_zeroed!(CNC_AircraftTypeTable_123, [AircraftTypeClass; 5]);
cnc_lazy_zeroed!(CNC_BuildingTypeTable_121, [BuildingTypeClass; 64]);
cnc_lazy_zeroed!(CNC_HouseTable_124, [HouseClass; 10]);
cnc_lazy_zeroed!(CNC_InfantryTypeTable_122, [InfantryTypeClass; 20]);
cnc_lazy_zeroed!(CNC_Rec_Blit_111, i32);
cnc_lazy_zeroed!(CNC_Rec_CenterMap_93, i32);
cnc_lazy_zeroed!(CNC_Rec_DrawLine_113, i32);
cnc_lazy_zeroed!(CNC_Rec_FlagRedraw_94, i32);
cnc_lazy_zeroed!(CNC_Rec_HelpText_96, i32);
cnc_lazy_zeroed!(CNC_Rec_MouseErase_106, i32);
cnc_lazy_zeroed!(CNC_Rec_OutListAdd_95, i32);
cnc_lazy_zeroed!(CNC_Rec_PrevNext_108, i32);
cnc_lazy_zeroed!(CNC_Rec_RecordRead_102, i32);
cnc_lazy_zeroed!(CNC_Rec_RecordWrite_101, i32);
cnc_lazy_zeroed!(CNC_Rec_Select_91, i32);
cnc_lazy_zeroed!(CNC_Rec_SetTactical_107, i32);
cnc_lazy_zeroed!(CNC_Rec_TextureFill_112, i32);
cnc_lazy_zeroed!(CNC_Rec_ThemeAI_98, i32);
cnc_lazy_zeroed!(CNC_Rec_ThemeStop_97, i32);
cnc_lazy_zeroed!(CNC_Rec_Unselect_92, i32);
cnc_lazy_zeroed!(CNC_UnitTypeTable_120, [UnitTypeClass; 22]);
cnc_lazy_zeroed!(CommProtocol_202, i32);
cnc_lazy_zeroed!(ConnectionLost_182, bool);
cnc_lazy_zeroed!(CurrentObject_125, ObjectVector);
cnc_lazy_zeroed!(DDEServer_152, DDEClass);
cnc_lazy_zeroed!(Debug_Check_Map_178, bool);
cnc_lazy_zeroed!(Debug_Flag_176, bool);
cnc_lazy_zeroed!(Debug_Map_177, bool);
cnc_lazy_zeroed!(Debug_Trap_Check_Heap_179, bool);
cnc_lazy_zeroed!(DesiredFrameRate_203, i32);
cnc_lazy_zeroed!(EndCountDown_208, i32);
cnc_lazy_zeroed!(FrameTimer_212, CountDownTimerClass);
cnc_lazy_zeroed!(Frame_187, u64);
cnc_lazy_zeroed!(GAddress_143, IPXAddressClass);
cnc_lazy_zeroed!(GPacket_141, GPacketStruct);
cnc_lazy_zeroed!(GPacketlen_142, i32);
cnc_lazy_zeroed!(GProductID_144, i32);
cnc_lazy_zeroed!(GamePalette_118, [u8; 768]);
cnc_lazy_zeroed!(GameStatisticsPacketSent_180, bool);
cnc_lazy_zeroed!(GameToPlay_190, GameType);
cnc_lazy_zeroed!(GeneralMix_215, *mut MixFileClass);
cnc_lazy_zeroed!(HidPage_159, GraphicBufferClass);
cnc_lazy_zeroed!(HiddenPage_160, GraphicBufferClass);
cnc_lazy_zeroed!(Infantry_128, InfantryHeap);
cnc_lazy_zeroed!(Ipx_147, IPXManagerClass);
cnc_lazy_zeroed!(LastMessage_211, [c_char; 80]);
cnc_lazy_zeroed!(LogicPage_158, *mut GraphicBufferClass);
cnc_lazy_zeroed!(Logic_155, LogicClass);
cnc_lazy_zeroed!(MPlayerColorIdx_196, i32);
cnc_lazy_zeroed!(MPlayerGameName_200, [c_char; 80]);
cnc_lazy_zeroed!(MPlayerGhosts_199, bool);
cnc_lazy_zeroed!(MPlayerMax_195, i32);
cnc_lazy_zeroed!(MPlayerObiWan_198, bool);
cnc_lazy_zeroed!(MPlayerTColors_197, [i32; 8]);
cnc_lazy_zeroed!(Map_148, DisplayClass);
cnc_lazy_zeroed!(MessageAddress_194, IPXAddressClass);
cnc_lazy_zeroed!(Messages_139, MessageClass);
cnc_lazy_zeroed!(ModemService_201, bool);
cnc_lazy_zeroed!(MoviesMix_214, *mut MixFileClass);
cnc_lazy_zeroed!(NetProtect_210, bool);
cnc_lazy_zeroed!(Options_150, OptionsClass);
cnc_lazy_zeroed!(OutList_136, EventVector);
cnc_lazy_zeroed!(PacketLater_181, *mut c_void);
cnc_lazy_zeroed!(PlaybackGame_191, bool);
cnc_lazy_zeroed!(PlayerLoses_173, bool);
cnc_lazy_zeroed!(PlayerPtr_157, *mut HouseClass);
cnc_lazy_zeroed!(PlayerRestarts_174, bool);
cnc_lazy_zeroed!(PlayerWins_172, bool);
cnc_lazy_zeroed!(ProcessFrames_207, u64);
cnc_lazy_zeroed!(ProcessTicks_206, u64);
cnc_lazy_zeroed!(ProcessTimer_213, CountDownTimerClass);
cnc_lazy_zeroed!(RecordFile_138, CCFileClass);
cnc_lazy_zeroed!(RecordGame_192, bool);
cnc_lazy_zeroed!(RunningAsDLL_168, bool);
cnc_lazy_zeroed!(SampleType_186, i32);
cnc_lazy_zeroed!(ScenarioInit_169, i32);
cnc_lazy_zeroed!(Score_156, ScoreClass);
cnc_lazy_zeroed!(ScoreMix_216, *mut MixFileClass);
cnc_lazy_zeroed!(SeenBuff_161, GraphicBufferClass);
cnc_lazy_zeroed!(SpareTicks_188, i32);
cnc_lazy_zeroed!(SpecialDialog_189, SpecialDialogType);
cnc_lazy_zeroed!(SuperRecord_193, bool);
cnc_lazy_zeroed!(SysMemPage_162, GraphicBufferClass);
cnc_lazy_zeroed!(Theme_149, ThemeClass);
cnc_lazy_zeroed!(TotalLocks_184, i32);
cnc_lazy_zeroed!(TrapCheckHeap_205, bool);
cnc_lazy_zeroed!(TrapCoord_134, u64);
cnc_lazy_zeroed!(TrapFrame_204, u64);
cnc_lazy_zeroed!(TrapObjType_133, RTTIType);
cnc_lazy_zeroed!(TrapObject_132, TrapObjectStruct);
cnc_lazy_zeroed!(TrapThis_135, *mut ObjectClass);
cnc_lazy_zeroed!(Units_127, UnitHeap);
cnc_lazy_zeroed!(Views_167, [u64; 4]);
cnc_lazy_zeroed!(VisiblePage_163, GraphicBufferClass);
cnc_lazy_zeroed!(WWMouse_154, *mut WWMouseClass);
cnc_lazy_zeroed!(WindowList_166, [[i32; 4]; 9]);
cnc_lazy_zeroed!(_ShapeBuffer_164, *mut u8);
cnc_lazy_zeroed!(_ShapeBufferSize_165, u64);
pub static mut AllowVoice_175: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
pub static mut GameActive_170: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
pub static mut GameInFocus_171: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
pub static mut NetOpen_209: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
pub static mut SourceName_218: std::cell::LazyCell<[*const c_char; 11]> = std::cell::LazyCell::new(|| [
    b"North\0".as_ptr() as *const c_char, b"East\0".as_ptr() as *const c_char,
    b"South\0".as_ptr() as *const c_char, b"West\0".as_ptr() as *const c_char,
    b"Shipping\0".as_ptr() as *const c_char, b"Beach\0".as_ptr() as *const c_char,
    b"Air\0".as_ptr() as *const c_char, b"Visible\0".as_ptr() as *const c_char,
    b"EnemyBase\0".as_ptr() as *const c_char, b"HomeBase\0".as_ptr() as *const c_char,
    b"Ocean\0".as_ptr() as *const c_char,
]);
pub static mut Theaters_217: std::cell::LazyCell<[TheaterDataType; 4]> = std::cell::LazyCell::new(|| [
    TheaterDataType { Name: b"DESERT\0".as_ptr() as *const c_char, Root: b"DESERT\0".as_ptr() as *const c_char, Suffix: b"DES\0".as_ptr() as *const c_char },
    TheaterDataType { Name: b"JUNGLE\0".as_ptr() as *const c_char, Root: b"JUNGLE\0".as_ptr() as *const c_char, Suffix: b"JUN\0".as_ptr() as *const c_char },
    TheaterDataType { Name: b"TEMPERATE\0".as_ptr() as *const c_char, Root: b"TEMPERAT\0".as_ptr() as *const c_char, Suffix: b"TEM\0".as_ptr() as *const c_char },
    TheaterDataType { Name: b"WINTER\0".as_ptr() as *const c_char, Root: b"WINTER\0".as_ptr() as *const c_char, Suffix: b"WIN\0".as_ptr() as *const c_char },
]);
pub unsafe fn cnc_conquer_td_tables_init() {
    let units = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_UnitTypeTable_120);
    for i in 0..22 { (*units)[i].IType = i as i32; (*units)[i].IRTTI = RTTIType_RTTI_UNITTYPE; (*units)[i].Type = i as UnitType; }
    let buildings = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_BuildingTypeTable_121);
    for i in 0..64 { (*buildings)[i].IType = i as i32; (*buildings)[i].IRTTI = RTTIType_RTTI_BUILDINGTYPE; (*buildings)[i].Type = i as StructType; }
    let infantry = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_InfantryTypeTable_122);
    for i in 0..20 { (*infantry)[i].IType = i as i32; (*infantry)[i].IRTTI = RTTIType_RTTI_INFANTRYTYPE; (*infantry)[i].Type = i as InfantryType; }
    let aircraft = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AircraftTypeTable_123);
    for i in 0..5 { (*aircraft)[i].IType = i as i32; (*aircraft)[i].IRTTI = RTTIType_RTTI_AIRCRAFTTYPE; (*aircraft)[i].Type = i as AircraftType; }
    let htypes = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HouseTypeTable_Rust);
    let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HouseTable_124);
    for i in 0..10 {
        (*htypes)[i].House = i as HousesType;
        (*houses)[i].Class = &raw mut (*htypes)[i];
    }
}
impl HouseClass {
    pub unsafe fn As_Pointer(h: HousesType) -> *mut HouseClass {
        let idx = h as i32;
        if idx < 0 || idx >= 10 { return std::ptr::null_mut(); }
        let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HouseTable_124);
        &raw mut (*houses)[idx as usize]
    }
}
impl PartialEq for IPXAddressClass {
    fn eq(&self, _other: &Self) -> bool { true }
}
pub unsafe fn cnc_conquer_crt_str(p: *const c_char) -> CrtArg { CrtArg::Str(p) }
pub unsafe fn malloc_unsafe(size: usize) -> *mut c_void { cnc_malloc(size) }
pub unsafe fn free_unsafe(p: *mut c_void) { cnc_free(p) }
pub unsafe fn cnc_strcat(dst: *mut c_char, src: *const c_char) -> *mut c_char {
    let mut d = dst;
    while *d != 0 { d = d.add(1); }
    let mut s = src;
    while *s != 0 { *d = *s; d = d.add(1); s = s.add(1); }
    *d = 0;
    dst
}
pub unsafe fn Get_Shape_Header_Data_298(ptr: *mut c_void) -> *mut c_void { ptr }
pub unsafe fn As_Object_329(target: i64) -> *mut ObjectClass {
    let cur = std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125);
    for i in 0..(*cur).N {
        let o = (*cur).P[i as usize];
        if !o.is_null() && (*o).TargetValue == target { return o; }
    }
    macro_rules! scan { ($heap:ident, $t:ty) => {{
        let heap = std::cell::LazyCell::force_mut(&mut *&raw mut $heap);
        for i in 0..(*heap).ActiveCount {
            let o: *mut $t = (*heap).P[i as usize];
            if !o.is_null() && (*o).TargetValue == target { return o as *mut ObjectClass; }
        }
    }} }
    scan!(Units_127, UnitClass);
    scan!(Infantry_128, InfantryClass);
    scan!(Aircraft_129, AircraftClass);
    scan!(Buildings_126, BuildingClass);
    scan!(Anims_130, AnimClass);
    scan!(Bullets_131, BulletClass);
    std::ptr::null_mut()
}
pub unsafe fn Init_Game_222(_argc: i32, _argv: *mut *mut c_char) -> bool { CNC_InitGame_Result != 0 }
pub unsafe fn Select_Game_224(_fade: bool) -> bool {
    if CNC_SelectGame_Count > 0 { CNC_SelectGame_Count -= 1; return true; }
    false
}
pub unsafe fn CCDebugString_223(_txt: *const c_char) { CNC_Rec_CCDebug_Plain += 1; }
pub unsafe fn Fade_Palette_To_225(_pal: *mut u8, _speed: i32, _unused: *mut c_void) { CNC_Rec_FadePalette_Plain += 1; }
pub unsafe fn Hide_Mouse_226() {}
pub unsafe fn Show_Mouse_227() {}
pub unsafe fn Register_Game_Start_Time_228() {}
pub unsafe fn Special_Dialog_230() {}
pub unsafe fn Surrender_Dialog_231() -> bool { false }
pub unsafe fn Send_Statistics_Packet_232() {}
pub unsafe fn Shutdown_Network_233() { CNC_Rec_ShutdownNetwork_Plain += 1; }
pub unsafe fn Free_Scenario_Descriptions_234() { CNC_Rec_FreeScen_Plain += 1; }
pub unsafe fn Uninit_Game_235() { CNC_Rec_UninitGame_Plain += 1; }
pub unsafe fn Queue_Options_238() {}
pub unsafe fn Text_String_243(_txt: i32) -> *const c_char { b"\0".as_ptr() as *const c_char }
pub unsafe fn Wait_Vert_Blank_249() {}
pub unsafe fn Set_Palette_250(_pal: *mut u8) { CNC_Rec_PaletteSet_Plain += 1; }
pub unsafe fn Speak_AI_252() { CNC_Rec_SpeakAI_Plain += 1; }
pub unsafe fn Destroy_Connection_253(_id: i32, _flag: i32) {}
pub unsafe fn Compute_Name_CRC_254(_name: *const c_char) -> u16 { 0 }
pub unsafe fn MPlayerID_To_ColorIndex_255(_id: i32) -> i32 { 0 }
pub unsafe fn Process_Global_Packet_256(_packet: *mut GPacketStruct, _addr: *mut IPXAddressClass) {}
pub unsafe fn Get_Mouse_State_264() -> bool { false }
pub unsafe fn Check_For_Focus_Loss_265() {}
pub unsafe fn Reallocate_Big_Shape_Buffer_266() {}
pub unsafe fn Queue_AI_269() { CNC_Rec_QueueAI_Plain += 1; }
pub unsafe fn Register_Game_End_Time_270() {}
pub unsafe fn Do_Win_271() {}
pub unsafe fn Do_Lose_272() {}
pub unsafe fn Do_Restart_273() {}
pub unsafe fn IRandom_274(_low: i32, _high: i32) -> i32 { 0 }
pub unsafe fn Computer_Message_275() {}
pub unsafe fn Play_Movie_GlyphX_286(_name: *const c_char, _theme: ThemeType) { CNC_Rec_PlayMovieGlyphX_Plain += 1; }
pub unsafe fn GlyphX_Debug_Print_287(_txt: *const c_char) { CNC_Rec_GlyphDebug_Plain += 1; }
pub unsafe fn Get_Build_Frame_Width_294(_shapefile: *const c_void) -> i32 { 0 }
pub unsafe fn Get_Build_Frame_Height_295(_shapefile: *const c_void) -> i32 { 0 }
pub unsafe fn Get_Build_Frame_Count_296(_shapefile: *const c_void) -> i32 { 0 }
pub unsafe fn Build_Frame_297(_shapefile: *const c_void, _shapenum: i32, _buffer: *mut c_void) -> u64 { 0 }
pub unsafe fn Get_Last_Frame_Length_300() -> i32 { 0 }
pub type VaArg = CrtArg;
pub unsafe fn Mono_Printf_301(_fmt: *const c_char, _args: Box<[VaArg]>) -> i32 { 0 }
pub unsafe fn Get_Key_302() -> i32 { 0 }
pub unsafe fn DLL_Draw_Intercept_304(_shape_number: i32, _x: i32, _y: i32, _width: i32, _height: i32, _flags: i32, _object: *mut ObjectClass, _shape_file_name: *const c_char, _override_owner: c_char, _scale: i32) { CNC_Rec_DLLDraw_Plain += 1; }
pub unsafe fn DLL_Draw_Pip_Intercept_308(_object: *const ObjectClass, _pip: i32) { CNC_Rec_DLLDraw_Plain += 1; }
pub unsafe fn DLL_Draw_Line_Intercept_310(_x: i32, _y: i32, _x1: i32, _y1: i32, _color: u8, _frame: i32) { CNC_Rec_DLLDraw_Plain += 1; }
pub unsafe fn Buffer_Frame_To_Page_311(_x: i32, _y: i32, _width: i32, _height: i32, _buffer: *mut c_char, _window: *mut GraphicViewPortClass, _flags: i32, _ghostdata: *const c_void, _fadingdata: *const c_void, _scale: i32, _predoffset: i32) {}
pub unsafe fn Buffer_Frame_To_Page_312(_x: i32, _y: i32, _width: i32, _height: i32, _buffer: *mut c_char, _window: *mut GraphicViewPortClass, _flags: i32, _fadingdata: *const c_void, _scale: i32, _predoffset: i32) {}
pub unsafe fn Buffer_Frame_To_Page_313(_x: i32, _y: i32, _width: i32, _height: i32, _buffer: *mut c_char, _window: *mut GraphicViewPortClass, _flags: i32, _predoffset: i32) {}
pub unsafe fn Buffer_Frame_To_Page_314(_x: i32, _y: i32, _width: i32, _height: i32, _buffer: *mut c_char, _window: *mut GraphicViewPortClass, _flags: i32, _ghostdata: *const c_void, _predoffset: i32) {}
pub unsafe fn GetVolumeInformation_321(_root: *const c_char, _volume_name: *mut c_char, _size: u64, _serial: *mut u64, _max_len: *mut u64, _flags: *mut u64, _fs_name: *mut c_char, _fs_size: u64) -> i32 { 0 }
pub unsafe fn CreateFile_322(_name: *const c_char, _access: u64, _share: u64, _sec: *mut c_void, _disp: u64, _attr: u64, _tmpl: *mut c_void) -> *mut c_void { (-1_isize) as *mut c_void }
pub unsafe fn CloseHandle_323(_h: *mut c_void) -> i32 { 1 }
pub unsafe fn GetLastError_324() -> u64 { 0 }
