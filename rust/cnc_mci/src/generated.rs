use std::ffi::{c_char, c_void};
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
pub struct tagMCI_GENERIC_PARMS {
    pub dwCallback: u64,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct tagMCI_SYSINFO_PARMS {
    pub dwCallback: u64,
    pub lpstrReturn: *mut c_char,
    pub dwRetSize: u64,
    pub dwNumber: u64,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct tagMCI_INFO_PARMS {
    pub dwCallback: u64,
    pub lpstrReturn: *mut c_char,
    pub dwRetSize: u64,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct tagMCI_GETDEVCAPS_PARMS {
    pub dwCallback: u64,
    pub dwReturn: u32,
    pub dwItem: u64,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct McistubRecord {
    pub SendCalls: i32,
    pub LastDevice: u32,
    pub LastCommand: u32,
    pub LastFlags: u64,
    pub LastParam: u64,
    pub SysinfoResult: i32,
    pub SysinfoCount: u32,
    pub SysinfoNumber: i32,
    pub SysinfoRetSize: u64,
    pub InfoResult: i32,
    pub ProductName: [c_char; 128],
    pub OpenResult: i32,
    pub OpenDeviceID: u32,
    pub CloseResult: i32,
    pub CapsResult: i32,
    pub CapsValues: [u64; 16],
    pub CapsCalls: i32,
    pub DeviceNames: [[c_char; 64]; 8],
    pub DeviceNameCount: i32,
}
impl Default for McistubRecord {
    fn default() -> Self {
        unsafe {
            McistubRecord {
                SendCalls: 0_i32,
                LastDevice: 0_u32,
                LastCommand: 0_u32,
                LastFlags: 0_u64,
                LastParam: 0_u64,
                SysinfoResult: 0_i32,
                SysinfoCount: 0_u32,
                SysinfoNumber: 0_i32,
                SysinfoRetSize: 0_u64,
                InfoResult: 0_i32,
                ProductName: [(0 as c_char); 128],
                OpenResult: 0_i32,
                OpenDeviceID: 0_u32,
                CloseResult: 0_i32,
                CapsResult: 0_i32,
                CapsValues: [0_u64; 16],
                CapsCalls: 0_i32,
                DeviceNames: [[(0 as c_char); 64]; 8],
                DeviceNameCount: 0_i32,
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

unsafe fn __static_init_record_0() -> record_0_SyncCell<McistubRecord> {
    record_0_SyncCell(unsafe {  <McistubRecord>::default() 
    })
}

/// The static, initialised exactly once.
pub static record_0: std::sync::OnceLock<record_0_SyncCell<McistubRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn record_0_get() -> &'static McistubRecord {
    &record_0.get_or_init(|| unsafe { __static_init_record_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn record_0_get_mut() -> &'static mut McistubRecord {
    let cell = record_0.get_or_init(|| unsafe { __static_init_record_0() });
    &mut (*(cell as *const record_0_SyncCell<McistubRecord> as *mut record_0_SyncCell<McistubRecord>)).0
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
            __v if __v == 2308_u32 => {
                let mut p: *mut tagMCI_SYSINFO_PARMS =
                    ((dwParam as *mut c_void) as *mut tagMCI_SYSINFO_PARMS);
                (*record_0_get_mut()).SysinfoRetSize =
                    if !(p).is_null() {
                        ((*p).dwRetSize as u64)
                    } else {
                        0_u64
                    };
                if (((dwFlags) & (256_u64)) != 0) {
                    if (!(p).is_null()) && (!((*p).lpstrReturn).is_null()) {
                        (*(((*p).lpstrReturn as *mut c_void) as *mut u32)) =
                            (*record_0_get_mut()).SysinfoCount;
                    }
                } else if (((dwFlags) & (512_u64)) != 0) {
                    (*record_0_get_mut()).SysinfoNumber =
                        if !(p).is_null() {
                            ((*p).dwNumber as i32)
                        } else {
                            0
                        };
                    if (!(p).is_null()) && (!((*p).lpstrReturn).is_null()) {
                        let mut idx: i32 =
                            (((*record_0_get_mut())
                                .SysinfoNumber)
                                - (1));
                        let mut src: *const c_char = if (((idx) >= (0)) && ((idx) < (8))) {
                            ((*record_0_get_mut()).DeviceNames
                                [(idx) as usize]
                                .as_mut_ptr())
                            .cast_const()
                        } else {
                            c"".as_ptr()
                        };
                        (unsafe {
                            cnc_sprintf((*p).lpstrReturn as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((src))]))
                        });
                    }
                }
                return ((*record_0_get_mut()).SysinfoResult
                    as u64);
            }
            __v if __v == 2309_u32 => {
                let mut p: *mut tagMCI_INFO_PARMS =
                    ((dwParam as *mut c_void) as *mut tagMCI_INFO_PARMS);
                if (!(p).is_null()) && (!((*p).lpstrReturn).is_null()) {
                    (unsafe {
                        cnc_sprintf((*p).lpstrReturn as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str(((*record_0_get_mut())
                                .ProductName
                                .as_mut_ptr()))]))
                    });
                }
                return ((*record_0_get_mut()).InfoResult
                    as u64);
            }
            __v if __v == 2051_u32 => {
                if (dwParam != 0) {
                    (*((dwParam as *mut c_void) as *mut tagMCI_OPEN_PARMS)).wDeviceID =
                        (*record_0_get_mut()).OpenDeviceID;
                }
                return ((*record_0_get_mut()).OpenResult
                    as u64);
            }
            __v if __v == 2052_u32 => {
                return ((*record_0_get_mut()).CloseResult
                    as u64);
            }
            __v if __v == 2310_u32 => {
                (*record_0_get_mut())
                    .CapsCalls
                    .postfix_inc();
                let mut p: *mut tagMCI_GETDEVCAPS_PARMS =
                    ((dwParam as *mut c_void) as *mut tagMCI_GETDEVCAPS_PARMS);
                if (!(p).is_null()) && (((*p).dwItem) < (16_u64)) {
                    (*p).dwReturn = (((*record_0_get_mut())
                        .CapsValues[((*p).dwItem) as usize]
                        as u64) as u32);
                }
                return ((*record_0_get_mut()).CapsResult
                    as u64);
            }
            _ => {
                return 0_u64;
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn CNC_MCI_Record_Get() -> *mut McistubRecord {
    return (&raw mut (*record_0_get_mut())
        as *mut McistubRecord);
}
pub unsafe fn CNC_MCI_Record_Reset() {
    {
        let mut byte_0 = ((&raw mut (*record_0_get_mut())
            as *mut McistubRecord) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<McistubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*record_0_get_mut()) as *mut McistubRecord)
            as *mut c_void)
    };
}
pub unsafe fn CNC_MCI_Sysinfo_Set(mut result: i32, mut count: u32) {
    (*record_0_get_mut()).SysinfoResult = result;
    (*record_0_get_mut()).SysinfoCount = count;
}
pub unsafe fn CNC_MCI_Info_Set(mut result: i32, mut product: *const c_char) {
    (*record_0_get_mut()).InfoResult = result;
    if !(product).is_null() {
        (unsafe {
            cnc_sprintf((*record_0_get_mut())
                    .ProductName
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((product))]))
        });
    }
}
pub unsafe fn CNC_MCI_Open_Set(mut result: i32, mut device_id: u32) {
    (*record_0_get_mut()).OpenResult = result;
    (*record_0_get_mut()).OpenDeviceID = device_id;
}
pub unsafe fn CNC_MCI_Close_Set(mut result: i32) {
    (*record_0_get_mut()).CloseResult = result;
}
pub unsafe fn CNC_MCI_Caps_Set(mut result: i32, mut item: u32, mut value: u64) {
    (*record_0_get_mut()).CapsResult = result;
    if ((item) < (16_u32)) {
        (*record_0_get_mut()).CapsValues[(item) as usize] =
            value;
    }
}
pub unsafe fn CNC_MCI_DeviceName_Set(mut index1based: i32, mut name: *const c_char) {
    if (((index1based) >= (1)) && ((index1based) <= (8))) && (!(name).is_null()) {
        (unsafe {
            cnc_sprintf((*record_0_get_mut()).DeviceNames
                    [((index1based) - (1)) as usize]
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((name))]))
        });
        if ((index1based)
            > ((*record_0_get_mut()).DeviceNameCount))
        {
            (*record_0_get_mut()).DeviceNameCount =
                index1based;
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct _MCIDevice {
    pub name: [c_char; 64],
    pub description: [c_char; 64],
    pub type_: u32,
    pub canEject: bool,
    pub canPlay: bool,
    pub canRecord: bool,
    pub canSave: bool,
    pub usesDevElem: bool,
    pub hasAudio: bool,
    pub hasVideo: bool,
    pub reqElemFile: bool,
}
impl Default for _MCIDevice {
    fn default() -> Self {
        unsafe {
            _MCIDevice {
                name: [(0 as c_char); 64],
                description: [(0 as c_char); 64],
                type_: 0_u32,
                canEject: false,
                canPlay: false,
                canRecord: false,
                canSave: false,
                usesDevElem: false,
                hasAudio: false,
                hasVideo: false,
                reqElemFile: false,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MCI {}
impl MCI {
pub unsafe fn GetDeviceCount(this: *mut Self) -> u32 {
        let mut rc: u64 = 0_u64;
        let mut sysInfo: tagMCI_SYSINFO_PARMS = <tagMCI_SYSINFO_PARMS>::default();
        let mut count: u32 = 0_u32;
        {
            let mut __tmp_0 =
                { ((&mut sysInfo as *mut tagMCI_SYSINFO_PARMS) as *mut c_void) };
            let mut byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<tagMCI_SYSINFO_PARMS>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
        sysInfo.lpstrReturn = ((&mut count as *mut u32) as *mut c_char);
        sysInfo.dwRetSize = (::std::mem::size_of::<u32>() as u64);
        rc = (unsafe {
            mciSendCommand(
                (-1_i32 as u32),
                2308_u32,
                (((2) | (256)) as u64),
                ((&mut sysInfo as *mut tagMCI_SYSINFO_PARMS) as u64),
            )
        });
        if (rc != 0) {
            return 0_u32;
        }
        return count;
    }
pub unsafe fn GetDeviceName(
        this: *mut Self,
        mut item: u32,
        mut buffer: *mut c_char,
    ) -> bool {
        let mut rc: u64 = 0_u64;
        let mut sysInfo: tagMCI_SYSINFO_PARMS = <tagMCI_SYSINFO_PARMS>::default();
        {
            let mut __tmp_1 =
                { ((&mut sysInfo as *mut tagMCI_SYSINFO_PARMS) as *mut c_void) };
            let mut byte_0 = __tmp_1 as *mut u8;
            for offset in 0..::std::mem::size_of::<tagMCI_SYSINFO_PARMS>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_1
        };
        sysInfo.lpstrReturn = (buffer as *mut c_char);
        sysInfo.dwRetSize = 63_u64;
        sysInfo.dwNumber = (item as u64);
        rc = (unsafe {
            mciSendCommand(
                (-1_i32 as u32),
                2308_u32,
                (((2) | (512)) as u64),
                ((&mut sysInfo as *mut tagMCI_SYSINFO_PARMS) as u64),
            )
        });
        if (rc != 0) {
            return false;
        }
        return true;
    }
pub unsafe fn GetProductName(
        this: *mut Self,
        mut id: u32,
        mut buffer: *mut c_char,
    ) -> bool {
        let mut rc: u64 = 0_u64;
        let mut info: tagMCI_INFO_PARMS = <tagMCI_INFO_PARMS>::default();
        {
            let mut __tmp_2 = { ((&mut info as *mut tagMCI_INFO_PARMS) as *mut c_void) };
            let mut byte_0 = __tmp_2 as *mut u8;
            for offset in 0..::std::mem::size_of::<tagMCI_INFO_PARMS>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_2
        };
        info.lpstrReturn = (buffer as *mut c_char);
        info.dwRetSize = 63_u64;
        rc = (unsafe {
            mciSendCommand(
                id,
                2309_u32,
                (((2) | (256)) as u64),
                ((&mut info as *mut tagMCI_INFO_PARMS) as u64),
            )
        });
        if (rc != 0) {
            return false;
        }
        return true;
    }
pub unsafe fn OpenDevice(this: *mut Self, mut name: *const c_char) -> u32 {
        let mut rc: u64 = 0_u64;
        let mut open: tagMCI_OPEN_PARMS = <tagMCI_OPEN_PARMS>::default();
        {
            let mut __tmp_3 = { ((&mut open as *mut tagMCI_OPEN_PARMS) as *mut c_void) };
            let mut byte_0 = __tmp_3 as *mut u8;
            for offset in 0..::std::mem::size_of::<tagMCI_OPEN_PARMS>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_3
        };
        open.lpstrDeviceType = name;
        rc = (unsafe {
            mciSendCommand(
                0_u32,
                2051_u32,
                (((2) | (8192)) as u64),
                ((&mut open as *mut tagMCI_OPEN_PARMS) as u64),
            )
        });
        if (rc != 0) {
            return 0_u32;
        }
        return (open.wDeviceID);
    }
pub unsafe fn CloseDevice(this: *mut Self, mut id: u32) {
        let mut close: tagMCI_GENERIC_PARMS = <tagMCI_GENERIC_PARMS>::default();
        close.dwCallback = (0_u64);
        if (id != 0) {
            (unsafe {
                mciSendCommand(
                    id,
                    2052_u32,
                    2_u64,
                    ((&mut close as *mut tagMCI_GENERIC_PARMS) as u64),
                )
            });
        }
    }
pub unsafe fn GetDeviceDescription(
        this: *mut Self,
        mut name: *const c_char,
        mut caps: *mut _MCIDevice,
    ) -> bool {
        let mut id: u32 = 0_u32;
        let mut result: u32 = 0_u32;
        (unsafe { cnc_strncpy((*caps).name.as_mut_ptr(), name, 63_usize) });
        if (({
            id = (unsafe { MCI::OpenDevice(this, name) });
            id
        }) == (0_u32))
        {
            return false;
        }
        (unsafe { MCI::GetProductName(this, id, (*caps).description.as_mut_ptr()) });
        if (unsafe { MCI::GetCapability(this, id, 1_u32, (&mut result as *mut u32)) }) {
            (*caps).type_ = result;
        }
        if (unsafe { MCI::GetCapability(this, id, 2_u32, (&mut result as *mut u32)) }) {
            (*caps).canEject = (if ((result) != 0) { true } else { false });
        }
        if (unsafe { MCI::GetCapability(this, id, 3_u32, (&mut result as *mut u32)) }) {
            (*caps).canPlay = (if ((result) != 0) { true } else { false });
        }
        if (unsafe { MCI::GetCapability(this, id, 4_u32, (&mut result as *mut u32)) }) {
            (*caps).canRecord = (if ((result) != 0) { true } else { false });
        }
        if (unsafe { MCI::GetCapability(this, id, 5_u32, (&mut result as *mut u32)) }) {
            (*caps).canSave = (if ((result) != 0) { true } else { false });
        }
        if (unsafe { MCI::GetCapability(this, id, 6_u32, (&mut result as *mut u32)) }) {
            (*caps).usesDevElem = (if ((result) != 0) { true } else { false });
        }
        if (unsafe { MCI::GetCapability(this, id, 7_u32, (&mut result as *mut u32)) }) {
            (*caps).hasAudio = (if ((result) != 0) { true } else { false });
        }
        if (unsafe { MCI::GetCapability(this, id, 8_u32, (&mut result as *mut u32)) }) {
            (*caps).hasVideo = (if ((result) != 0) { true } else { false });
        }
        if (unsafe { MCI::GetCapability(this, id, 9_u32, (&mut result as *mut u32)) }) {
            (*caps).reqElemFile = (if ((result) != 0) { true } else { false });
        }
        (unsafe { MCI::CloseDevice(this, id) });
        return true;
    }
pub unsafe fn GetCapability(
        this: *mut Self,
        mut id: u32,
        mut capItem: u32,
        mut result: *mut u32,
    ) -> bool {
        let mut rc: u64 = 0_u64;
        let mut devCaps: tagMCI_GETDEVCAPS_PARMS = <tagMCI_GETDEVCAPS_PARMS>::default();
        {
            let mut __tmp_4 =
                { ((&mut devCaps as *mut tagMCI_GETDEVCAPS_PARMS) as *mut c_void) };
            let mut byte_0 = __tmp_4 as *mut u8;
            for offset in 0..::std::mem::size_of::<tagMCI_GETDEVCAPS_PARMS>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_4
        };
        devCaps.dwItem = (capItem as u64);
        rc = (unsafe {
            mciSendCommand(
                id,
                2310_u32,
                (((2) | (256)) as u64),
                ((&mut devCaps as *mut tagMCI_GETDEVCAPS_PARMS) as u64),
            )
        });
        if (rc != 0) {
            return false;
        }
        (*result) = devCaps.dwReturn;
        return true;
    }
pub unsafe fn GetDeviceTypeName(this: *mut Self, mut type_: u32) -> *const c_char {
        let mut i: i32 = 0;
        'loop_: while (((*_deviceTypeNames_12_get_mut())
            [(i) as usize]
            .typeID)
            != (0_u32))
        {
            if (((*_deviceTypeNames_12_get_mut())
                [(i) as usize]
                .typeID)
                == (type_))
            {
                return (*_deviceTypeNames_12_get_mut())
                    [(i) as usize]
                    .typeName;
            }
            i.postfix_inc();
        }
        return std::ptr::null();
    }
pub unsafe fn EnumerateDevices(
        this: *mut Self,
        mut callback: Option<unsafe fn(*mut _MCIDevice, *mut c_void) -> bool>,
        mut context: *mut c_void,
    ) -> bool {
        let mut count: u64 = 0_u64;
        let mut i: u64 = 0_u64;
        let mut name: [c_char; 64] = [(0 as c_char); 64];
        let mut device: _MCIDevice = <_MCIDevice>::default();
        count = ((unsafe { MCI::GetDeviceCount(this) }) as u64);
        i = 1_u64;
        'loop_: while ((i) <= (count)) {
            'for_body: {
                (unsafe { MCI::GetDeviceName(this, (i as u32), name.as_mut_ptr()) });
                {
                    let mut __tmp_5 = { ((&mut device as *mut _MCIDevice) as *mut c_void) };
                    let mut byte_0 = __tmp_5 as *mut u8;
                    for offset in 0..::std::mem::size_of::<_MCIDevice>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_5
                };
                if (unsafe {
                    MCI::GetDeviceDescription(
                        this,
                        (name.as_mut_ptr()).cast_const(),
                        (&mut device as *mut _MCIDevice),
                    )
                }) {
                    if !(unsafe { (callback).unwrap()((&mut device as *mut _MCIDevice), context) })
                    {
                        break 'loop_;
                    }
                }
            }
            i.postfix_inc();
        }
        return true;
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct _DeviceType_11 {
    pub typeID: u32,
    pub typeName: *const c_char,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _deviceTypeNames_12_SyncCell<T>(T);
impl<T> std::ops::Deref for _deviceTypeNames_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _deviceTypeNames_12_SyncCell<T> {}
unsafe impl<T> Send for _deviceTypeNames_12_SyncCell<T> {}

unsafe fn __static_init__deviceTypeNames_12() -> _deviceTypeNames_12_SyncCell<[_DeviceType_11; 12]> {
    _deviceTypeNames_12_SyncCell(unsafe { 
        [
            _DeviceType_11 {
                typeID: 1_u32,
                typeName: c"Animation".as_ptr(),
            },
            _DeviceType_11 {
                typeID: 2_u32,
                typeName: c"CD Audio".as_ptr(),
            },
            _DeviceType_11 {
                typeID: 3_u32,
                typeName: c"DAT".as_ptr(),
            },
            _DeviceType_11 {
                typeID: 4_u32,
                typeName: c"Digital Video".as_ptr(),
            },
            _DeviceType_11 {
                typeID: 5_u32,
                typeName: c"Other".as_ptr(),
            },
            _DeviceType_11 {
                typeID: 6_u32,
                typeName: c"Overlay".as_ptr(),
            },
            _DeviceType_11 {
                typeID: 7_u32,
                typeName: c"Scanner".as_ptr(),
            },
            _DeviceType_11 {
                typeID: 8_u32,
                typeName: c"MIDI Sequencer".as_ptr(),
            },
            _DeviceType_11 {
                typeID: 9_u32,
                typeName: c"VCR".as_ptr(),
            },
            _DeviceType_11 {
                typeID: 10_u32,
                typeName: c"VideoDisc".as_ptr(),
            },
            _DeviceType_11 {
                typeID: 11_u32,
                typeName: c"Wave Audio".as_ptr(),
            },
            _DeviceType_11 {
                typeID: 0_u32,
                typeName: std::ptr::null(),
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _deviceTypeNames_12: std::sync::OnceLock<_deviceTypeNames_12_SyncCell<[_DeviceType_11; 12]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _deviceTypeNames_12_get() -> &'static [_DeviceType_11; 12] {
    &_deviceTypeNames_12.get_or_init(|| unsafe { __static_init__deviceTypeNames_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _deviceTypeNames_12_get_mut() -> &'static mut [_DeviceType_11; 12] {
    let cell = _deviceTypeNames_12.get_or_init(|| unsafe { __static_init__deviceTypeNames_12() });
    &mut (*(cell as *const _deviceTypeNames_12_SyncCell<[_DeviceType_11; 12]> as *mut _deviceTypeNames_12_SyncCell<[_DeviceType_11; 12]>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *record_0_get();
}
