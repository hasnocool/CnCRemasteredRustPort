extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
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
pub struct tagPOINT {
    pub x: i32,
    pub y: i32,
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
pub struct tagRECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}
const _: () = assert!(
    ((::std::mem::size_of::<tagPOINT>()) == (8_usize)),
    "sizeof(POINT) == 8"
);
const _: () = assert!(
    ((::std::mem::size_of::<tagRECT>()) == (16_usize)),
    "sizeof(RECT) == 16"
);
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
pub struct tagMCI_OPEN_PARMS {
    pub dwCallback: u64,
    pub wDeviceID: u32,
    pub lpstrDeviceType: *const libc::c_char,
    pub lpstrElementName: *const libc::c_char,
    pub lpstrAlias: *const libc::c_char,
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
pub struct tagMCI_PLAY_PARMS {
    pub dwCallback: u64,
    pub dwFrom: u64,
    pub dwTo: u64,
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
pub struct tagMCI_DGV_RECT_PARMS {
    pub dwCallback: u64,
    pub rc: tagRECT,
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
pub struct tagMCI_BREAK_PARMS {
    pub dwCallback: u64,
    pub nVirtKey: i32,
    pub hwndBreak: *mut ::libc::c_void,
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
pub struct tagMCI_DGV_PUT_PARMS {
    pub dwCallback: u64,
    pub rc: tagRECT,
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
pub struct tagMCI_DGV_WINDOW_PARMS {
    pub dwCallback: u64,
    pub hWnd: *mut ::libc::c_void,
    pub nCmdShow: u32,
    pub hwndParent: *mut ::libc::c_void,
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
pub struct tagWNDCLASS {
    pub style: u32,
    pub lpfnWndProc: *mut ::libc::c_void,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: *mut ::libc::c_void,
    pub hIcon: *mut ::libc::c_void,
    pub hCursor: *mut ::libc::c_void,
    pub hbrBackground: *mut ::libc::c_void,
    pub lpszMenuName: *const libc::c_char,
    pub lpszClassName: *const libc::c_char,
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
)]
pub struct McimovieStubRecord {
    pub SendCalls: i32,
    pub LastDevice: u32,
    pub LastCommand: u32,
    pub LastFlags: u32,
    pub LastParam: u64,
    pub OpenResult: i32,
    pub OpenDeviceID: u32,
    pub WhereResult: i32,
    pub WhereLeft: i32,
    pub WhereTop: i32,
    pub WhereRight: i32,
    pub WhereBottom: i32,
    pub BreakResult: i32,
    pub PlayResult: i32,
    pub PauseResult: i32,
    pub CloseResult: i32,
    pub PutResult: i32,
    pub WindowResult: i32,
    pub GetErrorStringCalls: i32,
    pub LastErrorCode: i32,
    pub LastErrorText: [libc::c_char; 64],
    pub GetClientRectCalls: i32,
    pub ClientLeft: i32,
    pub ClientTop: i32,
    pub ClientRight: i32,
    pub ClientBottom: i32,
    pub ClientToScreenCalls: i32,
    pub ScreenOffX: i32,
    pub ScreenOffY: i32,
}
impl Default for McimovieStubRecord {
    fn default() -> Self {
        unsafe {
            McimovieStubRecord {
                SendCalls: 0_i32,
                LastDevice: 0_u32,
                LastCommand: 0_u32,
                LastFlags: 0_u32,
                LastParam: 0_u64,
                OpenResult: 0_i32,
                OpenDeviceID: 0_u32,
                WhereResult: 0_i32,
                WhereLeft: 0_i32,
                WhereTop: 0_i32,
                WhereRight: 0_i32,
                WhereBottom: 0_i32,
                BreakResult: 0_i32,
                PlayResult: 0_i32,
                PauseResult: 0_i32,
                CloseResult: 0_i32,
                PutResult: 0_i32,
                WindowResult: 0_i32,
                GetErrorStringCalls: 0_i32,
                LastErrorCode: 0_i32,
                LastErrorText: [(0 as libc::c_char); 64],
                GetClientRectCalls: 0_i32,
                ClientLeft: 0_i32,
                ClientTop: 0_i32,
                ClientRight: 0_i32,
                ClientBottom: 0_i32,
                ClientToScreenCalls: 0_i32,
                ScreenOffX: 0_i32,
                ScreenOffY: 0_i32,
            }
        }
    }
}
pub static mut record_0: std::cell::LazyCell<McimovieStubRecord> =
    std::cell::LazyCell::new(|| unsafe { <McimovieStubRecord>::default() });
pub unsafe fn mciSendCommand_1(
    mut wDeviceID: u32,
    mut wCommand: u32,
    mut dwFlags: u64,
    mut dwParam: u64,
) -> u64 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        .SendCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).LastDevice = wDeviceID;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).LastCommand = wCommand;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).LastFlags = (dwFlags as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).LastParam = (dwParam as u64);
    'switch: {
        match { wCommand } {
            __v if __v == 2051_u32 => {
                if (dwParam != 0) {
                    (*((dwParam as *mut ::libc::c_void) as *mut tagMCI_OPEN_PARMS)).wDeviceID =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).OpenDeviceID;
                }
                return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).OpenResult
                    as u64);
            }
            __v if __v == 2305_u32 => {
                if (dwParam != 0) {
                    let mut p: *mut tagMCI_DGV_RECT_PARMS =
                        ((dwParam as *mut ::libc::c_void) as *mut tagMCI_DGV_RECT_PARMS);
                    (*p).rc.left =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).WhereLeft;
                    (*p).rc.top =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).WhereTop;
                    (*p).rc.right =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).WhereRight;
                    (*p).rc.bottom =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).WhereBottom;
                }
                return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).WhereResult
                    as u64);
            }
            __v if __v == 2059_u32 => {
                return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).BreakResult
                    as u64);
            }
            __v if __v == 2054_u32 => {
                return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).PlayResult
                    as u64);
            }
            __v if __v == 2057_u32 => {
                return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).PauseResult
                    as u64);
            }
            __v if __v == 2052_u32 => {
                return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).CloseResult
                    as u64);
            }
            __v if __v == 2307_u32 => {
                return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).PutResult
                    as u64);
            }
            __v if __v == 2306_u32 => {
                return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).WindowResult
                    as u64);
            }
            _ => {
                return 0_u64;
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn mciGetErrorString_2(
    mut wError: u64,
    mut pszText: *mut libc::c_char,
    mut cchText: u32,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        .GetErrorStringCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).LastErrorCode = (wError as i32);
    if (!(pszText).is_null()) && ((cchText) > (0_u32)) {
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                    .LastErrorText
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
                c"MCIERR %d".as_ptr() as *const libc::c_char,
                (wError as i32),
            )
        });
        (unsafe {
            libc::snprintf(
                pszText as *mut libc::c_char,
                (cchText as usize) as usize,
                c"MCIERR %d".as_ptr() as *const libc::c_char,
                (wError as i32),
            )
        });
    }
    return 1;
}
pub unsafe fn GetClientRect_3(mut hWnd: *mut ::libc::c_void, mut lpRect: *mut tagRECT) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        .GetClientRectCalls
        .postfix_inc();
    if !(lpRect).is_null() {
        (*lpRect).left = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).ClientLeft;
        (*lpRect).top = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).ClientTop;
        (*lpRect).right = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).ClientRight;
        (*lpRect).bottom = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).ClientBottom;
    }
    return 1;
}
pub unsafe fn ClientToScreen_4(mut hWnd: *mut ::libc::c_void, mut lpPoint: *mut tagPOINT) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        .ClientToScreenCalls
        .postfix_inc();
    if !(lpPoint).is_null() {
        (*lpPoint).x += (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).ScreenOffX;
        (*lpPoint).y += (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).ScreenOffY;
    }
    return 1;
}
pub unsafe fn CNC_MCIMOVIE_Record_Get_5() -> *mut McimovieStubRecord {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        as *mut McimovieStubRecord);
}
pub unsafe fn CNC_MCIMOVIE_Record_Reset_6() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            as *mut McimovieStubRecord) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<McimovieStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            as *mut McimovieStubRecord) as *mut ::libc::c_void)
    };
}
pub unsafe fn CNC_MCIMOVIE_Open_Set_7(mut result: i32, mut device_id: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).OpenResult = result;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).OpenDeviceID = device_id;
}
pub unsafe fn CNC_MCIMOVIE_Where_Set_8(
    mut result: i32,
    mut left: i32,
    mut top: i32,
    mut right: i32,
    mut bottom: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).WhereResult = result;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).WhereLeft = left;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).WhereTop = top;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).WhereRight = right;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).WhereBottom = bottom;
}
pub unsafe fn CNC_MCIMOVIE_Break_Set_9(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).BreakResult = result;
}
pub unsafe fn CNC_MCIMOVIE_Play_Set_10(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).PlayResult = result;
}
pub unsafe fn CNC_MCIMOVIE_Pause_Set_11(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).PauseResult = result;
}
pub unsafe fn CNC_MCIMOVIE_Close_Set_12(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).CloseResult = result;
}
pub unsafe fn CNC_MCIMOVIE_Put_Set_13(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).PutResult = result;
}
pub unsafe fn CNC_MCIMOVIE_Window_Set_14(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).WindowResult = result;
}
pub unsafe fn CNC_MCIMOVIE_ClientRect_Set_15(
    mut left: i32,
    mut top: i32,
    mut right: i32,
    mut bottom: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).ClientLeft = left;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).ClientTop = top;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).ClientRight = right;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).ClientBottom = bottom;
}
pub unsafe fn CNC_MCIMOVIE_ScreenOffset_Set_16(mut dx: i32, mut dy: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).ScreenOffX = dx;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).ScreenOffY = dy;
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<tagPOINT>()) == (8_usize)),
    "sizeof(POINT) == 8"
);
const _: () = assert!(
    ((::std::mem::size_of::<tagRECT>()) == (16_usize)),
    "sizeof(RECT) == 16"
);
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(*mut ::libc::c_void , construct, value)]
pub struct MCIMovie {
    mMainWindow: *mut ::libc::c_void,
    mMCIWindow: *mut ::libc::c_void,
    mName: *mut libc::c_char,
    mDeviceID: u32,
    mOpenParm: tagMCI_OPEN_PARMS,
    mPlayParm: tagMCI_PLAY_PARMS,
    mWidth: i32,
    mHeight: i32,
}
impl MCIMovie {
    pub unsafe fn construct(this: *mut Self, mut mainWindow: *mut ::libc::c_void) {
        (&raw mut (*this).mMainWindow).write(mainWindow);
        (&raw mut (*this).mMCIWindow).write(std::ptr::null_mut());
        (&raw mut (*this).mName).write(std::ptr::null_mut());
        (&raw mut (*this).mDeviceID).write(0_u32);
        (&raw mut (*this).mOpenParm).write(<tagMCI_OPEN_PARMS>::default());
        (&raw mut (*this).mPlayParm).write(<tagMCI_PLAY_PARMS>::default());
        (&raw mut (*this).mWidth).write(0_i32);
        (&raw mut (*this).mHeight).write(0_i32);
        (*this).mWidth = {
            (*this).mHeight = 0;
            (*this).mHeight
        };
    }
    pub unsafe fn GetWidth(this: *mut Self) -> i32 {
        return (if (((*this).mDeviceID) != 0) {
            (*this).mWidth
        } else {
            0
        });
    }
    pub unsafe fn GetHeight(this: *mut Self) -> i32 {
        return (if (((*this).mDeviceID) != 0) {
            (*this).mHeight
        } else {
            0
        });
    }
}
impl MCIMovie {}
impl DestructibleUnsafe for MCIMovie {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { MCIMovie::Close(this) });
        if !(((*this).mName).is_null()) {
            libcc2rs::free_unsafe(((*this).mName as *mut ::libc::c_void));
        }
    }
}
impl MCIMovie {
    pub unsafe fn Open(
        this: *mut Self,
        mut name: *const libc::c_char,
        mut device: *const libc::c_char,
    ) -> bool {
        let mut rc: u64 = 0_u64;
        let mut rectParm: tagMCI_DGV_RECT_PARMS = <tagMCI_DGV_RECT_PARMS>::default();
        let mut breakParm: tagMCI_BREAK_PARMS = <tagMCI_BREAK_PARMS>::default();
        (unsafe { MCIMovie::Close(this) });
        if !(((*this).mName).is_null()) {
            libcc2rs::free_unsafe(((*this).mName as *mut ::libc::c_void));
        }
        (*this).mName = libcc2rs::strdup_unsafe(name);
        if (device).is_null() {
            device = c"mpegvideo".as_ptr();
        }
        {
            let mut __tmp_0 =
                { ((&mut (*this).mOpenParm as *mut tagMCI_OPEN_PARMS) as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<tagMCI_OPEN_PARMS>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
        (*this).mOpenParm.dwCallback = (Default::default() as u64);
        (*this).mOpenParm.lpstrDeviceType = device;
        (*this).mOpenParm.lpstrElementName = name;
        rc = (unsafe {
            mciSendCommand_1(
                0_u32,
                2051_u32,
                ((((2) | (8192)) | (16)) as u64),
                ((&mut (*this).mOpenParm as *mut tagMCI_OPEN_PARMS) as u64),
            )
        });
        if (rc != 0) {
            let mut buffer: [libc::c_char; 512] = [(0 as libc::c_char); 512];
            (unsafe { mciGetErrorString_2(rc, buffer.as_mut_ptr(), 512_u32) });
            return false;
        }
        (*this).mDeviceID = (*this).mOpenParm.wDeviceID;
        rectParm.dwCallback = (Default::default() as u64);
        rc = (unsafe {
            mciSendCommand_1(
                (*this).mDeviceID,
                2305_u32,
                (((2) | (1)) as u64),
                ((&mut rectParm as *mut tagMCI_DGV_RECT_PARMS) as u64),
            )
        });
        if (rc != 0) {
            let mut buffer: [libc::c_char; 512] = [(0 as libc::c_char); 512];
            (unsafe { mciGetErrorString_2(rc, buffer.as_mut_ptr(), 512_u32) });
            return false;
        }
        (*this).mWidth = ((rectParm.rc.right) - (rectParm.rc.left));
        (*this).mHeight = ((rectParm.rc.bottom) - (rectParm.rc.top));
        breakParm.dwCallback = (Default::default() as u64);
        breakParm.nVirtKey = 27;
        breakParm.hwndBreak = (*this).mMainWindow;
        rc = (unsafe {
            mciSendCommand_1(
                (*this).mDeviceID,
                2059_u32,
                ((((2) | (1)) | (16)) as u64),
                ((&mut breakParm as *mut tagMCI_BREAK_PARMS) as u64),
            )
        });
        if (rc != 0) {
            let mut buffer: [libc::c_char; 512] = [(0 as libc::c_char); 512];
            (unsafe { mciGetErrorString_2(rc, buffer.as_mut_ptr(), 512_u32) });
        }
        return true;
    }
}
impl MCIMovie {
    pub unsafe fn Play(this: *mut Self, mut window: *mut ::libc::c_void) -> bool {
        let mut rc: u64 = 0_u64;
        if (((*this).mDeviceID) == (0_u32)) {
            return false;
        }
        if (unsafe { MCIMovie::AttachWindow(this, window) }) {
            if (unsafe { MCIMovie::SizeDestination(this) }) {
                {
                    let mut __tmp_1 = {
                        ((&mut (*this).mPlayParm as *mut tagMCI_PLAY_PARMS) as *mut ::libc::c_void)
                    };
                    let byte_0 = __tmp_1 as *mut u8;
                    for offset in 0..::std::mem::size_of::<tagMCI_PLAY_PARMS>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_1
                };
                (*this).mPlayParm.dwCallback = (Default::default() as u64);
                rc = (unsafe {
                    let _wDeviceID: u32 = (*this).mDeviceID;
                    let _dwParam: u64 = ((&mut (*this).mPlayParm as *mut tagMCI_PLAY_PARMS) as u64);
                    mciSendCommand_1(_wDeviceID, 2054_u32, 2_u64, _dwParam)
                });
                if (rc != 0) {
                    let mut buffer: [libc::c_char; 512] = [(0 as libc::c_char); 512];
                    (unsafe { mciGetErrorString_2(rc, buffer.as_mut_ptr(), 512_u32) });
                    return false;
                }
                (unsafe { MCIMovie::Close(this) });
            }
        }
        return true;
    }
}
impl MCIMovie {
    pub unsafe fn Pause(this: *mut Self) -> bool {
        if (((*this).mDeviceID) == (0_u32)) {
            return false;
        }
        if ((unsafe {
            mciSendCommand_1(
                (*this).mDeviceID,
                2057_u32,
                0_u64,
                (Default::default() as u64),
            )
        }) != 0)
        {
            return false;
        }
        return true;
    }
}
impl MCIMovie {
    pub unsafe fn Close(this: *mut Self) -> bool {
        let mut rc: u64 = 0_u64;
        if (((*this).mDeviceID) == (0_u32)) {
            return false;
        }
        rc = (unsafe {
            mciSendCommand_1(
                (*this).mDeviceID,
                2052_u32,
                0_u64,
                (Default::default() as u64),
            )
        });
        (*this).mDeviceID = 0_u32;
        if (rc != 0) {
            let mut buffer: [libc::c_char; 512] = [(0 as libc::c_char); 512];
            (unsafe { mciGetErrorString_2(rc, buffer.as_mut_ptr(), 512_u32) });
            return false;
        }
        return true;
    }
}
impl MCIMovie {
    unsafe fn SizeDestination(this: *mut Self) -> bool {
        let mut rc: u64 = 0_u64;
        let mut putParm: tagMCI_DGV_PUT_PARMS = <tagMCI_DGV_PUT_PARMS>::default();
        let mut rect: tagRECT = <tagRECT>::default();
        if ((*this).mMCIWindow).is_null() {
            return false;
        }
        (unsafe { GetClientRect_3((*this).mMCIWindow, (&mut rect as *mut tagRECT)) });
        (unsafe {
            ClientToScreen_4(
                (*this).mMCIWindow,
                ((&mut rect as *mut tagRECT) as *mut tagPOINT),
            )
        });
        (unsafe {
            ClientToScreen_4(
                (*this).mMCIWindow,
                ((&mut rect as *mut tagRECT) as *mut tagPOINT).offset((1) as isize),
            )
        });
        putParm.dwCallback = (Default::default() as u64);
        putParm.rc.left = rect.left;
        putParm.rc.top = rect.top;
        putParm.rc.right = rect.right;
        putParm.rc.bottom = rect.bottom;
        rc = (unsafe {
            mciSendCommand_1(
                (*this).mDeviceID,
                2307_u32,
                ((((2) | (16)) | (1)) as u64),
                ((&mut putParm as *mut tagMCI_DGV_PUT_PARMS) as u64),
            )
        });
        if (rc != 0) {
            let mut buffer: [libc::c_char; 512] = [(0 as libc::c_char); 512];
            (unsafe { mciGetErrorString_2(rc, buffer.as_mut_ptr(), 512_u32) });
            return false;
        }
        return true;
    }
}
impl MCIMovie {
    unsafe fn AttachWindow(this: *mut Self, mut window: *mut ::libc::c_void) -> bool {
        let mut rc: u64 = 0_u64;
        let mut winParm: tagMCI_DGV_WINDOW_PARMS = <tagMCI_DGV_WINDOW_PARMS>::default();
        (*this).mMCIWindow = window;
        {
            let mut __tmp_2 =
                { ((&mut winParm as *mut tagMCI_DGV_WINDOW_PARMS) as *mut ::libc::c_void) };
            let byte_0 = __tmp_2 as *mut u8;
            for offset in 0..::std::mem::size_of::<tagMCI_DGV_WINDOW_PARMS>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_2
        };
        winParm.dwCallback = (Default::default() as u64);
        winParm.hWnd = window;
        winParm.nCmdShow = 5_u32;
        rc = (unsafe {
            mciSendCommand_1(
                (*this).mDeviceID,
                2306_u32,
                ((((2) | (1)) | (16)) as u64),
                ((&mut winParm as *mut tagMCI_DGV_WINDOW_PARMS) as u64),
            )
        });
        if (rc != 0) {
            let mut buffer: [libc::c_char; 512] = [(0 as libc::c_char); 512];
            (unsafe { mciGetErrorString_2(rc, buffer.as_mut_ptr(), 512_u32) });
            return false;
        }
        return true;
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const record_0);
}
