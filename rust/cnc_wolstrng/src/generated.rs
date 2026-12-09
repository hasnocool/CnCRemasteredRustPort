use std::ffi::{c_char};
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_INTERNETBUTTON_0_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_INTERNETBUTTON_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_INTERNETBUTTON_0_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_INTERNETBUTTON_0_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_INTERNETBUTTON_0() -> TXT_WOL_INTERNETBUTTON_0_SyncCell<[c_char; 9]> {
    TXT_WOL_INTERNETBUTTON_0_SyncCell(unsafe {  std::mem::transmute(*b"Internet\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_INTERNETBUTTON_0: std::sync::OnceLock<TXT_WOL_INTERNETBUTTON_0_SyncCell<[c_char; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_INTERNETBUTTON_0_get() -> &'static [c_char; 9] {
    &TXT_WOL_INTERNETBUTTON_0.get_or_init(|| unsafe { __static_init_TXT_WOL_INTERNETBUTTON_0() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_ERRORMESSAGE_1_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_ERRORMESSAGE_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_ERRORMESSAGE_1_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_ERRORMESSAGE_1_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_ERRORMESSAGE_1() -> TXT_WOL_ERRORMESSAGE_1_SyncCell<[c_char; 62]> {
    TXT_WOL_ERRORMESSAGE_1_SyncCell(unsafe { 
        std::mem::transmute(*b"Unexpected error occurred communicating with Westwood Online.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_ERRORMESSAGE_1: std::sync::OnceLock<TXT_WOL_ERRORMESSAGE_1_SyncCell<[c_char; 62]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_ERRORMESSAGE_1_get() -> &'static [c_char; 62] {
    &TXT_WOL_ERRORMESSAGE_1.get_or_init(|| unsafe { __static_init_TXT_WOL_ERRORMESSAGE_1() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CONNECT_2_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CONNECT_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CONNECT_2_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CONNECT_2_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CONNECT_2() -> TXT_WOL_CONNECT_2_SyncCell<[c_char; 8]> {
    TXT_WOL_CONNECT_2_SyncCell(unsafe {  std::mem::transmute(*b"Connect\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CONNECT_2: std::sync::OnceLock<TXT_WOL_CONNECT_2_SyncCell<[c_char; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CONNECT_2_get() -> &'static [c_char; 8] {
    &TXT_WOL_CONNECT_2.get_or_init(|| unsafe { __static_init_TXT_WOL_CONNECT_2() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_LOGINDIALOG_3_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_LOGINDIALOG_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_LOGINDIALOG_3_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_LOGINDIALOG_3_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_LOGINDIALOG_3() -> TXT_WOL_LOGINDIALOG_3_SyncCell<[c_char; 22]> {
    TXT_WOL_LOGINDIALOG_3_SyncCell(unsafe {  std::mem::transmute(*b"Westwood Online Login\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_LOGINDIALOG_3: std::sync::OnceLock<TXT_WOL_LOGINDIALOG_3_SyncCell<[c_char; 22]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_LOGINDIALOG_3_get() -> &'static [c_char; 22] {
    &TXT_WOL_LOGINDIALOG_3.get_or_init(|| unsafe { __static_init_TXT_WOL_LOGINDIALOG_3() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_NAME_4_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_NAME_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_NAME_4_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_NAME_4_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_NAME_4() -> TXT_WOL_NAME_4_SyncCell<[c_char; 9]> {
    TXT_WOL_NAME_4_SyncCell(unsafe {  std::mem::transmute(*b"Nickname\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_NAME_4: std::sync::OnceLock<TXT_WOL_NAME_4_SyncCell<[c_char; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_NAME_4_get() -> &'static [c_char; 9] {
    &TXT_WOL_NAME_4.get_or_init(|| unsafe { __static_init_TXT_WOL_NAME_4() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_PASSWORD_5_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_PASSWORD_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_PASSWORD_5_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_PASSWORD_5_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_PASSWORD_5() -> TXT_WOL_PASSWORD_5_SyncCell<[c_char; 9]> {
    TXT_WOL_PASSWORD_5_SyncCell(unsafe {  std::mem::transmute(*b"Password\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_PASSWORD_5: std::sync::OnceLock<TXT_WOL_PASSWORD_5_SyncCell<[c_char; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_PASSWORD_5_get() -> &'static [c_char; 9] {
    &TXT_WOL_PASSWORD_5.get_or_init(|| unsafe { __static_init_TXT_WOL_PASSWORD_5() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_SAVELOGIN_6_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_SAVELOGIN_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_SAVELOGIN_6_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_SAVELOGIN_6_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_SAVELOGIN_6() -> TXT_WOL_SAVELOGIN_6_SyncCell<[c_char; 5]> {
    TXT_WOL_SAVELOGIN_6_SyncCell(unsafe {  std::mem::transmute(*b"Save\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_SAVELOGIN_6: std::sync::OnceLock<TXT_WOL_SAVELOGIN_6_SyncCell<[c_char; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_SAVELOGIN_6_get() -> &'static [c_char; 5] {
    &TXT_WOL_SAVELOGIN_6.get_or_init(|| unsafe { __static_init_TXT_WOL_SAVELOGIN_6() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_LOGINCANCEL_7_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_LOGINCANCEL_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_LOGINCANCEL_7_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_LOGINCANCEL_7_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_LOGINCANCEL_7() -> TXT_WOL_LOGINCANCEL_7_SyncCell<[c_char; 17]> {
    TXT_WOL_LOGINCANCEL_7_SyncCell(unsafe {  std::mem::transmute(*b"Login cancelled.\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_LOGINCANCEL_7: std::sync::OnceLock<TXT_WOL_LOGINCANCEL_7_SyncCell<[c_char; 17]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_LOGINCANCEL_7_get() -> &'static [c_char; 17] {
    &TXT_WOL_LOGINCANCEL_7.get_or_init(|| unsafe { __static_init_TXT_WOL_LOGINCANCEL_7() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_MISSINGNAME_8_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_MISSINGNAME_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_MISSINGNAME_8_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_MISSINGNAME_8_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_MISSINGNAME_8() -> TXT_WOL_MISSINGNAME_8_SyncCell<[c_char; 34]> {
    TXT_WOL_MISSINGNAME_8_SyncCell(unsafe { 
        std::mem::transmute(*b"Please enter your login nickname.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_MISSINGNAME_8: std::sync::OnceLock<TXT_WOL_MISSINGNAME_8_SyncCell<[c_char; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_MISSINGNAME_8_get() -> &'static [c_char; 34] {
    &TXT_WOL_MISSINGNAME_8.get_or_init(|| unsafe { __static_init_TXT_WOL_MISSINGNAME_8() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_MISSINGPASSWORD_9_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_MISSINGPASSWORD_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_MISSINGPASSWORD_9_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_MISSINGPASSWORD_9_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_MISSINGPASSWORD_9() -> TXT_WOL_MISSINGPASSWORD_9_SyncCell<[c_char; 34]> {
    TXT_WOL_MISSINGPASSWORD_9_SyncCell(unsafe { 
        std::mem::transmute(*b"Please enter your login password.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_MISSINGPASSWORD_9: std::sync::OnceLock<TXT_WOL_MISSINGPASSWORD_9_SyncCell<[c_char; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_MISSINGPASSWORD_9_get() -> &'static [c_char; 34] {
    &TXT_WOL_MISSINGPASSWORD_9.get_or_init(|| unsafe { __static_init_TXT_WOL_MISSINGPASSWORD_9() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CANTSAVENICK_10_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CANTSAVENICK_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CANTSAVENICK_10_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CANTSAVENICK_10_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CANTSAVENICK_10() -> TXT_WOL_CANTSAVENICK_10_SyncCell<[c_char; 32]> {
    TXT_WOL_CANTSAVENICK_10_SyncCell(unsafe { 
        std::mem::transmute(*b"Error saving nickname/password.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CANTSAVENICK_10: std::sync::OnceLock<TXT_WOL_CANTSAVENICK_10_SyncCell<[c_char; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CANTSAVENICK_10_get() -> &'static [c_char; 32] {
    &TXT_WOL_CANTSAVENICK_10.get_or_init(|| unsafe { __static_init_TXT_WOL_CANTSAVENICK_10() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_NICKINUSE_11_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_NICKINUSE_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_NICKINUSE_11_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_NICKINUSE_11_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_NICKINUSE_11() -> TXT_WOL_NICKINUSE_11_SyncCell<[c_char; 48]> {
    TXT_WOL_NICKINUSE_11_SyncCell(unsafe { 
        std::mem::transmute(*b"That nickname is in use. Please select another.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_NICKINUSE_11: std::sync::OnceLock<TXT_WOL_NICKINUSE_11_SyncCell<[c_char; 48]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_NICKINUSE_11_get() -> &'static [c_char; 48] {
    &TXT_WOL_NICKINUSE_11.get_or_init(|| unsafe { __static_init_TXT_WOL_NICKINUSE_11() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_BADPASS_12_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_BADPASS_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_BADPASS_12_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_BADPASS_12_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_BADPASS_12() -> TXT_WOL_BADPASS_12_SyncCell<[c_char; 36]> {
    TXT_WOL_BADPASS_12_SyncCell(unsafe { 
        std::mem::transmute(*b"Invalid password for this nickname.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_BADPASS_12: std::sync::OnceLock<TXT_WOL_BADPASS_12_SyncCell<[c_char; 36]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_BADPASS_12_get() -> &'static [c_char; 36] {
    &TXT_WOL_BADPASS_12.get_or_init(|| unsafe { __static_init_TXT_WOL_BADPASS_12() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TIMEOUT_13_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TIMEOUT_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TIMEOUT_13_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TIMEOUT_13_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TIMEOUT_13() -> TXT_WOL_TIMEOUT_13_SyncCell<[c_char; 41]> {
    TXT_WOL_TIMEOUT_13_SyncCell(unsafe { 
        std::mem::transmute(*b"Connection to Westwood Online timed out.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TIMEOUT_13: std::sync::OnceLock<TXT_WOL_TIMEOUT_13_SyncCell<[c_char; 41]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TIMEOUT_13_get() -> &'static [c_char; 41] {
    &TXT_WOL_TIMEOUT_13.get_or_init(|| unsafe { __static_init_TXT_WOL_TIMEOUT_13() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CONNECTING_14_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CONNECTING_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CONNECTING_14_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CONNECTING_14_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CONNECTING_14() -> TXT_WOL_CONNECTING_14_SyncCell<[c_char; 33]> {
    TXT_WOL_CONNECTING_14_SyncCell(unsafe { 
        std::mem::transmute(*b"Connecting to Westwood Online...\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CONNECTING_14: std::sync::OnceLock<TXT_WOL_CONNECTING_14_SyncCell<[c_char; 33]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CONNECTING_14_get() -> &'static [c_char; 33] {
    &TXT_WOL_CONNECTING_14.get_or_init(|| unsafe { __static_init_TXT_WOL_CONNECTING_14() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CANTCONNECT_15_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CANTCONNECT_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CANTCONNECT_15_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CANTCONNECT_15_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CANTCONNECT_15() -> TXT_WOL_CANTCONNECT_15_SyncCell<[c_char; 51]> {
    TXT_WOL_CANTCONNECT_15_SyncCell(unsafe { 
        std::mem::transmute(*b"Could not establish connection to Westwood Online.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CANTCONNECT_15: std::sync::OnceLock<TXT_WOL_CANTCONNECT_15_SyncCell<[c_char; 51]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CANTCONNECT_15_get() -> &'static [c_char; 51] {
    &TXT_WOL_CANTCONNECT_15.get_or_init(|| unsafe { __static_init_TXT_WOL_CANTCONNECT_15() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_ATTEMPTLOGIN_16_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_ATTEMPTLOGIN_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_ATTEMPTLOGIN_16_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_ATTEMPTLOGIN_16_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_ATTEMPTLOGIN_16() -> TXT_WOL_ATTEMPTLOGIN_16_SyncCell<[c_char; 14]> {
    TXT_WOL_ATTEMPTLOGIN_16_SyncCell(unsafe {  std::mem::transmute(*b"Logging in...\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_ATTEMPTLOGIN_16: std::sync::OnceLock<TXT_WOL_ATTEMPTLOGIN_16_SyncCell<[c_char; 14]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_ATTEMPTLOGIN_16_get() -> &'static [c_char; 14] {
    &TXT_WOL_ATTEMPTLOGIN_16.get_or_init(|| unsafe { __static_init_TXT_WOL_ATTEMPTLOGIN_16() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_ATTEMPTLOGOUT_17_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_ATTEMPTLOGOUT_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_ATTEMPTLOGOUT_17_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_ATTEMPTLOGOUT_17_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_ATTEMPTLOGOUT_17() -> TXT_WOL_ATTEMPTLOGOUT_17_SyncCell<[c_char; 15]> {
    TXT_WOL_ATTEMPTLOGOUT_17_SyncCell(unsafe {  std::mem::transmute(*b"Logging out...\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_ATTEMPTLOGOUT_17: std::sync::OnceLock<TXT_WOL_ATTEMPTLOGOUT_17_SyncCell<[c_char; 15]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_ATTEMPTLOGOUT_17_get() -> &'static [c_char; 15] {
    &TXT_WOL_ATTEMPTLOGOUT_17.get_or_init(|| unsafe { __static_init_TXT_WOL_ATTEMPTLOGOUT_17() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_ERRORLOGOUT_18_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_ERRORLOGOUT_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_ERRORLOGOUT_18_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_ERRORLOGOUT_18_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_ERRORLOGOUT_18() -> TXT_WOL_ERRORLOGOUT_18_SyncCell<[c_char; 47]> {
    TXT_WOL_ERRORLOGOUT_18_SyncCell(unsafe { 
        std::mem::transmute(*b"Terminating connection with Westwood Online...\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_ERRORLOGOUT_18: std::sync::OnceLock<TXT_WOL_ERRORLOGOUT_18_SyncCell<[c_char; 47]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_ERRORLOGOUT_18_get() -> &'static [c_char; 47] {
    &TXT_WOL_ERRORLOGOUT_18.get_or_init(|| unsafe { __static_init_TXT_WOL_ERRORLOGOUT_18() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_WAIT_19_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_WAIT_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_WAIT_19_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_WAIT_19_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_WAIT_19() -> TXT_WOL_WAIT_19_SyncCell<[c_char; 53]> {
    TXT_WOL_WAIT_19_SyncCell(unsafe { 
        std::mem::transmute(*b"Please wait... communicating with Westwood Online...\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_WAIT_19: std::sync::OnceLock<TXT_WOL_WAIT_19_SyncCell<[c_char; 53]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_WAIT_19_get() -> &'static [c_char; 53] {
    &TXT_WOL_WAIT_19.get_or_init(|| unsafe { __static_init_TXT_WOL_WAIT_19() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TOPLEVELTITLE_103_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TOPLEVELTITLE_103_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TOPLEVELTITLE_103_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TOPLEVELTITLE_103_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TOPLEVELTITLE_103() -> TXT_WOL_TOPLEVELTITLE_103_SyncCell<[c_char; 16]> {
    TXT_WOL_TOPLEVELTITLE_103_SyncCell(unsafe {  std::mem::transmute(*b"Westwood Online\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TOPLEVELTITLE_103: std::sync::OnceLock<TXT_WOL_TOPLEVELTITLE_103_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TOPLEVELTITLE_103_get() -> &'static [c_char; 16] {
    &TXT_WOL_TOPLEVELTITLE_103.get_or_init(|| unsafe { __static_init_TXT_WOL_TOPLEVELTITLE_103() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_OFFICIALCHAT_20_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_OFFICIALCHAT_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_OFFICIALCHAT_20_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_OFFICIALCHAT_20_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_OFFICIALCHAT_20() -> TXT_WOL_OFFICIALCHAT_20_SyncCell<[c_char; 14]> {
    TXT_WOL_OFFICIALCHAT_20_SyncCell(unsafe {  std::mem::transmute(*b"Official Chat\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_OFFICIALCHAT_20: std::sync::OnceLock<TXT_WOL_OFFICIALCHAT_20_SyncCell<[c_char; 14]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_OFFICIALCHAT_20_get() -> &'static [c_char; 14] {
    &TXT_WOL_OFFICIALCHAT_20.get_or_init(|| unsafe { __static_init_TXT_WOL_OFFICIALCHAT_20() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_USERCHAT_21_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_USERCHAT_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_USERCHAT_21_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_USERCHAT_21_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_USERCHAT_21() -> TXT_WOL_USERCHAT_21_SyncCell<[c_char; 10]> {
    TXT_WOL_USERCHAT_21_SyncCell(unsafe {  std::mem::transmute(*b"User Chat\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_USERCHAT_21: std::sync::OnceLock<TXT_WOL_USERCHAT_21_SyncCell<[c_char; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_USERCHAT_21_get() -> &'static [c_char; 10] {
    &TXT_WOL_USERCHAT_21.get_or_init(|| unsafe { __static_init_TXT_WOL_USERCHAT_21() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_GAMECHANNELS_63_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_GAMECHANNELS_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_GAMECHANNELS_63_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_GAMECHANNELS_63_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_GAMECHANNELS_63() -> TXT_WOL_GAMECHANNELS_63_SyncCell<[c_char; 14]> {
    TXT_WOL_GAMECHANNELS_63_SyncCell(unsafe {  std::mem::transmute(*b"Game Channels\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_GAMECHANNELS_63: std::sync::OnceLock<TXT_WOL_GAMECHANNELS_63_SyncCell<[c_char; 14]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_GAMECHANNELS_63_get() -> &'static [c_char; 14] {
    &TXT_WOL_GAMECHANNELS_63.get_or_init(|| unsafe { __static_init_TXT_WOL_GAMECHANNELS_63() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_REDALERTLOBBIES_102_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_REDALERTLOBBIES_102_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_REDALERTLOBBIES_102_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_REDALERTLOBBIES_102_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_REDALERTLOBBIES_102() -> TXT_WOL_REDALERTLOBBIES_102_SyncCell<[c_char; 18]> {
    TXT_WOL_REDALERTLOBBIES_102_SyncCell(unsafe {  std::mem::transmute(*b"Red Alert Lobbies\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_REDALERTLOBBIES_102: std::sync::OnceLock<TXT_WOL_REDALERTLOBBIES_102_SyncCell<[c_char; 18]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_REDALERTLOBBIES_102_get() -> &'static [c_char; 18] {
    &TXT_WOL_REDALERTLOBBIES_102.get_or_init(|| unsafe { __static_init_TXT_WOL_REDALERTLOBBIES_102() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CHANNELLISTLOADING_64_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CHANNELLISTLOADING_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CHANNELLISTLOADING_64_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CHANNELLISTLOADING_64_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CHANNELLISTLOADING_64() -> TXT_WOL_CHANNELLISTLOADING_64_SyncCell<[c_char; 18]> {
    TXT_WOL_CHANNELLISTLOADING_64_SyncCell(unsafe {  std::mem::transmute(*b"...downloading...\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CHANNELLISTLOADING_64: std::sync::OnceLock<TXT_WOL_CHANNELLISTLOADING_64_SyncCell<[c_char; 18]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CHANNELLISTLOADING_64_get() -> &'static [c_char; 18] {
    &TXT_WOL_CHANNELLISTLOADING_64.get_or_init(|| unsafe { __static_init_TXT_WOL_CHANNELLISTLOADING_64() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_YOURENOTINCHANNEL_22_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_YOURENOTINCHANNEL_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_YOURENOTINCHANNEL_22_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_YOURENOTINCHANNEL_22_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_YOURENOTINCHANNEL_22() -> TXT_WOL_YOURENOTINCHANNEL_22_SyncCell<[c_char; 41]> {
    TXT_WOL_YOURENOTINCHANNEL_22_SyncCell(unsafe { 
        std::mem::transmute(*b"You are not currently in a chat channel.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_YOURENOTINCHANNEL_22: std::sync::OnceLock<TXT_WOL_YOURENOTINCHANNEL_22_SyncCell<[c_char; 41]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_YOURENOTINCHANNEL_22_get() -> &'static [c_char; 41] {
    &TXT_WOL_YOURENOTINCHANNEL_22.get_or_init(|| unsafe { __static_init_TXT_WOL_YOURENOTINCHANNEL_22() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_ACTION_23_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_ACTION_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_ACTION_23_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_ACTION_23_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_ACTION_23() -> TXT_WOL_ACTION_23_SyncCell<[c_char; 7]> {
    TXT_WOL_ACTION_23_SyncCell(unsafe {  std::mem::transmute(*b"Action\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_ACTION_23: std::sync::OnceLock<TXT_WOL_ACTION_23_SyncCell<[c_char; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_ACTION_23_get() -> &'static [c_char; 7] {
    &TXT_WOL_ACTION_23.get_or_init(|| unsafe { __static_init_TXT_WOL_ACTION_23() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_JOIN_24_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_JOIN_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_JOIN_24_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_JOIN_24_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_JOIN_24() -> TXT_WOL_JOIN_24_SyncCell<[c_char; 5]> {
    TXT_WOL_JOIN_24_SyncCell(unsafe {  std::mem::transmute(*b"Join\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_JOIN_24: std::sync::OnceLock<TXT_WOL_JOIN_24_SyncCell<[c_char; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_JOIN_24_get() -> &'static [c_char; 5] {
    &TXT_WOL_JOIN_24.get_or_init(|| unsafe { __static_init_TXT_WOL_JOIN_24() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CANTCREATEINCHANNEL_25_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CANTCREATEINCHANNEL_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CANTCREATEINCHANNEL_25_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CANTCREATEINCHANNEL_25_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CANTCREATEINCHANNEL_25() -> TXT_WOL_CANTCREATEINCHANNEL_25_SyncCell<[c_char; 60]> {
    TXT_WOL_CANTCREATEINCHANNEL_25_SyncCell(unsafe { 
        std::mem::transmute(*b"You can\'t create a new channel until you exit this channel.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CANTCREATEINCHANNEL_25: std::sync::OnceLock<TXT_WOL_CANTCREATEINCHANNEL_25_SyncCell<[c_char; 60]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CANTCREATEINCHANNEL_25_get() -> &'static [c_char; 60] {
    &TXT_WOL_CANTCREATEINCHANNEL_25.get_or_init(|| unsafe { __static_init_TXT_WOL_CANTCREATEINCHANNEL_25() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_NEWSOMETHING_26_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_NEWSOMETHING_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_NEWSOMETHING_26_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_NEWSOMETHING_26_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_NEWSOMETHING_26() -> TXT_WOL_NEWSOMETHING_26_SyncCell<[c_char; 4]> {
    TXT_WOL_NEWSOMETHING_26_SyncCell(unsafe {  std::mem::transmute(*b"New\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_NEWSOMETHING_26: std::sync::OnceLock<TXT_WOL_NEWSOMETHING_26_SyncCell<[c_char; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_NEWSOMETHING_26_get() -> &'static [c_char; 4] {
    &TXT_WOL_NEWSOMETHING_26.get_or_init(|| unsafe { __static_init_TXT_WOL_NEWSOMETHING_26() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CREATECHANNELTITLE_27_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CREATECHANNELTITLE_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CREATECHANNELTITLE_27_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CREATECHANNELTITLE_27_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CREATECHANNELTITLE_27() -> TXT_WOL_CREATECHANNELTITLE_27_SyncCell<[c_char; 15]> {
    TXT_WOL_CREATECHANNELTITLE_27_SyncCell(unsafe {  std::mem::transmute(*b"Create Channel\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CREATECHANNELTITLE_27: std::sync::OnceLock<TXT_WOL_CREATECHANNELTITLE_27_SyncCell<[c_char; 15]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CREATECHANNELTITLE_27_get() -> &'static [c_char; 15] {
    &TXT_WOL_CREATECHANNELTITLE_27.get_or_init(|| unsafe { __static_init_TXT_WOL_CREATECHANNELTITLE_27() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CREATECHANNELPROMPT_28_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CREATECHANNELPROMPT_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CREATECHANNELPROMPT_28_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CREATECHANNELPROMPT_28_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CREATECHANNELPROMPT_28() -> TXT_WOL_CREATECHANNELPROMPT_28_SyncCell<[c_char; 15]> {
    TXT_WOL_CREATECHANNELPROMPT_28_SyncCell(unsafe {  std::mem::transmute(*b"Channel Name: \0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CREATECHANNELPROMPT_28: std::sync::OnceLock<TXT_WOL_CREATECHANNELPROMPT_28_SyncCell<[c_char; 15]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CREATECHANNELPROMPT_28_get() -> &'static [c_char; 15] {
    &TXT_WOL_CREATECHANNELPROMPT_28.get_or_init(|| unsafe { __static_init_TXT_WOL_CREATECHANNELPROMPT_28() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_PASSPROMPT_29_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_PASSPROMPT_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_PASSPROMPT_29_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_PASSPROMPT_29_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_PASSPROMPT_29() -> TXT_WOL_PASSPROMPT_29_SyncCell<[c_char; 11]> {
    TXT_WOL_PASSPROMPT_29_SyncCell(unsafe {  std::mem::transmute(*b"Password: \0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_PASSPROMPT_29: std::sync::OnceLock<TXT_WOL_PASSPROMPT_29_SyncCell<[c_char; 11]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_PASSPROMPT_29_get() -> &'static [c_char; 11] {
    &TXT_WOL_PASSPROMPT_29.get_or_init(|| unsafe { __static_init_TXT_WOL_PASSPROMPT_29() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_OPTIONALPASSPROMPT_30_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_OPTIONALPASSPROMPT_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_OPTIONALPASSPROMPT_30_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_OPTIONALPASSPROMPT_30_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_OPTIONALPASSPROMPT_30() -> TXT_WOL_OPTIONALPASSPROMPT_30_SyncCell<[c_char; 22]> {
    TXT_WOL_OPTIONALPASSPROMPT_30_SyncCell(unsafe {  std::mem::transmute(*b"Password (optional): \0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_OPTIONALPASSPROMPT_30: std::sync::OnceLock<TXT_WOL_OPTIONALPASSPROMPT_30_SyncCell<[c_char; 22]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_OPTIONALPASSPROMPT_30_get() -> &'static [c_char; 22] {
    &TXT_WOL_OPTIONALPASSPROMPT_30.get_or_init(|| unsafe { __static_init_TXT_WOL_OPTIONALPASSPROMPT_30() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CHANNEL_TOP_31_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CHANNEL_TOP_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CHANNEL_TOP_31_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CHANNEL_TOP_31_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CHANNEL_TOP_31() -> TXT_WOL_CHANNEL_TOP_31_SyncCell<[c_char; 17]> {
    TXT_WOL_CHANNEL_TOP_31_SyncCell(unsafe {  std::mem::transmute(*b".. <back to top>\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CHANNEL_TOP_31: std::sync::OnceLock<TXT_WOL_CHANNEL_TOP_31_SyncCell<[c_char; 17]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CHANNEL_TOP_31_get() -> &'static [c_char; 17] {
    &TXT_WOL_CHANNEL_TOP_31.get_or_init(|| unsafe { __static_init_TXT_WOL_CHANNEL_TOP_31() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CHANNEL_BACK_32_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CHANNEL_BACK_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CHANNEL_BACK_32_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CHANNEL_BACK_32_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CHANNEL_BACK_32() -> TXT_WOL_CHANNEL_BACK_32_SyncCell<[c_char; 10]> {
    TXT_WOL_CHANNEL_BACK_32_SyncCell(unsafe {  std::mem::transmute(*b".. <back>\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CHANNEL_BACK_32: std::sync::OnceLock<TXT_WOL_CHANNEL_BACK_32_SyncCell<[c_char; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CHANNEL_BACK_32_get() -> &'static [c_char; 10] {
    &TXT_WOL_CHANNEL_BACK_32.get_or_init(|| unsafe { __static_init_TXT_WOL_CHANNEL_BACK_32() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_YOUJOINED_33_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_YOUJOINED_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_YOUJOINED_33_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_YOUJOINED_33_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_YOUJOINED_33() -> TXT_WOL_YOUJOINED_33_SyncCell<[c_char; 32]> {
    TXT_WOL_YOUJOINED_33_SyncCell(unsafe { 
        std::mem::transmute(*b"You have joined the %s channel.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_YOUJOINED_33: std::sync::OnceLock<TXT_WOL_YOUJOINED_33_SyncCell<[c_char; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_YOUJOINED_33_get() -> &'static [c_char; 32] {
    &TXT_WOL_YOUJOINED_33.get_or_init(|| unsafe { __static_init_TXT_WOL_YOUJOINED_33() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_YOUJOINEDGAME_34_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_YOUJOINEDGAME_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_YOUJOINEDGAME_34_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_YOUJOINEDGAME_34_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_YOUJOINEDGAME_34() -> TXT_WOL_YOUJOINEDGAME_34_SyncCell<[c_char; 27]> {
    TXT_WOL_YOUJOINEDGAME_34_SyncCell(unsafe {  std::mem::transmute(*b"You have joined %s\'s game.\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_YOUJOINEDGAME_34: std::sync::OnceLock<TXT_WOL_YOUJOINEDGAME_34_SyncCell<[c_char; 27]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_YOUJOINEDGAME_34_get() -> &'static [c_char; 27] {
    &TXT_WOL_YOUJOINEDGAME_34.get_or_init(|| unsafe { __static_init_TXT_WOL_YOUJOINEDGAME_34() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_YOUCREATEDGAME_35_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_YOUCREATEDGAME_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_YOUCREATEDGAME_35_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_YOUCREATEDGAME_35_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_YOUCREATEDGAME_35() -> TXT_WOL_YOUCREATEDGAME_35_SyncCell<[c_char; 18]> {
    TXT_WOL_YOUCREATEDGAME_35_SyncCell(unsafe {  std::mem::transmute(*b"New game created.\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_YOUCREATEDGAME_35: std::sync::OnceLock<TXT_WOL_YOUCREATEDGAME_35_SyncCell<[c_char; 18]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_YOUCREATEDGAME_35_get() -> &'static [c_char; 18] {
    &TXT_WOL_YOUCREATEDGAME_35.get_or_init(|| unsafe { __static_init_TXT_WOL_YOUCREATEDGAME_35() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_YOUJOINEDLOBBY_36_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_YOUJOINEDLOBBY_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_YOUJOINEDLOBBY_36_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_YOUJOINEDLOBBY_36_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_YOUJOINEDLOBBY_36() -> TXT_WOL_YOUJOINEDLOBBY_36_SyncCell<[c_char; 31]> {
    TXT_WOL_YOUJOINEDLOBBY_36_SyncCell(unsafe { 
        std::mem::transmute(*b"You have entered the %s lobby.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_YOUJOINEDLOBBY_36: std::sync::OnceLock<TXT_WOL_YOUJOINEDLOBBY_36_SyncCell<[c_char; 31]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_YOUJOINEDLOBBY_36_get() -> &'static [c_char; 31] {
    &TXT_WOL_YOUJOINEDLOBBY_36.get_or_init(|| unsafe { __static_init_TXT_WOL_YOUJOINEDLOBBY_36() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_YOULEFT_37_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_YOULEFT_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_YOULEFT_37_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_YOULEFT_37_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_YOULEFT_37() -> TXT_WOL_YOULEFT_37_SyncCell<[c_char; 30]> {
    TXT_WOL_YOULEFT_37_SyncCell(unsafe { 
        std::mem::transmute(*b"You have left the %s channel.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_YOULEFT_37: std::sync::OnceLock<TXT_WOL_YOULEFT_37_SyncCell<[c_char; 30]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_YOULEFT_37_get() -> &'static [c_char; 30] {
    &TXT_WOL_YOULEFT_37.get_or_init(|| unsafe { __static_init_TXT_WOL_YOULEFT_37() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_YOULEFTLOBBY_38_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_YOULEFTLOBBY_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_YOULEFTLOBBY_38_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_YOULEFTLOBBY_38_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_YOULEFTLOBBY_38() -> TXT_WOL_YOULEFTLOBBY_38_SyncCell<[c_char; 28]> {
    TXT_WOL_YOULEFTLOBBY_38_SyncCell(unsafe {  std::mem::transmute(*b"You have left the %s lobby.\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_YOULEFTLOBBY_38: std::sync::OnceLock<TXT_WOL_YOULEFTLOBBY_38_SyncCell<[c_char; 28]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_YOULEFTLOBBY_38_get() -> &'static [c_char; 28] {
    &TXT_WOL_YOULEFTLOBBY_38.get_or_init(|| unsafe { __static_init_TXT_WOL_YOULEFTLOBBY_38() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_JOINPRIVATETITLE_39_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_JOINPRIVATETITLE_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_JOINPRIVATETITLE_39_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_JOINPRIVATETITLE_39_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_JOINPRIVATETITLE_39() -> TXT_WOL_JOINPRIVATETITLE_39_SyncCell<[c_char; 21]> {
    TXT_WOL_JOINPRIVATETITLE_39_SyncCell(unsafe {  std::mem::transmute(*b"Join Private Channel\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_JOINPRIVATETITLE_39: std::sync::OnceLock<TXT_WOL_JOINPRIVATETITLE_39_SyncCell<[c_char; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_JOINPRIVATETITLE_39_get() -> &'static [c_char; 21] {
    &TXT_WOL_JOINPRIVATETITLE_39.get_or_init(|| unsafe { __static_init_TXT_WOL_JOINPRIVATETITLE_39() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_JOINPRIVATEPROMPT_40_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_JOINPRIVATEPROMPT_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_JOINPRIVATEPROMPT_40_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_JOINPRIVATEPROMPT_40_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_JOINPRIVATEPROMPT_40() -> TXT_WOL_JOINPRIVATEPROMPT_40_SyncCell<[c_char; 25]> {
    TXT_WOL_JOINPRIVATEPROMPT_40_SyncCell(unsafe {  std::mem::transmute(*b"Enter Channel Password: \0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_JOINPRIVATEPROMPT_40: std::sync::OnceLock<TXT_WOL_JOINPRIVATEPROMPT_40_SyncCell<[c_char; 25]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_JOINPRIVATEPROMPT_40_get() -> &'static [c_char; 25] {
    &TXT_WOL_JOINPRIVATEPROMPT_40.get_or_init(|| unsafe { __static_init_TXT_WOL_JOINPRIVATEPROMPT_40() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_BADCHANKEY_41_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_BADCHANKEY_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_BADCHANKEY_41_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_BADCHANKEY_41_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_BADCHANKEY_41() -> TXT_WOL_BADCHANKEY_41_SyncCell<[c_char; 28]> {
    TXT_WOL_BADCHANKEY_41_SyncCell(unsafe {  std::mem::transmute(*b"Incorrect channel password.\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_BADCHANKEY_41: std::sync::OnceLock<TXT_WOL_BADCHANKEY_41_SyncCell<[c_char; 28]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_BADCHANKEY_41_get() -> &'static [c_char; 28] {
    &TXT_WOL_BADCHANKEY_41.get_or_init(|| unsafe { __static_init_TXT_WOL_BADCHANKEY_41() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_PAGELOCATE_42_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_PAGELOCATE_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_PAGELOCATE_42_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_PAGELOCATE_42_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_PAGELOCATE_42() -> TXT_WOL_PAGELOCATE_42_SyncCell<[c_char; 12]> {
    TXT_WOL_PAGELOCATE_42_SyncCell(unsafe {  std::mem::transmute(*b"Page/Locate\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_PAGELOCATE_42: std::sync::OnceLock<TXT_WOL_PAGELOCATE_42_SyncCell<[c_char; 12]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_PAGELOCATE_42_get() -> &'static [c_char; 12] {
    &TXT_WOL_PAGELOCATE_42.get_or_init(|| unsafe { __static_init_TXT_WOL_PAGELOCATE_42() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_USERNAMEPROMPT_43_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_USERNAMEPROMPT_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_USERNAMEPROMPT_43_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_USERNAMEPROMPT_43_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_USERNAMEPROMPT_43() -> TXT_WOL_USERNAMEPROMPT_43_SyncCell<[c_char; 12]> {
    TXT_WOL_USERNAMEPROMPT_43_SyncCell(unsafe {  std::mem::transmute(*b"User Name: \0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_USERNAMEPROMPT_43: std::sync::OnceLock<TXT_WOL_USERNAMEPROMPT_43_SyncCell<[c_char; 12]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_USERNAMEPROMPT_43_get() -> &'static [c_char; 12] {
    &TXT_WOL_USERNAMEPROMPT_43.get_or_init(|| unsafe { __static_init_TXT_WOL_USERNAMEPROMPT_43() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_PAGE_44_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_PAGE_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_PAGE_44_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_PAGE_44_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_PAGE_44() -> TXT_WOL_PAGE_44_SyncCell<[c_char; 5]> {
    TXT_WOL_PAGE_44_SyncCell(unsafe {  std::mem::transmute(*b"Page\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_PAGE_44: std::sync::OnceLock<TXT_WOL_PAGE_44_SyncCell<[c_char; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_PAGE_44_get() -> &'static [c_char; 5] {
    &TXT_WOL_PAGE_44.get_or_init(|| unsafe { __static_init_TXT_WOL_PAGE_44() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_LOCATE_45_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_LOCATE_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_LOCATE_45_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_LOCATE_45_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_LOCATE_45() -> TXT_WOL_LOCATE_45_SyncCell<[c_char; 7]> {
    TXT_WOL_LOCATE_45_SyncCell(unsafe {  std::mem::transmute(*b"Locate\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_LOCATE_45: std::sync::OnceLock<TXT_WOL_LOCATE_45_SyncCell<[c_char; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_LOCATE_45_get() -> &'static [c_char; 7] {
    &TXT_WOL_LOCATE_45.get_or_init(|| unsafe { __static_init_TXT_WOL_LOCATE_45() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_LOCATING_46_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_LOCATING_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_LOCATING_46_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_LOCATING_46_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_LOCATING_46() -> TXT_WOL_LOCATING_46_SyncCell<[c_char; 15]> {
    TXT_WOL_LOCATING_46_SyncCell(unsafe {  std::mem::transmute(*b"Locating %s...\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_LOCATING_46: std::sync::OnceLock<TXT_WOL_LOCATING_46_SyncCell<[c_char; 15]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_LOCATING_46_get() -> &'static [c_char; 15] {
    &TXT_WOL_LOCATING_46.get_or_init(|| unsafe { __static_init_TXT_WOL_LOCATING_46() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_FIND_NOTHERE_47_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_FIND_NOTHERE_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_FIND_NOTHERE_47_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_FIND_NOTHERE_47_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_FIND_NOTHERE_47() -> TXT_WOL_FIND_NOTHERE_47_SyncCell<[c_char; 40]> {
    TXT_WOL_FIND_NOTHERE_47_SyncCell(unsafe { 
        std::mem::transmute(*b"The specified user name does not exist.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_FIND_NOTHERE_47: std::sync::OnceLock<TXT_WOL_FIND_NOTHERE_47_SyncCell<[c_char; 40]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_FIND_NOTHERE_47_get() -> &'static [c_char; 40] {
    &TXT_WOL_FIND_NOTHERE_47.get_or_init(|| unsafe { __static_init_TXT_WOL_FIND_NOTHERE_47() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_FIND_NOCHAN_48_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_FIND_NOCHAN_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_FIND_NOCHAN_48_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_FIND_NOCHAN_48_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_FIND_NOCHAN_48() -> TXT_WOL_FIND_NOCHAN_48_SyncCell<[c_char; 50]> {
    TXT_WOL_FIND_NOCHAN_48_SyncCell(unsafe { 
        std::mem::transmute(*b"The specified user is currently not in a channel.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_FIND_NOCHAN_48: std::sync::OnceLock<TXT_WOL_FIND_NOCHAN_48_SyncCell<[c_char; 50]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_FIND_NOCHAN_48_get() -> &'static [c_char; 50] {
    &TXT_WOL_FIND_NOCHAN_48.get_or_init(|| unsafe { __static_init_TXT_WOL_FIND_NOCHAN_48() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_FIND_OFF_49_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_FIND_OFF_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_FIND_OFF_49_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_FIND_OFF_49_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_FIND_OFF_49() -> TXT_WOL_FIND_OFF_49_SyncCell<[c_char; 49]> {
    TXT_WOL_FIND_OFF_49_SyncCell(unsafe { 
        std::mem::transmute(*b"The specified user has disabled find capability.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_FIND_OFF_49: std::sync::OnceLock<TXT_WOL_FIND_OFF_49_SyncCell<[c_char; 49]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_FIND_OFF_49_get() -> &'static [c_char; 49] {
    &TXT_WOL_FIND_OFF_49.get_or_init(|| unsafe { __static_init_TXT_WOL_FIND_OFF_49() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_FOUNDIN_50_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_FOUNDIN_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_FOUNDIN_50_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_FOUNDIN_50_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_FOUNDIN_50() -> TXT_WOL_FOUNDIN_50_SyncCell<[c_char; 30]> {
    TXT_WOL_FOUNDIN_50_SyncCell(unsafe { 
        std::mem::transmute(*b"User found in the %s channel.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_FOUNDIN_50: std::sync::OnceLock<TXT_WOL_FOUNDIN_50_SyncCell<[c_char; 30]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_FOUNDIN_50_get() -> &'static [c_char; 30] {
    &TXT_WOL_FOUNDIN_50.get_or_init(|| unsafe { __static_init_TXT_WOL_FOUNDIN_50() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_PAGEMESSAGETITLE_51_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_PAGEMESSAGETITLE_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_PAGEMESSAGETITLE_51_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_PAGEMESSAGETITLE_51_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_PAGEMESSAGETITLE_51() -> TXT_WOL_PAGEMESSAGETITLE_51_SyncCell<[c_char; 10]> {
    TXT_WOL_PAGEMESSAGETITLE_51_SyncCell(unsafe {  std::mem::transmute(*b"Page User\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_PAGEMESSAGETITLE_51: std::sync::OnceLock<TXT_WOL_PAGEMESSAGETITLE_51_SyncCell<[c_char; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_PAGEMESSAGETITLE_51_get() -> &'static [c_char; 10] {
    &TXT_WOL_PAGEMESSAGETITLE_51.get_or_init(|| unsafe { __static_init_TXT_WOL_PAGEMESSAGETITLE_51() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_PAGEMESSAGEPROMPT_52_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_PAGEMESSAGEPROMPT_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_PAGEMESSAGEPROMPT_52_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_PAGEMESSAGEPROMPT_52_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_PAGEMESSAGEPROMPT_52() -> TXT_WOL_PAGEMESSAGEPROMPT_52_SyncCell<[c_char; 18]> {
    TXT_WOL_PAGEMESSAGEPROMPT_52_SyncCell(unsafe {  std::mem::transmute(*b"Message to Send: \0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_PAGEMESSAGEPROMPT_52: std::sync::OnceLock<TXT_WOL_PAGEMESSAGEPROMPT_52_SyncCell<[c_char; 18]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_PAGEMESSAGEPROMPT_52_get() -> &'static [c_char; 18] {
    &TXT_WOL_PAGEMESSAGEPROMPT_52.get_or_init(|| unsafe { __static_init_TXT_WOL_PAGEMESSAGEPROMPT_52() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_PAGING_53_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_PAGING_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_PAGING_53_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_PAGING_53_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_PAGING_53() -> TXT_WOL_PAGING_53_SyncCell<[c_char; 13]> {
    TXT_WOL_PAGING_53_SyncCell(unsafe {  std::mem::transmute(*b"Paging %s...\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_PAGING_53: std::sync::OnceLock<TXT_WOL_PAGING_53_SyncCell<[c_char; 13]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_PAGING_53_get() -> &'static [c_char; 13] {
    &TXT_WOL_PAGING_53.get_or_init(|| unsafe { __static_init_TXT_WOL_PAGING_53() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_PAGE_NOTHERE_54_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_PAGE_NOTHERE_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_PAGE_NOTHERE_54_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_PAGE_NOTHERE_54_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_PAGE_NOTHERE_54() -> TXT_WOL_PAGE_NOTHERE_54_SyncCell<[c_char; 37]> {
    TXT_WOL_PAGE_NOTHERE_54_SyncCell(unsafe { 
        std::mem::transmute(*b"The specified user is not logged in.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_PAGE_NOTHERE_54: std::sync::OnceLock<TXT_WOL_PAGE_NOTHERE_54_SyncCell<[c_char; 37]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_PAGE_NOTHERE_54_get() -> &'static [c_char; 37] {
    &TXT_WOL_PAGE_NOTHERE_54.get_or_init(|| unsafe { __static_init_TXT_WOL_PAGE_NOTHERE_54() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_PAGE_OFF_55_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_PAGE_OFF_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_PAGE_OFF_55_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_PAGE_OFF_55_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_PAGE_OFF_55() -> TXT_WOL_PAGE_OFF_55_SyncCell<[c_char; 49]> {
    TXT_WOL_PAGE_OFF_55_SyncCell(unsafe { 
        std::mem::transmute(*b"The specified user has disabled page capability.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_PAGE_OFF_55: std::sync::OnceLock<TXT_WOL_PAGE_OFF_55_SyncCell<[c_char; 49]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_PAGE_OFF_55_get() -> &'static [c_char; 49] {
    &TXT_WOL_PAGE_OFF_55.get_or_init(|| unsafe { __static_init_TXT_WOL_PAGE_OFF_55() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_ONPAGE_56_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_ONPAGE_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_ONPAGE_56_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_ONPAGE_56_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_ONPAGE_56() -> TXT_WOL_ONPAGE_56_SyncCell<[c_char; 17]> {
    TXT_WOL_ONPAGE_56_SyncCell(unsafe {  std::mem::transmute(*b"Page from %s: %s\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_ONPAGE_56: std::sync::OnceLock<TXT_WOL_ONPAGE_56_SyncCell<[c_char; 17]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_ONPAGE_56_get() -> &'static [c_char; 17] {
    &TXT_WOL_ONPAGE_56.get_or_init(|| unsafe { __static_init_TXT_WOL_ONPAGE_56() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_WASPAGED_57_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_WASPAGED_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_WASPAGED_57_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_WASPAGED_57_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_WASPAGED_57() -> TXT_WOL_WASPAGED_57_SyncCell<[c_char; 27]> {
    TXT_WOL_WASPAGED_57_SyncCell(unsafe {  std::mem::transmute(*b"%s was successfully paged.\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_WASPAGED_57: std::sync::OnceLock<TXT_WOL_WASPAGED_57_SyncCell<[c_char; 27]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_WASPAGED_57_get() -> &'static [c_char; 27] {
    &TXT_WOL_WASPAGED_57.get_or_init(|| unsafe { __static_init_TXT_WOL_WASPAGED_57() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_ONLYOWNERCANKICK_58_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_ONLYOWNERCANKICK_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_ONLYOWNERCANKICK_58_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_ONLYOWNERCANKICK_58_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_ONLYOWNERCANKICK_58() -> TXT_WOL_ONLYOWNERCANKICK_58_SyncCell<[c_char; 43]> {
    TXT_WOL_ONLYOWNERCANKICK_58_SyncCell(unsafe { 
        std::mem::transmute(*b"Only the channel owner can kick users out.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_ONLYOWNERCANKICK_58: std::sync::OnceLock<TXT_WOL_ONLYOWNERCANKICK_58_SyncCell<[c_char; 43]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_ONLYOWNERCANKICK_58_get() -> &'static [c_char; 43] {
    &TXT_WOL_ONLYOWNERCANKICK_58.get_or_init(|| unsafe { __static_init_TXT_WOL_ONLYOWNERCANKICK_58() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_USERKICKEDUSER_59_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_USERKICKEDUSER_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_USERKICKEDUSER_59_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_USERKICKEDUSER_59_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_USERKICKEDUSER_59() -> TXT_WOL_USERKICKEDUSER_59_SyncCell<[c_char; 33]> {
    TXT_WOL_USERKICKEDUSER_59_SyncCell(unsafe { 
        std::mem::transmute(*b"%s kicked %s out of the channel.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_USERKICKEDUSER_59: std::sync::OnceLock<TXT_WOL_USERKICKEDUSER_59_SyncCell<[c_char; 33]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_USERKICKEDUSER_59_get() -> &'static [c_char; 33] {
    &TXT_WOL_USERKICKEDUSER_59.get_or_init(|| unsafe { __static_init_TXT_WOL_USERKICKEDUSER_59() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_USERKICKEDYOU_60_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_USERKICKEDYOU_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_USERKICKEDYOU_60_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_USERKICKEDYOU_60_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_USERKICKEDYOU_60() -> TXT_WOL_USERKICKEDYOU_60_SyncCell<[c_char; 42]> {
    TXT_WOL_USERKICKEDYOU_60_SyncCell(unsafe { 
        std::mem::transmute(*b"You were kicked out of the channel by %s.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_USERKICKEDYOU_60: std::sync::OnceLock<TXT_WOL_USERKICKEDYOU_60_SyncCell<[c_char; 42]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_USERKICKEDYOU_60_get() -> &'static [c_char; 42] {
    &TXT_WOL_USERKICKEDYOU_60.get_or_init(|| unsafe { __static_init_TXT_WOL_USERKICKEDYOU_60() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_NOONETOKICK_61_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_NOONETOKICK_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_NOONETOKICK_61_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_NOONETOKICK_61_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_NOONETOKICK_61() -> TXT_WOL_NOONETOKICK_61_SyncCell<[c_char; 41]> {
    TXT_WOL_NOONETOKICK_61_SyncCell(unsafe { 
        std::mem::transmute(*b"Select the user(s) you wish to kick out.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_NOONETOKICK_61: std::sync::OnceLock<TXT_WOL_NOONETOKICK_61_SyncCell<[c_char; 41]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_NOONETOKICK_61_get() -> &'static [c_char; 41] {
    &TXT_WOL_NOONETOKICK_61.get_or_init(|| unsafe { __static_init_TXT_WOL_NOONETOKICK_61() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_USERWASBANNED_62_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_USERWASBANNED_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_USERWASBANNED_62_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_USERWASBANNED_62_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_USERWASBANNED_62() -> TXT_WOL_USERWASBANNED_62_SyncCell<[c_char; 37]> {
    TXT_WOL_USERWASBANNED_62_SyncCell(unsafe { 
        std::mem::transmute(*b"%s has been banned from the channel.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_USERWASBANNED_62: std::sync::OnceLock<TXT_WOL_USERWASBANNED_62_SyncCell<[c_char; 37]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_USERWASBANNED_62_get() -> &'static [c_char; 37] {
    &TXT_WOL_USERWASBANNED_62.get_or_init(|| unsafe { __static_init_TXT_WOL_USERWASBANNED_62() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CREATEPRIVGAMETITLE_65_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CREATEPRIVGAMETITLE_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CREATEPRIVGAMETITLE_65_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CREATEPRIVGAMETITLE_65_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CREATEPRIVGAMETITLE_65() -> TXT_WOL_CREATEPRIVGAMETITLE_65_SyncCell<[c_char; 20]> {
    TXT_WOL_CREATEPRIVGAMETITLE_65_SyncCell(unsafe {  std::mem::transmute(*b"Create Private Game\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CREATEPRIVGAMETITLE_65: std::sync::OnceLock<TXT_WOL_CREATEPRIVGAMETITLE_65_SyncCell<[c_char; 20]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CREATEPRIVGAMETITLE_65_get() -> &'static [c_char; 20] {
    &TXT_WOL_CREATEPRIVGAMETITLE_65.get_or_init(|| unsafe { __static_init_TXT_WOL_CREATEPRIVGAMETITLE_65() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_YOUREBANNED_66_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_YOUREBANNED_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_YOUREBANNED_66_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_YOUREBANNED_66_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_YOUREBANNED_66() -> TXT_WOL_YOUREBANNED_66_SyncCell<[c_char; 47]> {
    TXT_WOL_YOUREBANNED_66_SyncCell(unsafe { 
        std::mem::transmute(*b"You\'ve been banned from entering this channel.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_YOUREBANNED_66: std::sync::OnceLock<TXT_WOL_YOUREBANNED_66_SyncCell<[c_char; 47]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_YOUREBANNED_66_get() -> &'static [c_char; 47] {
    &TXT_WOL_YOUREBANNED_66.get_or_init(|| unsafe { __static_init_TXT_WOL_YOUREBANNED_66() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_PLAYERLEFTGAME_67_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_PLAYERLEFTGAME_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_PLAYERLEFTGAME_67_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_PLAYERLEFTGAME_67_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_PLAYERLEFTGAME_67() -> TXT_WOL_PLAYERLEFTGAME_67_SyncCell<[c_char; 22]> {
    TXT_WOL_PLAYERLEFTGAME_67_SyncCell(unsafe {  std::mem::transmute(*b"%s has left the game.\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_PLAYERLEFTGAME_67: std::sync::OnceLock<TXT_WOL_PLAYERLEFTGAME_67_SyncCell<[c_char; 22]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_PLAYERLEFTGAME_67_get() -> &'static [c_char; 22] {
    &TXT_WOL_PLAYERLEFTGAME_67.get_or_init(|| unsafe { __static_init_TXT_WOL_PLAYERLEFTGAME_67() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_PLAYERJOINEDGAME_68_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_PLAYERJOINEDGAME_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_PLAYERJOINEDGAME_68_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_PLAYERJOINEDGAME_68_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_PLAYERJOINEDGAME_68() -> TXT_WOL_PLAYERJOINEDGAME_68_SyncCell<[c_char; 24]> {
    TXT_WOL_PLAYERJOINEDGAME_68_SyncCell(unsafe {  std::mem::transmute(*b"%s has joined the game.\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_PLAYERJOINEDGAME_68: std::sync::OnceLock<TXT_WOL_PLAYERJOINEDGAME_68_SyncCell<[c_char; 24]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_PLAYERJOINEDGAME_68_get() -> &'static [c_char; 24] {
    &TXT_WOL_PLAYERJOINEDGAME_68.get_or_init(|| unsafe { __static_init_TXT_WOL_PLAYERJOINEDGAME_68() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_YOUWEREKICKEDFROMGAME_69_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_YOUWEREKICKEDFROMGAME_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_YOUWEREKICKEDFROMGAME_69_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_YOUWEREKICKEDFROMGAME_69_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_YOUWEREKICKEDFROMGAME_69() -> TXT_WOL_YOUWEREKICKEDFROMGAME_69_SyncCell<[c_char; 36]> {
    TXT_WOL_YOUWEREKICKEDFROMGAME_69_SyncCell(unsafe { 
        std::mem::transmute(*b"You\'ve been kicked out of the game.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_YOUWEREKICKEDFROMGAME_69: std::sync::OnceLock<TXT_WOL_YOUWEREKICKEDFROMGAME_69_SyncCell<[c_char; 36]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_YOUWEREKICKEDFROMGAME_69_get() -> &'static [c_char; 36] {
    &TXT_WOL_YOUWEREKICKEDFROMGAME_69.get_or_init(|| unsafe { __static_init_TXT_WOL_YOUWEREKICKEDFROMGAME_69() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_PERSONALWINLOSSRECORD_70_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_PERSONALWINLOSSRECORD_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_PERSONALWINLOSSRECORD_70_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_PERSONALWINLOSSRECORD_70_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_PERSONALWINLOSSRECORD_70() -> TXT_WOL_PERSONALWINLOSSRECORD_70_SyncCell<[c_char; 54]> {
    TXT_WOL_PERSONALWINLOSSRECORD_70_SyncCell(unsafe { 
        std::mem::transmute(*b"%s. Red Alert: Ranked %u. Won %u. Lost %u. Points %u.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_PERSONALWINLOSSRECORD_70: std::sync::OnceLock<TXT_WOL_PERSONALWINLOSSRECORD_70_SyncCell<[c_char; 54]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_PERSONALWINLOSSRECORD_70_get() -> &'static [c_char; 54] {
    &TXT_WOL_PERSONALWINLOSSRECORD_70.get_or_init(|| unsafe { __static_init_TXT_WOL_PERSONALWINLOSSRECORD_70() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_PERSONALWINLOSSRECORDAM_71_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_PERSONALWINLOSSRECORDAM_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_PERSONALWINLOSSRECORDAM_71_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_PERSONALWINLOSSRECORDAM_71_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_PERSONALWINLOSSRECORDAM_71() -> TXT_WOL_PERSONALWINLOSSRECORDAM_71_SyncCell<[c_char; 54]> {
    TXT_WOL_PERSONALWINLOSSRECORDAM_71_SyncCell(unsafe { 
        std::mem::transmute(*b"%s. Aftermath: Ranked %u. Won %u. Lost %u. Points %u.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_PERSONALWINLOSSRECORDAM_71: std::sync::OnceLock<TXT_WOL_PERSONALWINLOSSRECORDAM_71_SyncCell<[c_char; 54]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_PERSONALWINLOSSRECORDAM_71_get() -> &'static [c_char; 54] {
    &TXT_WOL_PERSONALWINLOSSRECORDAM_71.get_or_init(|| unsafe { __static_init_TXT_WOL_PERSONALWINLOSSRECORDAM_71() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_USERRANK_72_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_USERRANK_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_USERRANK_72_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_USERRANK_72_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_USERRANK_72() -> TXT_WOL_USERRANK_72_SyncCell<[c_char; 13]> {
    TXT_WOL_USERRANK_72_SyncCell(unsafe {  std::mem::transmute(*b"%s (Rank %u)\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_USERRANK_72: std::sync::OnceLock<TXT_WOL_USERRANK_72_SyncCell<[c_char; 13]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_USERRANK_72_get() -> &'static [c_char; 13] {
    &TXT_WOL_USERRANK_72.get_or_init(|| unsafe { __static_init_TXT_WOL_USERRANK_72() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_USERHOUSE_73_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_USERHOUSE_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_USERHOUSE_73_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_USERHOUSE_73_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_USERHOUSE_73() -> TXT_WOL_USERHOUSE_73_SyncCell<[c_char; 8]> {
    TXT_WOL_USERHOUSE_73_SyncCell(unsafe {  std::mem::transmute(*b"%s <%s>\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_USERHOUSE_73: std::sync::OnceLock<TXT_WOL_USERHOUSE_73_SyncCell<[c_char; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_USERHOUSE_73_get() -> &'static [c_char; 8] {
    &TXT_WOL_USERHOUSE_73.get_or_init(|| unsafe { __static_init_TXT_WOL_USERHOUSE_73() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_USERRANKHOUSE_74_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_USERRANKHOUSE_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_USERRANKHOUSE_74_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_USERRANKHOUSE_74_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_USERRANKHOUSE_74() -> TXT_WOL_USERRANKHOUSE_74_SyncCell<[c_char; 18]> {
    TXT_WOL_USERRANKHOUSE_74_SyncCell(unsafe {  std::mem::transmute(*b"%s (Rank %u) <%s>\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_USERRANKHOUSE_74: std::sync::OnceLock<TXT_WOL_USERRANKHOUSE_74_SyncCell<[c_char; 18]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_USERRANKHOUSE_74_get() -> &'static [c_char; 18] {
    &TXT_WOL_USERRANKHOUSE_74.get_or_init(|| unsafe { __static_init_TXT_WOL_USERRANKHOUSE_74() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_STARTBUTTON_75_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_STARTBUTTON_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_STARTBUTTON_75_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_STARTBUTTON_75_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_STARTBUTTON_75() -> TXT_WOL_STARTBUTTON_75_SyncCell<[c_char; 6]> {
    TXT_WOL_STARTBUTTON_75_SyncCell(unsafe {  std::mem::transmute(*b"Start\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_STARTBUTTON_75: std::sync::OnceLock<TXT_WOL_STARTBUTTON_75_SyncCell<[c_char; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_STARTBUTTON_75_get() -> &'static [c_char; 6] {
    &TXT_WOL_STARTBUTTON_75.get_or_init(|| unsafe { __static_init_TXT_WOL_STARTBUTTON_75() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_ACCEPTBUTTON_76_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_ACCEPTBUTTON_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_ACCEPTBUTTON_76_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_ACCEPTBUTTON_76_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_ACCEPTBUTTON_76() -> TXT_WOL_ACCEPTBUTTON_76_SyncCell<[c_char; 7]> {
    TXT_WOL_ACCEPTBUTTON_76_SyncCell(unsafe {  std::mem::transmute(*b"Accept\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_ACCEPTBUTTON_76: std::sync::OnceLock<TXT_WOL_ACCEPTBUTTON_76_SyncCell<[c_char; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_ACCEPTBUTTON_76_get() -> &'static [c_char; 7] {
    &TXT_WOL_ACCEPTBUTTON_76.get_or_init(|| unsafe { __static_init_TXT_WOL_ACCEPTBUTTON_76() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_HOSTLEFTGAME_77_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_HOSTLEFTGAME_77_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_HOSTLEFTGAME_77_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_HOSTLEFTGAME_77_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_HOSTLEFTGAME_77() -> TXT_WOL_HOSTLEFTGAME_77_SyncCell<[c_char; 27]> {
    TXT_WOL_HOSTLEFTGAME_77_SyncCell(unsafe {  std::mem::transmute(*b"%s has cancelled the game.\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_HOSTLEFTGAME_77: std::sync::OnceLock<TXT_WOL_HOSTLEFTGAME_77_SyncCell<[c_char; 27]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_HOSTLEFTGAME_77_get() -> &'static [c_char; 27] {
    &TXT_WOL_HOSTLEFTGAME_77.get_or_init(|| unsafe { __static_init_TXT_WOL_HOSTLEFTGAME_77() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_WAITINGTOSTART_78_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_WAITINGTOSTART_78_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_WAITINGTOSTART_78_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_WAITINGTOSTART_78_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_WAITINGTOSTART_78() -> TXT_WOL_WAITINGTOSTART_78_SyncCell<[c_char; 18]> {
    TXT_WOL_WAITINGTOSTART_78_SyncCell(unsafe {  std::mem::transmute(*b"Launching game...\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_WAITINGTOSTART_78: std::sync::OnceLock<TXT_WOL_WAITINGTOSTART_78_SyncCell<[c_char; 18]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_WAITINGTOSTART_78_get() -> &'static [c_char; 18] {
    &TXT_WOL_WAITINGTOSTART_78.get_or_init(|| unsafe { __static_init_TXT_WOL_WAITINGTOSTART_78() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_DISCON_79_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_DISCON_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_DISCON_79_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_DISCON_79_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_DISCON_79() -> TXT_WOL_TTIP_DISCON_79_SyncCell<[c_char; 24]> {
    TXT_WOL_TTIP_DISCON_79_SyncCell(unsafe {  std::mem::transmute(*b" Leave Westwood Online \0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_DISCON_79: std::sync::OnceLock<TXT_WOL_TTIP_DISCON_79_SyncCell<[c_char; 24]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_DISCON_79_get() -> &'static [c_char; 24] {
    &TXT_WOL_TTIP_DISCON_79.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_DISCON_79() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_LEAVE_80_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_LEAVE_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_LEAVE_80_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_LEAVE_80_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_LEAVE_80() -> TXT_WOL_TTIP_LEAVE_80_SyncCell<[c_char; 31]> {
    TXT_WOL_TTIP_LEAVE_80_SyncCell(unsafe { 
        std::mem::transmute(*b" Leave the channel you are in \0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_LEAVE_80: std::sync::OnceLock<TXT_WOL_TTIP_LEAVE_80_SyncCell<[c_char; 31]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_LEAVE_80_get() -> &'static [c_char; 31] {
    &TXT_WOL_TTIP_LEAVE_80.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_LEAVE_80() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_REFRESH_81_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_REFRESH_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_REFRESH_81_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_REFRESH_81_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_REFRESH_81() -> TXT_WOL_TTIP_REFRESH_81_SyncCell<[c_char; 31]> {
    TXT_WOL_TTIP_REFRESH_81_SyncCell(unsafe { 
        std::mem::transmute(*b" Refresh current channel list \0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_REFRESH_81: std::sync::OnceLock<TXT_WOL_TTIP_REFRESH_81_SyncCell<[c_char; 31]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_REFRESH_81_get() -> &'static [c_char; 31] {
    &TXT_WOL_TTIP_REFRESH_81.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_REFRESH_81() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_SQUELCH_82_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_SQUELCH_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_SQUELCH_82_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_SQUELCH_82_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_SQUELCH_82() -> TXT_WOL_TTIP_SQUELCH_82_SyncCell<[c_char; 47]> {
    TXT_WOL_TTIP_SQUELCH_82_SyncCell(unsafe { 
        std::mem::transmute(*b" Enable/disable incoming message from user(s) \0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_SQUELCH_82: std::sync::OnceLock<TXT_WOL_TTIP_SQUELCH_82_SyncCell<[c_char; 47]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_SQUELCH_82_get() -> &'static [c_char; 47] {
    &TXT_WOL_TTIP_SQUELCH_82.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_SQUELCH_82() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_BAN_83_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_BAN_83_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_BAN_83_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_BAN_83_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_BAN_83() -> TXT_WOL_TTIP_BAN_83_SyncCell<[c_char; 27]> {
    TXT_WOL_TTIP_BAN_83_SyncCell(unsafe {  std::mem::transmute(*b" Ban user(s) from channel \0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_BAN_83: std::sync::OnceLock<TXT_WOL_TTIP_BAN_83_SyncCell<[c_char; 27]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_BAN_83_get() -> &'static [c_char; 27] {
    &TXT_WOL_TTIP_BAN_83.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_BAN_83() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_KICK_84_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_KICK_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_KICK_84_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_KICK_84_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_KICK_84() -> TXT_WOL_TTIP_KICK_84_SyncCell<[c_char; 30]> {
    TXT_WOL_TTIP_KICK_84_SyncCell(unsafe { 
        std::mem::transmute(*b" Kick user(s) out of channel \0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_KICK_84: std::sync::OnceLock<TXT_WOL_TTIP_KICK_84_SyncCell<[c_char; 30]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_KICK_84_get() -> &'static [c_char; 30] {
    &TXT_WOL_TTIP_KICK_84.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_KICK_84() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_FINDPAGE_85_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_FINDPAGE_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_FINDPAGE_85_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_FINDPAGE_85_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_FINDPAGE_85() -> TXT_WOL_TTIP_FINDPAGE_85_SyncCell<[c_char; 22]> {
    TXT_WOL_TTIP_FINDPAGE_85_SyncCell(unsafe {  std::mem::transmute(*b" Find or page a user \0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_FINDPAGE_85: std::sync::OnceLock<TXT_WOL_TTIP_FINDPAGE_85_SyncCell<[c_char; 22]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_FINDPAGE_85_get() -> &'static [c_char; 22] {
    &TXT_WOL_TTIP_FINDPAGE_85.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_FINDPAGE_85() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_OPTIONS_86_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_OPTIONS_86_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_OPTIONS_86_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_OPTIONS_86_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_OPTIONS_86() -> TXT_WOL_TTIP_OPTIONS_86_SyncCell<[c_char; 30]> {
    TXT_WOL_TTIP_OPTIONS_86_SyncCell(unsafe { 
        std::mem::transmute(*b" Set Westwood Online options \0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_OPTIONS_86: std::sync::OnceLock<TXT_WOL_TTIP_OPTIONS_86_SyncCell<[c_char; 30]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_OPTIONS_86_get() -> &'static [c_char; 30] {
    &TXT_WOL_TTIP_OPTIONS_86.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_OPTIONS_86() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_LADDER_87_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_LADDER_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_LADDER_87_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_LADDER_87_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_LADDER_87() -> TXT_WOL_TTIP_LADDER_87_SyncCell<[c_char; 27]> {
    TXT_WOL_TTIP_LADDER_87_SyncCell(unsafe {  std::mem::transmute(*b" Browse Red Alert ladders \0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_LADDER_87: std::sync::OnceLock<TXT_WOL_TTIP_LADDER_87_SyncCell<[c_char; 27]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_LADDER_87_get() -> &'static [c_char; 27] {
    &TXT_WOL_TTIP_LADDER_87.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_LADDER_87() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_HELP_88_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_HELP_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_HELP_88_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_HELP_88_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_HELP_88() -> TXT_WOL_TTIP_HELP_88_SyncCell<[c_char; 28]> {
    TXT_WOL_TTIP_HELP_88_SyncCell(unsafe {  std::mem::transmute(*b" Show Westwood Online help \0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_HELP_88: std::sync::OnceLock<TXT_WOL_TTIP_HELP_88_SyncCell<[c_char; 28]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_HELP_88_get() -> &'static [c_char; 28] {
    &TXT_WOL_TTIP_HELP_88.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_HELP_88() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_START_89_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_START_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_START_89_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_START_89_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_START_89() -> TXT_WOL_TTIP_START_89_SyncCell<[c_char; 17]> {
    TXT_WOL_TTIP_START_89_SyncCell(unsafe {  std::mem::transmute(*b" Start the game \0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_START_89: std::sync::OnceLock<TXT_WOL_TTIP_START_89_SyncCell<[c_char; 17]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_START_89_get() -> &'static [c_char; 17] {
    &TXT_WOL_TTIP_START_89.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_START_89() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_ACCEPT_90_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_ACCEPT_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_ACCEPT_90_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_ACCEPT_90_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_ACCEPT_90() -> TXT_WOL_TTIP_ACCEPT_90_SyncCell<[c_char; 35]> {
    TXT_WOL_TTIP_ACCEPT_90_SyncCell(unsafe { 
        std::mem::transmute(*b" Accept the current game settings \0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_ACCEPT_90: std::sync::OnceLock<TXT_WOL_TTIP_ACCEPT_90_SyncCell<[c_char; 35]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_ACCEPT_90_get() -> &'static [c_char; 35] {
    &TXT_WOL_TTIP_ACCEPT_90.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_ACCEPT_90() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_EXPANDLIST_91_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_EXPANDLIST_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_EXPANDLIST_91_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_EXPANDLIST_91_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_EXPANDLIST_91() -> TXT_WOL_TTIP_EXPANDLIST_91_SyncCell<[c_char; 23]> {
    TXT_WOL_TTIP_EXPANDLIST_91_SyncCell(unsafe {  std::mem::transmute(*b" Expand/contract list \0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_EXPANDLIST_91: std::sync::OnceLock<TXT_WOL_TTIP_EXPANDLIST_91_SyncCell<[c_char; 23]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_EXPANDLIST_91_get() -> &'static [c_char; 23] {
    &TXT_WOL_TTIP_EXPANDLIST_91.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_EXPANDLIST_91() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_CANCELGAME_92_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_CANCELGAME_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_CANCELGAME_92_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_CANCELGAME_92_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_CANCELGAME_92() -> TXT_WOL_TTIP_CANCELGAME_92_SyncCell<[c_char; 18]> {
    TXT_WOL_TTIP_CANCELGAME_92_SyncCell(unsafe {  std::mem::transmute(*b" Go back a level \0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_CANCELGAME_92: std::sync::OnceLock<TXT_WOL_TTIP_CANCELGAME_92_SyncCell<[c_char; 18]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_CANCELGAME_92_get() -> &'static [c_char; 18] {
    &TXT_WOL_TTIP_CANCELGAME_92.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_CANCELGAME_92() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_JOIN_93_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_JOIN_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_JOIN_93_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_JOIN_93_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_JOIN_93() -> TXT_WOL_TTIP_JOIN_93_SyncCell<[c_char; 30]> {
    TXT_WOL_TTIP_JOIN_93_SyncCell(unsafe { 
        std::mem::transmute(*b" Join a chat or game channel \0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_JOIN_93: std::sync::OnceLock<TXT_WOL_TTIP_JOIN_93_SyncCell<[c_char; 30]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_JOIN_93_get() -> &'static [c_char; 30] {
    &TXT_WOL_TTIP_JOIN_93.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_JOIN_93() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_BACK_94_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_BACK_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_BACK_94_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_BACK_94_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_BACK_94() -> TXT_WOL_TTIP_BACK_94_SyncCell<[c_char; 18]> {
    TXT_WOL_TTIP_BACK_94_SyncCell(unsafe {  std::mem::transmute(*b" Go back a level \0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_BACK_94: std::sync::OnceLock<TXT_WOL_TTIP_BACK_94_SyncCell<[c_char; 18]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_BACK_94_get() -> &'static [c_char; 18] {
    &TXT_WOL_TTIP_BACK_94.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_BACK_94() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_CREATE_95_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_CREATE_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_CREATE_95_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_CREATE_95_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_CREATE_95() -> TXT_WOL_TTIP_CREATE_95_SyncCell<[c_char; 33]> {
    TXT_WOL_TTIP_CREATE_95_SyncCell(unsafe { 
        std::mem::transmute(*b" Create a new chat/game channel \0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_CREATE_95: std::sync::OnceLock<TXT_WOL_TTIP_CREATE_95_SyncCell<[c_char; 33]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_CREATE_95_get() -> &'static [c_char; 33] {
    &TXT_WOL_TTIP_CREATE_95.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_CREATE_95() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_ACTION_96_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_ACTION_96_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_ACTION_96_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_ACTION_96_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_ACTION_96() -> TXT_WOL_TTIP_ACTION_96_SyncCell<[c_char; 17]> {
    TXT_WOL_TTIP_ACTION_96_SyncCell(unsafe {  std::mem::transmute(*b" Action message \0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_ACTION_96: std::sync::OnceLock<TXT_WOL_TTIP_ACTION_96_SyncCell<[c_char; 17]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_ACTION_96_get() -> &'static [c_char; 17] {
    &TXT_WOL_TTIP_ACTION_96.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_ACTION_96() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_OPTFIND_97_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_OPTFIND_97_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_OPTFIND_97_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_OPTFIND_97_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_OPTFIND_97() -> TXT_WOL_OPTFIND_97_SyncCell<[c_char; 21]> {
    TXT_WOL_OPTFIND_97_SyncCell(unsafe {  std::mem::transmute(*b"Let others FIND you.\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_OPTFIND_97: std::sync::OnceLock<TXT_WOL_OPTFIND_97_SyncCell<[c_char; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_OPTFIND_97_get() -> &'static [c_char; 21] {
    &TXT_WOL_OPTFIND_97.get_or_init(|| unsafe { __static_init_TXT_WOL_OPTFIND_97() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_OPTPAGE_98_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_OPTPAGE_98_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_OPTPAGE_98_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_OPTPAGE_98_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_OPTPAGE_98() -> TXT_WOL_OPTPAGE_98_SyncCell<[c_char; 21]> {
    TXT_WOL_OPTPAGE_98_SyncCell(unsafe {  std::mem::transmute(*b"Let others PAGE you.\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_OPTPAGE_98: std::sync::OnceLock<TXT_WOL_OPTPAGE_98_SyncCell<[c_char; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_OPTPAGE_98_get() -> &'static [c_char; 21] {
    &TXT_WOL_OPTPAGE_98.get_or_init(|| unsafe { __static_init_TXT_WOL_OPTPAGE_98() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_OPTLANGUAGE_99_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_OPTLANGUAGE_99_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_OPTLANGUAGE_99_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_OPTLANGUAGE_99_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_OPTLANGUAGE_99() -> TXT_WOL_OPTLANGUAGE_99_SyncCell<[c_char; 25]> {
    TXT_WOL_OPTLANGUAGE_99_SyncCell(unsafe {  std::mem::transmute(*b"Filter out bad language.\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_OPTLANGUAGE_99: std::sync::OnceLock<TXT_WOL_OPTLANGUAGE_99_SyncCell<[c_char; 25]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_OPTLANGUAGE_99_get() -> &'static [c_char; 25] {
    &TXT_WOL_OPTLANGUAGE_99.get_or_init(|| unsafe { __static_init_TXT_WOL_OPTLANGUAGE_99() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_OPTGAMESCOPE_100_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_OPTGAMESCOPE_100_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_OPTGAMESCOPE_100_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_OPTGAMESCOPE_100_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_OPTGAMESCOPE_100() -> TXT_WOL_OPTGAMESCOPE_100_SyncCell<[c_char; 29]> {
    TXT_WOL_OPTGAMESCOPE_100_SyncCell(unsafe {  std::mem::transmute(*b"Show local lobby games only.\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_OPTGAMESCOPE_100: std::sync::OnceLock<TXT_WOL_OPTGAMESCOPE_100_SyncCell<[c_char; 29]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_OPTGAMESCOPE_100_get() -> &'static [c_char; 29] {
    &TXT_WOL_OPTGAMESCOPE_100.get_or_init(|| unsafe { __static_init_TXT_WOL_OPTGAMESCOPE_100() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CHANNELGONE_104_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CHANNELGONE_104_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CHANNELGONE_104_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CHANNELGONE_104_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CHANNELGONE_104() -> TXT_WOL_CHANNELGONE_104_SyncCell<[c_char; 26]> {
    TXT_WOL_CHANNELGONE_104_SyncCell(unsafe {  std::mem::transmute(*b"Channel no longer exists.\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CHANNELGONE_104: std::sync::OnceLock<TXT_WOL_CHANNELGONE_104_SyncCell<[c_char; 26]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CHANNELGONE_104_get() -> &'static [c_char; 26] {
    &TXT_WOL_CHANNELGONE_104.get_or_init(|| unsafe { __static_init_TXT_WOL_CHANNELGONE_104() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CG_TITLE_105_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CG_TITLE_105_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CG_TITLE_105_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CG_TITLE_105_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CG_TITLE_105() -> TXT_WOL_CG_TITLE_105_SyncCell<[c_char; 12]> {
    TXT_WOL_CG_TITLE_105_SyncCell(unsafe {  std::mem::transmute(*b"Create Game\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CG_TITLE_105: std::sync::OnceLock<TXT_WOL_CG_TITLE_105_SyncCell<[c_char; 12]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CG_TITLE_105_get() -> &'static [c_char; 12] {
    &TXT_WOL_CG_TITLE_105.get_or_init(|| unsafe { __static_init_TXT_WOL_CG_TITLE_105() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CG_PLAYERS_106_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CG_PLAYERS_106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CG_PLAYERS_106_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CG_PLAYERS_106_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CG_PLAYERS_106() -> TXT_WOL_CG_PLAYERS_106_SyncCell<[c_char; 13]> {
    TXT_WOL_CG_PLAYERS_106_SyncCell(unsafe {  std::mem::transmute(*b"Players:  %i\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CG_PLAYERS_106: std::sync::OnceLock<TXT_WOL_CG_PLAYERS_106_SyncCell<[c_char; 13]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CG_PLAYERS_106_get() -> &'static [c_char; 13] {
    &TXT_WOL_CG_PLAYERS_106.get_or_init(|| unsafe { __static_init_TXT_WOL_CG_PLAYERS_106() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CG_TOURNAMENT_107_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CG_TOURNAMENT_107_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CG_TOURNAMENT_107_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CG_TOURNAMENT_107_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CG_TOURNAMENT_107() -> TXT_WOL_CG_TOURNAMENT_107_SyncCell<[c_char; 11]> {
    TXT_WOL_CG_TOURNAMENT_107_SyncCell(unsafe {  std::mem::transmute(*b"Tournament\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CG_TOURNAMENT_107: std::sync::OnceLock<TXT_WOL_CG_TOURNAMENT_107_SyncCell<[c_char; 11]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CG_TOURNAMENT_107_get() -> &'static [c_char; 11] {
    &TXT_WOL_CG_TOURNAMENT_107.get_or_init(|| unsafe { __static_init_TXT_WOL_CG_TOURNAMENT_107() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CG_PRIVACY_108_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CG_PRIVACY_108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CG_PRIVACY_108_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CG_PRIVACY_108_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CG_PRIVACY_108() -> TXT_WOL_CG_PRIVACY_108_SyncCell<[c_char; 8]> {
    TXT_WOL_CG_PRIVACY_108_SyncCell(unsafe {  std::mem::transmute(*b"Private\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CG_PRIVACY_108: std::sync::OnceLock<TXT_WOL_CG_PRIVACY_108_SyncCell<[c_char; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CG_PRIVACY_108_get() -> &'static [c_char; 8] {
    &TXT_WOL_CG_PRIVACY_108.get_or_init(|| unsafe { __static_init_TXT_WOL_CG_PRIVACY_108() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CG_RAGAME_109_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CG_RAGAME_109_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CG_RAGAME_109_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CG_RAGAME_109_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CG_RAGAME_109() -> TXT_WOL_CG_RAGAME_109_SyncCell<[c_char; 15]> {
    TXT_WOL_CG_RAGAME_109_SyncCell(unsafe {  std::mem::transmute(*b"Red Alert game\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CG_RAGAME_109: std::sync::OnceLock<TXT_WOL_CG_RAGAME_109_SyncCell<[c_char; 15]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CG_RAGAME_109_get() -> &'static [c_char; 15] {
    &TXT_WOL_CG_RAGAME_109.get_or_init(|| unsafe { __static_init_TXT_WOL_CG_RAGAME_109() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CG_CSGAME_110_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CG_CSGAME_110_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CG_CSGAME_110_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CG_CSGAME_110_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CG_CSGAME_110() -> TXT_WOL_CG_CSGAME_110_SyncCell<[c_char; 19]> {
    TXT_WOL_CG_CSGAME_110_SyncCell(unsafe {  std::mem::transmute(*b"Counterstrike game\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CG_CSGAME_110: std::sync::OnceLock<TXT_WOL_CG_CSGAME_110_SyncCell<[c_char; 19]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CG_CSGAME_110_get() -> &'static [c_char; 19] {
    &TXT_WOL_CG_CSGAME_110.get_or_init(|| unsafe { __static_init_TXT_WOL_CG_CSGAME_110() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CG_AMGAME_111_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CG_AMGAME_111_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CG_AMGAME_111_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CG_AMGAME_111_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CG_AMGAME_111() -> TXT_WOL_CG_AMGAME_111_SyncCell<[c_char; 15]> {
    TXT_WOL_CG_AMGAME_111_SyncCell(unsafe {  std::mem::transmute(*b"Aftermath game\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CG_AMGAME_111: std::sync::OnceLock<TXT_WOL_CG_AMGAME_111_SyncCell<[c_char; 15]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CG_AMGAME_111_get() -> &'static [c_char; 15] {
    &TXT_WOL_CG_AMGAME_111.get_or_init(|| unsafe { __static_init_TXT_WOL_CG_AMGAME_111() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_NEEDCOUNTERSTRIKE_112_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_NEEDCOUNTERSTRIKE_112_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_NEEDCOUNTERSTRIKE_112_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_NEEDCOUNTERSTRIKE_112_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_NEEDCOUNTERSTRIKE_112() -> TXT_WOL_NEEDCOUNTERSTRIKE_112_SyncCell<[c_char; 64]> {
    TXT_WOL_NEEDCOUNTERSTRIKE_112_SyncCell(unsafe { 
        std::mem::transmute(*b"Sorry, you must have Counterstrike installed to play this game.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_NEEDCOUNTERSTRIKE_112: std::sync::OnceLock<TXT_WOL_NEEDCOUNTERSTRIKE_112_SyncCell<[c_char; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_NEEDCOUNTERSTRIKE_112_get() -> &'static [c_char; 64] {
    &TXT_WOL_NEEDCOUNTERSTRIKE_112.get_or_init(|| unsafe { __static_init_TXT_WOL_NEEDCOUNTERSTRIKE_112() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_NEEDAFTERMATH_113_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_NEEDAFTERMATH_113_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_NEEDAFTERMATH_113_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_NEEDAFTERMATH_113_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_NEEDAFTERMATH_113() -> TXT_WOL_NEEDAFTERMATH_113_SyncCell<[c_char; 60]> {
    TXT_WOL_NEEDAFTERMATH_113_SyncCell(unsafe { 
        std::mem::transmute(*b"Sorry, you must have Aftermath installed to play this game.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_NEEDAFTERMATH_113: std::sync::OnceLock<TXT_WOL_NEEDAFTERMATH_113_SyncCell<[c_char; 60]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_NEEDAFTERMATH_113_get() -> &'static [c_char; 60] {
    &TXT_WOL_NEEDAFTERMATH_113.get_or_init(|| unsafe { __static_init_TXT_WOL_NEEDAFTERMATH_113() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_CHANLIST_CHAT_114_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_CHANLIST_CHAT_114_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_CHANLIST_CHAT_114_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_CHANLIST_CHAT_114_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_CHANLIST_CHAT_114() -> TXT_WOL_TTIP_CHANLIST_CHAT_114_SyncCell<[c_char; 59]> {
    TXT_WOL_TTIP_CHANLIST_CHAT_114_SyncCell(unsafe { 
        std::mem::transmute(*b" Doubleclick to join the \'%s\' channel (%i current users). \0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_CHANLIST_CHAT_114: std::sync::OnceLock<TXT_WOL_TTIP_CHANLIST_CHAT_114_SyncCell<[c_char; 59]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_CHANLIST_CHAT_114_get() -> &'static [c_char; 59] {
    &TXT_WOL_TTIP_CHANLIST_CHAT_114.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_CHANLIST_CHAT_114() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_CHANLIST_LOBBY_115_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_CHANLIST_LOBBY_115_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_CHANLIST_LOBBY_115_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_CHANLIST_LOBBY_115_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_CHANLIST_LOBBY_115() -> TXT_WOL_TTIP_CHANLIST_LOBBY_115_SyncCell<[c_char; 57]> {
    TXT_WOL_TTIP_CHANLIST_LOBBY_115_SyncCell(unsafe { 
        std::mem::transmute(*b" Doubleclick to join the \'%s\' lobby (%i current users). \0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_CHANLIST_LOBBY_115: std::sync::OnceLock<TXT_WOL_TTIP_CHANLIST_LOBBY_115_SyncCell<[c_char; 57]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_CHANLIST_LOBBY_115_get() -> &'static [c_char; 57] {
    &TXT_WOL_TTIP_CHANLIST_LOBBY_115.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_CHANLIST_LOBBY_115() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_REDALERT_116_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_REDALERT_116_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_REDALERT_116_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_REDALERT_116_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_REDALERT_116() -> TXT_WOL_TTIP_REDALERT_116_SyncCell<[c_char; 10]> {
    TXT_WOL_TTIP_REDALERT_116_SyncCell(unsafe {  std::mem::transmute(*b"Red Alert\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_REDALERT_116: std::sync::OnceLock<TXT_WOL_TTIP_REDALERT_116_SyncCell<[c_char; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_REDALERT_116_get() -> &'static [c_char; 10] {
    &TXT_WOL_TTIP_REDALERT_116.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_REDALERT_116() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_COUNTERSTRIKE_117_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_COUNTERSTRIKE_117_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_COUNTERSTRIKE_117_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_COUNTERSTRIKE_117_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_COUNTERSTRIKE_117() -> TXT_WOL_TTIP_COUNTERSTRIKE_117_SyncCell<[c_char; 14]> {
    TXT_WOL_TTIP_COUNTERSTRIKE_117_SyncCell(unsafe {  std::mem::transmute(*b"Counterstrike\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_COUNTERSTRIKE_117: std::sync::OnceLock<TXT_WOL_TTIP_COUNTERSTRIKE_117_SyncCell<[c_char; 14]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_COUNTERSTRIKE_117_get() -> &'static [c_char; 14] {
    &TXT_WOL_TTIP_COUNTERSTRIKE_117.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_COUNTERSTRIKE_117() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_AFTERMATH_118_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_AFTERMATH_118_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_AFTERMATH_118_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_AFTERMATH_118_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_AFTERMATH_118() -> TXT_WOL_TTIP_AFTERMATH_118_SyncCell<[c_char; 10]> {
    TXT_WOL_TTIP_AFTERMATH_118_SyncCell(unsafe {  std::mem::transmute(*b"Aftermath\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_AFTERMATH_118: std::sync::OnceLock<TXT_WOL_TTIP_AFTERMATH_118_SyncCell<[c_char; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_AFTERMATH_118_get() -> &'static [c_char; 10] {
    &TXT_WOL_TTIP_AFTERMATH_118.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_AFTERMATH_118() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_CHANLIST_RAGAME_119_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_CHANLIST_RAGAME_119_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_CHANLIST_RAGAME_119_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_CHANLIST_RAGAME_119_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_CHANLIST_RAGAME_119() -> TXT_WOL_TTIP_CHANLIST_RAGAME_119_SyncCell<[c_char; 40]> {
    TXT_WOL_TTIP_CHANLIST_RAGAME_119_SyncCell(unsafe { 
        std::mem::transmute(*b" %s game (%i players of a maximum %i). \0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_CHANLIST_RAGAME_119: std::sync::OnceLock<TXT_WOL_TTIP_CHANLIST_RAGAME_119_SyncCell<[c_char; 40]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_CHANLIST_RAGAME_119_get() -> &'static [c_char; 40] {
    &TXT_WOL_TTIP_CHANLIST_RAGAME_119.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_CHANLIST_RAGAME_119() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_CHANLIST_GAME_120_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_CHANLIST_GAME_120_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_CHANLIST_GAME_120_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_CHANLIST_GAME_120_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_CHANLIST_GAME_120() -> TXT_WOL_TTIP_CHANLIST_GAME_120_SyncCell<[c_char; 24]> {
    TXT_WOL_TTIP_CHANLIST_GAME_120_SyncCell(unsafe {  std::mem::transmute(*b" %s game (%i players). \0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_CHANLIST_GAME_120: std::sync::OnceLock<TXT_WOL_TTIP_CHANLIST_GAME_120_SyncCell<[c_char; 24]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_CHANLIST_GAME_120_get() -> &'static [c_char; 24] {
    &TXT_WOL_TTIP_CHANLIST_GAME_120.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_CHANLIST_GAME_120() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_PRIVATEGAME_121_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_PRIVATEGAME_121_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_PRIVATEGAME_121_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_PRIVATEGAME_121_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_PRIVATEGAME_121() -> TXT_WOL_TTIP_PRIVATEGAME_121_SyncCell<[c_char; 11]> {
    TXT_WOL_TTIP_PRIVATEGAME_121_SyncCell(unsafe {  std::mem::transmute(*b"(Private) \0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_PRIVATEGAME_121: std::sync::OnceLock<TXT_WOL_TTIP_PRIVATEGAME_121_SyncCell<[c_char; 11]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_PRIVATEGAME_121_get() -> &'static [c_char; 11] {
    &TXT_WOL_TTIP_PRIVATEGAME_121.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_PRIVATEGAME_121() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_TOURNAMENTGAME_122_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_TOURNAMENTGAME_122_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_TOURNAMENTGAME_122_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_TOURNAMENTGAME_122_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_TOURNAMENTGAME_122() -> TXT_WOL_TTIP_TOURNAMENTGAME_122_SyncCell<[c_char; 14]> {
    TXT_WOL_TTIP_TOURNAMENTGAME_122_SyncCell(unsafe {  std::mem::transmute(*b"(Tournament) \0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_TOURNAMENTGAME_122: std::sync::OnceLock<TXT_WOL_TTIP_TOURNAMENTGAME_122_SyncCell<[c_char; 14]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_TOURNAMENTGAME_122_get() -> &'static [c_char; 14] {
    &TXT_WOL_TTIP_TOURNAMENTGAME_122.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_TOURNAMENTGAME_122() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_CHANNELTYPE_GAMESOFTYPE_123_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_CHANNELTYPE_GAMESOFTYPE_123_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_CHANNELTYPE_GAMESOFTYPE_123_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_CHANNELTYPE_GAMESOFTYPE_123_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_CHANNELTYPE_GAMESOFTYPE_123() -> TXT_WOL_TTIP_CHANNELTYPE_GAMESOFTYPE_123_SyncCell<[c_char; 32]> {
    TXT_WOL_TTIP_CHANNELTYPE_GAMESOFTYPE_123_SyncCell(unsafe { 
        std::mem::transmute(*b" Doubleclick to view %s games. \0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_CHANNELTYPE_GAMESOFTYPE_123: std::sync::OnceLock<TXT_WOL_TTIP_CHANNELTYPE_GAMESOFTYPE_123_SyncCell<[c_char; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_CHANNELTYPE_GAMESOFTYPE_123_get() -> &'static [c_char; 32] {
    &TXT_WOL_TTIP_CHANNELTYPE_GAMESOFTYPE_123.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_CHANNELTYPE_GAMESOFTYPE_123() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TOURNAMENTPLAYERLIMIT_124_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TOURNAMENTPLAYERLIMIT_124_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TOURNAMENTPLAYERLIMIT_124_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TOURNAMENTPLAYERLIMIT_124_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TOURNAMENTPLAYERLIMIT_124() -> TXT_WOL_TOURNAMENTPLAYERLIMIT_124_SyncCell<[c_char; 43]> {
    TXT_WOL_TOURNAMENTPLAYERLIMIT_124_SyncCell(unsafe { 
        std::mem::transmute(*b"Tournament games must be two player games.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TOURNAMENTPLAYERLIMIT_124: std::sync::OnceLock<TXT_WOL_TOURNAMENTPLAYERLIMIT_124_SyncCell<[c_char; 43]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TOURNAMENTPLAYERLIMIT_124_get() -> &'static [c_char; 43] {
    &TXT_WOL_TOURNAMENTPLAYERLIMIT_124.get_or_init(|| unsafe { __static_init_TXT_WOL_TOURNAMENTPLAYERLIMIT_124() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_PRIVATEPASSWORD_125_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_PRIVATEPASSWORD_125_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_PRIVATEPASSWORD_125_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_PRIVATEPASSWORD_125_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_PRIVATEPASSWORD_125() -> TXT_WOL_PRIVATEPASSWORD_125_SyncCell<[c_char; 13]> {
    TXT_WOL_PRIVATEPASSWORD_125_SyncCell(unsafe {  std::mem::transmute(*b"Password: %s\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_PRIVATEPASSWORD_125: std::sync::OnceLock<TXT_WOL_PRIVATEPASSWORD_125_SyncCell<[c_char; 13]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_PRIVATEPASSWORD_125_get() -> &'static [c_char; 13] {
    &TXT_WOL_PRIVATEPASSWORD_125.get_or_init(|| unsafe { __static_init_TXT_WOL_PRIVATEPASSWORD_125() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_RULESMISMATCH_126_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_RULESMISMATCH_126_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_RULESMISMATCH_126_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_RULESMISMATCH_126_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_RULESMISMATCH_126() -> TXT_WOL_RULESMISMATCH_126_SyncCell<[c_char; 43]> {
    TXT_WOL_RULESMISMATCH_126_SyncCell(unsafe { 
        std::mem::transmute(*b"Your game is incompatible with the host\'s!\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_RULESMISMATCH_126: std::sync::OnceLock<TXT_WOL_RULESMISMATCH_126_SyncCell<[c_char; 43]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_RULESMISMATCH_126_get() -> &'static [c_char; 43] {
    &TXT_WOL_RULESMISMATCH_126.get_or_init(|| unsafe { __static_init_TXT_WOL_RULESMISMATCH_126() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_STARTTIMEOUT_127_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_STARTTIMEOUT_127_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_STARTTIMEOUT_127_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_STARTTIMEOUT_127_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_STARTTIMEOUT_127() -> TXT_WOL_STARTTIMEOUT_127_SyncCell<[c_char; 61]> {
    TXT_WOL_STARTTIMEOUT_127_SyncCell(unsafe { 
        std::mem::transmute(*b"Timed out waiting for guest responses! Game start cancelled.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_STARTTIMEOUT_127: std::sync::OnceLock<TXT_WOL_STARTTIMEOUT_127_SyncCell<[c_char; 61]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_STARTTIMEOUT_127_get() -> &'static [c_char; 61] {
    &TXT_WOL_STARTTIMEOUT_127.get_or_init(|| unsafe { __static_init_TXT_WOL_STARTTIMEOUT_127() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_STARTCANCELLED_145_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_STARTCANCELLED_145_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_STARTCANCELLED_145_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_STARTCANCELLED_145_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_STARTCANCELLED_145() -> TXT_WOL_STARTCANCELLED_145_SyncCell<[c_char; 22]> {
    TXT_WOL_STARTCANCELLED_145_SyncCell(unsafe {  std::mem::transmute(*b"Game start cancelled.\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_STARTCANCELLED_145: std::sync::OnceLock<TXT_WOL_STARTCANCELLED_145_SyncCell<[c_char; 22]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_STARTCANCELLED_145_get() -> &'static [c_char; 22] {
    &TXT_WOL_STARTCANCELLED_145.get_or_init(|| unsafe { __static_init_TXT_WOL_STARTCANCELLED_145() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CANCELGAME_128_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CANCELGAME_128_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CANCELGAME_128_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CANCELGAME_128_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CANCELGAME_128() -> TXT_WOL_CANCELGAME_128_SyncCell<[c_char; 5]> {
    TXT_WOL_CANCELGAME_128_SyncCell(unsafe {  std::mem::transmute(*b"Back\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CANCELGAME_128: std::sync::OnceLock<TXT_WOL_CANCELGAME_128_SyncCell<[c_char; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CANCELGAME_128_get() -> &'static [c_char; 5] {
    &TXT_WOL_CANCELGAME_128.get_or_init(|| unsafe { __static_init_TXT_WOL_CANCELGAME_128() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_PATCHQUESTION_129_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_PATCHQUESTION_129_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_PATCHQUESTION_129_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_PATCHQUESTION_129_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_PATCHQUESTION_129() -> TXT_WOL_PATCHQUESTION_129_SyncCell<[c_char; 79]> {
    TXT_WOL_PATCHQUESTION_129_SyncCell(unsafe { 
        std::mem::transmute(
            *b"An update patch is required for Internet play. Do you want to download it now?\0",
        )
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_PATCHQUESTION_129: std::sync::OnceLock<TXT_WOL_PATCHQUESTION_129_SyncCell<[c_char; 79]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_PATCHQUESTION_129_get() -> &'static [c_char; 79] {
    &TXT_WOL_PATCHQUESTION_129.get_or_init(|| unsafe { __static_init_TXT_WOL_PATCHQUESTION_129() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_DOWNLOADING_130_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_DOWNLOADING_130_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_DOWNLOADING_130_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_DOWNLOADING_130_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_DOWNLOADING_130() -> TXT_WOL_DOWNLOADING_130_SyncCell<[c_char; 23]> {
    TXT_WOL_DOWNLOADING_130_SyncCell(unsafe {  std::mem::transmute(*b"Download file %i of %i\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_DOWNLOADING_130: std::sync::OnceLock<TXT_WOL_DOWNLOADING_130_SyncCell<[c_char; 23]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_DOWNLOADING_130_get() -> &'static [c_char; 23] {
    &TXT_WOL_DOWNLOADING_130.get_or_init(|| unsafe { __static_init_TXT_WOL_DOWNLOADING_130() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_DOWNLOADERROR_131_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_DOWNLOADERROR_131_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_DOWNLOADERROR_131_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_DOWNLOADERROR_131_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_DOWNLOADERROR_131() -> TXT_WOL_DOWNLOADERROR_131_SyncCell<[c_char; 40]> {
    TXT_WOL_DOWNLOADERROR_131_SyncCell(unsafe { 
        std::mem::transmute(*b"An error occurred during file download.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_DOWNLOADERROR_131: std::sync::OnceLock<TXT_WOL_DOWNLOADERROR_131_SyncCell<[c_char; 40]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_DOWNLOADERROR_131_get() -> &'static [c_char; 40] {
    &TXT_WOL_DOWNLOADERROR_131.get_or_init(|| unsafe { __static_init_TXT_WOL_DOWNLOADERROR_131() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_DOWNLOADBYTES_132_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_DOWNLOADBYTES_132_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_DOWNLOADBYTES_132_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_DOWNLOADBYTES_132_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_DOWNLOADBYTES_132() -> TXT_WOL_DOWNLOADBYTES_132_SyncCell<[c_char; 38]> {
    TXT_WOL_DOWNLOADBYTES_132_SyncCell(unsafe { 
        std::mem::transmute(*b"Received %i bytes out of %i. (%i%%%%)\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_DOWNLOADBYTES_132: std::sync::OnceLock<TXT_WOL_DOWNLOADBYTES_132_SyncCell<[c_char; 38]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_DOWNLOADBYTES_132_get() -> &'static [c_char; 38] {
    &TXT_WOL_DOWNLOADBYTES_132.get_or_init(|| unsafe { __static_init_TXT_WOL_DOWNLOADBYTES_132() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_DOWNLOADTIME_133_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_DOWNLOADTIME_133_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_DOWNLOADTIME_133_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_DOWNLOADTIME_133_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_DOWNLOADTIME_133() -> TXT_WOL_DOWNLOADTIME_133_SyncCell<[c_char; 33]> {
    TXT_WOL_DOWNLOADTIME_133_SyncCell(unsafe { 
        std::mem::transmute(*b"Time Remaining: %i min. %i secs.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_DOWNLOADTIME_133: std::sync::OnceLock<TXT_WOL_DOWNLOADTIME_133_SyncCell<[c_char; 33]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_DOWNLOADTIME_133_get() -> &'static [c_char; 33] {
    &TXT_WOL_DOWNLOADTIME_133.get_or_init(|| unsafe { __static_init_TXT_WOL_DOWNLOADTIME_133() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_DOWNLOADRESUMED_134_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_DOWNLOADRESUMED_134_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_DOWNLOADRESUMED_134_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_DOWNLOADRESUMED_134_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_DOWNLOADRESUMED_134() -> TXT_WOL_DOWNLOADRESUMED_134_SyncCell<[c_char; 33]> {
    TXT_WOL_DOWNLOADRESUMED_134_SyncCell(unsafe { 
        std::mem::transmute(*b"%s (Resumed after interruption.)\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_DOWNLOADRESUMED_134: std::sync::OnceLock<TXT_WOL_DOWNLOADRESUMED_134_SyncCell<[c_char; 33]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_DOWNLOADRESUMED_134_get() -> &'static [c_char; 33] {
    &TXT_WOL_DOWNLOADRESUMED_134.get_or_init(|| unsafe { __static_init_TXT_WOL_DOWNLOADRESUMED_134() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_DOWNLOADCONNECTING_135_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_DOWNLOADCONNECTING_135_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_DOWNLOADCONNECTING_135_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_DOWNLOADCONNECTING_135_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_DOWNLOADCONNECTING_135() -> TXT_WOL_DOWNLOADCONNECTING_135_SyncCell<[c_char; 22]> {
    TXT_WOL_DOWNLOADCONNECTING_135_SyncCell(unsafe {  std::mem::transmute(*b"Status: Connecting...\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_DOWNLOADCONNECTING_135: std::sync::OnceLock<TXT_WOL_DOWNLOADCONNECTING_135_SyncCell<[c_char; 22]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_DOWNLOADCONNECTING_135_get() -> &'static [c_char; 22] {
    &TXT_WOL_DOWNLOADCONNECTING_135.get_or_init(|| unsafe { __static_init_TXT_WOL_DOWNLOADCONNECTING_135() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_DOWNLOADLOCATING_136_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_DOWNLOADLOCATING_136_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_DOWNLOADLOCATING_136_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_DOWNLOADLOCATING_136_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_DOWNLOADLOCATING_136() -> TXT_WOL_DOWNLOADLOCATING_136_SyncCell<[c_char; 25]> {
    TXT_WOL_DOWNLOADLOCATING_136_SyncCell(unsafe {  std::mem::transmute(*b"Status: Locating file...\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_DOWNLOADLOCATING_136: std::sync::OnceLock<TXT_WOL_DOWNLOADLOCATING_136_SyncCell<[c_char; 25]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_DOWNLOADLOCATING_136_get() -> &'static [c_char; 25] {
    &TXT_WOL_DOWNLOADLOCATING_136.get_or_init(|| unsafe { __static_init_TXT_WOL_DOWNLOADLOCATING_136() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_DOWNLOADDOWNLOADING_137_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_DOWNLOADDOWNLOADING_137_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_DOWNLOADDOWNLOADING_137_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_DOWNLOADDOWNLOADING_137_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_DOWNLOADDOWNLOADING_137() -> TXT_WOL_DOWNLOADDOWNLOADING_137_SyncCell<[c_char; 23]> {
    TXT_WOL_DOWNLOADDOWNLOADING_137_SyncCell(unsafe {  std::mem::transmute(*b"Status: Downloading...\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_DOWNLOADDOWNLOADING_137: std::sync::OnceLock<TXT_WOL_DOWNLOADDOWNLOADING_137_SyncCell<[c_char; 23]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_DOWNLOADDOWNLOADING_137_get() -> &'static [c_char; 23] {
    &TXT_WOL_DOWNLOADDOWNLOADING_137.get_or_init(|| unsafe { __static_init_TXT_WOL_DOWNLOADDOWNLOADING_137() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_DOWNLOADEXITWARNING_138_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_DOWNLOADEXITWARNING_138_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_DOWNLOADEXITWARNING_138_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_DOWNLOADEXITWARNING_138_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_DOWNLOADEXITWARNING_138() -> TXT_WOL_DOWNLOADEXITWARNING_138_SyncCell<[c_char; 82]> {
    TXT_WOL_DOWNLOADEXITWARNING_138_SyncCell(unsafe { 
        std::mem::transmute(
            *b"Download complete! Red Alert will now restart in order to apply the update patch.\0",
        )
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_DOWNLOADEXITWARNING_138: std::sync::OnceLock<TXT_WOL_DOWNLOADEXITWARNING_138_SyncCell<[c_char; 82]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_DOWNLOADEXITWARNING_138_get() -> &'static [c_char; 82] {
    &TXT_WOL_DOWNLOADEXITWARNING_138.get_or_init(|| unsafe { __static_init_TXT_WOL_DOWNLOADEXITWARNING_138() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_HELPSHELL_139_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_HELPSHELL_139_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_HELPSHELL_139_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_HELPSHELL_139_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_HELPSHELL_139() -> TXT_WOL_HELPSHELL_139_SyncCell<[c_char; 79]> {
    TXT_WOL_HELPSHELL_139_SyncCell(unsafe { 
        std::mem::transmute(
            *b"Are you sure you want to launch the Internet browser for Westwood Online help?\0",
        )
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_HELPSHELL_139: std::sync::OnceLock<TXT_WOL_HELPSHELL_139_SyncCell<[c_char; 79]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_HELPSHELL_139_get() -> &'static [c_char; 79] {
    &TXT_WOL_HELPSHELL_139.get_or_init(|| unsafe { __static_init_TXT_WOL_HELPSHELL_139() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_LADDERSHELL_140_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_LADDERSHELL_140_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_LADDERSHELL_140_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_LADDERSHELL_140_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_LADDERSHELL_140() -> TXT_WOL_LADDERSHELL_140_SyncCell<[c_char; 80]> {
    TXT_WOL_LADDERSHELL_140_SyncCell(unsafe { 
        std::mem::transmute(
            *b"Are you sure you want to launch the Internet browser for the Red Alert ladders?\0",
        )
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_LADDERSHELL_140: std::sync::OnceLock<TXT_WOL_LADDERSHELL_140_SyncCell<[c_char; 80]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_LADDERSHELL_140_get() -> &'static [c_char; 80] {
    &TXT_WOL_LADDERSHELL_140.get_or_init(|| unsafe { __static_init_TXT_WOL_LADDERSHELL_140() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_WEBREGISTRATIONSHELL_141_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_WEBREGISTRATIONSHELL_141_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_WEBREGISTRATIONSHELL_141_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_WEBREGISTRATIONSHELL_141_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_WEBREGISTRATIONSHELL_141() -> TXT_WOL_WEBREGISTRATIONSHELL_141_SyncCell<[c_char; 89]> {
    TXT_WOL_WEBREGISTRATIONSHELL_141_SyncCell(unsafe { 
        std::mem::transmute(*b"No saved usernames found. Would you like to register a new username for Westwood Online?\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_WEBREGISTRATIONSHELL_141: std::sync::OnceLock<TXT_WOL_WEBREGISTRATIONSHELL_141_SyncCell<[c_char; 89]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_WEBREGISTRATIONSHELL_141_get() -> &'static [c_char; 89] {
    &TXT_WOL_WEBREGISTRATIONSHELL_141.get_or_init(|| unsafe { __static_init_TXT_WOL_WEBREGISTRATIONSHELL_141() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_GAMEADVERTSHELL_142_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_GAMEADVERTSHELL_142_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_GAMEADVERTSHELL_142_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_GAMEADVERTSHELL_142_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_GAMEADVERTSHELL_142() -> TXT_WOL_GAMEADVERTSHELL_142_SyncCell<[c_char; 79]> {
    TXT_WOL_GAMEADVERTSHELL_142_SyncCell(unsafe { 
        std::mem::transmute(
            *b"Are you sure you want to launch the Internet browser for information about %s?\0",
        )
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_GAMEADVERTSHELL_142: std::sync::OnceLock<TXT_WOL_GAMEADVERTSHELL_142_SyncCell<[c_char; 79]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_GAMEADVERTSHELL_142_get() -> &'static [c_char; 79] {
    &TXT_WOL_GAMEADVERTSHELL_142.get_or_init(|| unsafe { __static_init_TXT_WOL_GAMEADVERTSHELL_142() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_USERLIST_143_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_USERLIST_143_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_USERLIST_143_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_USERLIST_143_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_USERLIST_143() -> TXT_WOL_USERLIST_143_SyncCell<[c_char; 11]> {
    TXT_WOL_USERLIST_143_SyncCell(unsafe {  std::mem::transmute(*b"Users   %i\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_USERLIST_143: std::sync::OnceLock<TXT_WOL_USERLIST_143_SyncCell<[c_char; 11]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_USERLIST_143_get() -> &'static [c_char; 11] {
    &TXT_WOL_USERLIST_143.get_or_init(|| unsafe { __static_init_TXT_WOL_USERLIST_143() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_NOUSERLIST_144_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_NOUSERLIST_144_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_NOUSERLIST_144_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_NOUSERLIST_144_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_NOUSERLIST_144() -> TXT_WOL_NOUSERLIST_144_SyncCell<[c_char; 19]> {
    TXT_WOL_NOUSERLIST_144_SyncCell(unsafe {  std::mem::transmute(*b"(not in a channel)\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_NOUSERLIST_144: std::sync::OnceLock<TXT_WOL_NOUSERLIST_144_SyncCell<[c_char; 19]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_NOUSERLIST_144_get() -> &'static [c_char; 19] {
    &TXT_WOL_NOUSERLIST_144.get_or_init(|| unsafe { __static_init_TXT_WOL_NOUSERLIST_144() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CANTCREATEHERE_146_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CANTCREATEHERE_146_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CANTCREATEHERE_146_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CANTCREATEHERE_146_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CANTCREATEHERE_146() -> TXT_WOL_CANTCREATEHERE_146_SyncCell<[c_char; 54]> {
    TXT_WOL_CANTCREATEHERE_146_SyncCell(unsafe { 
        std::mem::transmute(*b"To start a game, you have to be in a Red Alert lobby.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CANTCREATEHERE_146: std::sync::OnceLock<TXT_WOL_CANTCREATEHERE_146_SyncCell<[c_char; 54]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CANTCREATEHERE_146_get() -> &'static [c_char; 54] {
    &TXT_WOL_CANTCREATEHERE_146.get_or_init(|| unsafe { __static_init_TXT_WOL_CANTCREATEHERE_146() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_WOLAPIGONE_147_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_WOLAPIGONE_147_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_WOLAPIGONE_147_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_WOLAPIGONE_147_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_WOLAPIGONE_147() -> TXT_WOL_WOLAPIGONE_147_SyncCell<[c_char; 45]> {
    TXT_WOL_WOLAPIGONE_147_SyncCell(unsafe { 
        std::mem::transmute(*b"Connection to Westwood Online has been lost!\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_WOLAPIGONE_147: std::sync::OnceLock<TXT_WOL_WOLAPIGONE_147_SyncCell<[c_char; 45]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_WOLAPIGONE_147_get() -> &'static [c_char; 45] {
    &TXT_WOL_WOLAPIGONE_147.get_or_init(|| unsafe { __static_init_TXT_WOL_WOLAPIGONE_147() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_WOLAPIREINIT_148_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_WOLAPIREINIT_148_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_WOLAPIREINIT_148_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_WOLAPIREINIT_148_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_WOLAPIREINIT_148() -> TXT_WOL_WOLAPIREINIT_148_SyncCell<[c_char; 58]> {
    TXT_WOL_WOLAPIREINIT_148_SyncCell(unsafe { 
        std::mem::transmute(*b"Connection to Westwood Online was lost. Reinitializing...\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_WOLAPIREINIT_148: std::sync::OnceLock<TXT_WOL_WOLAPIREINIT_148_SyncCell<[c_char; 58]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_WOLAPIREINIT_148_get() -> &'static [c_char; 58] {
    &TXT_WOL_WOLAPIREINIT_148.get_or_init(|| unsafe { __static_init_TXT_WOL_WOLAPIREINIT_148() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_NOTPAGED_149_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_NOTPAGED_149_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_NOTPAGED_149_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_NOTPAGED_149_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_NOTPAGED_149() -> TXT_WOL_NOTPAGED_149_SyncCell<[c_char; 45]> {
    TXT_WOL_NOTPAGED_149_SyncCell(unsafe { 
        std::mem::transmute(*b"Can\'t respond to page; no one has paged you.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_NOTPAGED_149: std::sync::OnceLock<TXT_WOL_NOTPAGED_149_SyncCell<[c_char; 45]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_NOTPAGED_149_get() -> &'static [c_char; 45] {
    &TXT_WOL_NOTPAGED_149.get_or_init(|| unsafe { __static_init_TXT_WOL_NOTPAGED_149() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_SCENARIONAMEWAIT_150_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_SCENARIONAMEWAIT_150_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_SCENARIONAMEWAIT_150_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_SCENARIONAMEWAIT_150_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_SCENARIONAMEWAIT_150() -> TXT_WOL_SCENARIONAMEWAIT_150_SyncCell<[c_char; 24]> {
    TXT_WOL_SCENARIONAMEWAIT_150_SyncCell(unsafe {  std::mem::transmute(*b"waiting for scenario...\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_SCENARIONAMEWAIT_150: std::sync::OnceLock<TXT_WOL_SCENARIONAMEWAIT_150_SyncCell<[c_char; 24]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_SCENARIONAMEWAIT_150_get() -> &'static [c_char; 24] {
    &TXT_WOL_SCENARIONAMEWAIT_150.get_or_init(|| unsafe { __static_init_TXT_WOL_SCENARIONAMEWAIT_150() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_BACK_151_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_BACK_151_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_BACK_151_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_BACK_151_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_BACK_151() -> TXT_WOL_BACK_151_SyncCell<[c_char; 5]> {
    TXT_WOL_BACK_151_SyncCell(unsafe {  std::mem::transmute(*b"Back\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_BACK_151: std::sync::OnceLock<TXT_WOL_BACK_151_SyncCell<[c_char; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_BACK_151_get() -> &'static [c_char; 5] {
    &TXT_WOL_BACK_151.get_or_init(|| unsafe { __static_init_TXT_WOL_BACK_151() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_AMDISCNEEDED_152_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_AMDISCNEEDED_152_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_AMDISCNEEDED_152_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_AMDISCNEEDED_152_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_AMDISCNEEDED_152() -> TXT_WOL_AMDISCNEEDED_152_SyncCell<[c_char; 73]> {
    TXT_WOL_AMDISCNEEDED_152_SyncCell(unsafe { 
        std::mem::transmute(
            *b"The Aftermath disk will be required for this game; please insert it now.\0",
        )
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_AMDISCNEEDED_152: std::sync::OnceLock<TXT_WOL_AMDISCNEEDED_152_SyncCell<[c_char; 73]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_AMDISCNEEDED_152_get() -> &'static [c_char; 73] {
    &TXT_WOL_AMDISCNEEDED_152.get_or_init(|| unsafe { __static_init_TXT_WOL_AMDISCNEEDED_152() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CONFIRMLOGOUT_153_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CONFIRMLOGOUT_153_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CONFIRMLOGOUT_153_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CONFIRMLOGOUT_153_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CONFIRMLOGOUT_153() -> TXT_WOL_CONFIRMLOGOUT_153_SyncCell<[c_char; 48]> {
    TXT_WOL_CONFIRMLOGOUT_153_SyncCell(unsafe { 
        std::mem::transmute(*b"Are you sure you want to leave Westwood Online?\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CONFIRMLOGOUT_153: std::sync::OnceLock<TXT_WOL_CONFIRMLOGOUT_153_SyncCell<[c_char; 48]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CONFIRMLOGOUT_153_get() -> &'static [c_char; 48] {
    &TXT_WOL_CONFIRMLOGOUT_153.get_or_init(|| unsafe { __static_init_TXT_WOL_CONFIRMLOGOUT_153() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_PROPOSE_DRAW_154_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_PROPOSE_DRAW_154_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_PROPOSE_DRAW_154_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_PROPOSE_DRAW_154_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_PROPOSE_DRAW_154() -> TXT_WOL_PROPOSE_DRAW_154_SyncCell<[c_char; 15]> {
    TXT_WOL_PROPOSE_DRAW_154_SyncCell(unsafe {  std::mem::transmute(*b"Propose a Draw\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_PROPOSE_DRAW_154: std::sync::OnceLock<TXT_WOL_PROPOSE_DRAW_154_SyncCell<[c_char; 15]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_PROPOSE_DRAW_154_get() -> &'static [c_char; 15] {
    &TXT_WOL_PROPOSE_DRAW_154.get_or_init(|| unsafe { __static_init_TXT_WOL_PROPOSE_DRAW_154() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_RETRACT_DRAW_155_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_RETRACT_DRAW_155_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_RETRACT_DRAW_155_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_RETRACT_DRAW_155_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_RETRACT_DRAW_155() -> TXT_WOL_RETRACT_DRAW_155_SyncCell<[c_char; 22]> {
    TXT_WOL_RETRACT_DRAW_155_SyncCell(unsafe {  std::mem::transmute(*b"Retract Draw Proposal\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_RETRACT_DRAW_155: std::sync::OnceLock<TXT_WOL_RETRACT_DRAW_155_SyncCell<[c_char; 22]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_RETRACT_DRAW_155_get() -> &'static [c_char; 22] {
    &TXT_WOL_RETRACT_DRAW_155.get_or_init(|| unsafe { __static_init_TXT_WOL_RETRACT_DRAW_155() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_ACCEPT_DRAW_156_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_ACCEPT_DRAW_156_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_ACCEPT_DRAW_156_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_ACCEPT_DRAW_156_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_ACCEPT_DRAW_156() -> TXT_WOL_ACCEPT_DRAW_156_SyncCell<[c_char; 21]> {
    TXT_WOL_ACCEPT_DRAW_156_SyncCell(unsafe {  std::mem::transmute(*b"Accept Proposed Draw\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_ACCEPT_DRAW_156: std::sync::OnceLock<TXT_WOL_ACCEPT_DRAW_156_SyncCell<[c_char; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_ACCEPT_DRAW_156_get() -> &'static [c_char; 21] {
    &TXT_WOL_ACCEPT_DRAW_156.get_or_init(|| unsafe { __static_init_TXT_WOL_ACCEPT_DRAW_156() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_PROPOSE_DRAW_CONFIRM_157_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_PROPOSE_DRAW_CONFIRM_157_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_PROPOSE_DRAW_CONFIRM_157_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_PROPOSE_DRAW_CONFIRM_157_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_PROPOSE_DRAW_CONFIRM_157() -> TXT_WOL_PROPOSE_DRAW_CONFIRM_157_SyncCell<[c_char; 41]> {
    TXT_WOL_PROPOSE_DRAW_CONFIRM_157_SyncCell(unsafe { 
        std::mem::transmute(*b"Are you sure you want to propose a draw?\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_PROPOSE_DRAW_CONFIRM_157: std::sync::OnceLock<TXT_WOL_PROPOSE_DRAW_CONFIRM_157_SyncCell<[c_char; 41]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_PROPOSE_DRAW_CONFIRM_157_get() -> &'static [c_char; 41] {
    &TXT_WOL_PROPOSE_DRAW_CONFIRM_157.get_or_init(|| unsafe { __static_init_TXT_WOL_PROPOSE_DRAW_CONFIRM_157() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_ACCEPT_DRAW_CONFIRM_158_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_ACCEPT_DRAW_CONFIRM_158_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_ACCEPT_DRAW_CONFIRM_158_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_ACCEPT_DRAW_CONFIRM_158_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_ACCEPT_DRAW_CONFIRM_158() -> TXT_WOL_ACCEPT_DRAW_CONFIRM_158_SyncCell<[c_char; 40]> {
    TXT_WOL_ACCEPT_DRAW_CONFIRM_158_SyncCell(unsafe { 
        std::mem::transmute(*b"Are you sure you want to accept a draw?\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_ACCEPT_DRAW_CONFIRM_158: std::sync::OnceLock<TXT_WOL_ACCEPT_DRAW_CONFIRM_158_SyncCell<[c_char; 40]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_ACCEPT_DRAW_CONFIRM_158_get() -> &'static [c_char; 40] {
    &TXT_WOL_ACCEPT_DRAW_CONFIRM_158.get_or_init(|| unsafe { __static_init_TXT_WOL_ACCEPT_DRAW_CONFIRM_158() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_DRAW_PROPOSED_LOCAL_159_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_DRAW_PROPOSED_LOCAL_159_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_DRAW_PROPOSED_LOCAL_159_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_DRAW_PROPOSED_LOCAL_159_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_DRAW_PROPOSED_LOCAL_159() -> TXT_WOL_DRAW_PROPOSED_LOCAL_159_SyncCell<[c_char; 52]> {
    TXT_WOL_DRAW_PROPOSED_LOCAL_159_SyncCell(unsafe { 
        std::mem::transmute(*b"You have proposed that the game be declared a draw.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_DRAW_PROPOSED_LOCAL_159: std::sync::OnceLock<TXT_WOL_DRAW_PROPOSED_LOCAL_159_SyncCell<[c_char; 52]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_DRAW_PROPOSED_LOCAL_159_get() -> &'static [c_char; 52] {
    &TXT_WOL_DRAW_PROPOSED_LOCAL_159.get_or_init(|| unsafe { __static_init_TXT_WOL_DRAW_PROPOSED_LOCAL_159() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_DRAW_PROPOSED_OTHER_160_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_DRAW_PROPOSED_OTHER_160_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_DRAW_PROPOSED_OTHER_160_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_DRAW_PROPOSED_OTHER_160_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_DRAW_PROPOSED_OTHER_160() -> TXT_WOL_DRAW_PROPOSED_OTHER_160_SyncCell<[c_char; 50]> {
    TXT_WOL_DRAW_PROPOSED_OTHER_160_SyncCell(unsafe { 
        std::mem::transmute(*b"%s has proposed that the game be declared a draw.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_DRAW_PROPOSED_OTHER_160: std::sync::OnceLock<TXT_WOL_DRAW_PROPOSED_OTHER_160_SyncCell<[c_char; 50]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_DRAW_PROPOSED_OTHER_160_get() -> &'static [c_char; 50] {
    &TXT_WOL_DRAW_PROPOSED_OTHER_160.get_or_init(|| unsafe { __static_init_TXT_WOL_DRAW_PROPOSED_OTHER_160() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_DRAW_RETRACTED_LOCAL_161_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_DRAW_RETRACTED_LOCAL_161_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_DRAW_RETRACTED_LOCAL_161_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_DRAW_RETRACTED_LOCAL_161_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_DRAW_RETRACTED_LOCAL_161() -> TXT_WOL_DRAW_RETRACTED_LOCAL_161_SyncCell<[c_char; 41]> {
    TXT_WOL_DRAW_RETRACTED_LOCAL_161_SyncCell(unsafe { 
        std::mem::transmute(*b"You have retracted your offer of a draw.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_DRAW_RETRACTED_LOCAL_161: std::sync::OnceLock<TXT_WOL_DRAW_RETRACTED_LOCAL_161_SyncCell<[c_char; 41]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_DRAW_RETRACTED_LOCAL_161_get() -> &'static [c_char; 41] {
    &TXT_WOL_DRAW_RETRACTED_LOCAL_161.get_or_init(|| unsafe { __static_init_TXT_WOL_DRAW_RETRACTED_LOCAL_161() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_DRAW_RETRACTED_OTHER_162_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_DRAW_RETRACTED_OTHER_162_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_DRAW_RETRACTED_OTHER_162_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_DRAW_RETRACTED_OTHER_162_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_DRAW_RETRACTED_OTHER_162() -> TXT_WOL_DRAW_RETRACTED_OTHER_162_SyncCell<[c_char; 38]> {
    TXT_WOL_DRAW_RETRACTED_OTHER_162_SyncCell(unsafe { 
        std::mem::transmute(*b"%s has retracted the offer of a draw.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_DRAW_RETRACTED_OTHER_162: std::sync::OnceLock<TXT_WOL_DRAW_RETRACTED_OTHER_162_SyncCell<[c_char; 38]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_DRAW_RETRACTED_OTHER_162_get() -> &'static [c_char; 38] {
    &TXT_WOL_DRAW_RETRACTED_OTHER_162.get_or_init(|| unsafe { __static_init_TXT_WOL_DRAW_RETRACTED_OTHER_162() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_DRAW_163_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_DRAW_163_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_DRAW_163_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_DRAW_163_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_DRAW_163() -> TXT_WOL_DRAW_163_SyncCell<[c_char; 19]> {
    TXT_WOL_DRAW_163_SyncCell(unsafe {  std::mem::transmute(*b"The Game is a Draw\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_DRAW_163: std::sync::OnceLock<TXT_WOL_DRAW_163_SyncCell<[c_char; 19]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_DRAW_163_get() -> &'static [c_char; 19] {
    &TXT_WOL_DRAW_163.get_or_init(|| unsafe { __static_init_TXT_WOL_DRAW_163() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CANTLAUNCHBROWSER_164_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CANTLAUNCHBROWSER_164_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CANTLAUNCHBROWSER_164_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CANTLAUNCHBROWSER_164_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CANTLAUNCHBROWSER_164() -> TXT_WOL_CANTLAUNCHBROWSER_164_SyncCell<[c_char; 37]> {
    TXT_WOL_CANTLAUNCHBROWSER_164_SyncCell(unsafe { 
        std::mem::transmute(*b"Can\'t launch web browser to open %s!\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CANTLAUNCHBROWSER_164: std::sync::OnceLock<TXT_WOL_CANTLAUNCHBROWSER_164_SyncCell<[c_char; 37]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CANTLAUNCHBROWSER_164_get() -> &'static [c_char; 37] {
    &TXT_WOL_CANTLAUNCHBROWSER_164.get_or_init(|| unsafe { __static_init_TXT_WOL_CANTLAUNCHBROWSER_164() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CHANNELFULL_165_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CHANNELFULL_165_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CHANNELFULL_165_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CHANNELFULL_165_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CHANNELFULL_165() -> TXT_WOL_CHANNELFULL_165_SyncCell<[c_char; 32]> {
    TXT_WOL_CHANNELFULL_165_SyncCell(unsafe { 
        std::mem::transmute(*b"That chat/game channel is full.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CHANNELFULL_165: std::sync::OnceLock<TXT_WOL_CHANNELFULL_165_SyncCell<[c_char; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CHANNELFULL_165_get() -> &'static [c_char; 32] {
    &TXT_WOL_CHANNELFULL_165.get_or_init(|| unsafe { __static_init_TXT_WOL_CHANNELFULL_165() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CHANNELTYPE_TOP_166_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CHANNELTYPE_TOP_166_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CHANNELTYPE_TOP_166_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CHANNELTYPE_TOP_166_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CHANNELTYPE_TOP_166() -> TXT_WOL_CHANNELTYPE_TOP_166_SyncCell<[c_char; 38]> {
    TXT_WOL_CHANNELTYPE_TOP_166_SyncCell(unsafe { 
        std::mem::transmute(*b" Doubleclick to go to the top level. \0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CHANNELTYPE_TOP_166: std::sync::OnceLock<TXT_WOL_CHANNELTYPE_TOP_166_SyncCell<[c_char; 38]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CHANNELTYPE_TOP_166_get() -> &'static [c_char; 38] {
    &TXT_WOL_CHANNELTYPE_TOP_166.get_or_init(|| unsafe { __static_init_TXT_WOL_CHANNELTYPE_TOP_166() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CHANNELTYPE_OFFICIALCHAT_167_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CHANNELTYPE_OFFICIALCHAT_167_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CHANNELTYPE_OFFICIALCHAT_167_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CHANNELTYPE_OFFICIALCHAT_167_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CHANNELTYPE_OFFICIALCHAT_167() -> TXT_WOL_CHANNELTYPE_OFFICIALCHAT_167_SyncCell<[c_char; 57]> {
    TXT_WOL_CHANNELTYPE_OFFICIALCHAT_167_SyncCell(unsafe { 
        std::mem::transmute(*b" Doubleclick to go to the official chat channels level. \0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CHANNELTYPE_OFFICIALCHAT_167: std::sync::OnceLock<TXT_WOL_CHANNELTYPE_OFFICIALCHAT_167_SyncCell<[c_char; 57]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CHANNELTYPE_OFFICIALCHAT_167_get() -> &'static [c_char; 57] {
    &TXT_WOL_CHANNELTYPE_OFFICIALCHAT_167.get_or_init(|| unsafe { __static_init_TXT_WOL_CHANNELTYPE_OFFICIALCHAT_167() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CHANNELTYPE_USERCHAT_168_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CHANNELTYPE_USERCHAT_168_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CHANNELTYPE_USERCHAT_168_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CHANNELTYPE_USERCHAT_168_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CHANNELTYPE_USERCHAT_168() -> TXT_WOL_CHANNELTYPE_USERCHAT_168_SyncCell<[c_char; 53]> {
    TXT_WOL_CHANNELTYPE_USERCHAT_168_SyncCell(unsafe { 
        std::mem::transmute(*b" Doubleclick to go to the user chat channels level. \0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CHANNELTYPE_USERCHAT_168: std::sync::OnceLock<TXT_WOL_CHANNELTYPE_USERCHAT_168_SyncCell<[c_char; 53]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CHANNELTYPE_USERCHAT_168_get() -> &'static [c_char; 53] {
    &TXT_WOL_CHANNELTYPE_USERCHAT_168.get_or_init(|| unsafe { __static_init_TXT_WOL_CHANNELTYPE_USERCHAT_168() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CHANNELTYPE_GAMES_169_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CHANNELTYPE_GAMES_169_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CHANNELTYPE_GAMES_169_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CHANNELTYPE_GAMES_169_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CHANNELTYPE_GAMES_169() -> TXT_WOL_CHANNELTYPE_GAMES_169_SyncCell<[c_char; 48]> {
    TXT_WOL_CHANNELTYPE_GAMES_169_SyncCell(unsafe { 
        std::mem::transmute(*b" Doubleclick to go to the game channels level. \0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CHANNELTYPE_GAMES_169: std::sync::OnceLock<TXT_WOL_CHANNELTYPE_GAMES_169_SyncCell<[c_char; 48]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CHANNELTYPE_GAMES_169_get() -> &'static [c_char; 48] {
    &TXT_WOL_CHANNELTYPE_GAMES_169.get_or_init(|| unsafe { __static_init_TXT_WOL_CHANNELTYPE_GAMES_169() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CHANNELTYPE_LOADING_170_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CHANNELTYPE_LOADING_170_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CHANNELTYPE_LOADING_170_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CHANNELTYPE_LOADING_170_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CHANNELTYPE_LOADING_170() -> TXT_WOL_CHANNELTYPE_LOADING_170_SyncCell<[c_char; 52]> {
    TXT_WOL_CHANNELTYPE_LOADING_170_SyncCell(unsafe { 
        std::mem::transmute(*b" Loading list from Westwood Online, please wait... \0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CHANNELTYPE_LOADING_170: std::sync::OnceLock<TXT_WOL_CHANNELTYPE_LOADING_170_SyncCell<[c_char; 52]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CHANNELTYPE_LOADING_170_get() -> &'static [c_char; 52] {
    &TXT_WOL_CHANNELTYPE_LOADING_170.get_or_init(|| unsafe { __static_init_TXT_WOL_CHANNELTYPE_LOADING_170() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CHANNELTYPE_LOBBIES_171_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CHANNELTYPE_LOBBIES_171_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CHANNELTYPE_LOBBIES_171_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CHANNELTYPE_LOBBIES_171_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CHANNELTYPE_LOBBIES_171() -> TXT_WOL_CHANNELTYPE_LOBBIES_171_SyncCell<[c_char; 42]> {
    TXT_WOL_CHANNELTYPE_LOBBIES_171_SyncCell(unsafe { 
        std::mem::transmute(*b" Doubleclick to go to the lobbies level. \0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CHANNELTYPE_LOBBIES_171: std::sync::OnceLock<TXT_WOL_CHANNELTYPE_LOBBIES_171_SyncCell<[c_char; 42]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CHANNELTYPE_LOBBIES_171_get() -> &'static [c_char; 42] {
    &TXT_WOL_CHANNELTYPE_LOBBIES_171.get_or_init(|| unsafe { __static_init_TXT_WOL_CHANNELTYPE_LOBBIES_171() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_FINDINGLOBBY_172_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_FINDINGLOBBY_172_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_FINDINGLOBBY_172_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_FINDINGLOBBY_172_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_FINDINGLOBBY_172() -> TXT_WOL_FINDINGLOBBY_172_SyncCell<[c_char; 48]> {
    TXT_WOL_FINDINGLOBBY_172_SyncCell(unsafe { 
        std::mem::transmute(*b"Connected - finding available lobby to enter...\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_FINDINGLOBBY_172: std::sync::OnceLock<TXT_WOL_FINDINGLOBBY_172_SyncCell<[c_char; 48]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_FINDINGLOBBY_172_get() -> &'static [c_char; 48] {
    &TXT_WOL_FINDINGLOBBY_172.get_or_init(|| unsafe { __static_init_TXT_WOL_FINDINGLOBBY_172() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_PRIVATETOMULTIPLE_173_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_PRIVATETOMULTIPLE_173_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_PRIVATETOMULTIPLE_173_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_PRIVATETOMULTIPLE_173_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_PRIVATETOMULTIPLE_173() -> TXT_WOL_PRIVATETOMULTIPLE_173_SyncCell<[c_char; 29]> {
    TXT_WOL_PRIVATETOMULTIPLE_173_SyncCell(unsafe {  std::mem::transmute(*b"<Private to multiple users>:\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_PRIVATETOMULTIPLE_173: std::sync::OnceLock<TXT_WOL_PRIVATETOMULTIPLE_173_SyncCell<[c_char; 29]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_PRIVATETOMULTIPLE_173_get() -> &'static [c_char; 29] {
    &TXT_WOL_PRIVATETOMULTIPLE_173.get_or_init(|| unsafe { __static_init_TXT_WOL_PRIVATETOMULTIPLE_173() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_PRIVATETO_174_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_PRIVATETO_174_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_PRIVATETO_174_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_PRIVATETO_174_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_PRIVATETO_174() -> TXT_WOL_PRIVATETO_174_SyncCell<[c_char; 11]> {
    TXT_WOL_PRIVATETO_174_SyncCell(unsafe {  std::mem::transmute(*b"Private to\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_PRIVATETO_174: std::sync::OnceLock<TXT_WOL_PRIVATETO_174_SyncCell<[c_char; 11]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_PRIVATETO_174_get() -> &'static [c_char; 11] {
    &TXT_WOL_PRIVATETO_174.get_or_init(|| unsafe { __static_init_TXT_WOL_PRIVATETO_174() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CS_MISSIONS_175_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CS_MISSIONS_175_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CS_MISSIONS_175_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CS_MISSIONS_175_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CS_MISSIONS_175() -> TXT_WOL_CS_MISSIONS_175_SyncCell<[c_char; 23]> {
    TXT_WOL_CS_MISSIONS_175_SyncCell(unsafe {  std::mem::transmute(*b"Counterstrike Missions\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CS_MISSIONS_175: std::sync::OnceLock<TXT_WOL_CS_MISSIONS_175_SyncCell<[c_char; 23]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CS_MISSIONS_175_get() -> &'static [c_char; 23] {
    &TXT_WOL_CS_MISSIONS_175.get_or_init(|| unsafe { __static_init_TXT_WOL_CS_MISSIONS_175() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_AM_MISSIONS_176_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_AM_MISSIONS_176_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_AM_MISSIONS_176_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_AM_MISSIONS_176_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_AM_MISSIONS_176() -> TXT_WOL_AM_MISSIONS_176_SyncCell<[c_char; 19]> {
    TXT_WOL_AM_MISSIONS_176_SyncCell(unsafe {  std::mem::transmute(*b"Aftermath Missions\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_AM_MISSIONS_176: std::sync::OnceLock<TXT_WOL_AM_MISSIONS_176_SyncCell<[c_char; 19]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_AM_MISSIONS_176_get() -> &'static [c_char; 19] {
    &TXT_WOL_AM_MISSIONS_176.get_or_init(|| unsafe { __static_init_TXT_WOL_AM_MISSIONS_176() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CANTSQUELCHSELF_177_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CANTSQUELCHSELF_177_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CANTSQUELCHSELF_177_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CANTSQUELCHSELF_177_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CANTSQUELCHSELF_177() -> TXT_WOL_CANTSQUELCHSELF_177_SyncCell<[c_char; 49]> {
    TXT_WOL_CANTSQUELCHSELF_177_SyncCell(unsafe { 
        std::mem::transmute(*b"You cannot disable viewing of your own messages!\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CANTSQUELCHSELF_177: std::sync::OnceLock<TXT_WOL_CANTSQUELCHSELF_177_SyncCell<[c_char; 49]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CANTSQUELCHSELF_177_get() -> &'static [c_char; 49] {
    &TXT_WOL_CANTSQUELCHSELF_177.get_or_init(|| unsafe { __static_init_TXT_WOL_CANTSQUELCHSELF_177() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_OPTTITLE_101_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_OPTTITLE_101_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_OPTTITLE_101_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_OPTTITLE_101_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_OPTTITLE_101() -> TXT_WOL_OPTTITLE_101_SyncCell<[c_char; 24]> {
    TXT_WOL_OPTTITLE_101_SyncCell(unsafe {  std::mem::transmute(*b"Westwood Online Options\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_OPTTITLE_101: std::sync::OnceLock<TXT_WOL_OPTTITLE_101_SyncCell<[c_char; 24]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_OPTTITLE_101_get() -> &'static [c_char; 24] {
    &TXT_WOL_OPTTITLE_101.get_or_init(|| unsafe { __static_init_TXT_WOL_OPTTITLE_101() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_SLOWUNITBUILD_178_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_SLOWUNITBUILD_178_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_SLOWUNITBUILD_178_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_SLOWUNITBUILD_178_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_SLOWUNITBUILD_178() -> TXT_WOL_SLOWUNITBUILD_178_SyncCell<[c_char; 16]> {
    TXT_WOL_SLOWUNITBUILD_178_SyncCell(unsafe {  std::mem::transmute(*b"Slow Unit Build\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_SLOWUNITBUILD_178: std::sync::OnceLock<TXT_WOL_SLOWUNITBUILD_178_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_SLOWUNITBUILD_178_get() -> &'static [c_char; 16] {
    &TXT_WOL_SLOWUNITBUILD_178.get_or_init(|| unsafe { __static_init_TXT_WOL_SLOWUNITBUILD_178() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_THEGAMEHOST_179_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_THEGAMEHOST_179_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_THEGAMEHOST_179_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_THEGAMEHOST_179_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_THEGAMEHOST_179() -> TXT_WOL_THEGAMEHOST_179_SyncCell<[c_char; 14]> {
    TXT_WOL_THEGAMEHOST_179_SyncCell(unsafe {  std::mem::transmute(*b"The game host\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_THEGAMEHOST_179: std::sync::OnceLock<TXT_WOL_THEGAMEHOST_179_SyncCell<[c_char; 14]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_THEGAMEHOST_179_get() -> &'static [c_char; 14] {
    &TXT_WOL_THEGAMEHOST_179.get_or_init(|| unsafe { __static_init_TXT_WOL_THEGAMEHOST_179() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_RANKRA_180_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_RANKRA_180_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_RANKRA_180_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_RANKRA_180_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_RANKRA_180() -> TXT_WOL_TTIP_RANKRA_180_SyncCell<[c_char; 33]> {
    TXT_WOL_TTIP_RANKRA_180_SyncCell(unsafe { 
        std::mem::transmute(*b" Show Red Alert ladder rankings \0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_RANKRA_180: std::sync::OnceLock<TXT_WOL_TTIP_RANKRA_180_SyncCell<[c_char; 33]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_RANKRA_180_get() -> &'static [c_char; 33] {
    &TXT_WOL_TTIP_RANKRA_180.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_RANKRA_180() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_TTIP_RANKAM_181_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_TTIP_RANKAM_181_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_TTIP_RANKAM_181_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_TTIP_RANKAM_181_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_TTIP_RANKAM_181() -> TXT_WOL_TTIP_RANKAM_181_SyncCell<[c_char; 33]> {
    TXT_WOL_TTIP_RANKAM_181_SyncCell(unsafe { 
        std::mem::transmute(*b" Show Aftermath ladder rankings \0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_TTIP_RANKAM_181: std::sync::OnceLock<TXT_WOL_TTIP_RANKAM_181_SyncCell<[c_char; 33]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_TTIP_RANKAM_181_get() -> &'static [c_char; 33] {
    &TXT_WOL_TTIP_RANKAM_181.get_or_init(|| unsafe { __static_init_TXT_WOL_TTIP_RANKAM_181() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_OPTRANKAM_182_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_OPTRANKAM_182_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_OPTRANKAM_182_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_OPTRANKAM_182_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_OPTRANKAM_182() -> TXT_WOL_OPTRANKAM_182_SyncCell<[c_char; 47]> {
    TXT_WOL_OPTRANKAM_182_SyncCell(unsafe { 
        std::mem::transmute(*b"Show Aftermath rankings (instead of Red Alert)\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_OPTRANKAM_182: std::sync::OnceLock<TXT_WOL_OPTRANKAM_182_SyncCell<[c_char; 47]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_OPTRANKAM_182_get() -> &'static [c_char; 47] {
    &TXT_WOL_OPTRANKAM_182.get_or_init(|| unsafe { __static_init_TXT_WOL_OPTRANKAM_182() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_CANCELMEANSFORFEIT_183_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_CANCELMEANSFORFEIT_183_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_CANCELMEANSFORFEIT_183_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_CANCELMEANSFORFEIT_183_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_CANCELMEANSFORFEIT_183() -> TXT_WOL_CANCELMEANSFORFEIT_183_SyncCell<[c_char; 24]> {
    TXT_WOL_CANCELMEANSFORFEIT_183_SyncCell(unsafe {  std::mem::transmute(*b" (AND FORFEIT THE GAME)\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_CANCELMEANSFORFEIT_183: std::sync::OnceLock<TXT_WOL_CANCELMEANSFORFEIT_183_SyncCell<[c_char; 24]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_CANCELMEANSFORFEIT_183_get() -> &'static [c_char; 24] {
    &TXT_WOL_CANCELMEANSFORFEIT_183.get_or_init(|| unsafe { __static_init_TXT_WOL_CANCELMEANSFORFEIT_183() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_DLLERROR_GETIE3_184_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_DLLERROR_GETIE3_184_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_DLLERROR_GETIE3_184_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_DLLERROR_GETIE3_184_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_DLLERROR_GETIE3_184() -> TXT_WOL_DLLERROR_GETIE3_184_SyncCell<[c_char; 115]> {
    TXT_WOL_DLLERROR_GETIE3_184_SyncCell(unsafe { 
        std::mem::transmute(*b"Your version of Windows is out of date. Please upgrade to Windows SP1, or install Internet Explorer 3.0 or higher.\0")
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_DLLERROR_GETIE3_184: std::sync::OnceLock<TXT_WOL_DLLERROR_GETIE3_184_SyncCell<[c_char; 115]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_DLLERROR_GETIE3_184_get() -> &'static [c_char; 115] {
    &TXT_WOL_DLLERROR_GETIE3_184.get_or_init(|| unsafe { __static_init_TXT_WOL_DLLERROR_GETIE3_184() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_DLLERROR_CALLUS_185_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_DLLERROR_CALLUS_185_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_DLLERROR_CALLUS_185_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_DLLERROR_CALLUS_185_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_DLLERROR_CALLUS_185() -> TXT_WOL_DLLERROR_CALLUS_185_SyncCell<[c_char; 77]> {
    TXT_WOL_DLLERROR_CALLUS_185_SyncCell(unsafe { 
        std::mem::transmute(
            *b"An unexpected error has occurred. Please contact Westwood technical support.\0",
        )
    
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_DLLERROR_CALLUS_185: std::sync::OnceLock<TXT_WOL_DLLERROR_CALLUS_185_SyncCell<[c_char; 77]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_DLLERROR_CALLUS_185_get() -> &'static [c_char; 77] {
    &TXT_WOL_DLLERROR_CALLUS_185.get_or_init(|| unsafe { __static_init_TXT_WOL_DLLERROR_CALLUS_185() }).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TXT_WOL_PRIVATE_186_SyncCell<T>(T);
impl<T> std::ops::Deref for TXT_WOL_PRIVATE_186_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TXT_WOL_PRIVATE_186_SyncCell<T> {}
unsafe impl<T> Send for TXT_WOL_PRIVATE_186_SyncCell<T> {}

unsafe fn __static_init_TXT_WOL_PRIVATE_186() -> TXT_WOL_PRIVATE_186_SyncCell<[c_char; 10]> {
    TXT_WOL_PRIVATE_186_SyncCell(unsafe {  std::mem::transmute(*b"<private>\0") 
    })
}

/// The static, initialised exactly once.
pub static TXT_WOL_PRIVATE_186: std::sync::OnceLock<TXT_WOL_PRIVATE_186_SyncCell<[c_char; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TXT_WOL_PRIVATE_186_get() -> &'static [c_char; 10] {
    &TXT_WOL_PRIVATE_186.get_or_init(|| unsafe { __static_init_TXT_WOL_PRIVATE_186() }).0
}

