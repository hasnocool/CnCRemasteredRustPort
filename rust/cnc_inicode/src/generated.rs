use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BigInt {
    pub Limb: [u64; 4],
}
impl BigInt {
pub unsafe fn construct_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).Limb).write([0_u64; 4]);
        (*this).Limb[(0) as usize] = (v as u64);
        (*this).Limb[(1) as usize] = {
            (*this).Limb[(2) as usize] = {
                (*this).Limb[(3) as usize] = 0_u64;
                (*this).Limb[(3) as usize]
            };
            (*this).Limb[(2) as usize]
        };
    }
pub unsafe fn DERDecode(this: *mut Self, mut data: *mut u8) {
        (*this).Limb[(0) as usize] = {
            (*this).Limb[(1) as usize] = {
                (*this).Limb[(2) as usize] = {
                    (*this).Limb[(3) as usize] = 0_u64;
                    (*this).Limb[(3) as usize]
                };
                (*this).Limb[(2) as usize]
            };
            (*this).Limb[(1) as usize]
        };
        if !(!(data).is_null()) {
            return;
        }
        let mut n: u32 = ((*data.offset((0) as isize)) as u32);
        if ((n) > (8_u32)) {
            n = 8_u32;
        }
        {
            let mut i: u32 = 0_u32;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    (*this).Limb[(0) as usize] |=
                        (((*data.offset(((1_u32).wrapping_add(i)) as isize)) as u64)
                            << ((8_u32).wrapping_mul(i)));
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Decode_ASCII(this: *mut Self, mut text: *const c_char) -> BigInt {
        let mut r: BigInt = std::mem::zeroed();
        if !(text).is_null() {
            {
                let mut p: *const c_char = text;
                'loop_: while (((*p) as i32) >= (('0' as c_char) as i32))
                    && (((*p) as i32) <= (('9' as c_char) as i32))
                {
                    'for_body: {
                        r.Limb[(0) as usize] = ((r.Limb[(0) as usize]).wrapping_mul(10_u64))
                            .wrapping_add(
                                ((((*p) as i32) - (('0' as c_char) as i32)) as u64),
                            );
                    }
                    p.postfix_inc();
                }
            }
        }
        return r;
    }
pub unsafe fn exp_b_mod_c(this: *mut Self, exp: *const BigInt, mod_: *const BigInt) -> BigInt {
        let mut r: BigInt = std::mem::zeroed();
        let mut m: u64 = (*mod_).Limb[(0) as usize];
        if ((m) == (0_u64)) {
            return r;
        }
        let mut base: u64 = ((*this).Limb[(0) as usize]).wrapping_rem(m);
        let mut e: u64 = (*exp).Limb[(0) as usize];
        let mut acc: u64 = (1_u64).wrapping_rem(m);
        'loop_: while (e != 0) {
            if (((e) & (1_u64)) != 0) {
                acc = ((((acc as u128).wrapping_mul((base as u128))).wrapping_rem((m as u128)))
                    as u64);
            }
            base =
                ((((base as u128).wrapping_mul((base as u128))).wrapping_rem((m as u128))) as u64);
            e >>= 1;
        }
        r.Limb[(0) as usize] = acc;
        return r;
    }
}
impl Default for BigInt {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BigInt = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SHAEngine {
    pub HashValue: u64,
}
impl Default for SHAEngine {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SHAEngine = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WWMessageBoxClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCFileClass {
    pub FileName: [c_char; 256],
}
impl CCFileClass {
pub unsafe fn construct(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).FileName).write([(0 as c_char); 256]);
        (*this).FileName[(0) as usize] = ('\0' as c_char);
        if !(filename).is_null() {
            (unsafe {
                cnc_sprintf((*this).FileName.as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((filename))]))
            });
        }
    }
pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i32) -> i32 {
        (*record_9_get_mut())
            .FileReadCalls
            .postfix_inc();
        let mut n: i32 = if ((size)
            < ((*record_9_get_mut()).FileContentLen))
        {
            size
        } else {
            (*record_9_get_mut()).FileContentLen
        };
        if (!(buffer).is_null()) && ((n) > (0)) {
            {
                let mut __tmp_7 = { (n as usize) };
                if __tmp_7 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*record_9_get_mut())
                            .FileContent
                            .as_mut_ptr() as *const c_void),
                        buffer,
                        __tmp_7,
                    )
                }
                buffer
            };
        }
        return n;
    }
pub unsafe fn Set_Name(this: *mut Self, mut filename: *const c_char) {
        (*record_9_get_mut())
            .SetNameCalls
            .postfix_inc();
        (*this).FileName[(0) as usize] = ('\0' as c_char);
        if !(filename).is_null() {
            (unsafe {
                cnc_sprintf((*this).FileName.as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((filename))]))
            });
        }
        (unsafe {
            cnc_sprintf((*record_9_get_mut())
                    .LastFileName
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str(((*this).FileName.as_mut_ptr()))]))
        });
    }
pub unsafe fn Cache(this: *mut Self, mut size: i32) {
        (*record_9_get_mut())
            .FileCacheCalls
            .postfix_inc();
    }
pub unsafe fn Open(this: *mut Self, mut mode: i32) {
        (*record_9_get_mut())
            .FileOpenCalls
            .postfix_inc();
    }
pub unsafe fn Write(this: *mut Self, mut buffer: *const c_void, mut size: i32) -> i32 {
        (*record_9_get_mut())
            .FileWriteCalls
            .postfix_inc();
        if (!(buffer).is_null()) && ((size) > (0)) {
            let mut room: i32 = ((::std::mem::size_of::<[u8; 8192]>() as i32)
                - ((*record_9_get_mut()).WrittenLen));
            let mut n: i32 = if ((size) < (room)) { size } else { room };
            if ((n) > (0)) {
                {
                    let mut __tmp_8 = {
                        ((*record_9_get_mut())
                            .Written
                            .as_mut_ptr()
                            .offset(
                                ((*record_9_get_mut())
                                    .WrittenLen) as isize,
                            ) as *mut c_void)
                    };
                    let mut __tmp_9 = { (n as usize) };
                    if __tmp_9 != 0 {
                        ::std::ptr::copy_nonoverlapping(buffer, __tmp_8, __tmp_9)
                    }
                    __tmp_8
                };
            }
            (*record_9_get_mut()).WrittenLen += (n as i32);
            return n;
        }
        return 0;
    }
