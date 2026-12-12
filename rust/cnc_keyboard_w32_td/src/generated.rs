use std::ffi::{c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type WWKey_Type = u32;
pub const WWKey_Type_WWKEY_SHIFT_BIT: WWKey_Type = 256;
pub const WWKey_Type_WWKEY_CTRL_BIT: WWKey_Type = 512;
pub const WWKey_Type_WWKEY_ALT_BIT: WWKey_Type = 1024;
pub const WWKey_Type_WWKEY_RLS_BIT: WWKey_Type = 2048;
pub const WWKey_Type_WWKEY_VK_BIT: WWKey_Type = 4096;
pub const WWKey_Type_WWKEY_DBL_BIT: WWKey_Type = 8192;
pub const WWKey_Type_WWKEY_BTN_BIT: WWKey_Type = 32768;
pub type anon_0 = u32;
pub const anon_0_KA_NONE: anon_0 = 0;
pub const anon_0_KA_0: anon_0 = 48;
pub const anon_0_KN_NONE: anon_0 = 0;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WWKeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
    pub VKRemap: [u8; 256],
    AsciiRemap: [u8; 2048],
    Buffer: [u16; 256],
    ToggleKeys: [u8; 256],
    Head: i32,
    Tail: i32,
    MState: i32,
    Conditional: i32,
    CurrentCursor: *mut c_void,
}
impl Default for WWKeyboardClass {
    fn default() -> Self {
        unsafe {
            WWKeyboardClass {
                MouseQX: 0_i32,
                MouseQY: 0_i32,
                VKRemap: [0_u8; 256],
                AsciiRemap: [0_u8; 2048],
                Buffer: [0_u16; 256],
                ToggleKeys: [0_u8; 256],
                Head: 0_i32,
                Tail: 0_i32,
                MState: 0_i32,
                Conditional: 0_i32,
                CurrentCursor: std::ptr::null_mut(),
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KeyState_2_SyncCell<T>(T);
impl<T> std::ops::Deref for KeyState_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KeyState_2_SyncCell<T> {}
unsafe impl<T> Send for KeyState_2_SyncCell<T> {}

unsafe fn __static_init_KeyState_2() -> KeyState_2_SyncCell<[i16; 256]> {
    KeyState_2_SyncCell(unsafe {  [0_i16; 256]
    })
}

/// The static, initialised exactly once.
pub static KeyState_2: std::sync::OnceLock<KeyState_2_SyncCell<[i16; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KeyState_2_get() -> &'static [i16; 256] {
    &KeyState_2.get_or_init(|| unsafe { __static_init_KeyState_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KeyState_2_get_mut() -> &'static mut [i16; 256] {
    let cell = KeyState_2.get_or_init(|| unsafe { __static_init_KeyState_2() });
    &mut (*(cell as *const KeyState_2_SyncCell<[i16; 256]> as *mut KeyState_2_SyncCell<[i16; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AsyncKeyState_3_SyncCell<T>(T);
impl<T> std::ops::Deref for AsyncKeyState_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AsyncKeyState_3_SyncCell<T> {}
unsafe impl<T> Send for AsyncKeyState_3_SyncCell<T> {}

unsafe fn __static_init_AsyncKeyState_3() -> AsyncKeyState_3_SyncCell<[i16; 256]> {
    AsyncKeyState_3_SyncCell(unsafe {  [0_i16; 256]
    })
}

/// The static, initialised exactly once.
pub static AsyncKeyState_3: std::sync::OnceLock<AsyncKeyState_3_SyncCell<[i16; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AsyncKeyState_3_get() -> &'static [i16; 256] {
    &AsyncKeyState_3.get_or_init(|| unsafe { __static_init_AsyncKeyState_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AsyncKeyState_3_get_mut() -> &'static mut [i16; 256] {
    let cell = AsyncKeyState_3.get_or_init(|| unsafe { __static_init_AsyncKeyState_3() });
    &mut (*(cell as *const AsyncKeyState_3_SyncCell<[i16; 256]> as *mut AsyncKeyState_3_SyncCell<[i16; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PeekCount_4_SyncCell<T>(T);
impl<T> std::ops::Deref for PeekCount_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PeekCount_4_SyncCell<T> {}
unsafe impl<T> Send for PeekCount_4_SyncCell<T> {}

unsafe fn __static_init_PeekCount_4() -> PeekCount_4_SyncCell<i32> {
    PeekCount_4_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PeekCount_4: std::sync::OnceLock<PeekCount_4_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PeekCount_4_get() -> &'static i32 {
    &PeekCount_4.get_or_init(|| unsafe { __static_init_PeekCount_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PeekCount_4_get_mut() -> &'static mut i32 {
    let cell = PeekCount_4.get_or_init(|| unsafe { __static_init_PeekCount_4() });
    &mut (*(cell as *const PeekCount_4_SyncCell<i32> as *mut PeekCount_4_SyncCell<i32>)).0
}
pub unsafe fn VkKeyScan(mut ch: i32) -> i16 {
    if ((ch) < (0)) || ((ch) > (255)) {
        return ((0) as i16);
    }
    return (ch as i16);
}
pub unsafe fn GetKeyState(mut vKey: i32) -> i16 {
    if ((vKey) < (0)) || ((vKey) > (255)) {
        return ((0) as i16);
    }
    return ((*KeyState_2_get_mut())[(vKey) as usize]);
}
pub unsafe fn GetAsyncKeyState(mut vKey: i32) -> i16 {
    if ((vKey) < (0)) || ((vKey) > (255)) {
        return ((0) as i16);
    }
    return ((*AsyncKeyState_3_get_mut())[(vKey) as usize]);
}
pub unsafe fn PeekMessage(
    mut lpMsg: *mut tagMSG,
    mut hWnd: *mut c_void,
    mut wMsgFilterMin: u32,
    mut wMsgFilterMax: u32,
    mut wRemoveMsg: u32,
) -> i32 {
    (*PeekCount_4_get_mut()).postfix_inc();
    return (0);
}
pub unsafe fn GetMessage(
    mut lpMsg: *mut tagMSG,
    mut hWnd: *mut c_void,
    mut wMsgFilterMin: u32,
    mut wMsgFilterMax: u32,
) -> i32 {
    return (0);
}
pub unsafe fn TranslateMessage(mut lpMsg: *const tagMSG) -> i64 {
    return ((0) as i64);
}
pub unsafe fn DispatchMessage(mut lpMsg: *const tagMSG) -> i64 {
    return ((0) as i64);
}
pub unsafe fn CNC_KEYBOARD_W32_TD_Reset() {
    {
        let mut byte_0 = ((*KeyState_2_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[i16; 256]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*KeyState_2_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*AsyncKeyState_3_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[i16; 256]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*AsyncKeyState_3_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (*PeekCount_4_get_mut()) = 0;
}
pub unsafe fn CNC_KEYBOARD_W32_TD_SetKeyState(mut vk: i32, mut value: i16) {
    if ((vk) >= (0)) && ((vk) <= (255)) {
        (*KeyState_2_get_mut())[(vk) as usize] = value;
    }
}
pub unsafe fn CNC_KEYBOARD_W32_TD_GetKeyState(mut vk: i32) -> i16 {
    if ((vk) < (0)) || ((vk) > (255)) {
        return ((0) as i16);
    }
    return ((*KeyState_2_get_mut())[(vk) as usize]);
}
pub unsafe fn CNC_KEYBOARD_W32_TD_SetAsyncKeyState(mut vk: i32, mut value: i16) {
    if ((vk) >= (0)) && ((vk) <= (255)) {
        (*AsyncKeyState_3_get_mut())[(vk) as usize] = value;
    }
}
pub unsafe fn CNC_KEYBOARD_W32_TD_GetAsyncKeyState(mut vk: i32) -> i16 {
    if ((vk) < (0)) || ((vk) > (255)) {
        return ((0) as i16);
    }
    return ((*AsyncKeyState_3_get_mut())[(vk) as usize]);
}
pub unsafe fn CNC_KEYBOARD_W32_TD_PeekCount() -> i32 {
    return (*PeekCount_4_get_mut());
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _Kbd_1_SyncCell<T>(T);
impl<T> std::ops::Deref for _Kbd_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _Kbd_1_SyncCell<T> {}
unsafe impl<T> Send for _Kbd_1_SyncCell<T> {}

unsafe fn __static_init__Kbd_1() -> _Kbd_1_SyncCell<*mut WWKeyboardClass> {
    _Kbd_1_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static _Kbd_1: std::sync::OnceLock<_Kbd_1_SyncCell<*mut WWKeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _Kbd_1_get() -> &'static *mut WWKeyboardClass {
    &_Kbd_1.get_or_init(|| unsafe { __static_init__Kbd_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _Kbd_1_get_mut() -> &'static mut *mut WWKeyboardClass {
    let cell = _Kbd_1.get_or_init(|| unsafe { __static_init__Kbd_1() });
    &mut (*(cell as *const _Kbd_1_SyncCell<*mut WWKeyboardClass> as *mut _Kbd_1_SyncCell<*mut WWKeyboardClass>)).0
}
impl WWKeyboardClass {
unsafe fn Buff_Get(this: *mut Self) -> i32 {
        'loop_: while !((unsafe { WWKeyboardClass::Check(this) }) != 0) {}
        let mut temp: i32 = ((*this).Buffer[((*this).Head) as usize] as i32);
        let mut newhead: i32 = (*this).Head;
        if ((unsafe { WWKeyboardClass::Is_Mouse_Key(this, temp) }) != 0) {
            (*this).MouseQX = ((*this).Buffer[((((*this).Head) + (1)) & (255)) as usize] as i32);
            (*this).MouseQY = ((*this).Buffer[((((*this).Head) + (2)) & (255)) as usize] as i32);
            newhead += 3;
        } else {
            newhead += 1;
        }
        newhead &= 255;
        (*this).Head = newhead;
        return (temp);
    }
pub unsafe fn Is_Mouse_Key(this: *mut Self, mut key: i32) -> i32 {
        key &= 255;
        return (((((key) == (1)) || ((key) == (4))) || ((key) == (2))) as i32);
    }
pub unsafe fn Check(this: *mut Self) -> i32 {
        (unsafe { Message_Loop() });
        let mut temp: u16 = 0_u16;
        if (((*this).Head) == ((*this).Tail)) {
            return (0);
        }
        temp = (*this).Buffer[((*this).Head) as usize];
        return ((temp) as i32);
    }
pub unsafe fn Get(this: *mut Self) -> i32 {
        let mut temp: i32 = 0_i32;
        let mut bits: i32 = 0_i32;
        'loop_: while !((unsafe { WWKeyboardClass::Check(this) }) != 0) {}
        temp = (unsafe { WWKeyboardClass::Buff_Get(this) });
        bits = ((temp) & (65280));
        if !(((bits) & (WWKey_Type_WWKEY_VK_BIT as i32)) != 0) {
            temp = (((*this).AsciiRemap[((temp) & (511)) as usize] as i32) | (bits));
        }
        return (temp);
    }
pub unsafe fn Put(this: *mut Self, mut key: i32) -> i32 {
        let mut temp: i32 = ((((*this).Tail) + (1)) & (255));
        if ((temp) != ((*this).Head)) {
            (*this).Buffer[((*this).Tail) as usize] = ((key as i16) as u16);
            (*this).Tail = temp;
            return (1);
        }
        return (0);
    }
pub unsafe fn Put_Key_Message(
        this: *mut Self,
        mut vk_key: u32,
        mut release: i32,
        mut dbl: i32,
    ) -> i32 {
        let mut bits: i32 = 0;
        if (((vk_key) != (1_u32)) && ((vk_key) != (4_u32))) && ((vk_key) != (2_u32)) {
            let mut shift: i32 =
                (((((unsafe { GetKeyState(16) }) as i32) & (65280)) != (0)) as i32);
            let mut ctrl: i32 =
                (((((unsafe { GetKeyState(17) }) as i32) & (65280)) != (0)) as i32);
            let mut alt: i32 =
                (((((unsafe { GetKeyState(18) }) as i32) & (65280)) != (0)) as i32);
            let mut caps: i32 = ((((((unsafe { GetKeyState(20) }) as i32) & (255)) != (0))
                && (((*this).ToggleKeys[(vk_key) as usize] as i32) == (1)))
                as i32);
            let mut nums: i32 = ((((((unsafe { GetKeyState(144) }) as i32) & (255)) != (0))
                && (((*this).ToggleKeys[(vk_key) as usize] as i32) == (2)))
                as i32);
            if ((shift != 0) || (caps != 0)) || (nums != 0) {
                bits |= (WWKey_Type_WWKEY_SHIFT_BIT as i32);
            }
            if (ctrl != 0) {
                bits |= (WWKey_Type_WWKEY_CTRL_BIT as i32);
            }
            if (alt != 0) {
                bits |= (WWKey_Type_WWKEY_ALT_BIT as i32);
            }
        }
        if !((*this).AsciiRemap[((vk_key) | (bits as u32)) as usize] != 0) {
            bits |= (WWKey_Type_WWKEY_VK_BIT as i32);
        }
        if (release != 0) {
            bits |= (WWKey_Type_WWKEY_RLS_BIT as i32);
        }
        if (dbl != 0) {
            bits |= (WWKey_Type_WWKEY_DBL_BIT as i32);
        }
        return (unsafe { WWKeyboardClass::Put(this, (((vk_key) | (bits as u32)) as i32)) });
    }
pub unsafe fn Clear(this: *mut Self) {
        (*this).Head = (*this).Tail;
    }
pub unsafe fn To_ASCII(this: *mut Self, mut key: i32) -> i32 {
        if (key != 0) && (WWKey_Type_WWKEY_RLS_BIT != 0) {
            return ((anon_0_KN_NONE) as i32);
        }
        return (key);
    }
pub unsafe fn Down(this: *mut Self, mut key: i32) -> i32 {
        return ((unsafe { GetAsyncKeyState(((key) & (255))) }) as i32);
    }
pub unsafe fn Split(
        this: *mut Self,
        mut key: *mut i32,
        shift: *mut i32,
        ctrl: *mut i32,
        alt: *mut i32,
        rls: *mut i32,
        dbl: *mut i32,
    ) {
        (*shift) = ((((*key) & (WWKey_Type_WWKEY_SHIFT_BIT as i32)) != (0)) as i32);
        (*ctrl) = ((((*key) & (WWKey_Type_WWKEY_CTRL_BIT as i32)) != (0)) as i32);
        (*alt) = ((((*key) & (WWKey_Type_WWKEY_ALT_BIT as i32)) != (0)) as i32);
        (*rls) = ((((*key) & (WWKey_Type_WWKEY_RLS_BIT as i32)) != (0)) as i32);
        (*dbl) = ((((*key) & (WWKey_Type_WWKEY_DBL_BIT as i32)) != (0)) as i32);
        (*key) = ((*key) & (255));
    }
pub unsafe fn Message_Handler(
        this: *mut Self,
        mut _a0: *mut c_void,
        mut message: u32,
        mut wParam: u32,
        mut lParam: i64,
    ) {
        return;
    }
}

pub unsafe fn Message_Loop() {
    let mut msg: tagMSG = unsafe { std::mem::zeroed::<tagMSG>() };
    'loop_: while ((unsafe {
        PeekMessage(
            (&mut msg as *mut tagMSG),
            std::ptr::null_mut(),
            0_u32,
            0_u32,
            0_u32,
        )
    }) != 0)
    {
        if !((unsafe {
            GetMessage(
                (&mut msg as *mut tagMSG),
                std::ptr::null_mut(),
                0_u32,
                0_u32,
            )
        }) != 0)
        {
            return;
        }
        (unsafe { TranslateMessage((&mut msg as *mut tagMSG).cast_const()) });
        (unsafe { DispatchMessage((&mut msg as *mut tagMSG).cast_const()) });
    }
}
pub unsafe fn Check_Key() -> i32 {
    if !(!(*_Kbd_1_get_mut()).is_null()) {
        return ((anon_0_KA_NONE) as i32);
    }
    return ((unsafe {
        WWKeyboardClass::Check(&raw mut (*(*_Kbd_1_get_mut())))
    }) & (!(WWKey_Type_WWKEY_SHIFT_BIT as i32)));
}
pub unsafe fn Clear_KeyBuffer() {
    if !(!(*_Kbd_1_get_mut()).is_null()) {
        return;
    }
    (unsafe {
        WWKeyboardClass::Clear(&raw mut (*(*_Kbd_1_get_mut())))
    });
}
pub unsafe fn Check_Key_Num() -> i32 {
    if !(!(*_Kbd_1_get_mut()).is_null()) {
        return ((anon_0_KN_NONE) as i32);
    }
    let mut key: i32 = (unsafe {
        WWKeyboardClass::Check(&raw mut (*(*_Kbd_1_get_mut())))
    });
    let mut flags: i32 = ((key) & (65280));
    key = ((key) & (255));
    if ((unsafe { cnc_isupper(key) }) != 0) {
        key = (unsafe { cnc_tolower(key) });
        if !(((flags) & (WWKey_Type_WWKEY_VK_BIT as i32)) != 0) {
            flags |= (WWKey_Type_WWKEY_SHIFT_BIT as i32);
        }
    }
    return ((key) | (flags));
}
pub unsafe fn Get_Key_Num() -> i32 {
    if !(!(*_Kbd_1_get_mut()).is_null()) {
        return ((anon_0_KN_NONE) as i32);
    }
    let mut key: i32 = (unsafe {
        WWKeyboardClass::Get(&raw mut (*(*_Kbd_1_get_mut())))
    });
    let mut flags: i32 = ((key) & (65280));
    key = ((key) & (255));
    if ((unsafe { cnc_isupper(key) }) != 0) {
        key = (unsafe { cnc_tolower(key) });
        if !(((flags) & (WWKey_Type_WWKEY_VK_BIT as i32)) != 0) {
            flags |= (WWKey_Type_WWKEY_SHIFT_BIT as i32);
        }
    }
    return ((key) | (flags));
}
pub unsafe fn KN_To_KA(mut key: i32) -> i32 {
    if (((key) & (WWKey_Type_WWKEY_RLS_BIT as i32)) != 0) {
        return ((anon_0_KA_NONE) as i32);
    }
    if !(((key) & (WWKey_Type_WWKEY_VK_BIT as i32)) != 0) {
        let mut flags: i32 = ((key) & (65280));
        key = ((key) & (255));
        if (((flags) & (WWKey_Type_WWKEY_SHIFT_BIT as i32)) != 0) {
            key = if (0..=255).contains(&key) {
                (key as u8).to_ascii_uppercase() as i32
            } else {
                key
            };
            flags &= !(WWKey_Type_WWKEY_SHIFT_BIT as i32);
        }
    } else {
        if (((key) & (255)) >= (96)) && (((key) & (255)) <= (105)) {
            key = ((((key) & (255)) - (96)) + (anon_0_KA_0 as i32));
        }
    }
    return (key);
}
pub unsafe fn KN_To_VK(mut key: i32) -> i32 {
    if !(!(*_Kbd_1_get_mut()).is_null()) {
        return ((anon_0_KN_NONE) as i32);
    }
    if (((key) & (WWKey_Type_WWKEY_RLS_BIT as i32)) != 0) {
        return (0);
    }
    let mut flags: i32 = ((key) & (65280));
    if !(((flags) & (WWKey_Type_WWKEY_VK_BIT as i32)) != 0) {
        key = (((*(*_Kbd_1_get_mut())).VKRemap
            [((key) & (255)) as usize] as i32)
            | (flags));
    }
    key &= !(WWKey_Type_WWKEY_VK_BIT as i32);
    return (key);
}
pub unsafe fn Key_Down(mut key: i32) -> i32 {
    if !(!(*_Kbd_1_get_mut()).is_null()) {
        return (0);
    }
    return (unsafe {
        WWKeyboardClass::Down(
            &raw mut (*(*_Kbd_1_get_mut())),
            key,
        )
    });
}
pub unsafe fn Get_Key() -> i32 {
    let mut retval: i32 = 0_i32;
    if !(!(*_Kbd_1_get_mut()).is_null()) {
        return ((anon_0_KN_NONE) as i32);
    }
    retval = ((unsafe {
        WWKeyboardClass::Get(&raw mut (*(*_Kbd_1_get_mut())))
    }) & (!(WWKey_Type_WWKEY_SHIFT_BIT as i32)));
    if (((retval) & (WWKey_Type_WWKEY_RLS_BIT as i32)) != 0) {
        retval = (anon_0_KN_NONE as i32);
    }
    return (retval);
}
pub unsafe fn __cpp2rust_init_globals() {
    *KeyState_2_get();
    *AsyncKeyState_3_get();
    *PeekCount_4_get();
    *_Kbd_1_get();
}

// `windows.h`'s `MSG`, as `cpp/win32shim/windows.h` declares it (the shipped
// source never reads its fields; PeekMessage always reports no message).
pub type tagMSG = MSG;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MSG {
    pub hwnd: *mut c_void,
    pub message: u32,
    pub wParam: u32,
    pub lParam: i64,
    pub time: u32,
    pub pt: POINT,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}
pub unsafe fn cnc_isprint(c: i32) -> i32 { ((c >= 0x20) && (c <= 0x7e)) as i32 }
pub unsafe fn cnc_isalpha(c: i32) -> i32 {
    (((c >= 65) && (c <= 90)) || ((c >= 97) && (c <= 122))) as i32
}
pub unsafe fn cnc_isupper(c: i32) -> i32 { ((c >= 65) && (c <= 90)) as i32 }
pub unsafe fn cnc_tolower(c: i32) -> i32 {
    if (c >= 65) && (c <= 90) { c + 32 } else { c }
}
impl WWKeyboardClass {
    pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).MouseQX).write(0_i32);
        (&raw mut (*this).MouseQY).write(0_i32);
        (&raw mut (*this).VKRemap).write([0_u8; 256]);
        (&raw mut (*this).AsciiRemap).write([0_u8; 2048]);
        (&raw mut (*this).Buffer).write([0_u16; 256]);
        (&raw mut (*this).ToggleKeys).write([0_u8; 256]);
        (&raw mut (*this).Head).write(0_i32);
        (&raw mut (*this).Tail).write(0_i32);
        (&raw mut (*this).MState).write(0_i32);
        (&raw mut (*this).Conditional).write(0_i32);
        (&raw mut (*this).CurrentCursor).write(std::ptr::null_mut());
        *_Kbd_1_get_mut() = this;
        let mut lp: i16 = 31_i16;
        while (lp as i32) < 255 {
            if (unsafe { cnc_isprint(lp as i32) }) != 0 {
                let vk_key: i32 = (unsafe { VkKeyScan((lp as u8) as i32) }) as i32;
                if (vk_key > 0) && (vk_key < 2048) {
                    (*this).AsciiRemap[vk_key as usize] = lp as u8;
                    (*this).VKRemap[lp as usize] = ((vk_key) & (255)) as u8;
                }
            }
            lp += 1;
        }
        lp = 0_i16;
        while (lp as i32) < 255 {
            if ((unsafe { cnc_isalpha(lp as i32) }) != 0)
                && ((unsafe { cnc_isupper(lp as i32) }) != 0)
            {
                (*this).ToggleKeys[lp as usize] = 1_u8;
            }
            if ((lp as i32) >= (96)) && ((lp as i32) <= (111)) {
                (*this).ToggleKeys[lp as usize] = 2_u8;
            }
            lp += 1;
        }
        (*this).Head = 0_i32;
        (*this).Tail = 0_i32;
        (*this).MouseQX = 0;
        (*this).MouseQY = 0;
        (*this).MState = 0;
        (*this).Conditional = 0;
        (*this).CurrentCursor = std::ptr::null_mut();
    }
}
