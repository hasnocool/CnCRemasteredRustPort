extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
    CurrentCursor: *mut ::libc::c_void,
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
pub static mut KeyState_2: std::cell::LazyCell<[i16; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16; 256] });
pub static mut AsyncKeyState_3: std::cell::LazyCell<[i16; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16; 256] });
pub static mut PeekCount_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn VkKeyScan_5(mut ch: i32) -> i16 {
    if ((ch) < (0)) || ((ch) > (255)) {
        return ((0) as i16);
    }
    return (ch as i16);
}
pub unsafe fn GetKeyState_6(mut vKey: i32) -> i16 {
    if ((vKey) < (0)) || ((vKey) > (255)) {
        return ((0) as i16);
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut KeyState_2))[(vKey) as usize]);
}
pub unsafe fn GetAsyncKeyState_7(mut vKey: i32) -> i16 {
    if ((vKey) < (0)) || ((vKey) > (255)) {
        return ((0) as i16);
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut AsyncKeyState_3))[(vKey) as usize]);
}
pub unsafe fn PeekMessage_8(
    mut lpMsg: *mut tagMSG,
    mut hWnd: *mut ::libc::c_void,
    mut wMsgFilterMin: u32,
    mut wMsgFilterMax: u32,
    mut wRemoveMsg: u32,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PeekCount_4)).postfix_inc();
    return (0);
}
pub unsafe fn GetMessage_9(
    mut lpMsg: *mut tagMSG,
    mut hWnd: *mut ::libc::c_void,
    mut wMsgFilterMin: u32,
    mut wMsgFilterMax: u32,
) -> i32 {
    return (0);
}
pub unsafe fn TranslateMessage_10(mut lpMsg: *const tagMSG) -> i64 {
    return ((0) as i64);
}
pub unsafe fn DispatchMessage_11(mut lpMsg: *const tagMSG) -> i64 {
    return ((0) as i64);
}
pub unsafe fn CNC_KEYBOARD_W32_TD_Reset_12() {
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut KeyState_2)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[i16; 256]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut KeyState_2)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut AsyncKeyState_3)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[i16; 256]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut AsyncKeyState_3)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PeekCount_4)) = 0;
}
pub unsafe fn CNC_KEYBOARD_W32_TD_SetKeyState_13(mut vk: i32, mut value: i16) {
    if ((vk) >= (0)) && ((vk) <= (255)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyState_2))[(vk) as usize] = value;
    }
}
pub unsafe fn CNC_KEYBOARD_W32_TD_GetKeyState_14(mut vk: i32) -> i16 {
    if ((vk) < (0)) || ((vk) > (255)) {
        return ((0) as i16);
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut KeyState_2))[(vk) as usize]);
}
pub unsafe fn CNC_KEYBOARD_W32_TD_SetAsyncKeyState_15(mut vk: i32, mut value: i16) {
    if ((vk) >= (0)) && ((vk) <= (255)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AsyncKeyState_3))[(vk) as usize] = value;
    }
}
pub unsafe fn CNC_KEYBOARD_W32_TD_GetAsyncKeyState_16(mut vk: i32) -> i16 {
    if ((vk) < (0)) || ((vk) > (255)) {
        return ((0) as i16);
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut AsyncKeyState_3))[(vk) as usize]);
}
pub unsafe fn CNC_KEYBOARD_W32_TD_PeekCount_17() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PeekCount_4));
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl DefaultConstructibleUnsafe for WWKeyboardClass {
    unsafe fn default_constructor(this: *mut Self) {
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_1)) = this;
        {
            let mut __tmp_0 = { ((*this).VKRemap.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..256_usize {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
        {
            let mut __tmp_1 = { ((*this).AsciiRemap.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_1 as *mut u8;
            for offset in 0..2048_usize {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_1
        };
        let mut lp: i16 = 0_i16;
        lp = 31_i16;
        'loop_: while ((lp as i32) < (255)) {
            'for_body: {
                if ((unsafe { isprint_18((lp as i32)) }) != 0) {
                    let mut vk_key: i32 = ((unsafe { VkKeyScan_5(((lp as u8) as i32)) }) as i32);
                    if ((vk_key) > (0)) && ((vk_key) < (2048)) {
                        (*this).AsciiRemap[(vk_key) as usize] = (lp as u8);
                        (*this).VKRemap[(lp) as usize] = (((vk_key) & (255)) as u8);
                    }
                }
            }
            lp.postfix_inc();
        }
        {
            let mut __tmp_2 = { ((*this).ToggleKeys.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_2 as *mut u8;
            for offset in 0..256_usize {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_2
        };
        lp = 0_i16;
        'loop_: while ((lp as i32) < (255)) {
            'for_body: {
                if ((unsafe { isalpha_19((lp as i32)) }) != 0)
                    && ((unsafe { isupper_20((lp as i32)) }) != 0)
                {
                    (*this).ToggleKeys[(lp) as usize] = 1_u8;
                }
                if ((lp as i32) >= (96)) && ((lp as i32) <= (111)) {
                    (*this).ToggleKeys[(lp) as usize] = 2_u8;
                }
            }
            lp.postfix_inc();
        }
        {
            let mut __tmp_3 = { ((*this).Buffer.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_3 as *mut u8;
            for offset in 0..256_usize {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_3
        };
        (*this).Head = 0;
        (*this).Tail = 0;
        (*this).MouseQX = 0;
        (*this).MouseQY = 0;
        (*this).MState = 0;
        (*this).Conditional = 0;
        (*this).CurrentCursor = std::ptr::null_mut();
    }
}
pub static mut _Kbd_1: std::cell::LazyCell<*mut WWKeyboardClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
}
impl WWKeyboardClass {
    pub unsafe fn Is_Mouse_Key(this: *mut Self, mut key: i32) -> i32 {
        key &= 255;
        return (((((key) == (1)) || ((key) == (4))) || ((key) == (2))) as i32);
    }
}
impl WWKeyboardClass {
    pub unsafe fn Check(this: *mut Self) -> i32 {
        (unsafe { Message_Loop_21() });
        let mut temp: u16 = 0_u16;
        if (((*this).Head) == ((*this).Tail)) {
            return (0);
        }
        temp = (*this).Buffer[((*this).Head) as usize];
        return ((temp) as i32);
    }
}
impl WWKeyboardClass {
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
}
impl WWKeyboardClass {
    pub unsafe fn Put(this: *mut Self, mut key: i32) -> i32 {
        let mut temp: i32 = ((((*this).Tail) + (1)) & (255));
        if ((temp) != ((*this).Head)) {
            (*this).Buffer[((*this).Tail) as usize] = ((key as i16) as u16);
            (*this).Tail = temp;
            return (1);
        }
        return (0);
    }
}
impl WWKeyboardClass {
    pub unsafe fn Put_Key_Message(
        this: *mut Self,
        mut vk_key: u32,
        mut release: i32,
        mut dbl: i32,
    ) -> i32 {
        let mut bits: i32 = 0;
        if (((vk_key) != (1_u32)) && ((vk_key) != (4_u32))) && ((vk_key) != (2_u32)) {
            let mut shift: i32 =
                (((((unsafe { GetKeyState_6(16) }) as i32) & (65280)) != (0)) as i32);
            let mut ctrl: i32 =
                (((((unsafe { GetKeyState_6(17) }) as i32) & (65280)) != (0)) as i32);
            let mut alt: i32 =
                (((((unsafe { GetKeyState_6(18) }) as i32) & (65280)) != (0)) as i32);
            let mut caps: i32 = ((((((unsafe { GetKeyState_6(20) }) as i32) & (255)) != (0))
                && (((*this).ToggleKeys[(vk_key) as usize] as i32) == (1)))
                as i32);
            let mut nums: i32 = ((((((unsafe { GetKeyState_6(144) }) as i32) & (255)) != (0))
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
}
impl WWKeyboardClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*this).Head = (*this).Tail;
    }
}
impl WWKeyboardClass {
    pub unsafe fn To_ASCII(this: *mut Self, mut key: i32) -> i32 {
        if (key != 0) && (WWKey_Type_WWKEY_RLS_BIT != 0) {
            return ((anon_0_KN_NONE) as i32);
        }
        return (key);
    }
}
impl WWKeyboardClass {
    pub unsafe fn Down(this: *mut Self, mut key: i32) -> i32 {
        return ((unsafe { GetAsyncKeyState_7(((key) & (255))) }) as i32);
    }
}
impl WWKeyboardClass {
    pub unsafe fn Split(
        this: *mut Self,
        key: *mut i32,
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
}
impl WWKeyboardClass {
    pub unsafe fn Message_Handler(
        this: *mut Self,
        mut _a0: *mut ::libc::c_void,
        mut message: u32,
        mut wParam: u32,
        mut lParam: i64,
    ) {
        return;
    }
}
pub unsafe fn Message_Loop_21() {
    let mut msg: tagMSG = unsafe { std::mem::zeroed::<tagMSG>() };
    'loop_: while ((unsafe {
        PeekMessage_8(
            (&mut msg as *mut tagMSG),
            std::ptr::null_mut(),
            0_u32,
            0_u32,
            0_u32,
        )
    }) != 0)
    {
        if !((unsafe {
            GetMessage_9(
                (&mut msg as *mut tagMSG),
                std::ptr::null_mut(),
                0_u32,
                0_u32,
            )
        }) != 0)
        {
            return;
        }
        (unsafe { TranslateMessage_10((&mut msg as *mut tagMSG).cast_const()) });
        (unsafe { DispatchMessage_11((&mut msg as *mut tagMSG).cast_const()) });
    }
}
pub unsafe fn Check_Key_22() -> i32 {
    if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_1)).is_null()) {
        return ((anon_0_KA_NONE) as i32);
    }
    return ((unsafe {
        WWKeyboardClass::Check(&raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_1))))
    }) & (!(WWKey_Type_WWKEY_SHIFT_BIT as i32)));
}
pub unsafe fn Clear_KeyBuffer_23() {
    if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_1)).is_null()) {
        return;
    }
    (unsafe {
        WWKeyboardClass::Clear(&raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_1))))
    });
}
pub unsafe fn Check_Key_Num_24() -> i32 {
    if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_1)).is_null()) {
        return ((anon_0_KN_NONE) as i32);
    }
    let mut key: i32 = (unsafe {
        WWKeyboardClass::Check(&raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_1))))
    });
    let mut flags: i32 = ((key) & (65280));
    key = ((key) & (255));
    if ((unsafe { isupper_20(key) }) != 0) {
        key = (unsafe { tolower_25(key) });
        if !(((flags) & (WWKey_Type_WWKEY_VK_BIT as i32)) != 0) {
            flags |= (WWKey_Type_WWKEY_SHIFT_BIT as i32);
        }
    }
    return ((key) | (flags));
}
pub unsafe fn Get_Key_Num_26() -> i32 {
    if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_1)).is_null()) {
        return ((anon_0_KN_NONE) as i32);
    }
    let mut key: i32 = (unsafe {
        WWKeyboardClass::Get(&raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_1))))
    });
    let mut flags: i32 = ((key) & (65280));
    key = ((key) & (255));
    if ((unsafe { isupper_20(key) }) != 0) {
        key = (unsafe { tolower_25(key) });
        if !(((flags) & (WWKey_Type_WWKEY_VK_BIT as i32)) != 0) {
            flags |= (WWKey_Type_WWKEY_SHIFT_BIT as i32);
        }
    }
    return ((key) | (flags));
}
pub unsafe fn KN_To_KA_27(mut key: i32) -> i32 {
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
pub unsafe fn KN_To_VK_28(mut key: i32) -> i32 {
    if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_1)).is_null()) {
        return ((anon_0_KN_NONE) as i32);
    }
    if (((key) & (WWKey_Type_WWKEY_RLS_BIT as i32)) != 0) {
        return (0);
    }
    let mut flags: i32 = ((key) & (65280));
    if !(((flags) & (WWKey_Type_WWKEY_VK_BIT as i32)) != 0) {
        key = (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_1))).VKRemap
            [((key) & (255)) as usize] as i32)
            | (flags));
    }
    key &= !(WWKey_Type_WWKEY_VK_BIT as i32);
    return (key);
}
pub unsafe fn Key_Down_29(mut key: i32) -> i32 {
    if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_1)).is_null()) {
        return (0);
    }
    return (unsafe {
        WWKeyboardClass::Down(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_1))),
            key,
        )
    });
}
pub unsafe fn Get_Key_30() -> i32 {
    let mut retval: i32 = 0_i32;
    if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_1)).is_null()) {
        return ((anon_0_KN_NONE) as i32);
    }
    retval = ((unsafe {
        WWKeyboardClass::Get(&raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_1))))
    }) & (!(WWKey_Type_WWKEY_SHIFT_BIT as i32)));
    if (((retval) & (WWKey_Type_WWKEY_RLS_BIT as i32)) != 0) {
        retval = (anon_0_KN_NONE as i32);
    }
    return (retval);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const KeyState_2);
    std::cell::LazyCell::force(&*&raw const AsyncKeyState_3);
    std::cell::LazyCell::force(&*&raw const PeekCount_4);
    std::cell::LazyCell::force(&*&raw const _Kbd_1);
}