pub unsafe fn Close(this: *mut Self) {
        (*record_9_get_mut())
            .FileCloseCalls
            .postfix_inc();
    }
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScenarioClass {
    pub IntroMovie: [c_char; 32],
    pub BriefMovie: [c_char; 32],
    pub WinMovie: [c_char; 32],
    pub LoseMovie: [c_char; 32],
    pub ActionMovie: [c_char; 32],
    pub BriefingText: [c_char; 1024],
    pub TransitTheme: i32,
    pub PlayerHouse: i32,
    pub CarryOverPercent: i32,
    pub CarryOverMoney: i32,
    pub CarryOverCap: i32,
    pub Percent: i32,
    pub IsToCarryOver: i32,
    pub IsToInherit: i32,
}
impl Default for ScenarioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScenarioClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ThemeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseTypeClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionClass {
    pub Type: i32,
}
impl Default for SessionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_5 {
    pub InitialCredits: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub IsHuman: bool,
    pub Credits: i32,
    pub Control: anon_5,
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
#[derive(Copy, Clone, Default)]
pub struct TeamTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TriggerClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TerrainClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct VesselClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InfantryClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OverlayClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SmudgeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MapClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BaseClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InicodeStubRecord {
    pub GetStringCalls: i32,
    pub GetIntCalls: i32,
    pub MessageBoxCalls: i32,
    pub LastMsg1: i32,
    pub LastMsg2: i32,
    pub ReadINICalls: [i32; 13],
    pub CallBackCalls: i32,
    pub AssignHousesCalls: i32,
    pub CRCCalls: i32,
    pub FileReadCalls: i32,
    pub FileWriteCalls: i32,
    pub FileOpenCalls: i32,
    pub FileCloseCalls: i32,
    pub FileCacheCalls: i32,
    pub SetNameCalls: i32,
    pub LastFileName: [c_char; 256],
    pub FileContent: [c_char; 8192],
    pub FileContentLen: i32,
    pub Written: [u8; 8192],
    pub WrittenLen: i32,
    pub BinLengthFail: i32,
    pub MapBinaryCalls: i32,
    pub MapBinaryResult: i32,
    pub AllocCalls: i32,
    pub ThemeValue: i32,
    pub ThemeCalls: i32,
    pub LastThemeNameHash: i64,
    pub HouseValue: i32,
    pub HouseFromNameCalls: i32,
    pub LastHouseNameHash: i64,
    pub IniVersion: u32,
    pub PlayerHouseIdx: i32,
    pub ErrorExitCalls: i32,
    pub LastErrorHash: i64,
}
impl Default for InicodeStubRecord {
    fn default() -> Self {
        unsafe {
            InicodeStubRecord {
                GetStringCalls: 0_i32,
                GetIntCalls: 0_i32,
                MessageBoxCalls: 0_i32,
                LastMsg1: 0_i32,
                LastMsg2: 0_i32,
                ReadINICalls: [0_i32; 13],
                CallBackCalls: 0_i32,
                AssignHousesCalls: 0_i32,
                CRCCalls: 0_i32,
                FileReadCalls: 0_i32,
                FileWriteCalls: 0_i32,
                FileOpenCalls: 0_i32,
                FileCloseCalls: 0_i32,
                FileCacheCalls: 0_i32,
                SetNameCalls: 0_i32,
                LastFileName: [(0 as c_char); 256],
                FileContent: [(0 as c_char); 8192],
                FileContentLen: 0_i32,
                Written: [0_u8; 8192],
                WrittenLen: 0_i32,
                BinLengthFail: 0_i32,
                MapBinaryCalls: 0_i32,
                MapBinaryResult: 0_i32,
                AllocCalls: 0_i32,
                ThemeValue: 0_i32,
                ThemeCalls: 0_i32,
                LastThemeNameHash: 0_i64,
                HouseValue: 0_i32,
                HouseFromNameCalls: 0_i32,
                LastHouseNameHash: 0_i64,
                IniVersion: 0_u32,
                PlayerHouseIdx: 0_i32,
                ErrorExitCalls: 0_i32,
                LastErrorHash: 0_i64,
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct record_9_SyncCell<T>(T);
impl<T> std::ops::Deref for record_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for record_9_SyncCell<T> {}
unsafe impl<T> Send for record_9_SyncCell<T> {}

unsafe fn __static_init_record_9() -> record_9_SyncCell<InicodeStubRecord> {
    record_9_SyncCell(unsafe {  <InicodeStubRecord>::default()
    })
}

/// The static, initialised exactly once.
pub static record_9: std::sync::OnceLock<record_9_SyncCell<InicodeStubRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn record_9_get() -> &'static InicodeStubRecord {
    &record_9.get_or_init(|| unsafe { __static_init_record_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn record_9_get_mut() -> &'static mut InicodeStubRecord {
    let cell = record_9.get_or_init(|| unsafe { __static_init_record_9() });
    &mut (*(cell as *const record_9_SyncCell<InicodeStubRecord> as *mut record_9_SyncCell<InicodeStubRecord>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct messageBox_10_SyncCell<T>(T);
impl<T> std::ops::Deref for messageBox_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for messageBox_10_SyncCell<T> {}
unsafe impl<T> Send for messageBox_10_SyncCell<T> {}

unsafe fn __static_init_messageBox_10() -> messageBox_10_SyncCell<WWMessageBoxClass> {
    messageBox_10_SyncCell(unsafe {  <WWMessageBoxClass>::default()
    })
}

/// The static, initialised exactly once.
pub static messageBox_10: std::sync::OnceLock<messageBox_10_SyncCell<WWMessageBoxClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn messageBox_10_get() -> &'static WWMessageBoxClass {
    &messageBox_10.get_or_init(|| unsafe { __static_init_messageBox_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn messageBox_10_get_mut() -> &'static mut WWMessageBoxClass {
    let cell = messageBox_10.get_or_init(|| unsafe { __static_init_messageBox_10() });
    &mut (*(cell as *const messageBox_10_SyncCell<WWMessageBoxClass> as *mut messageBox_10_SyncCell<WWMessageBoxClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTable_11_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTable_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTable_11_SyncCell<T> {}
unsafe impl<T> Send for HouseTable_11_SyncCell<T> {}

unsafe fn __static_init_HouseTable_11() -> HouseTable_11_SyncCell<[HouseClass; 16]> {
    HouseTable_11_SyncCell(unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static HouseTable_11: std::sync::OnceLock<HouseTable_11_SyncCell<[HouseClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_11_get() -> &'static [HouseClass; 16] {
    &HouseTable_11.get_or_init(|| unsafe { __static_init_HouseTable_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_11_get_mut() -> &'static mut [HouseClass; 16] {
    let cell = HouseTable_11.get_or_init(|| unsafe { __static_init_HouseTable_11() });
    &mut (*(cell as *const HouseTable_11_SyncCell<[HouseClass; 16]> as *mut HouseTable_11_SyncCell<[HouseClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _staging_buffer_0_SyncCell<T>(T);
impl<T> std::ops::Deref for _staging_buffer_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _staging_buffer_0_SyncCell<T> {}
unsafe impl<T> Send for _staging_buffer_0_SyncCell<T> {}

unsafe fn __static_init__staging_buffer_0() -> _staging_buffer_0_SyncCell<[c_char; 32000]> {
    _staging_buffer_0_SyncCell(unsafe {  [(0 as c_char); 32000]
    })
}

/// The static, initialised exactly once.
pub static _staging_buffer_0: std::sync::OnceLock<_staging_buffer_0_SyncCell<[c_char; 32000]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _staging_buffer_0_get() -> &'static [c_char; 32000] {
    &_staging_buffer_0.get_or_init(|| unsafe { __static_init__staging_buffer_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _staging_buffer_0_get_mut() -> &'static mut [c_char; 32000] {
    let cell = _staging_buffer_0.get_or_init(|| unsafe { __static_init__staging_buffer_0() });
    &mut (*(cell as *const _staging_buffer_0_SyncCell<[c_char; 32000]> as *mut _staging_buffer_0_SyncCell<[c_char; 32000]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioCRC_1_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioCRC_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioCRC_1_SyncCell<T> {}
unsafe impl<T> Send for ScenarioCRC_1_SyncCell<T> {}

unsafe fn __static_init_ScenarioCRC_1() -> ScenarioCRC_1_SyncCell<u32> {
    ScenarioCRC_1_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static ScenarioCRC_1: std::sync::OnceLock<ScenarioCRC_1_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioCRC_1_get() -> &'static u32 {
    &ScenarioCRC_1.get_or_init(|| unsafe { __static_init_ScenarioCRC_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioCRC_1_get_mut() -> &'static mut u32 {
    let cell = ScenarioCRC_1.get_or_init(|| unsafe { __static_init_ScenarioCRC_1() });
    &mut (*(cell as *const ScenarioCRC_1_SyncCell<u32> as *mut ScenarioCRC_1_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scen_2_SyncCell<T>(T);
impl<T> std::ops::Deref for Scen_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scen_2_SyncCell<T> {}
unsafe impl<T> Send for Scen_2_SyncCell<T> {}

unsafe fn __static_init_Scen_2() -> Scen_2_SyncCell<ScenarioClass> {
    Scen_2_SyncCell(unsafe {
    {
        let mut __v: ScenarioClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Scen_2: std::sync::OnceLock<Scen_2_SyncCell<ScenarioClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scen_2_get() -> &'static ScenarioClass {
    &Scen_2.get_or_init(|| unsafe { __static_init_Scen_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scen_2_get_mut() -> &'static mut ScenarioClass {
    let cell = Scen_2.get_or_init(|| unsafe { __static_init_Scen_2() });
    &mut (*(cell as *const Scen_2_SyncCell<ScenarioClass> as *mut Scen_2_SyncCell<ScenarioClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theme_3_SyncCell<T>(T);
impl<T> std::ops::Deref for Theme_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theme_3_SyncCell<T> {}
unsafe impl<T> Send for Theme_3_SyncCell<T> {}

unsafe fn __static_init_Theme_3() -> Theme_3_SyncCell<ThemeClass> {
    Theme_3_SyncCell(unsafe {  <ThemeClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Theme_3: std::sync::OnceLock<Theme_3_SyncCell<ThemeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theme_3_get() -> &'static ThemeClass {
    &Theme_3.get_or_init(|| unsafe { __static_init_Theme_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theme_3_get_mut() -> &'static mut ThemeClass {
    let cell = Theme_3.get_or_init(|| unsafe { __static_init_Theme_3() });
    &mut (*(cell as *const Theme_3_SyncCell<ThemeClass> as *mut Theme_3_SyncCell<ThemeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_4_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_4_SyncCell<T> {}
unsafe impl<T> Send for Session_4_SyncCell<T> {}

unsafe fn __static_init_Session_4() -> Session_4_SyncCell<SessionClass> {
    Session_4_SyncCell(unsafe {
    {
        let mut __v: SessionClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Session_4: std::sync::OnceLock<Session_4_SyncCell<SessionClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_4_get() -> &'static SessionClass {
    &Session_4.get_or_init(|| unsafe { __static_init_Session_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_4_get_mut() -> &'static mut SessionClass {
    let cell = Session_4.get_or_init(|| unsafe { __static_init_Session_4() });
    &mut (*(cell as *const Session_4_SyncCell<SessionClass> as *mut Session_4_SyncCell<SessionClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_6_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_6_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_6_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_6() -> PlayerPtr_6_SyncCell<*mut HouseClass> {
    PlayerPtr_6_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_6: std::sync::OnceLock<PlayerPtr_6_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_6_get() -> &'static *mut HouseClass {
    &PlayerPtr_6.get_or_init(|| unsafe { __static_init_PlayerPtr_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_6_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_6.get_or_init(|| unsafe { __static_init_PlayerPtr_6() });
    &mut (*(cell as *const PlayerPtr_6_SyncCell<*mut HouseClass> as *mut PlayerPtr_6_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_7_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_7_SyncCell<T> {}
unsafe impl<T> Send for Map_7_SyncCell<T> {}

unsafe fn __static_init_Map_7() -> Map_7_SyncCell<MapClass> {
    Map_7_SyncCell(unsafe {  <MapClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Map_7: std::sync::OnceLock<Map_7_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_7_get() -> &'static MapClass {
    &Map_7.get_or_init(|| unsafe { __static_init_Map_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_7_get_mut() -> &'static mut MapClass {
    let cell = Map_7.get_or_init(|| unsafe { __static_init_Map_7() });
    &mut (*(cell as *const Map_7_SyncCell<MapClass> as *mut Map_7_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Base_8_SyncCell<T>(T);
impl<T> std::ops::Deref for Base_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Base_8_SyncCell<T> {}
unsafe impl<T> Send for Base_8_SyncCell<T> {}

unsafe fn __static_init_Base_8() -> Base_8_SyncCell<BaseClass> {
    Base_8_SyncCell(unsafe {  <BaseClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Base_8: std::sync::OnceLock<Base_8_SyncCell<BaseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Base_8_get() -> &'static BaseClass {
    &Base_8.get_or_init(|| unsafe { __static_init_Base_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Base_8_get_mut() -> &'static mut BaseClass {
    let cell = Base_8.get_or_init(|| unsafe { __static_init_Base_8() });
    &mut (*(cell as *const Base_8_SyncCell<BaseClass> as *mut Base_8_SyncCell<BaseClass>)).0
}
pub unsafe fn hash_cstr(mut s: *const c_char) -> i64 {
    let mut h: u64 = 5381_u64;
    if !(s).is_null() {
        {
            let mut p: *const u8 = (s as *const u8);
            'loop_: while ((*p) != 0) {
                'for_body: {
                    h = ((h).wrapping_mul(33_u64)).wrapping_add(((*p) as u64));
                }
                p.postfix_inc();
            }
        }
    }
    return (h as i64);
}

impl SHAEngine {
pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).HashValue).write(5381_u64);
    }
pub unsafe fn Hash(this: *mut Self, mut data: *const c_void, mut length: i32) {
        let mut p: *const u8 = (data as *const u8);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (length)) {
                'for_body: {
                    (*this).HashValue = (((*this).HashValue).wrapping_mul(33_u64))
                        .wrapping_add(((*p.offset((i) as isize)) as u64));
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Result(this: *const Self, mut result: *mut c_void) -> i32 {
        let mut out: *mut u8 = (result as *mut u8);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (20)) {
                'for_body: {
                    (*out.offset((i) as isize)) = (((((*this).HashValue) >> ((8) * ((i) & (3))))
                        .wrapping_add((((i) * (7)) as u64)))
                        as u8);
                }
                i.postfix_inc();
            }
        }
        return 20;
    }
}

pub unsafe fn ci_equal(
    mut a: *const c_char,
    mut b: *const c_char,
    mut n: i32,
) -> bool {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                if ((unsafe { cnc_tolower((((*a.offset((i) as isize)) as u8) as i32)) })
                    != (unsafe { cnc_tolower((((*b.offset((i) as isize)) as u8) as i32)) }))
                {
                    return false;
                }
            }
            i.postfix_inc();
        }
    }
    return true;
}
pub unsafe fn ini_find_value(
    mut ini: *const c_char,
    mut section: *const c_char,
    mut key: *const c_char,
    mut value_out: *mut c_char,
    mut size: u32,
) -> bool {
    if ((!(!(ini).is_null())) || (!(!(section).is_null()))) || (!(!(key).is_null())) {
        return false;
    }
    let mut seclen: i32 = ((cnc_strlen(section)) as i32);
    let mut p: *const c_char = ini;
    let mut in_section: bool = false;
    'loop_: while ((*p) != 0) {
        let mut eol: *const c_char =
            (cnc_strchr(p, (('\n' as c_char) as i32)) as *const c_char);
        let mut linelen: i32 = if !(eol).is_null() {
            ((((eol as usize - p as usize) / ::std::mem::size_of::<c_char>()) as i64) as i32)
        } else {
            ((cnc_strlen(p)) as i32)
        };
        'loop__2: while ((linelen) > (0))
            && (((((*p.offset(((linelen) - (1)) as isize)) as i32)
                == (('\r' as c_char) as i32))
                || (((*p.offset(((linelen) - (1)) as isize)) as i32)
                    == ((' ' as c_char) as i32)))
                || (((*p.offset(((linelen) - (1)) as isize)) as i32)
                    == (('\t' as c_char) as i32)))
        {
            linelen.postfix_dec();
        }
        let mut s: *const c_char = p;
        'loop__3: while ((s) < (p.offset((linelen) as isize)))
            && ((((*s) as i32) == ((' ' as c_char) as i32))
                || (((*s) as i32) == (('\t' as c_char) as i32)))
        {
            s.postfix_inc();
        }
        let mut slen: i32 = ((((p.offset((linelen) as isize) as usize - s as usize)
            / ::std::mem::size_of::<c_char>()) as i64) as i32);
        if ((slen) > (0)) && (((*s) as i32) == (('[' as c_char) as i32)) {
            in_section = (((slen) > ((seclen) + (1)))
                && (unsafe { ci_equal(s.offset((1) as isize), section, seclen) }))
                && (((*s.offset(((1) + (seclen)) as isize)) as i32)
                    == ((']' as c_char) as i32));
        } else if (in_section) && ((slen) > (0)) {
            let mut eq: *const c_char = std::ptr::null();
            {
                let mut i: i32 = 0;
                'loop__4: while ((i) < (slen)) {
                    'for_body: {
                        if (((*s.offset((i) as isize)) as i32) == (('=' as c_char) as i32)) {
                            eq = s.offset((i) as isize);
                            break 'loop__4;
                        }
                    }
                    i.postfix_inc();
                }
            }
            if !(eq).is_null() {
                let mut ke: *const c_char = eq;
                'loop__5: while ((ke) > (s))
                    && ((((*ke.offset((-1_i32) as isize)) as i32)
                        == ((' ' as c_char) as i32))
                        || (((*ke.offset((-1_i32) as isize)) as i32)
                            == (('\t' as c_char) as i32)))
                {
                    ke.postfix_dec();
                }
                let mut klen: i32 = ((((ke as usize - s as usize)
                    / ::std::mem::size_of::<c_char>())
                    as i64) as i32);
                if ((klen) == ((cnc_strlen(key)) as i32))
                    && (unsafe { ci_equal(s, key, klen) })
                {
                    let mut v: *const c_char = eq.offset((1) as isize);
                    'loop__6: while ((v) < (s.offset((slen) as isize)))
                        && ((((*v) as i32) == ((' ' as c_char) as i32))
                            || (((*v) as i32) == (('\t' as c_char) as i32)))
                    {
                        v.postfix_inc();
                    }
                    let mut vlen: i32 = ((((s.offset((slen) as isize) as usize - v as usize)
                        / ::std::mem::size_of::<c_char>())
                        as i64) as i32);
                    let mut n: u32 = if ((vlen as u32) < ((size).wrapping_sub(1_u32))) {
                        (vlen as u32)
                    } else {
                        (size).wrapping_sub(1_u32)
                    };
                    {
                        let mut __tmp_1 = { (value_out as *mut c_void) };
                        let mut __tmp_2 = { (v as *const c_void) };
                        let mut __tmp_3 = { (n as usize) };
                        if __tmp_3 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_2, __tmp_1, __tmp_3)
                        }
                        __tmp_1
                    };
                    (*value_out.offset((n) as isize)) = ('\0' as c_char);
                    return true;
                }
            }
        }
        if !(!(eol).is_null()) {
            break;
        }
        p = eol.offset((1) as isize);
    }
    return false;
}
pub unsafe fn WWGetPrivateProfileString(
    mut section: *const c_char,
    mut key: *const c_char,
    mut def: *const c_char,
    mut buffer: *mut c_char,
    mut size: u32,
    mut ini: *const c_char,
) -> i32 {
    (*record_9_get_mut())
        .GetStringCalls
        .postfix_inc();
    if (!(!(buffer).is_null())) || ((size) == (0_u32)) {
        return 0;
    }
    (*buffer.offset((0) as isize)) = ('\0' as c_char);
    if !(!(key).is_null()) {
        if (!(section).is_null()) && (!(ini).is_null()) {
            let mut seclen: i32 = ((cnc_strlen(section)) as i32);
            let mut used: u32 = 0_u32;
            let mut in_section: bool = false;
            let mut p: *const c_char = ini;
            'loop_: while ((*p) != 0) {
                let mut eol: *const c_char =
                    (cnc_strchr(p, (('\n' as c_char) as i32)) as *const c_char);
                let mut linelen: i32 = if !(eol).is_null() {
                    ((((eol as usize - p as usize) / ::std::mem::size_of::<c_char>()) as i64)
                        as i32)
                } else {
                    ((cnc_strlen(p)) as i32)
                };
                'loop__7: while ((linelen) > (0))
                    && (((((*p.offset(((linelen) - (1)) as isize)) as i32)
                        == (('\r' as c_char) as i32))
                        || (((*p.offset(((linelen) - (1)) as isize)) as i32)
                            == ((' ' as c_char) as i32)))
                        || (((*p.offset(((linelen) - (1)) as isize)) as i32)
                            == (('\t' as c_char) as i32)))
                {
                    linelen.postfix_dec();
                }
                let mut s: *const c_char = p;
                'loop__8: while ((s) < (p.offset((linelen) as isize)))
                    && ((((*s) as i32) == ((' ' as c_char) as i32))
                        || (((*s) as i32) == (('\t' as c_char) as i32)))
                {
                    s.postfix_inc();
                }
                let mut slen: i32 = ((((p.offset((linelen) as isize) as usize - s as usize)
                    / ::std::mem::size_of::<c_char>())
                    as i64) as i32);
                if ((slen) > (0)) && (((*s) as i32) == (('[' as c_char) as i32)) {
                    in_section = (((slen) > ((seclen) + (1)))
                        && (unsafe { ci_equal(s.offset((1) as isize), section, seclen) }))
                        && (((*s.offset(((1) + (seclen)) as isize)) as i32)
                            == ((']' as c_char) as i32));
                } else if (in_section) && ((slen) > (0)) {
                    let mut eq: *const c_char = std::ptr::null();
                    {
                        let mut i: i32 = 0;
                        'loop__9: while ((i) < (slen)) {
                            'for_body: {
                                if (((*s.offset((i) as isize)) as i32)
                                    == (('=' as c_char) as i32))
                                {
                                    eq = s.offset((i) as isize);
                                    break 'loop__9;
                                }
                            }
                            i.postfix_inc();
                        }
                    }
                    if !(eq).is_null() {
                        let mut ke: *const c_char = eq;
                        'loop__10: while ((ke) > (s))
                            && ((((*ke.offset((-1_i32) as isize)) as i32)
                                == ((' ' as c_char) as i32))
                                || (((*ke.offset((-1_i32) as isize)) as i32)
                                    == (('\t' as c_char) as i32)))
                        {
                            ke.postfix_dec();
                        }
                        let mut klen: i32 = ((((ke as usize - s as usize)
                            / ::std::mem::size_of::<c_char>())
                            as i64) as i32);
                        if ((((used).wrapping_add((klen as u32))).wrapping_add(1_u32)) < (size)) {
                            {
                                let mut __tmp_4 =
                                    { (buffer.offset((used) as isize) as *mut c_void) };
                                let mut __tmp_5 = { (s as *const c_void) };
                                let mut __tmp_6 = { (klen as usize) };
                                if __tmp_6 != 0 {
                                    ::std::ptr::copy_nonoverlapping(__tmp_5, __tmp_4, __tmp_6)
                                }
                                __tmp_4
                            };
                            used = (used).wrapping_add((klen as u32));
                            (*buffer.offset((used.postfix_inc()) as isize)) =
                                ('\0' as c_char);
                        }
                    }
                }
                if !(!(eol).is_null()) {
                    break;
                }
                p = eol.offset((1) as isize);
            }
            if ((used) < (size)) {
                (*buffer.offset((used) as isize)) = ('\0' as c_char);
            }
        }
        return ((cnc_strlen((buffer).cast_const())) as i32);
    }
    let mut tmp: [c_char; 1024] = [(0 as c_char); 1024];
    if (unsafe {
        let _value_out: *mut c_char = tmp.as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 1024]>() as u32);
        ini_find_value(ini, section, key, _value_out, _size)
    }) {
        (unsafe {
            cnc_sprintf(buffer as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((tmp.as_mut_ptr()))]))
        });
    } else if !(def).is_null() {
        (unsafe {
            cnc_sprintf(buffer as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((def))]))
        });
    }
    return ((cnc_strlen((buffer).cast_const())) as i32);
}
pub unsafe fn WWGetPrivateProfileInt(
    mut section: *const c_char,
    mut key: *const c_char,
    mut def: i32,
    mut ini: *const c_char,
) -> i32 {
    (*record_9_get_mut())
        .GetIntCalls
        .postfix_inc();
    let mut tmp: [c_char; 1024] = [(0 as c_char); 1024];
    if (unsafe {
        let _value_out: *mut c_char = tmp.as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 1024]>() as u32);
        ini_find_value(ini, section, key, _value_out, _size)
    }) {
        return (unsafe { cnc_atoi((tmp.as_mut_ptr()).cast_const()) });
    }
    return def;
}
impl WWMessageBoxClass {
    pub unsafe fn Process(this: *mut Self, mut message: i32, mut button: i32) {
        (*record_9_get_mut())
            .MessageBoxCalls
            .postfix_inc();
        (*record_9_get_mut()).LastMsg1 = message;
        (*record_9_get_mut()).LastMsg2 = button;
    }
}
pub unsafe fn WWMessageBox() -> *mut WWMessageBoxClass {
    return &mut (*messageBox_10_get_mut());
}

pub unsafe fn Add_CRC(mut crc: *mut u32, mut value: u32) {
    (*record_9_get_mut())
        .CRCCalls
        .postfix_inc();
    if !(crc).is_null() {
        (*crc) = (((*crc).wrapping_mul(33_u32)).wrapping_add(value)).wrapping_add(1_u32);
    }
}
pub unsafe fn Ini_Binary_Version() -> u32 {
    return (*record_9_get_mut()).IniVersion;
}
pub unsafe fn Alloc(mut size: u32, mut flags: i32) -> *mut c_void {
    (*record_9_get_mut())
        .AllocCalls
        .postfix_inc();
    return cnc_malloc((size as usize));
}
pub unsafe fn Free(mut ptr: *mut c_void) {
    cnc_free(ptr);
}
pub unsafe fn Print_Error_End_Exit(mut message: *const c_char) {
    (*record_9_get_mut())
        .ErrorExitCalls
        .postfix_inc();
    (*record_9_get_mut()).LastErrorHash =
        (unsafe { hash_cstr(message) });
}
pub unsafe fn bin_cursor(mut buffer: *mut c_char) -> u32 {
    let mut n: u32 = 0_u32;
    {
        let mut __tmp_10 = { ((&mut n as *mut u32) as *mut c_void) };
        let mut __tmp_11 = { (buffer as *const c_void) };
        if ::std::mem::size_of::<u32>() != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_11, __tmp_10, ::std::mem::size_of::<u32>())
        }
        __tmp_10
    };
    return n;
}
pub unsafe fn bin_set_cursor(mut buffer: *mut c_char, mut n: u32) {
    {
        let mut __tmp_12 = { (buffer as *mut c_void) };
        let mut __tmp_13 = { ((&mut n as *mut u32) as *const c_void) };
        if ::std::mem::size_of::<u32>() != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_13, __tmp_12, ::std::mem::size_of::<u32>())
        }
        __tmp_12
    };
}
pub unsafe fn Write_Bin_Init(mut buffer: *mut c_char, mut size: u32) {
    if !(buffer).is_null() {
        (unsafe { bin_set_cursor(buffer, 0_u32) });
    }
}
pub unsafe fn Write_Bin_String(
    mut str: *const c_char,
    mut len: i32,
    mut buffer: *mut c_char,
) {
    if ((!(!(buffer).is_null())) || (!(!(str).is_null()))) || ((len) <= (0)) {
        return;
    }
    let mut cur: u32 = (unsafe { bin_cursor(buffer) });
    {
        let mut __tmp_14 =
            { (buffer.offset((4) as isize).offset((cur) as isize) as *mut c_void) };
        let mut __tmp_15 = { (str as *const c_void) };
        let mut __tmp_16 = { (len as usize) };
        if __tmp_16 != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_15, __tmp_14, __tmp_16)
        }
        __tmp_14
    };
    (unsafe { bin_set_cursor(buffer, (cur).wrapping_add((len as u32))) });
}
pub unsafe fn Write_Bin_Num(
    mut ptr: *mut c_void,
    mut size: i32,
    mut buffer: *mut c_char,
) {
    if ((!(!(buffer).is_null())) || (!(!(ptr).is_null()))) || ((size) <= (0)) {
        return;
    }
    let mut cur: u32 = (unsafe { bin_cursor(buffer) });
    {
        let mut __tmp_17 =
            { (buffer.offset((4) as isize).offset((cur) as isize) as *mut c_void) };
        let mut __tmp_18 = { (ptr).cast_const() };
        let mut __tmp_19 = { (size as usize) };
        if __tmp_19 != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_18, __tmp_17, __tmp_19)
        }
        __tmp_17
    };
    (unsafe { bin_set_cursor(buffer, (cur).wrapping_add((size as u32))) });
}
pub unsafe fn Write_Bin_Length(mut buffer: *mut c_char) -> i32 {
    if ((*record_9_get_mut()).BinLengthFail != 0) {
        return -1_i32;
    }
    if !(!(buffer).is_null()) {
        return -1_i32;
    }
    return (((4_u32).wrapping_add((unsafe { bin_cursor(buffer) }))) as i32);
}
impl ThemeClass {
    pub unsafe fn From_Name(this: *mut Self, mut name: *const c_char) -> i32 {
        (*record_9_get_mut())
            .ThemeCalls
            .postfix_inc();
        (*record_9_get_mut()).LastThemeNameHash =
            (unsafe { hash_cstr(name) });
        return (*record_9_get_mut()).ThemeValue;
    }
}
impl HouseTypeClass {
    pub unsafe fn From_Name(mut name: *const c_char) -> i32 {
        (*record_9_get_mut())
            .HouseFromNameCalls
            .postfix_inc();
        (*record_9_get_mut()).LastHouseNameHash =
            (unsafe { hash_cstr(name) });
        return (*record_9_get_mut()).HouseValue;
    }
}
impl HouseClass {
pub unsafe fn Read_INI(mut ini: *mut c_char) {
        (*record_9_get_mut()).ReadINICalls[(0) as usize]
            .postfix_inc();
    }
pub unsafe fn As_Pointer(mut house: i32) -> *mut HouseClass {
        (*record_9_get_mut()).PlayerHouseIdx = house;
        let mut idx: i32 = house;
        if ((idx) < (0)) || ((idx) >= (16)) {
            idx = 0;
        }
        return (&mut (*HouseTable_11_get_mut())[(idx) as usize]
            as *mut HouseClass);
    }
}
impl TeamTypeClass {
    pub unsafe fn Read_INI(mut ini: *mut c_char) {
        (*record_9_get_mut()).ReadINICalls[(1) as usize]
            .postfix_inc();
    }
}
impl TriggerClass {
    pub unsafe fn Read_INI(mut ini: *mut c_char) {
        (*record_9_get_mut()).ReadINICalls[(2) as usize]
            .postfix_inc();
    }
}
impl TerrainClass {
    pub unsafe fn Read_INI(mut ini: *mut c_char) {
        (*record_9_get_mut()).ReadINICalls[(4) as usize]
            .postfix_inc();
    }
}
impl UnitClass {
    pub unsafe fn Read_INI(mut ini: *mut c_char) {
        (*record_9_get_mut()).ReadINICalls[(5) as usize]
            .postfix_inc();
    }
}
impl AircraftClass {
    pub unsafe fn Read_INI(mut ini: *mut c_char) {
        (*record_9_get_mut()).ReadINICalls[(6) as usize]
            .postfix_inc();
    }
}
impl VesselClass {
    pub unsafe fn Read_INI(mut ini: *mut c_char) {
        (*record_9_get_mut()).ReadINICalls[(7) as usize]
            .postfix_inc();
    }
}
impl InfantryClass {
    pub unsafe fn Read_INI(mut ini: *mut c_char) {
        (*record_9_get_mut()).ReadINICalls[(8) as usize]
            .postfix_inc();
    }
}
impl BuildingClass {
    pub unsafe fn Read_INI(mut ini: *mut c_char) {
        (*record_9_get_mut()).ReadINICalls[(9) as usize]
            .postfix_inc();
    }
}
impl OverlayClass {
    pub unsafe fn Read_INI(mut ini: *mut c_char) {
        (*record_9_get_mut()).ReadINICalls[(11) as usize]
            .postfix_inc();
    }
}
impl SmudgeClass {
    pub unsafe fn Read_INI(mut ini: *mut c_char) {
        (*record_9_get_mut()).ReadINICalls[(12) as usize]
            .postfix_inc();
    }
}

impl MapClass {
pub unsafe fn Read_INI(this: *mut Self, mut ini: *mut c_char) {
        (*record_9_get_mut()).ReadINICalls[(3) as usize]
            .postfix_inc();
    }
pub unsafe fn Read_Binary(
        this: *mut Self,
        mut root: *mut c_char,
        mut crc: *mut u32,
    ) -> bool {
        (*record_9_get_mut())
            .MapBinaryCalls
            .postfix_inc();
        return (((*record_9_get_mut()).MapBinaryResult)
            != (0));
    }
}

impl BaseClass {
    pub unsafe fn Read_INI(this: *mut Self, mut ini: *mut c_char) {
        (*record_9_get_mut()).ReadINICalls[(10) as usize]
            .postfix_inc();
    }
}
pub unsafe fn Call_Back() {
    (*record_9_get_mut())
        .CallBackCalls
        .postfix_inc();
}
pub unsafe fn Assign_Houses() {
    (*record_9_get_mut())
        .AssignHousesCalls
        .postfix_inc();
}
pub unsafe fn Cardinal_To_Fixed(mut base: u32, mut cardinal: u32) -> u32 {
    if ((base) == (0_u32)) {
        return cardinal;
    }
    return ((cardinal) << (8)).wrapping_div(base);
}
pub unsafe fn Fixed_To_Cardinal(mut base: u32, mut fixed: u32) -> u32 {
    let mut eax: u32 = ((base).wrapping_mul(fixed)).wrapping_add(128_u32);
    if (((eax) & (4278190080_u32)) != 0) {
        eax = 16777215_u32;
    }
    return ((eax) >> (8));
}
pub unsafe fn CNC_INICODE_Record_Get() -> *mut InicodeStubRecord {
    return (&raw mut (*record_9_get_mut())
        as *mut InicodeStubRecord);
}
pub unsafe fn CNC_INICODE_Record_Reset() {
    {
        let mut byte_0 = ((&raw mut (*record_9_get_mut())
            as *mut InicodeStubRecord) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<InicodeStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*record_9_get_mut())
            as *mut InicodeStubRecord) as *mut c_void)
    };
    {
        let mut byte_0 = ((*HouseTable_11_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*HouseTable_11_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*_staging_buffer_0_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[c_char; 32000]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*_staging_buffer_0_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((&raw mut (*Scen_2_get_mut())
            as *mut ScenarioClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<ScenarioClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Scen_2_get_mut()) as *mut ScenarioClass)
            as *mut c_void)
    };
    {
        let mut byte_0 = ((&raw mut (*Session_4_get_mut())
            as *mut SessionClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SessionClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Session_4_get_mut()) as *mut SessionClass)
            as *mut c_void)
    };
    (*ScenarioCRC_1_get_mut()) = 0_u32;
    (*PlayerPtr_6_get_mut()) = std::ptr::null_mut();
}
pub unsafe fn CNC_INICODE_File_Set(mut content: *const c_char) {
    (*record_9_get_mut()).FileContentLen = 0;
    (*record_9_get_mut()).FileContent[(0) as usize] =
        ('\0' as c_char);
    if !(content).is_null() {
        (unsafe {
            cnc_sprintf((*record_9_get_mut())
                    .FileContent
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((content))]))
        });
        (*record_9_get_mut()).FileContentLen = ((cnc_strlen(
            ((*record_9_get_mut())
                .FileContent
                .as_mut_ptr())
            .cast_const(),
        ))
            as i32);
    }
}
pub unsafe fn CNC_INICODE_IniVersion_Set(mut value: u32) {
    (*record_9_get_mut()).IniVersion = value;
}
pub unsafe fn CNC_INICODE_Theme_Set(mut value: i32) {
    (*record_9_get_mut()).ThemeValue = value;
}
pub unsafe fn CNC_INICODE_House_Set(mut value: i32) {
    (*record_9_get_mut()).HouseValue = value;
}
pub unsafe fn CNC_INICODE_MapBinary_Set(mut result: i32) {
    (*record_9_get_mut()).MapBinaryResult = result;
}
pub unsafe fn CNC_INICODE_BinLengthFail_Set(mut value: i32) {
    (*record_9_get_mut()).BinLengthFail = value;
}
pub unsafe fn CNC_INICODE_HouseCredits_Set(mut index: i32, mut credits: i32, mut initial: i32) {
    if ((index) >= (0)) && ((index) < (16)) {
        (*HouseTable_11_get_mut())[(index) as usize].Credits =
            credits;
        (*HouseTable_11_get_mut())[(index) as usize]
            .Control
            .InitialCredits = initial;
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn Get_Scenario_Digest(mut digest: *mut c_char, mut buffer: *mut c_char) {
    let mut buf: [c_char; 128] = [(0 as c_char); 128];
    let mut stage: [c_char; 64] = [(0 as c_char); 64];
    let mut stage_ptr: *mut c_char = (&mut stage[(0) as usize] as *mut c_char);
    let mut len: i32 = (((cnc_strlen((buffer).cast_const())).wrapping_add(2_usize)) as i32);
    let mut tbuffer: *mut c_char = buffer.offset((len) as isize);
    (unsafe {
        WWGetPrivateProfileString(
            c"DIGEST".as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            tbuffer,
            (((::std::mem::size_of::<[c_char; 32000]>() as usize)
                .wrapping_sub((len as usize))) as u32),
            (buffer).cast_const(),
        )
    });
    stage[(0) as usize] = ('\0' as c_char);
    'loop_: while (((*tbuffer) as i32) != (('\0' as c_char) as i32)) {
        (unsafe {
            let _buffer: *mut c_char = buf.as_mut_ptr();
            let _size: u32 = (((::std::mem::size_of::<[c_char; 128]>() as usize)
                .wrapping_sub(1_usize)) as u32);
            WWGetPrivateProfileString(
                c"DIGEST".as_ptr(),
                (tbuffer).cast_const(),
                std::ptr::null(),
                _buffer,
                _size,
                (buffer).cast_const(),
            )
        });
        (unsafe { cnc_strcat(stage.as_mut_ptr(), (buf.as_mut_ptr()).cast_const()) });
        tbuffer = (tbuffer)
            .wrapping_add((cnc_strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize);
    }
    len = ((cnc_strlen((stage.as_mut_ptr()).cast_const())) as i32);
    let mut dbuffer: *mut c_char = (&mut stage[(0) as usize] as *mut c_char);
    tbuffer = (&mut stage[(0) as usize] as *mut c_char);
    {
        let mut index: i32 = 0;
        'loop_: while ((index) < ((len) / (2))) {
            'for_body: {
                let mut c: i32 = 0_i32;
                if ((unsafe { cnc_isdigit(((*tbuffer) as i32)) }) != 0) {
                    c = (((*tbuffer) as i32) - (('0' as c_char) as i32));
                } else {
                    c = ((10)
                        + (({
                            let mut __tmp_0 = { ((*tbuffer) as i32) };
                            if (0..=255).contains(&__tmp_0) {
                                (__tmp_0 as u8).to_ascii_uppercase() as i32
                            } else {
                                __tmp_0
                            }
                        }) - (('A' as c_char) as i32)));
                }
                tbuffer.postfix_inc();
                c <<= 4;
                if ((unsafe { cnc_isdigit(((*tbuffer) as i32)) }) != 0) {
                    c |= (((*tbuffer) as i32) - (('0' as c_char) as i32));
                } else {
                    c |= ((10)
                        + (({
                            let mut __tmp_1 = { ((*tbuffer) as i32) };
                            if (0..=255).contains(&__tmp_1) {
                                (__tmp_1 as u8).to_ascii_uppercase() as i32
                            } else {
                                __tmp_1
                            }
                        }) - (('A' as c_char) as i32)));
                }
                tbuffer.postfix_inc();
                (*dbuffer.postfix_inc()) = (c as c_char);
            }
            index.postfix_inc();
        }
    }
    let mut hash: BigInt = {
        let mut __v: BigInt = std::mem::zeroed();
        BigInt::construct_1(&raw mut __v, 0);
        __v
    };
    (unsafe { BigInt::DERDecode(&raw mut hash, (stage.as_mut_ptr() as *mut u8)) });
    let mut d: BigInt = std::mem::zeroed();
    d = (unsafe { BigInt::Decode_ASCII(&raw mut d, c"65537".as_ptr()) });
    let mut n: BigInt = std::mem::zeroed();
    n = (unsafe { BigInt::Decode_ASCII(&raw mut n, c"100000007".as_ptr()) });
    hash = (unsafe { BigInt::exp_b_mod_c(&raw mut hash, &d, &n) });
    {
        let mut __tmp_2 = { (digest as *mut c_void) };
        let mut __tmp_3 = { ((&mut hash as *mut BigInt) as *const c_void) };
        if 20_usize != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, 20_usize)
        }
        __tmp_2
    };
    buffer = cnc_strstr(buffer, c"[DIGEST]".as_ptr());
    if !(buffer).is_null() {
        (*buffer) = ('\0' as c_char);
    }
}
pub unsafe fn Read_Scenario_INI_Write_INB(mut root: *mut c_char, mut fresh: bool) -> bool {
    let mut buffer: *mut c_char = std::ptr::null_mut();
    let mut binbuf: *mut c_char = std::ptr::null_mut();
    let mut fname: [c_char; 84] = [(0 as c_char); 84];
    let mut buf: [c_char; 256] = [(0 as c_char); 256];
    let mut scenarioname: [c_char; 40] = [(0 as c_char); 40];
    let mut len: i32 = 0_i32;
    let mut val: u8 = 0_u8;
    buffer = (*_staging_buffer_0_get_mut()).as_mut_ptr();
    {
        let mut __tmp_4 = { (buffer as *mut c_void) };
        let mut byte_0 = __tmp_4 as *mut u8;
        for offset in 0..::std::mem::size_of::<[c_char; 32000]>() {
            *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
        }
        __tmp_4
    };
    (unsafe {
        cnc_sprintf(
            fname.as_mut_ptr(),
            c"%s.INI".as_ptr(),
            Box::new([CrtArg::Str(root)]),
        )
    });
    let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct(&raw mut file, (fname.as_mut_ptr()).cast_const());
    (unsafe {
        CCFileClass::Read(
            &raw mut file,
            (buffer as *mut c_void),
            (((::std::mem::size_of::<[c_char; 32000]>() as usize).wrapping_sub(1_usize))
                as i32),
        )
    });
    let mut digest: [c_char; 20] = [(0 as c_char); 20];
    (unsafe { Get_Scenario_Digest(digest.as_mut_ptr(), buffer) });
    let mut real_digest: [c_char; 20] = [(0 as c_char); 20];
    let mut digest_engine: SHAEngine = std::mem::zeroed();
    (unsafe { SHAEngine::construct(&raw mut digest_engine) });
    (unsafe {
        let _data: *const c_void = (buffer as *const c_void);
        let _length: i32 = ((cnc_strlen((buffer).cast_const())) as i32);
        SHAEngine::Hash(&raw mut digest_engine, _data, _length)
    });
    (unsafe {
        SHAEngine::Result(
            &raw const digest_engine,
            (real_digest.as_mut_ptr() as *mut c_void),
        )
    });
    if (({
        let mut sa = core::slice::from_raw_parts(
            (digest.as_mut_ptr() as *const c_void) as *const u8,
            ::std::mem::size_of::<[c_char; 20]>(),
        );
        let mut sb = core::slice::from_raw_parts(
            (real_digest.as_mut_ptr() as *const c_void) as *const u8,
            ::std::mem::size_of::<[c_char; 20]>(),
        );
        let mut diff = 0_i32;
        for (x, y) in sa.iter().zip(sb.iter()) {
            if x != y {
                diff = (*x as i32) - (*y as i32);
                break;
            }
        }
        diff
    }) != (0))
    {
        (unsafe {
            WWMessageBoxClass::Process(&raw mut (*(unsafe { WWMessageBox() })), 9001, 9002)
        });
    }
    (*ScenarioCRC_1_get_mut()) = 0_u32;
    len = ((cnc_strlen((buffer).cast_const())) as i32);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (len)) {
            'for_body: {
                val = ((*buffer.offset((i) as isize)) as u8);
                (unsafe {
                    Add_CRC(
                        (&raw mut (*ScenarioCRC_1_get_mut())
                            as *mut u32),
                        (val as u32),
                    )
                });
            }
            i.postfix_inc();
        }
    }
    (unsafe {
        cnc_sprintf(
            fname.as_mut_ptr(),
            c"%s.INB".as_ptr(),
            Box::new([CrtArg::Str(root)]),
        )
    });
    (unsafe { CCFileClass::Set_Name(&raw mut file, (fname.as_mut_ptr()).cast_const()) });
    (unsafe { CCFileClass::Cache(&raw mut file, 16384) });
    (unsafe { CCFileClass::Open(&raw mut file, 1) });
    let mut crc: u32 = (unsafe { Ini_Binary_Version() });
    (unsafe {
        let _buffer: *const c_void =
            (((&mut crc as *mut u32) as *mut c_char) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        CCFileClass::Write(&raw mut file, _buffer, _size)
    });
    binbuf = ((unsafe { Alloc((::std::mem::size_of::<[c_char; 32000]>() as u32), 0) })
        as *mut c_char);
    if !(binbuf).is_null() {
        (unsafe {
            Write_Bin_Init(
                binbuf,
                (::std::mem::size_of::<[c_char; 32000]>() as u32),
            )
        });
    } else {
        (unsafe { Print_Error_End_Exit(c"Unable to alloc space for writing INB".as_ptr()) });
    }
    (unsafe {
        let _buffer: *mut c_char = scenarioname.as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 40]>() as u32);
        WWGetPrivateProfileString(
            c"Basic".as_ptr(),
            c"Name".as_ptr(),
            c"".as_ptr(),
            _buffer,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _buffer: *mut c_char = (*Scen_2_get_mut())
            .IntroMovie
            .as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 32]>() as u32);
        WWGetPrivateProfileString(
            c"Basic".as_ptr(),
            c"Intro".as_ptr(),
            c"x".as_ptr(),
            _buffer,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _buffer: *mut c_char = (*Scen_2_get_mut())
            .BriefMovie
            .as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 32]>() as u32);
        WWGetPrivateProfileString(
            c"Basic".as_ptr(),
            c"Brief".as_ptr(),
            c"x".as_ptr(),
            _buffer,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _buffer: *mut c_char = (*Scen_2_get_mut())
            .WinMovie
            .as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 32]>() as u32);
        WWGetPrivateProfileString(
            c"Basic".as_ptr(),
            c"Win".as_ptr(),
            c"x".as_ptr(),
            _buffer,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _buffer: *mut c_char = (*Scen_2_get_mut())
            .LoseMovie
            .as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 32]>() as u32);
        WWGetPrivateProfileString(
            c"Basic".as_ptr(),
            c"Lose".as_ptr(),
            c"x".as_ptr(),
            _buffer,
            _size,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _buffer: *mut c_char = (*Scen_2_get_mut())
            .ActionMovie
            .as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 32]>() as u32);
        WWGetPrivateProfileString(
            c"Basic".as_ptr(),
            c"Action".as_ptr(),
            c"x".as_ptr(),
            _buffer,
            _size,
            (buffer).cast_const(),
        )
    });
    (*Scen_2_get_mut()).IsToCarryOver = (unsafe {
        WWGetPrivateProfileInt(
            c"Basic".as_ptr(),
            c"ToCarryOver".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (*Scen_2_get_mut()).IsToInherit = (unsafe {
        WWGetPrivateProfileInt(
            c"Basic".as_ptr(),
            c"ToInherit".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _str: *const c_char = (scenarioname.as_mut_ptr()).cast_const();
        let _len: i32 = ((cnc_strlen((scenarioname.as_mut_ptr()).cast_const())) as i32);
        Write_Bin_String(_str, _len, binbuf)
    });
    (unsafe {
        let _str: *const c_char = ((*Scen_2_get_mut())
            .IntroMovie
            .as_mut_ptr())
        .cast_const();
        let _len: i32 = ((cnc_strlen(
            ((*Scen_2_get_mut())
                .IntroMovie
                .as_mut_ptr())
            .cast_const(),
        )) as i32);
        Write_Bin_String(_str, _len, binbuf)
    });
    (unsafe {
        let _str: *const c_char = ((*Scen_2_get_mut())
            .BriefMovie
            .as_mut_ptr())
        .cast_const();
        let _len: i32 = ((cnc_strlen(
            ((*Scen_2_get_mut())
                .BriefMovie
                .as_mut_ptr())
            .cast_const(),
        )) as i32);
        Write_Bin_String(_str, _len, binbuf)
    });
    (unsafe {
        let _str: *const c_char = ((*Scen_2_get_mut())
            .WinMovie
            .as_mut_ptr())
        .cast_const();
        let _len: i32 = ((cnc_strlen(
            ((*Scen_2_get_mut())
                .WinMovie
                .as_mut_ptr())
            .cast_const(),
        )) as i32);
        Write_Bin_String(_str, _len, binbuf)
    });
    (unsafe {
        let _str: *const c_char = ((*Scen_2_get_mut())
            .LoseMovie
            .as_mut_ptr())
        .cast_const();
        let _len: i32 = ((cnc_strlen(
            ((*Scen_2_get_mut())
                .LoseMovie
                .as_mut_ptr())
            .cast_const(),
        )) as i32);
        Write_Bin_String(_str, _len, binbuf)
    });
    (unsafe {
        let _str: *const c_char = ((*Scen_2_get_mut())
            .ActionMovie
            .as_mut_ptr())
        .cast_const();
        let _len: i32 = ((cnc_strlen(
            ((*Scen_2_get_mut())
                .ActionMovie
                .as_mut_ptr())
            .cast_const(),
        )) as i32);
        Write_Bin_String(_str, _len, binbuf)
    });
    (*Scen_2_get_mut()).TransitTheme = (-1_i32);
    (unsafe {
        let _buffer: *mut c_char = buf.as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 256]>() as u32);
        WWGetPrivateProfileString(
            c"Basic".as_ptr(),
            c"Theme".as_ptr(),
            c"No Theme".as_ptr(),
            _buffer,
            _size,
            (buffer).cast_const(),
        )
    });
    (*Scen_2_get_mut()).TransitTheme = (unsafe {
        ThemeClass::From_Name(
            &raw mut (*Theme_3_get_mut()),
            (buf.as_mut_ptr()).cast_const(),
        )
    });
    (unsafe {
        WWGetPrivateProfileString(
            c"Basic".as_ptr(),
            c"Player".as_ptr(),
            c"Greece".as_ptr(),
            buf.as_mut_ptr(),
            127_u32,
            (buffer).cast_const(),
        )
    });
    (*Scen_2_get_mut()).PlayerHouse =
        (unsafe { HouseTypeClass::From_Name((buf.as_mut_ptr()).cast_const()) });
    if (((*Scen_2_get_mut()).PlayerHouse) >= (12)) {
        (*Scen_2_get_mut()).PlayerHouse = 1;
    }
    (*Scen_2_get_mut()).CarryOverCap = (unsafe {
        WWGetPrivateProfileInt(
            c"Basic".as_ptr(),
            c"CarryOverCap".as_ptr(),
            -1_i32,
            (buffer).cast_const(),
        )
    });
    (*Scen_2_get_mut()).Percent = (unsafe {
        WWGetPrivateProfileInt(
            c"Basic".as_ptr(),
            c"Percent".as_ptr(),
            0,
            (buffer).cast_const(),
        )
    });
    (unsafe {
        let _ptr: *mut c_void =
            ((&mut (*Scen_2_get_mut()).TransitTheme
                as *mut i32) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Write_Bin_Num(_ptr, _size, binbuf)
    });
    (unsafe {
        let _ptr: *mut c_void = ((&mut (*Scen_2_get_mut())
        .PlayerHouse as *mut i32) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Write_Bin_Num(_ptr, _size, binbuf)
    });
    (unsafe {
        Write_Bin_Num(
            ((&mut (*Scen_2_get_mut()).CarryOverPercent
                as *mut i32) as *mut c_void),
            1,
            binbuf,
        )
    });
    (unsafe {
        Write_Bin_Num(
            ((&mut (*Scen_2_get_mut()).CarryOverCap
                as *mut i32) as *mut c_void),
            2,
            binbuf,
        )
    });
    (unsafe {
        Write_Bin_Num(
            ((&mut (*Scen_2_get_mut()).Percent as *mut i32)
                as *mut c_void),
            1,
            binbuf,
        )
    });
    (unsafe { HouseClass::Read_INI(buffer) });
    (unsafe { Call_Back() });
    (unsafe { TeamTypeClass::Read_INI(buffer) });
    (unsafe { Call_Back() });
    if (((*Session_4_get_mut()).Type) == (0)) {
        (*Scen_2_get_mut()).CarryOverPercent = ((unsafe {
            Cardinal_To_Fixed(
                100_u32,
                ((*Scen_2_get_mut()).CarryOverPercent as u32),
            )
        })
            as i32);
        (*PlayerPtr_6_get_mut()) = (unsafe {
            HouseClass::As_Pointer(
                (*Scen_2_get_mut()).PlayerHouse,
            )
        });
        (*(*PlayerPtr_6_get_mut())).IsHuman = true;
        let mut carryover: i32 = 0_i32;
        if (((*Scen_2_get_mut()).CarryOverCap) != (-1_i32)) {
            carryover = ((if ((unsafe {
                let _base: u32 = ((*Scen_2_get_mut())
                    .CarryOverMoney as u32);
                let _fixed: u32 = ((*Scen_2_get_mut())
                    .CarryOverPercent as u32);
                Fixed_To_Cardinal(_base, _fixed)
            }) < ((((*Scen_2_get_mut())
                .CarryOverCap)
                * (100)) as u32))
            {
                (unsafe {
                    let _base: u32 = ((*Scen_2_get_mut())
                        .CarryOverMoney as u32);
                    let _fixed: u32 = ((*Scen_2_get_mut())
                        .CarryOverPercent as u32);
                    Fixed_To_Cardinal(_base, _fixed)
                })
            } else {
                ((((*Scen_2_get_mut()).CarryOverCap) * (100))
                    as u32)
            }) as i32);
        } else {
            carryover = ((unsafe {
                let _base: u32 = ((*Scen_2_get_mut())
                    .CarryOverMoney as u32);
                let _fixed: u32 = ((*Scen_2_get_mut())
                    .CarryOverPercent as u32);
                Fixed_To_Cardinal(_base, _fixed)
            }) as i32);
        }
        (*(*PlayerPtr_6_get_mut())).Credits += carryover;
        (*(*PlayerPtr_6_get_mut()))
            .Control
            .InitialCredits += carryover;
    } else {
        (unsafe { Assign_Houses() });
    }
    (unsafe { TriggerClass::Read_INI(buffer) });
    (unsafe { Call_Back() });
    (unsafe {
        MapClass::Read_INI(
            &raw mut (*Map_7_get_mut()),
            buffer,
        )
    });
    (unsafe { Call_Back() });
    if fresh {
        if !(unsafe {
            MapClass::Read_Binary(
                &raw mut (*Map_7_get_mut()),
                root,
                (&raw mut (*ScenarioCRC_1_get_mut())
                    as *mut u32),
            )
        }) {
            return (false);
        }
    }
    (unsafe { Call_Back() });
    (unsafe { TerrainClass::Read_INI(buffer) });
    (unsafe { Call_Back() });
    (unsafe { UnitClass::Read_INI(buffer) });
    (unsafe { Call_Back() });
    (unsafe { AircraftClass::Read_INI(buffer) });
    (unsafe { Call_Back() });
    (unsafe { VesselClass::Read_INI(buffer) });
    (unsafe { Call_Back() });
    (unsafe { InfantryClass::Read_INI(buffer) });
    (unsafe { Call_Back() });
    (unsafe { BuildingClass::Read_INI(buffer) });
    (unsafe { Call_Back() });
    (unsafe {
        BaseClass::Read_INI(
            &raw mut (*Base_8_get_mut()),
            buffer,
        )
    });
    (unsafe { Call_Back() });
    (unsafe { OverlayClass::Read_INI(buffer) });
    (unsafe { Call_Back() });
    (unsafe { SmudgeClass::Read_INI(buffer) });
    (unsafe { Call_Back() });
    let mut stage: *mut c_char =
        (&mut (*Scen_2_get_mut()).BriefingText[(0) as usize]
            as *mut c_char);
    (*stage) = ('\0' as c_char);
    let mut index: i32 = 1;
    'loop_: while true {
        let mut buff: [c_char; 16] = [(0 as c_char); 16];
        (unsafe {
            cnc_sprintf(
                buff.as_mut_ptr(),
                c"%d".as_ptr(),
                Box::new([(index.postfix_inc()).into()]),
            )
        });
        (*stage) = ('\0' as c_char);
        (unsafe {
            WWGetPrivateProfileString(
                c"Briefing".as_ptr(),
                (buff.as_mut_ptr()).cast_const(),
                c"".as_ptr(),
                stage,
                255_u32,
                (buffer).cast_const(),
            )
        });
        if ((cnc_strlen((stage).cast_const())) == (0_usize)) {
            break;
        }
        (unsafe { cnc_strcat(stage, c" ".as_ptr()) });
        stage = (stage).wrapping_add(cnc_strlen((stage).cast_const()) as usize);
    }
    len = (unsafe { Write_Bin_Length(binbuf) });
    if ((len) != (-1_i32)) {
        (unsafe { CCFileClass::Write(&raw mut file, (binbuf as *const c_void), len) });
    }
    (unsafe { Free((binbuf as *mut c_void)) });
    (unsafe { CCFileClass::Close(&raw mut file) });
    return (true);
}
pub unsafe fn __cpp2rust_init_globals() {
    *record_9_get();
    *messageBox_10_get();
    *HouseTable_11_get();
    *_staging_buffer_0_get();
    *ScenarioCRC_1_get();
    *Scen_2_get();
    *Theme_3_get();
    *Session_4_get();
    *PlayerPtr_6_get();
    *Map_7_get();
    *Base_8_get();
}
