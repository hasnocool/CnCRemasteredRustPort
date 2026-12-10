use std::ffi::{c_char, c_void};
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct tagPOINT {
    pub x: i32,
    pub y: i32,
}
pub type POINT = tagPOINT;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct tagRECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}
pub type RECT = tagRECT;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct tagMCI_OPEN_PARMS {
    pub dwCallback: u64,
    pub wDeviceID: u32,
    pub lpstrDeviceType: *const c_char,
    pub lpstrElementName: *const c_char,
    pub lpstrAlias: *const c_char,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct tagMCI_PLAY_PARMS {
    pub dwCallback: u64,
    pub dwFrom: u64,
    pub dwTo: u64,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tagMCI_DGV_RECT_PARMS {
    pub dwCallback: u64,
    pub rc: tagRECT,
}
impl Default for tagMCI_DGV_RECT_PARMS {
    fn default() -> Self {
        unsafe {
            tagMCI_DGV_RECT_PARMS {
                dwCallback: 0_u64,
                rc: unsafe { std::mem::zeroed::<tagRECT>() },
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct tagMCI_BREAK_PARMS {
    pub dwCallback: u64,
    pub nVirtKey: i32,
    pub hwndBreak: *mut c_void,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tagMCI_DGV_PUT_PARMS {
    pub dwCallback: u64,
    pub rc: tagRECT,
}
impl Default for tagMCI_DGV_PUT_PARMS {
    fn default() -> Self {
        unsafe {
            tagMCI_DGV_PUT_PARMS {
                dwCallback: 0_u64,
                rc: unsafe { std::mem::zeroed::<tagRECT>() },
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct tagMCI_DGV_WINDOW_PARMS {
    pub dwCallback: u64,
    pub hWnd: *mut c_void,
    pub nCmdShow: u32,
    pub hwndParent: *mut c_void,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct tagWNDCLASS {
    pub style: u32,
    pub lpfnWndProc: *mut c_void,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: *mut c_void,
    pub hIcon: *mut c_void,
    pub hCursor: *mut c_void,
    pub hbrBackground: *mut c_void,
    pub lpszMenuName: *const c_char,
    pub lpszClassName: *const c_char,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct McimovieStubRecord {
    pub SendCalls: i32,
    pub LastDevice: u32,
    pub LastCommand: u32,
    pub LastFlags: u64,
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
    pub LastErrorText: [c_char; 64],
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
                LastFlags: 0_u64,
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
                LastErrorText: [(0 as c_char); 64],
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct record_0_SyncCell<T>(T);
impl<T> std::ops::Deref for record_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for record_0_SyncCell<T> {}
unsafe impl<T> Send for record_0_SyncCell<T> {}

unsafe fn __static_init_record_0() -> record_0_SyncCell<McimovieStubRecord> {
    record_0_SyncCell(unsafe {  <McimovieStubRecord>::default() 
    })
}

/// The static, initialised exactly once.
pub static record_0: std::sync::OnceLock<record_0_SyncCell<McimovieStubRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn record_0_get() -> &'static McimovieStubRecord {
    &record_0.get_or_init(|| unsafe { __static_init_record_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn record_0_get_mut() -> &'static mut McimovieStubRecord {
    let cell = record_0.get_or_init(|| unsafe { __static_init_record_0() });
    &mut (*(cell as *const record_0_SyncCell<McimovieStubRecord> as *mut record_0_SyncCell<McimovieStubRecord>)).0
}
pub unsafe fn mciSendCommand(
    mut wDeviceID: u32,
    mut wCommand: u32,
    mut dwFlags: u64,
    mut dwParam: u64,
) -> u64 {
    (*record_0_get_mut())
        .SendCalls
        .postfix_inc();
    (*record_0_get_mut()).LastDevice = wDeviceID;
    (*record_0_get_mut()).LastCommand = wCommand;
    (*record_0_get_mut()).LastFlags = dwFlags;
    (*record_0_get_mut()).LastParam = (dwParam as u64);
    'switch: {
        match { wCommand } {
            __v if __v == 2051_u32 => {
                if (dwParam != 0) {
                    (*((dwParam as *mut c_void) as *mut tagMCI_OPEN_PARMS)).wDeviceID =
                        (*record_0_get_mut()).OpenDeviceID;
                }
                return ((*record_0_get_mut()).OpenResult
                    as u64);
            }
            __v if __v == 2305_u32 => {
                if (dwParam != 0) {
                    let mut p: *mut tagMCI_DGV_RECT_PARMS =
                        ((dwParam as *mut c_void) as *mut tagMCI_DGV_RECT_PARMS);
                    (*p).rc.left = ((*record_0_get_mut())
                        .WhereLeft as i32);
                    (*p).rc.top = ((*record_0_get_mut())
                        .WhereTop as i32);
                    (*p).rc.right = ((*record_0_get_mut())
                        .WhereRight as i32);
                    (*p).rc.bottom = ((*record_0_get_mut())
                        .WhereBottom as i32);
                }
                return ((*record_0_get_mut()).WhereResult
                    as u64);
            }
            __v if __v == 2059_u32 => {
                return ((*record_0_get_mut()).BreakResult
                    as u64);
            }
            __v if __v == 2054_u32 => {
                return ((*record_0_get_mut()).PlayResult
                    as u64);
            }
            __v if __v == 2057_u32 => {
                return ((*record_0_get_mut()).PauseResult
                    as u64);
            }
            __v if __v == 2052_u32 => {
                return ((*record_0_get_mut()).CloseResult
                    as u64);
            }
            __v if __v == 2307_u32 => {
                return ((*record_0_get_mut()).PutResult
                    as u64);
            }
            __v if __v == 2306_u32 => {
                return ((*record_0_get_mut()).WindowResult
                    as u64);
            }
            _ => {
                return 0_u64;
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn mciGetErrorString(
    mut wError: u64,
    mut pszText: *mut c_char,
    mut cchText: u32,
) -> i32 {
    (*record_0_get_mut())
        .GetErrorStringCalls
        .postfix_inc();
    (*record_0_get_mut()).LastErrorCode = (wError as i32);
    if (!(pszText).is_null()) && ((cchText) > (0_u32)) {
        (unsafe {
            cnc_sprintf((*record_0_get_mut())
                    .LastErrorText
                    .as_mut_ptr() as *mut c_char, c"MCIERR %d".as_ptr(), Box::new([CrtArg::Signed((wError as i32) as i64)]))
        });
        (unsafe {
            cnc_sprintf(pszText as *mut c_char, c"MCIERR %d".as_ptr(), Box::new([CrtArg::Signed((wError as i32) as i64)]))
        });
    }
    return 1;
}
pub unsafe fn GetClientRect(mut hWnd: *mut c_void, mut lpRect: *mut tagRECT) -> i32 {
    (*record_0_get_mut())
        .GetClientRectCalls
        .postfix_inc();
    if !(lpRect).is_null() {
        (*lpRect).left =
            ((*record_0_get_mut()).ClientLeft as i32);
        (*lpRect).top =
            ((*record_0_get_mut()).ClientTop as i32);
        (*lpRect).right =
            ((*record_0_get_mut()).ClientRight as i32);
        (*lpRect).bottom =
            ((*record_0_get_mut()).ClientBottom as i32);
    }
    return 1;
}
pub unsafe fn ClientToScreen(mut hWnd: *mut c_void, mut lpPoint: *mut tagPOINT) -> i32 {
    (*record_0_get_mut())
        .ClientToScreenCalls
        .postfix_inc();
    if !(lpPoint).is_null() {
        (*lpPoint).x +=
            ((*record_0_get_mut()).ScreenOffX as i32);
        (*lpPoint).y +=
            ((*record_0_get_mut()).ScreenOffY as i32);
    }
    return 1;
}
pub unsafe fn CNC_MCIMOVIE_Record_Get() -> *mut McimovieStubRecord {
    return (&raw mut (*record_0_get_mut())
        as *mut McimovieStubRecord);
}
pub unsafe fn CNC_MCIMOVIE_Record_Reset() {
    {
        let mut byte_0 = ((&raw mut (*record_0_get_mut())
            as *mut McimovieStubRecord) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<McimovieStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*record_0_get_mut())
            as *mut McimovieStubRecord) as *mut c_void)
    };
}
pub unsafe fn CNC_MCIMOVIE_Open_Set(mut result: i32, mut device_id: u32) {
    (*record_0_get_mut()).OpenResult = result;
    (*record_0_get_mut()).OpenDeviceID = device_id;
}
pub unsafe fn CNC_MCIMOVIE_Where_Set(
    mut result: i32,
    mut left: i32,
    mut top: i32,
    mut right: i32,
    mut bottom: i32,
) {
    (*record_0_get_mut()).WhereResult = result;
    (*record_0_get_mut()).WhereLeft = left;
    (*record_0_get_mut()).WhereTop = top;
    (*record_0_get_mut()).WhereRight = right;
    (*record_0_get_mut()).WhereBottom = bottom;
}
pub unsafe fn CNC_MCIMOVIE_Break_Set(mut result: i32) {
    (*record_0_get_mut()).BreakResult = result;
}
pub unsafe fn CNC_MCIMOVIE_Play_Set(mut result: i32) {
    (*record_0_get_mut()).PlayResult = result;
}
pub unsafe fn CNC_MCIMOVIE_Pause_Set(mut result: i32) {
    (*record_0_get_mut()).PauseResult = result;
}
pub unsafe fn CNC_MCIMOVIE_Close_Set(mut result: i32) {
    (*record_0_get_mut()).CloseResult = result;
}
pub unsafe fn CNC_MCIMOVIE_Put_Set(mut result: i32) {
    (*record_0_get_mut()).PutResult = result;
}
pub unsafe fn CNC_MCIMOVIE_Window_Set(mut result: i32) {
    (*record_0_get_mut()).WindowResult = result;
}
pub unsafe fn CNC_MCIMOVIE_ClientRect_Set(
    mut left: i32,
    mut top: i32,
    mut right: i32,
    mut bottom: i32,
) {
    (*record_0_get_mut()).ClientLeft = left;
    (*record_0_get_mut()).ClientTop = top;
    (*record_0_get_mut()).ClientRight = right;
    (*record_0_get_mut()).ClientBottom = bottom;
}
pub unsafe fn CNC_MCIMOVIE_ScreenOffset_Set(mut dx: i32, mut dy: i32) {
    (*record_0_get_mut()).ScreenOffX = dx;
    (*record_0_get_mut()).ScreenOffY = dy;
}
#[repr(C)]
#[derive(Clone)]
pub struct MCIMovie {
    pub mMainWindow: *mut c_void,
    pub mMCIWindow: *mut c_void,
    pub mName: *mut c_char,
    pub mDeviceID: u32,
    pub mOpenParm: tagMCI_OPEN_PARMS,
    pub mPlayParm: tagMCI_PLAY_PARMS,
    pub mWidth: i32,
    pub mHeight: i32,
}
impl MCIMovie {
pub unsafe fn construct(this: *mut Self, mut mainWindow: *mut c_void) {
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
pub unsafe fn Open(
        this: *mut Self,
        mut name: *const c_char,
        mut device: *const c_char,
    ) -> bool {
        let mut rc: u64 = 0_u64;
        let mut rectParm: tagMCI_DGV_RECT_PARMS = <tagMCI_DGV_RECT_PARMS>::default();
        let mut breakParm: tagMCI_BREAK_PARMS = <tagMCI_BREAK_PARMS>::default();
        (unsafe { MCIMovie::Close(this) });
        if !(((*this).mName).is_null()) {
            cnc_free(((*this).mName as *mut c_void));
        }
        (*this).mName = cnc_strdup(name);
        if (device).is_null() {
            device = c"mpegvideo".as_ptr();
        }
        {
            let mut __tmp_0 =
                { ((&mut (*this).mOpenParm as *mut tagMCI_OPEN_PARMS) as *mut c_void) };
            let mut byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<tagMCI_OPEN_PARMS>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
        (*this).mOpenParm.dwCallback = (0_u64);
        (*this).mOpenParm.lpstrDeviceType = device;
        (*this).mOpenParm.lpstrElementName = name;
        rc = (unsafe {
            mciSendCommand(
                0_u32,
                2051_u32,
                ((((2) | (8192)) | (16)) as u64),
                ((&mut (*this).mOpenParm as *mut tagMCI_OPEN_PARMS) as u64),
            )
        });
        if (rc != 0) {
            let mut buffer: [c_char; 512] = [(0 as c_char); 512];
            (unsafe { mciGetErrorString(rc, buffer.as_mut_ptr(), 512_u32) });
            return false;
        }
        (*this).mDeviceID = (*this).mOpenParm.wDeviceID;
        rectParm.dwCallback = (0_u64);
        rc = (unsafe {
            mciSendCommand(
                (*this).mDeviceID,
                2305_u32,
                (((2) | (1)) as u64),
                ((&mut rectParm as *mut tagMCI_DGV_RECT_PARMS) as u64),
            )
        });
        if (rc != 0) {
            let mut buffer: [c_char; 512] = [(0 as c_char); 512];
            (unsafe { mciGetErrorString(rc, buffer.as_mut_ptr(), 512_u32) });
            return false;
        }
        (*this).mWidth = (((rectParm.rc.right) - (rectParm.rc.left)) as i32);
        (*this).mHeight = (((rectParm.rc.bottom) - (rectParm.rc.top)) as i32);
        breakParm.dwCallback = (0_u64);
        breakParm.nVirtKey = 27;
        breakParm.hwndBreak = (*this).mMainWindow;
        rc = (unsafe {
            mciSendCommand(
                (*this).mDeviceID,
                2059_u32,
                ((((2) | (1)) | (16)) as u64),
                ((&mut breakParm as *mut tagMCI_BREAK_PARMS) as u64),
            )
        });
        if (rc != 0) {
            let mut buffer: [c_char; 512] = [(0 as c_char); 512];
            (unsafe { mciGetErrorString(rc, buffer.as_mut_ptr(), 512_u32) });
        }
        return true;
    }
pub unsafe fn Play(this: *mut Self, mut window: *mut c_void) -> bool {
        let mut rc: u64 = 0_u64;
        if (((*this).mDeviceID) == (0_u32)) {
            return false;
        }
        if (unsafe { MCIMovie::AttachWindow(this, window) }) {
            if (unsafe { MCIMovie::SizeDestination(this) }) {
                {
                    let mut __tmp_1 = {
                        ((&mut (*this).mPlayParm as *mut tagMCI_PLAY_PARMS) as *mut c_void)
                    };
                    let mut byte_0 = __tmp_1 as *mut u8;
                    for offset in 0..::std::mem::size_of::<tagMCI_PLAY_PARMS>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_1
                };
                (*this).mPlayParm.dwCallback = (0_u64);
                rc = (unsafe {
                    let _wDeviceID: u32 = (*this).mDeviceID;
                    let _dwParam: u64 = ((&mut (*this).mPlayParm as *mut tagMCI_PLAY_PARMS) as u64);
                    mciSendCommand(_wDeviceID, 2054_u32, 2_u64, _dwParam)
                });
                if (rc != 0) {
                    let mut buffer: [c_char; 512] = [(0 as c_char); 512];
                    (unsafe { mciGetErrorString(rc, buffer.as_mut_ptr(), 512_u32) });
                    return false;
                }
                (unsafe { MCIMovie::Close(this) });
            }
        }
        return true;
    }
pub unsafe fn Pause(this: *mut Self) -> bool {
        if (((*this).mDeviceID) == (0_u32)) {
            return false;
        }
        if ((unsafe {
            mciSendCommand(
                (*this).mDeviceID,
                2057_u32,
                0_u64,
                (0_u64),
            )
        }) != 0)
        {
            return false;
        }
        return true;
    }
pub unsafe fn Close(this: *mut Self) -> bool {
        let mut rc: u64 = 0_u64;
        if (((*this).mDeviceID) == (0_u32)) {
            return false;
        }
        rc = (unsafe {
            mciSendCommand(
                (*this).mDeviceID,
                2052_u32,
                0_u64,
                (0_u64),
            )
        });
        (*this).mDeviceID = 0_u32;
        if (rc != 0) {
            let mut buffer: [c_char; 512] = [(0 as c_char); 512];
            (unsafe { mciGetErrorString(rc, buffer.as_mut_ptr(), 512_u32) });
            return false;
        }
        return true;
    }
pub unsafe fn SizeDestination(this: *mut Self) -> bool {
        let mut rc: u64 = 0_u64;
        let mut putParm: tagMCI_DGV_PUT_PARMS = <tagMCI_DGV_PUT_PARMS>::default();
        let mut rect: tagRECT = unsafe { std::mem::zeroed::<tagRECT>() };
        if ((*this).mMCIWindow).is_null() {
            return false;
        }
        (unsafe { GetClientRect((*this).mMCIWindow, (&mut rect as *mut tagRECT)) });
        (unsafe {
            ClientToScreen(
                (*this).mMCIWindow,
                ((&mut rect as *mut tagRECT) as *mut tagPOINT),
            )
        });
        (unsafe {
            ClientToScreen(
                (*this).mMCIWindow,
                ((&mut rect as *mut tagRECT) as *mut tagPOINT).offset((1) as isize),
            )
        });
        putParm.dwCallback = (0_u64);
        putParm.rc.left = rect.left;
        putParm.rc.top = rect.top;
        putParm.rc.right = rect.right;
        putParm.rc.bottom = rect.bottom;
        rc = (unsafe {
            mciSendCommand(
                (*this).mDeviceID,
                2307_u32,
                ((((2) | (16)) | (1)) as u64),
                ((&mut putParm as *mut tagMCI_DGV_PUT_PARMS) as u64),
            )
        });
        if (rc != 0) {
            let mut buffer: [c_char; 512] = [(0 as c_char); 512];
            (unsafe { mciGetErrorString(rc, buffer.as_mut_ptr(), 512_u32) });
            return false;
        }
        return true;
    }
pub unsafe fn AttachWindow(this: *mut Self, mut window: *mut c_void) -> bool {
        let mut rc: u64 = 0_u64;
        let mut winParm: tagMCI_DGV_WINDOW_PARMS = <tagMCI_DGV_WINDOW_PARMS>::default();
        (*this).mMCIWindow = window;
        {
            let mut __tmp_2 =
                { ((&mut winParm as *mut tagMCI_DGV_WINDOW_PARMS) as *mut c_void) };
            let mut byte_0 = __tmp_2 as *mut u8;
            for offset in 0..::std::mem::size_of::<tagMCI_DGV_WINDOW_PARMS>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_2
        };
        winParm.dwCallback = (0_u64);
        winParm.hWnd = window;
        winParm.nCmdShow = 5_u32;
        rc = (unsafe {
            mciSendCommand(
                (*this).mDeviceID,
                2306_u32,
                ((((2) | (1)) | (16)) as u64),
                ((&mut winParm as *mut tagMCI_DGV_WINDOW_PARMS) as u64),
            )
        });
        if (rc != 0) {
            let mut buffer: [c_char; 512] = [(0 as c_char); 512];
            (unsafe { mciGetErrorString(rc, buffer.as_mut_ptr(), 512_u32) });
            return false;
        }
        return true;
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *record_0_get();
}
