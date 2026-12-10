use std::ffi::c_char;
pub type AnimType = i8;
pub const AnimType_ANIM_NONE: AnimType = -1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TheaterDataType {
    pub Name: [c_char; 16],
    pub Root: [c_char; 10],
    pub Suffix: [c_char; 4],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GroundType {
    pub Cost: [i32; 5],
    pub Build: bool,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayCodes_0_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayCodes_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for PlayCodes_0_SyncCell<T> {}
unsafe impl<T> Send for PlayCodes_0_SyncCell<T> {}

unsafe fn __static_init_PlayCodes_0() -> PlayCodes_0_SyncCell<[u32; 5]> {
    PlayCodes_0_SyncCell(unsafe {
        [
            3766037869_u32,
            2416209615_u32,
            3287194150_u32,
            3979878776_u32,
            0_u32,
        ]
    })
}

/// The static, initialised exactly once.
pub static PlayCodes_0: std::sync::OnceLock<PlayCodes_0_SyncCell<[u32; 5]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayCodes_0_get() -> &'static [u32; 5] {
    &PlayCodes_0
        .get_or_init(|| unsafe { __static_init_PlayCodes_0() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayCodes_0_get_mut() -> &'static mut [u32; 5] {
    let cell = PlayCodes_0.get_or_init(|| unsafe { __static_init_PlayCodes_0() });
    &mut (*(cell as *const PlayCodes_0_SyncCell<[u32; 5]> as *mut PlayCodes_0_SyncCell<[u32; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CheatCodes_1_SyncCell<T>(T);
impl<T> std::ops::Deref for CheatCodes_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for CheatCodes_1_SyncCell<T> {}
unsafe impl<T> Send for CheatCodes_1_SyncCell<T> {}

unsafe fn __static_init_CheatCodes_1() -> CheatCodes_1_SyncCell<[u32; 11]> {
    CheatCodes_1_SyncCell(unsafe {
        [
            2699209555_u32,
            5449363_u32,
            2111830052_u32,
            750112513_u32,
            3048617265_u32,
            3752575546_u32,
            1387371042_u32,
            3195603084_u32,
            2987830910_u32,
            235385363_u32,
            0_u32,
        ]
    })
}

/// The static, initialised exactly once.
pub static CheatCodes_1: std::sync::OnceLock<CheatCodes_1_SyncCell<[u32; 11]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CheatCodes_1_get() -> &'static [u32; 11] {
    &CheatCodes_1
        .get_or_init(|| unsafe { __static_init_CheatCodes_1() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CheatCodes_1_get_mut() -> &'static mut [u32; 11] {
    let cell = CheatCodes_1.get_or_init(|| unsafe { __static_init_CheatCodes_1() });
    &mut (*(cell as *const CheatCodes_1_SyncCell<[u32; 11]>
        as *mut CheatCodes_1_SyncCell<[u32; 11]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EditorCodes_2_SyncCell<T>(T);
impl<T> std::ops::Deref for EditorCodes_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for EditorCodes_2_SyncCell<T> {}
unsafe impl<T> Send for EditorCodes_2_SyncCell<T> {}

unsafe fn __static_init_EditorCodes_2() -> EditorCodes_2_SyncCell<[u32; 6]> {
    EditorCodes_2_SyncCell(unsafe {
        [
            2730529574_u32,
            529812403_u32,
            3725006157_u32,
            235385363_u32,
            380727473_u32,
            0_u32,
        ]
    })
}

/// The static, initialised exactly once.
pub static EditorCodes_2: std::sync::OnceLock<EditorCodes_2_SyncCell<[u32; 6]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EditorCodes_2_get() -> &'static [u32; 6] {
    &EditorCodes_2
        .get_or_init(|| unsafe { __static_init_EditorCodes_2() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EditorCodes_2_get_mut() -> &'static mut [u32; 6] {
    let cell = EditorCodes_2.get_or_init(|| unsafe { __static_init_EditorCodes_2() });
    &mut (*(cell as *const EditorCodes_2_SyncCell<[u32; 6]>
        as *mut EditorCodes_2_SyncCell<[u32; 6]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Missions_3_SyncCell<T>(T);
impl<T> std::ops::Deref for Missions_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for Missions_3_SyncCell<T> {}
unsafe impl<T> Send for Missions_3_SyncCell<T> {}

unsafe fn __static_init_Missions_3() -> Missions_3_SyncCell<[*const c_char; 23]> {
    Missions_3_SyncCell(unsafe {
        [
            c"Sleep".as_ptr(),
            c"Attack".as_ptr(),
            c"Move".as_ptr(),
            c"QMove".as_ptr(),
            c"Retreat".as_ptr(),
            c"Guard".as_ptr(),
            c"Sticky".as_ptr(),
            c"Enter".as_ptr(),
            c"Capture".as_ptr(),
            c"Harvest".as_ptr(),
            c"Area Guard".as_ptr(),
            c"Return".as_ptr(),
            c"Stop".as_ptr(),
            c"Ambush".as_ptr(),
            c"Hunt".as_ptr(),
            c"Unload".as_ptr(),
            c"Sabotage".as_ptr(),
            c"Construction".as_ptr(),
            c"Selling".as_ptr(),
            c"Repair".as_ptr(),
            c"Rescue".as_ptr(),
            c"Missile".as_ptr(),
            c"Harmless".as_ptr(),
        ]
    })
}

/// The static, initialised exactly once.
pub static Missions_3: std::sync::OnceLock<Missions_3_SyncCell<[*const c_char; 23]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Missions_3_get() -> &'static [*const c_char; 23] {
    &Missions_3
        .get_or_init(|| unsafe { __static_init_Missions_3() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Missions_3_get_mut() -> &'static mut [*const c_char; 23] {
    let cell = Missions_3.get_or_init(|| unsafe { __static_init_Missions_3() });
    &mut (*(cell as *const Missions_3_SyncCell<[*const c_char; 23]>
        as *mut Missions_3_SyncCell<[*const c_char; 23]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpecialWeaponHelp_4_SyncCell<T>(T);
impl<T> std::ops::Deref for SpecialWeaponHelp_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for SpecialWeaponHelp_4_SyncCell<T> {}
unsafe impl<T> Send for SpecialWeaponHelp_4_SyncCell<T> {}

unsafe fn __static_init_SpecialWeaponHelp_4() -> SpecialWeaponHelp_4_SyncCell<[i32; 8]> {
    SpecialWeaponHelp_4_SyncCell(unsafe { [465, 468, 507, 408, 409, 414, 423, 467] })
}

/// The static, initialised exactly once.
pub static SpecialWeaponHelp_4: std::sync::OnceLock<SpecialWeaponHelp_4_SyncCell<[i32; 8]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpecialWeaponHelp_4_get() -> &'static [i32; 8] {
    &SpecialWeaponHelp_4
        .get_or_init(|| unsafe { __static_init_SpecialWeaponHelp_4() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpecialWeaponHelp_4_get_mut() -> &'static mut [i32; 8] {
    let cell = SpecialWeaponHelp_4.get_or_init(|| unsafe { __static_init_SpecialWeaponHelp_4() });
    &mut (*(cell as *const SpecialWeaponHelp_4_SyncCell<[i32; 8]>
        as *mut SpecialWeaponHelp_4_SyncCell<[i32; 8]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpecialWeaponFile_5_SyncCell<T>(T);
impl<T> std::ops::Deref for SpecialWeaponFile_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for SpecialWeaponFile_5_SyncCell<T> {}
unsafe impl<T> Send for SpecialWeaponFile_5_SyncCell<T> {}

unsafe fn __static_init_SpecialWeaponFile_5() -> SpecialWeaponFile_5_SyncCell<[*const c_char; 8]> {
    SpecialWeaponFile_5_SyncCell(unsafe {
        [
            c"SONR".as_ptr(),
            c"ATOM".as_ptr(),
            c"WARP".as_ptr(),
            c"PBMB".as_ptr(),
            c"PINF".as_ptr(),
            c"CAM".as_ptr(),
            c"INFX".as_ptr(),
            c"GPSS".as_ptr(),
        ]
    })
}

/// The static, initialised exactly once.
pub static SpecialWeaponFile_5: std::sync::OnceLock<
    SpecialWeaponFile_5_SyncCell<[*const c_char; 8]>,
> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpecialWeaponFile_5_get() -> &'static [*const c_char; 8] {
    &SpecialWeaponFile_5
        .get_or_init(|| unsafe { __static_init_SpecialWeaponFile_5() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpecialWeaponFile_5_get_mut() -> &'static mut [*const c_char; 8] {
    let cell = SpecialWeaponFile_5.get_or_init(|| unsafe { __static_init_SpecialWeaponFile_5() });
    &mut (*(cell as *const SpecialWeaponFile_5_SyncCell<[*const c_char; 8]>
        as *mut SpecialWeaponFile_5_SyncCell<[*const c_char; 8]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct QuarryName_6_SyncCell<T>(T);
impl<T> std::ops::Deref for QuarryName_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for QuarryName_6_SyncCell<T> {}
unsafe impl<T> Send for QuarryName_6_SyncCell<T> {}

unsafe fn __static_init_QuarryName_6() -> QuarryName_6_SyncCell<[*const c_char; 12]> {
    QuarryName_6_SyncCell(unsafe {
        [
            c"N/A".as_ptr(),
            c"Anything".as_ptr(),
            c"Buildings - any".as_ptr(),
            c"Harvesters".as_ptr(),
            c"Infantry".as_ptr(),
            c"Vehicles - any".as_ptr(),
            c"Ships - any".as_ptr(),
            c"Factories".as_ptr(),
            c"Base Defenses".as_ptr(),
            c"Base Threats".as_ptr(),
            c"Power Facilities".as_ptr(),
            c"Fake Buildings".as_ptr(),
        ]
    })
}

/// The static, initialised exactly once.
pub static QuarryName_6: std::sync::OnceLock<QuarryName_6_SyncCell<[*const c_char; 12]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn QuarryName_6_get() -> &'static [*const c_char; 12] {
    &QuarryName_6
        .get_or_init(|| unsafe { __static_init_QuarryName_6() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn QuarryName_6_get_mut() -> &'static mut [*const c_char; 12] {
    let cell = QuarryName_6.get_or_init(|| unsafe { __static_init_QuarryName_6() });
    &mut (*(cell as *const QuarryName_6_SyncCell<[*const c_char; 12]>
        as *mut QuarryName_6_SyncCell<[*const c_char; 12]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FormationName_7_SyncCell<T>(T);
impl<T> std::ops::Deref for FormationName_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for FormationName_7_SyncCell<T> {}
unsafe impl<T> Send for FormationName_7_SyncCell<T> {}

unsafe fn __static_init_FormationName_7() -> FormationName_7_SyncCell<[*const c_char; 9]> {
    FormationName_7_SyncCell(unsafe {
        [
            c"None".as_ptr(),
            c"Tight".as_ptr(),
            c"Loose".as_ptr(),
            c"Wedge North".as_ptr(),
            c"Wedge East".as_ptr(),
            c"Wedge South".as_ptr(),
            c"Wedge West".as_ptr(),
            c"Line N/S".as_ptr(),
            c"Line E/W".as_ptr(),
        ]
    })
}

/// The static, initialised exactly once.
pub static FormationName_7: std::sync::OnceLock<FormationName_7_SyncCell<[*const c_char; 9]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FormationName_7_get() -> &'static [*const c_char; 9] {
    &FormationName_7
        .get_or_init(|| unsafe { __static_init_FormationName_7() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FormationName_7_get_mut() -> &'static mut [*const c_char; 9] {
    let cell = FormationName_7.get_or_init(|| unsafe { __static_init_FormationName_7() });
    &mut (*(cell as *const FormationName_7_SyncCell<[*const c_char; 9]>
        as *mut FormationName_7_SyncCell<[*const c_char; 9]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SourceName_8_SyncCell<T>(T);
impl<T> std::ops::Deref for SourceName_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for SourceName_8_SyncCell<T> {}
unsafe impl<T> Send for SourceName_8_SyncCell<T> {}

unsafe fn __static_init_SourceName_8() -> SourceName_8_SyncCell<[*const c_char; 5]> {
    SourceName_8_SyncCell(unsafe {
        [
            c"North".as_ptr(),
            c"East".as_ptr(),
            c"South".as_ptr(),
            c"West".as_ptr(),
            c"Air".as_ptr(),
        ]
    })
}

/// The static, initialised exactly once.
pub static SourceName_8: std::sync::OnceLock<SourceName_8_SyncCell<[*const c_char; 5]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SourceName_8_get() -> &'static [*const c_char; 5] {
    &SourceName_8
        .get_or_init(|| unsafe { __static_init_SourceName_8() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SourceName_8_get_mut() -> &'static mut [*const c_char; 5] {
    let cell = SourceName_8.get_or_init(|| unsafe { __static_init_SourceName_8() });
    &mut (*(cell as *const SourceName_8_SyncCell<[*const c_char; 5]>
        as *mut SourceName_8_SyncCell<[*const c_char; 5]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ArmorName_9_SyncCell<T>(T);
impl<T> std::ops::Deref for ArmorName_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for ArmorName_9_SyncCell<T> {}
unsafe impl<T> Send for ArmorName_9_SyncCell<T> {}

unsafe fn __static_init_ArmorName_9() -> ArmorName_9_SyncCell<[*const c_char; 5]> {
    ArmorName_9_SyncCell(unsafe {
        [
            c"none".as_ptr(),
            c"wood".as_ptr(),
            c"light".as_ptr(),
            c"heavy".as_ptr(),
            c"concrete".as_ptr(),
        ]
    })
}

/// The static, initialised exactly once.
pub static ArmorName_9: std::sync::OnceLock<ArmorName_9_SyncCell<[*const c_char; 5]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ArmorName_9_get() -> &'static [*const c_char; 5] {
    &ArmorName_9
        .get_or_init(|| unsafe { __static_init_ArmorName_9() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ArmorName_9_get_mut() -> &'static mut [*const c_char; 5] {
    let cell = ArmorName_9.get_or_init(|| unsafe { __static_init_ArmorName_9() });
    &mut (*(cell as *const ArmorName_9_SyncCell<[*const c_char; 5]>
        as *mut ArmorName_9_SyncCell<[*const c_char; 5]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct __test___10_SyncCell<T>(T);
impl<T> std::ops::Deref for __test___10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for __test___10_SyncCell<T> {}
unsafe impl<T> Send for __test___10_SyncCell<T> {}

unsafe fn __static_init___test___10() -> __test___10_SyncCell<*mut c_char> {
    __test___10_SyncCell(unsafe {
        (c"alskdfjlasdfjkajsdfkja;sldjfklasj9awutreqjfnfdkvnldzlknvadsjgflkasdjfkajsdfas".as_ptr())
            .cast_mut()
    })
}

/// The static, initialised exactly once.
pub static __test___10: std::sync::OnceLock<__test___10_SyncCell<*mut c_char>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn __test___10_get() -> &'static *mut c_char {
    &__test___10
        .get_or_init(|| unsafe { __static_init___test___10() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn __test___10_get_mut() -> &'static mut *mut c_char {
    let cell = __test___10.get_or_init(|| unsafe { __static_init___test___10() });
    &mut (*(cell as *const __test___10_SyncCell<*mut c_char>
        as *mut __test___10_SyncCell<*mut c_char>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VQName_11_SyncCell<T>(T);
impl<T> std::ops::Deref for VQName_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for VQName_11_SyncCell<T> {}
unsafe impl<T> Send for VQName_11_SyncCell<T> {}

unsafe fn __static_init_VQName_11() -> VQName_11_SyncCell<[*const c_char; 124]> {
    VQName_11_SyncCell(unsafe {
        [
            c"AAGUN".as_ptr(),
            c"MIG".as_ptr(),
            c"SFROZEN".as_ptr(),
            c"AIRFIELD".as_ptr(),
            c"BATTLE".as_ptr(),
            c"BMAP".as_ptr(),
            c"BOMBRUN".as_ptr(),
            c"DPTHCHRG".as_ptr(),
            c"GRVESTNE".as_ptr(),
            c"MONTPASS".as_ptr(),
            c"MTNKFACT".as_ptr(),
            c"CRONTEST".as_ptr(),
            c"OILDRUM".as_ptr(),
            c"ALLIEND".as_ptr(),
            c"RADRRAID".as_ptr(),
            c"SHIPYARD".as_ptr(),
            c"SHORBOMB".as_ptr(),
            c"SITDUCK".as_ptr(),
            c"SLNTSRVC".as_ptr(),
            c"SNOWBASE".as_ptr(),
            c"EXECUTE".as_ptr(),
            c"REDINTRO".as_ptr(),
            c"NUKESTOK".as_ptr(),
            c"V2ROCKET".as_ptr(),
            c"SEARCH".as_ptr(),
            c"BINOC".as_ptr(),
            c"ELEVATOR".as_ptr(),
            c"FROZEN".as_ptr(),
            c"MCV".as_ptr(),
            c"SHIPSINK".as_ptr(),
            c"SOVMCV".as_ptr(),
            c"TRINITY".as_ptr(),
            c"ALLYMORF".as_ptr(),
            c"APCESCPE".as_ptr(),
            c"BRDGTILT".as_ptr(),
            c"CRONFAIL".as_ptr(),
            c"STRAFE".as_ptr(),
            c"DESTROYR".as_ptr(),
            c"DOUBLE".as_ptr(),
            c"FLARE".as_ptr(),
            c"SNSTRAFE".as_ptr(),
            c"LANDING".as_ptr(),
            c"ONTHPRWL".as_ptr(),
            c"OVERRUN".as_ptr(),
            c"SNOWBOMB".as_ptr(),
            c"SOVCEMET".as_ptr(),
            c"TAKE_OFF".as_ptr(),
            c"TESLA".as_ptr(),
            c"SOVIET8".as_ptr(),
            c"SPOTTER".as_ptr(),
            c"ALLY1".as_ptr(),
            c"ALLY2".as_ptr(),
            c"ALLY4".as_ptr(),
            c"SOVFINAL".as_ptr(),
            c"ASSESS".as_ptr(),
            c"SOVIET10".as_ptr(),
            c"DUD".as_ptr(),
            c"MCV_LAND".as_ptr(),
            c"MCVBRDGE".as_ptr(),
            c"PERISCOP".as_ptr(),
            c"SHORBOM1".as_ptr(),
            c"SHORBOM2".as_ptr(),
            c"SOVBATL".as_ptr(),
            c"SOVTSTAR".as_ptr(),
            c"AFTRMATH".as_ptr(),
            c"SOVIET11".as_ptr(),
            c"MASASSLT".as_ptr(),
            c"ENGLISH".as_ptr(),
            c"SOVIET1".as_ptr(),
            c"SOVIET2".as_ptr(),
            c"SOVIET3".as_ptr(),
            c"SOVIET4".as_ptr(),
            c"SOVIET5".as_ptr(),
            c"SOVIET6".as_ptr(),
            c"SOVIET7".as_ptr(),
            c"PROLOG".as_ptr(),
            c"AVERTED".as_ptr(),
            c"COUNTDWN".as_ptr(),
            c"MOVINGIN".as_ptr(),
            c"ALLY10".as_ptr(),
            c"ALLY12".as_ptr(),
            c"ALLY5".as_ptr(),
            c"ALLY6".as_ptr(),
            c"ALLY8".as_ptr(),
            c"TANYA1".as_ptr(),
            c"TANYA2".as_ptr(),
            c"ALLY10B".as_ptr(),
            c"ALLY11".as_ptr(),
            c"ALLY14".as_ptr(),
            c"ALLY9".as_ptr(),
            c"SPY".as_ptr(),
            c"TOOFAR".as_ptr(),
            c"SOVIET12".as_ptr(),
            c"SOVIET13".as_ptr(),
            c"SOVIET9".as_ptr(),
            c"BEACHEAD".as_ptr(),
            c"SOVIET14".as_ptr(),
            c"SIZZLE".as_ptr(),
            c"SIZZLE2".as_ptr(),
            c"ANTEND".as_ptr(),
            c"ANTINTRO".as_ptr(),
            c"RETALIATION_ALLIED1".as_ptr(),
            c"RETALIATION_ALLIED2".as_ptr(),
            c"RETALIATION_ALLIED3".as_ptr(),
            c"RETALIATION_ALLIED4".as_ptr(),
            c"RETALIATION_ALLIED5".as_ptr(),
            c"RETALIATION_ALLIED6".as_ptr(),
            c"RETALIATION_ALLIED7".as_ptr(),
            c"RETALIATION_ALLIED8".as_ptr(),
            c"RETALIATION_ALLIED9".as_ptr(),
            c"RETALIATION_ALLIED10".as_ptr(),
            c"RETALIATION_SOVIET1".as_ptr(),
            c"RETALIATION_SOVIET2".as_ptr(),
            c"RETALIATION_SOVIET3".as_ptr(),
            c"RETALIATION_SOVIET4".as_ptr(),
            c"RETALIATION_SOVIET5".as_ptr(),
            c"RETALIATION_SOVIET6".as_ptr(),
            c"RETALIATION_SOVIET7".as_ptr(),
            c"RETALIATION_SOVIET8".as_ptr(),
            c"RETALIATION_SOVIET9".as_ptr(),
            c"RETALIATION_SOVIET10".as_ptr(),
            c"RETALIATION_WINA".as_ptr(),
            c"RETALIATION_WINS".as_ptr(),
            c"RETALIATION_ANTS".as_ptr(),
        ]
    })
}

/// The static, initialised exactly once.
pub static VQName_11: std::sync::OnceLock<VQName_11_SyncCell<[*const c_char; 124]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VQName_11_get() -> &'static [*const c_char; 124] {
    &VQName_11
        .get_or_init(|| unsafe { __static_init_VQName_11() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VQName_11_get_mut() -> &'static mut [*const c_char; 124] {
    let cell = VQName_11.get_or_init(|| unsafe { __static_init_VQName_11() });
    &mut (*(cell as *const VQName_11_SyncCell<[*const c_char; 124]>
        as *mut VQName_11_SyncCell<[*const c_char; 124]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StoppingCoordAbs_12_SyncCell<T>(T);
impl<T> std::ops::Deref for StoppingCoordAbs_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for StoppingCoordAbs_12_SyncCell<T> {}
unsafe impl<T> Send for StoppingCoordAbs_12_SyncCell<T> {}

unsafe fn __static_init_StoppingCoordAbs_12() -> StoppingCoordAbs_12_SyncCell<[u32; 5]> {
    StoppingCoordAbs_12_SyncCell(unsafe {
        [
            8388736_u32,
            4194368_u32,
            4194496_u32,
            12582976_u32,
            12583104_u32,
        ]
    })
}

/// The static, initialised exactly once.
pub static StoppingCoordAbs_12: std::sync::OnceLock<StoppingCoordAbs_12_SyncCell<[u32; 5]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StoppingCoordAbs_12_get() -> &'static [u32; 5] {
    &StoppingCoordAbs_12
        .get_or_init(|| unsafe { __static_init_StoppingCoordAbs_12() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StoppingCoordAbs_12_get_mut() -> &'static mut [u32; 5] {
    let cell = StoppingCoordAbs_12.get_or_init(|| unsafe { __static_init_StoppingCoordAbs_12() });
    &mut (*(cell as *const StoppingCoordAbs_12_SyncCell<[u32; 5]>
        as *mut StoppingCoordAbs_12_SyncCell<[u32; 5]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Pixel2Lepton_13_SyncCell<T>(T);
impl<T> std::ops::Deref for Pixel2Lepton_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for Pixel2Lepton_13_SyncCell<T> {}
unsafe impl<T> Send for Pixel2Lepton_13_SyncCell<T> {}

unsafe fn __static_init_Pixel2Lepton_13() -> Pixel2Lepton_13_SyncCell<[u8; 24]> {
    Pixel2Lepton_13_SyncCell(unsafe {
        [
            0_u8, 11_u8, 21_u8, 32_u8, 43_u8, 53_u8, 64_u8, 75_u8, 85_u8, 96_u8, 107_u8, 117_u8,
            128_u8, 139_u8, 149_u8, 160_u8, 171_u8, 181_u8, 192_u8, 203_u8, 213_u8, 224_u8, 235_u8,
            245_u8,
        ]
    })
}

/// The static, initialised exactly once.
pub static Pixel2Lepton_13: std::sync::OnceLock<Pixel2Lepton_13_SyncCell<[u8; 24]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Pixel2Lepton_13_get() -> &'static [u8; 24] {
    &Pixel2Lepton_13
        .get_or_init(|| unsafe { __static_init_Pixel2Lepton_13() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Pixel2Lepton_13_get_mut() -> &'static mut [u8; 24] {
    let cell = Pixel2Lepton_13.get_or_init(|| unsafe { __static_init_Pixel2Lepton_13() });
    &mut (*(cell as *const Pixel2Lepton_13_SyncCell<[u8; 24]>
        as *mut Pixel2Lepton_13_SyncCell<[u8; 24]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AdjacentCell_14_SyncCell<T>(T);
impl<T> std::ops::Deref for AdjacentCell_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for AdjacentCell_14_SyncCell<T> {}
unsafe impl<T> Send for AdjacentCell_14_SyncCell<T> {}

unsafe fn __static_init_AdjacentCell_14() -> AdjacentCell_14_SyncCell<[i16; 8]> {
    AdjacentCell_14_SyncCell(unsafe {
        [
            (-(128) as i16),
            (-((128) - (1)) as i16),
            1_i16,
            (((128) + (1)) as i16),
            128_i16,
            (((128) - (1)) as i16),
            (-1_i32 as i16),
            (-((128) + (1)) as i16),
        ]
    })
}

/// The static, initialised exactly once.
pub static AdjacentCell_14: std::sync::OnceLock<AdjacentCell_14_SyncCell<[i16; 8]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCell_14_get() -> &'static [i16; 8] {
    &AdjacentCell_14
        .get_or_init(|| unsafe { __static_init_AdjacentCell_14() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCell_14_get_mut() -> &'static mut [i16; 8] {
    let cell = AdjacentCell_14.get_or_init(|| unsafe { __static_init_AdjacentCell_14() });
    &mut (*(cell as *const AdjacentCell_14_SyncCell<[i16; 8]>
        as *mut AdjacentCell_14_SyncCell<[i16; 8]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AdjacentCoord_15_SyncCell<T>(T);
impl<T> std::ops::Deref for AdjacentCoord_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for AdjacentCoord_15_SyncCell<T> {}
unsafe impl<T> Send for AdjacentCoord_15_SyncCell<T> {}

unsafe fn __static_init_AdjacentCoord_15() -> AdjacentCoord_15_SyncCell<[u32; 8]> {
    AdjacentCoord_15_SyncCell(unsafe {
        [
            4278190080_u32,
            4278190336_u32,
            256_u32,
            16777472_u32,
            16777216_u32,
            16842496_u32,
            65280_u32,
            4278255360_u32,
        ]
    })
}

/// The static, initialised exactly once.
pub static AdjacentCoord_15: std::sync::OnceLock<AdjacentCoord_15_SyncCell<[u32; 8]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCoord_15_get() -> &'static [u32; 8] {
    &AdjacentCoord_15
        .get_or_init(|| unsafe { __static_init_AdjacentCoord_15() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCoord_15_get_mut() -> &'static mut [u32; 8] {
    let cell = AdjacentCoord_15.get_or_init(|| unsafe { __static_init_AdjacentCoord_15() });
    &mut (*(cell as *const AdjacentCoord_15_SyncCell<[u32; 8]>
        as *mut AdjacentCoord_15_SyncCell<[u32; 8]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CrateShares_16_SyncCell<T>(T);
impl<T> std::ops::Deref for CrateShares_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for CrateShares_16_SyncCell<T> {}
unsafe impl<T> Send for CrateShares_16_SyncCell<T> {}

unsafe fn __static_init_CrateShares_16() -> CrateShares_16_SyncCell<[i32; 18]> {
    CrateShares_16_SyncCell(unsafe { [50, 20, 3, 1, 3, 5, 5, 20, 1, 1, 3, 10, 10, 10, 1, 1, 3, 5] })
}

/// The static, initialised exactly once.
pub static CrateShares_16: std::sync::OnceLock<CrateShares_16_SyncCell<[i32; 18]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CrateShares_16_get() -> &'static [i32; 18] {
    &CrateShares_16
        .get_or_init(|| unsafe { __static_init_CrateShares_16() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CrateShares_16_get_mut() -> &'static mut [i32; 18] {
    let cell = CrateShares_16.get_or_init(|| unsafe { __static_init_CrateShares_16() });
    &mut (*(cell as *const CrateShares_16_SyncCell<[i32; 18]>
        as *mut CrateShares_16_SyncCell<[i32; 18]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CrateAnims_17_SyncCell<T>(T);
impl<T> std::ops::Deref for CrateAnims_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for CrateAnims_17_SyncCell<T> {}
unsafe impl<T> Send for CrateAnims_17_SyncCell<T> {}

unsafe fn __static_init_CrateAnims_17() -> CrateAnims_17_SyncCell<[AnimType; 18]> {
    CrateAnims_17_SyncCell(unsafe {
        [
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
        ]
    })
}

/// The static, initialised exactly once.
pub static CrateAnims_17: std::sync::OnceLock<CrateAnims_17_SyncCell<[AnimType; 18]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CrateAnims_17_get() -> &'static [AnimType; 18] {
    &CrateAnims_17
        .get_or_init(|| unsafe { __static_init_CrateAnims_17() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CrateAnims_17_get_mut() -> &'static mut [AnimType; 18] {
    let cell = CrateAnims_17.get_or_init(|| unsafe { __static_init_CrateAnims_17() });
    &mut (*(cell as *const CrateAnims_17_SyncCell<[AnimType; 18]>
        as *mut CrateAnims_17_SyncCell<[AnimType; 18]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CrateData_18_SyncCell<T>(T);
impl<T> std::ops::Deref for CrateData_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for CrateData_18_SyncCell<T> {}
unsafe impl<T> Send for CrateData_18_SyncCell<T> {}

unsafe fn __static_init_CrateData_18() -> CrateData_18_SyncCell<[i32; 18]> {
    CrateData_18_SyncCell(unsafe { [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] })
}

/// The static, initialised exactly once.
pub static CrateData_18: std::sync::OnceLock<CrateData_18_SyncCell<[i32; 18]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CrateData_18_get() -> &'static [i32; 18] {
    &CrateData_18
        .get_or_init(|| unsafe { __static_init_CrateData_18() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CrateData_18_get_mut() -> &'static mut [i32; 18] {
    let cell = CrateData_18.get_or_init(|| unsafe { __static_init_CrateData_18() });
    &mut (*(cell as *const CrateData_18_SyncCell<[i32; 18]>
        as *mut CrateData_18_SyncCell<[i32; 18]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CrateNames_19_SyncCell<T>(T);
impl<T> std::ops::Deref for CrateNames_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for CrateNames_19_SyncCell<T> {}
unsafe impl<T> Send for CrateNames_19_SyncCell<T> {}

unsafe fn __static_init_CrateNames_19() -> CrateNames_19_SyncCell<[*const c_char; 18]> {
    CrateNames_19_SyncCell(unsafe {
        [
            c"Money".as_ptr(),
            c"Unit".as_ptr(),
            c"ParaBomb".as_ptr(),
            c"HealBase".as_ptr(),
            c"Cloak".as_ptr(),
            c"Explosion".as_ptr(),
            c"Napalm".as_ptr(),
            c"Squad".as_ptr(),
            c"Darkness".as_ptr(),
            c"Reveal".as_ptr(),
            c"Sonar".as_ptr(),
            c"Armor".as_ptr(),
            c"Speed".as_ptr(),
            c"Firepower".as_ptr(),
            c"ICBM".as_ptr(),
            c"TimeQuake".as_ptr(),
            c"Invulnerability".as_ptr(),
            c"ChronalVortex".as_ptr(),
        ]
    })
}

/// The static, initialised exactly once.
pub static CrateNames_19: std::sync::OnceLock<CrateNames_19_SyncCell<[*const c_char; 18]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CrateNames_19_get() -> &'static [*const c_char; 18] {
    &CrateNames_19
        .get_or_init(|| unsafe { __static_init_CrateNames_19() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CrateNames_19_get_mut() -> &'static mut [*const c_char; 18] {
    let cell = CrateNames_19.get_or_init(|| unsafe { __static_init_CrateNames_19() });
    &mut (*(cell as *const CrateNames_19_SyncCell<[*const c_char; 18]>
        as *mut CrateNames_19_SyncCell<[*const c_char; 18]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Facing8_20_SyncCell<T>(T);
impl<T> std::ops::Deref for Facing8_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for Facing8_20_SyncCell<T> {}
unsafe impl<T> Send for Facing8_20_SyncCell<T> {}

unsafe fn __static_init_Facing8_20() -> Facing8_20_SyncCell<[u8; 256]> {
    Facing8_20_SyncCell(unsafe {
        [
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
            1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
            1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8,
            2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8,
            2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 3_u8, 3_u8, 3_u8, 3_u8,
            3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8,
            3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8,
            4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8,
            4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8,
            4_u8, 4_u8, 4_u8, 4_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8,
            5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8,
            5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8,
            6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8,
            6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 7_u8, 7_u8,
            7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8,
            7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8,
            7_u8, 7_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8,
        ]
    })
}

/// The static, initialised exactly once.
pub static Facing8_20: std::sync::OnceLock<Facing8_20_SyncCell<[u8; 256]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Facing8_20_get() -> &'static [u8; 256] {
    &Facing8_20
        .get_or_init(|| unsafe { __static_init_Facing8_20() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Facing8_20_get_mut() -> &'static mut [u8; 256] {
    let cell = Facing8_20.get_or_init(|| unsafe { __static_init_Facing8_20() });
    &mut (*(cell as *const Facing8_20_SyncCell<[u8; 256]> as *mut Facing8_20_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Facing16_21_SyncCell<T>(T);
impl<T> std::ops::Deref for Facing16_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for Facing16_21_SyncCell<T> {}
unsafe impl<T> Send for Facing16_21_SyncCell<T> {}

unsafe fn __static_init_Facing16_21() -> Facing16_21_SyncCell<[u8; 256]> {
    Facing16_21_SyncCell(unsafe {
        [
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
            1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 2_u8, 2_u8, 2_u8, 2_u8,
            2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 3_u8, 3_u8,
            3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8,
            4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8,
            4_u8, 4_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8,
            5_u8, 5_u8, 5_u8, 5_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8,
            6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8,
            7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8,
            8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 9_u8, 9_u8, 9_u8, 9_u8,
            9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 10_u8, 10_u8,
            10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8,
            10_u8, 10_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8,
            11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8,
            12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 13_u8, 13_u8,
            13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8,
            13_u8, 13_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8,
            14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8,
            15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        ]
    })
}

/// The static, initialised exactly once.
pub static Facing16_21: std::sync::OnceLock<Facing16_21_SyncCell<[u8; 256]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Facing16_21_get() -> &'static [u8; 256] {
    &Facing16_21
        .get_or_init(|| unsafe { __static_init_Facing16_21() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Facing16_21_get_mut() -> &'static mut [u8; 256] {
    let cell = Facing16_21.get_or_init(|| unsafe { __static_init_Facing16_21() });
    &mut (*(cell as *const Facing16_21_SyncCell<[u8; 256]> as *mut Facing16_21_SyncCell<[u8; 256]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rotation16_22_SyncCell<T>(T);
impl<T> std::ops::Deref for Rotation16_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for Rotation16_22_SyncCell<T> {}
unsafe impl<T> Send for Rotation16_22_SyncCell<T> {}

unsafe fn __static_init_Rotation16_22() -> Rotation16_22_SyncCell<[i8; 256]> {
    Rotation16_22_SyncCell(unsafe {
        [
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
        ]
    })
}

/// The static, initialised exactly once.
pub static Rotation16_22: std::sync::OnceLock<Rotation16_22_SyncCell<[i8; 256]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rotation16_22_get() -> &'static [i8; 256] {
    &Rotation16_22
        .get_or_init(|| unsafe { __static_init_Rotation16_22() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rotation16_22_get_mut() -> &'static mut [i8; 256] {
    let cell = Rotation16_22.get_or_init(|| unsafe { __static_init_Rotation16_22() });
    &mut (*(cell as *const Rotation16_22_SyncCell<[i8; 256]>
        as *mut Rotation16_22_SyncCell<[i8; 256]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Facing32_23_SyncCell<T>(T);
impl<T> std::ops::Deref for Facing32_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for Facing32_23_SyncCell<T> {}
unsafe impl<T> Send for Facing32_23_SyncCell<T> {}

unsafe fn __static_init_Facing32_23() -> Facing32_23_SyncCell<[u8; 256]> {
    Facing32_23_SyncCell(unsafe {
        [
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
            2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8,
            3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 5_u8, 5_u8, 5_u8,
            5_u8, 5_u8, 5_u8, 5_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 7_u8, 7_u8, 7_u8,
            7_u8, 7_u8, 7_u8, 7_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 9_u8, 9_u8, 9_u8,
            9_u8, 9_u8, 9_u8, 9_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 11_u8, 11_u8,
            11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8,
            12_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 14_u8, 14_u8, 14_u8,
            14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8,
            15_u8, 15_u8, 15_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8,
            16_u8, 16_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 18_u8,
            18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 19_u8, 19_u8, 19_u8, 19_u8,
            19_u8, 19_u8, 19_u8, 19_u8, 19_u8, 19_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8,
            21_u8, 21_u8, 21_u8, 21_u8, 21_u8, 21_u8, 21_u8, 22_u8, 22_u8, 22_u8, 22_u8, 22_u8,
            22_u8, 22_u8, 23_u8, 23_u8, 23_u8, 23_u8, 23_u8, 23_u8, 23_u8, 24_u8, 24_u8, 24_u8,
            24_u8, 24_u8, 24_u8, 24_u8, 25_u8, 25_u8, 25_u8, 25_u8, 25_u8, 25_u8, 25_u8, 26_u8,
            26_u8, 26_u8, 26_u8, 26_u8, 26_u8, 26_u8, 27_u8, 27_u8, 27_u8, 27_u8, 27_u8, 27_u8,
            27_u8, 28_u8, 28_u8, 28_u8, 28_u8, 28_u8, 28_u8, 28_u8, 28_u8, 29_u8, 29_u8, 29_u8,
            29_u8, 29_u8, 29_u8, 29_u8, 29_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8,
            30_u8, 30_u8, 31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        ]
    })
}

/// The static, initialised exactly once.
pub static Facing32_23: std::sync::OnceLock<Facing32_23_SyncCell<[u8; 256]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Facing32_23_get() -> &'static [u8; 256] {
    &Facing32_23
        .get_or_init(|| unsafe { __static_init_Facing32_23() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Facing32_23_get_mut() -> &'static mut [u8; 256] {
    let cell = Facing32_23.get_or_init(|| unsafe { __static_init_Facing32_23() });
    &mut (*(cell as *const Facing32_23_SyncCell<[u8; 256]> as *mut Facing32_23_SyncCell<[u8; 256]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GroundColor_24_SyncCell<T>(T);
impl<T> std::ops::Deref for GroundColor_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for GroundColor_24_SyncCell<T> {}
unsafe impl<T> Send for GroundColor_24_SyncCell<T> {}

unsafe fn __static_init_GroundColor_24() -> GroundColor_24_SyncCell<[i32; 9]> {
    GroundColor_24_SyncCell(unsafe { [141, 141, 172, 21, 21, 158, 141, 141, 174] })
}

/// The static, initialised exactly once.
pub static GroundColor_24: std::sync::OnceLock<GroundColor_24_SyncCell<[i32; 9]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GroundColor_24_get() -> &'static [i32; 9] {
    &GroundColor_24
        .get_or_init(|| unsafe { __static_init_GroundColor_24() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GroundColor_24_get_mut() -> &'static mut [i32; 9] {
    let cell = GroundColor_24.get_or_init(|| unsafe { __static_init_GroundColor_24() });
    &mut (*(cell as *const GroundColor_24_SyncCell<[i32; 9]>
        as *mut GroundColor_24_SyncCell<[i32; 9]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SnowColor_25_SyncCell<T>(T);
impl<T> std::ops::Deref for SnowColor_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for SnowColor_25_SyncCell<T> {}
unsafe impl<T> Send for SnowColor_25_SyncCell<T> {}

unsafe fn __static_init_SnowColor_25() -> SnowColor_25_SyncCell<[i32; 9]> {
    SnowColor_25_SyncCell(unsafe { [141, 141, 172, 21, 21, 158, 141, 141, 174] })
}

/// The static, initialised exactly once.
pub static SnowColor_25: std::sync::OnceLock<SnowColor_25_SyncCell<[i32; 9]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SnowColor_25_get() -> &'static [i32; 9] {
    &SnowColor_25
        .get_or_init(|| unsafe { __static_init_SnowColor_25() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SnowColor_25_get_mut() -> &'static mut [i32; 9] {
    let cell = SnowColor_25.get_or_init(|| unsafe { __static_init_SnowColor_25() });
    &mut (*(cell as *const SnowColor_25_SyncCell<[i32; 9]> as *mut SnowColor_25_SyncCell<[i32; 9]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ground_26_SyncCell<T>(T);
impl<T> std::ops::Deref for Ground_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for Ground_26_SyncCell<T> {}
unsafe impl<T> Send for Ground_26_SyncCell<T> {}

unsafe fn __static_init_Ground_26() -> Ground_26_SyncCell<[GroundType; 9]> {
    Ground_26_SyncCell(unsafe { [<GroundType>::default(); 9] })
}

/// The static, initialised exactly once.
pub static Ground_26: std::sync::OnceLock<Ground_26_SyncCell<[GroundType; 9]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ground_26_get() -> &'static [GroundType; 9] {
    &Ground_26
        .get_or_init(|| unsafe { __static_init_Ground_26() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ground_26_get_mut() -> &'static mut [GroundType; 9] {
    let cell = Ground_26.get_or_init(|| unsafe { __static_init_Ground_26() });
    &mut (*(cell as *const Ground_26_SyncCell<[GroundType; 9]>
        as *mut Ground_26_SyncCell<[GroundType; 9]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theaters_27_SyncCell<T>(T);
impl<T> std::ops::Deref for Theaters_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for Theaters_27_SyncCell<T> {}
unsafe impl<T> Send for Theaters_27_SyncCell<T> {}

unsafe fn __static_init_Theaters_27() -> Theaters_27_SyncCell<[TheaterDataType; 3]> {
    Theaters_27_SyncCell(unsafe {
        [
            TheaterDataType {
                Name: std::mem::transmute(*b"TEMPERATE\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"TEMPERAT\0\0"),
                Suffix: std::mem::transmute(*b"TEM\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"SNOW\0\0\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"SNOW\0\0\0\0\0\0"),
                Suffix: std::mem::transmute(*b"SNO\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"INTERIOR\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"INTERIOR\0\0"),
                Suffix: std::mem::transmute(*b"INT\0"),
            },
        ]
    })
}

/// The static, initialised exactly once.
pub static Theaters_27: std::sync::OnceLock<Theaters_27_SyncCell<[TheaterDataType; 3]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theaters_27_get() -> &'static [TheaterDataType; 3] {
    &Theaters_27
        .get_or_init(|| unsafe { __static_init_Theaters_27() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theaters_27_get_mut() -> &'static mut [TheaterDataType; 3] {
    let cell = Theaters_27.get_or_init(|| unsafe { __static_init_Theaters_27() });
    &mut (*(cell as *const Theaters_27_SyncCell<[TheaterDataType; 3]>
        as *mut Theaters_27_SyncCell<[TheaterDataType; 3]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapCiv2_28_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapCiv2_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for RemapCiv2_28_SyncCell<T> {}
unsafe impl<T> Send for RemapCiv2_28_SyncCell<T> {}

unsafe fn __static_init_RemapCiv2_28() -> RemapCiv2_28_SyncCell<[u8; 256]> {
    RemapCiv2_28_SyncCell(unsafe {
        [
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 209_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8,
            13_u8, 12_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8,
            25_u8, 26_u8, 27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8,
            37_u8, 38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8,
            49_u8, 50_u8, 51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8,
            61_u8, 62_u8, 63_u8, 64_u8, 65_u8, 66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8,
            73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8, 79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8,
            85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8, 96_u8,
            97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8, 104_u8, 105_u8, 106_u8, 107_u8,
            108_u8, 109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8, 115_u8, 116_u8, 117_u8, 187_u8,
            188_u8, 120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8, 126_u8, 127_u8, 128_u8, 129_u8,
            130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8, 140_u8,
            141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8, 148_u8, 149_u8, 150_u8, 151_u8,
            152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8, 209_u8, 160_u8, 161_u8, 162_u8,
            163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8, 170_u8, 171_u8, 172_u8, 173_u8,
            174_u8, 175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8, 181_u8, 182_u8, 183_u8, 184_u8,
            185_u8, 186_u8, 167_u8, 13_u8, 189_u8, 190_u8, 191_u8, 192_u8, 193_u8, 194_u8, 195_u8,
            196_u8, 197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8,
            207_u8, 208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 215_u8, 216_u8, 217_u8,
            218_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8,
            229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8,
            240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8,
            251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
        ]
    })
}

/// The static, initialised exactly once.
pub static RemapCiv2_28: std::sync::OnceLock<RemapCiv2_28_SyncCell<[u8; 256]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv2_28_get() -> &'static [u8; 256] {
    &RemapCiv2_28
        .get_or_init(|| unsafe { __static_init_RemapCiv2_28() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv2_28_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapCiv2_28.get_or_init(|| unsafe { __static_init_RemapCiv2_28() });
    &mut (*(cell as *const RemapCiv2_28_SyncCell<[u8; 256]>
        as *mut RemapCiv2_28_SyncCell<[u8; 256]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapCiv4_29_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapCiv4_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for RemapCiv4_29_SyncCell<T> {}
unsafe impl<T> Send for RemapCiv4_29_SyncCell<T> {}

unsafe fn __static_init_RemapCiv4_29() -> RemapCiv4_29_SyncCell<[u8; 256]> {
    RemapCiv4_29_SyncCell(unsafe {
        [
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 187_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8,
            13_u8, 14_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8,
            25_u8, 26_u8, 27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8,
            37_u8, 38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8,
            49_u8, 50_u8, 51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8,
            61_u8, 62_u8, 63_u8, 64_u8, 65_u8, 66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8,
            73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8, 79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8,
            85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8, 96_u8,
            97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8, 104_u8, 105_u8, 106_u8, 107_u8,
            108_u8, 118_u8, 110_u8, 119_u8, 112_u8, 113_u8, 114_u8, 115_u8, 116_u8, 117_u8, 118_u8,
            119_u8, 120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8, 126_u8, 127_u8, 128_u8, 129_u8,
            130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8, 140_u8,
            141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8, 148_u8, 149_u8, 150_u8, 151_u8,
            152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8, 159_u8, 160_u8, 161_u8, 162_u8,
            163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8, 170_u8, 171_u8, 172_u8, 173_u8,
            174_u8, 175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8, 181_u8, 182_u8, 183_u8, 184_u8,
            185_u8, 186_u8, 187_u8, 188_u8, 189_u8, 190_u8, 191_u8, 192_u8, 193_u8, 194_u8, 195_u8,
            196_u8, 197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 188_u8,
            207_u8, 208_u8, 209_u8, 182_u8, 211_u8, 212_u8, 213_u8, 214_u8, 215_u8, 216_u8, 217_u8,
            218_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8,
            229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8,
            240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8,
            251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
        ]
    })
}

/// The static, initialised exactly once.
pub static RemapCiv4_29: std::sync::OnceLock<RemapCiv4_29_SyncCell<[u8; 256]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv4_29_get() -> &'static [u8; 256] {
    &RemapCiv4_29
        .get_or_init(|| unsafe { __static_init_RemapCiv4_29() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv4_29_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapCiv4_29.get_or_init(|| unsafe { __static_init_RemapCiv4_29() });
    &mut (*(cell as *const RemapCiv4_29_SyncCell<[u8; 256]>
        as *mut RemapCiv4_29_SyncCell<[u8; 256]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapCiv5_30_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapCiv5_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for RemapCiv5_30_SyncCell<T> {}
unsafe impl<T> Send for RemapCiv5_30_SyncCell<T> {}

unsafe fn __static_init_RemapCiv5_30() -> RemapCiv5_30_SyncCell<[u8; 256]> {
    RemapCiv5_30_SyncCell(unsafe {
        [
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 109_u8, 8_u8, 9_u8, 10_u8, 11_u8, 131_u8,
            13_u8, 14_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8,
            25_u8, 26_u8, 27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8,
            37_u8, 38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8,
            49_u8, 50_u8, 51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8,
            61_u8, 62_u8, 63_u8, 64_u8, 65_u8, 66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8,
            73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8, 79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8,
            85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8, 96_u8,
            97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8, 104_u8, 105_u8, 106_u8, 107_u8,
            108_u8, 177_u8, 110_u8, 178_u8, 112_u8, 113_u8, 114_u8, 115_u8, 116_u8, 117_u8, 118_u8,
            119_u8, 120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8, 126_u8, 127_u8, 128_u8, 129_u8,
            130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8, 140_u8,
            141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8, 148_u8, 149_u8, 150_u8, 151_u8,
            152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8, 159_u8, 160_u8, 161_u8, 162_u8,
            163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8, 170_u8, 171_u8, 172_u8, 173_u8,
            174_u8, 175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8, 181_u8, 182_u8, 183_u8, 184_u8,
            185_u8, 186_u8, 187_u8, 188_u8, 189_u8, 190_u8, 191_u8, 192_u8, 193_u8, 194_u8, 195_u8,
            196_u8, 197_u8, 198_u8, 199_u8, 111_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 111_u8,
            207_u8, 208_u8, 209_u8, 182_u8, 211_u8, 212_u8, 213_u8, 214_u8, 215_u8, 216_u8, 217_u8,
            218_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8,
            229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8,
            240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8,
            251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
        ]
    })
}

/// The static, initialised exactly once.
pub static RemapCiv5_30: std::sync::OnceLock<RemapCiv5_30_SyncCell<[u8; 256]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv5_30_get() -> &'static [u8; 256] {
    &RemapCiv5_30
        .get_or_init(|| unsafe { __static_init_RemapCiv5_30() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv5_30_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapCiv5_30.get_or_init(|| unsafe { __static_init_RemapCiv5_30() });
    &mut (*(cell as *const RemapCiv5_30_SyncCell<[u8; 256]>
        as *mut RemapCiv5_30_SyncCell<[u8; 256]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapCiv6_31_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapCiv6_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for RemapCiv6_31_SyncCell<T> {}
unsafe impl<T> Send for RemapCiv6_31_SyncCell<T> {}

unsafe fn __static_init_RemapCiv6_31() -> RemapCiv6_31_SyncCell<[u8; 256]> {
    RemapCiv6_31_SyncCell(unsafe {
        [
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 120_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8,
            13_u8, 238_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8,
            25_u8, 26_u8, 27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8,
            37_u8, 38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8,
            49_u8, 50_u8, 51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8,
            61_u8, 62_u8, 63_u8, 64_u8, 65_u8, 66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8,
            73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8, 79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8,
            85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8, 96_u8,
            97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8, 104_u8, 105_u8, 106_u8, 107_u8,
            108_u8, 109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8, 115_u8, 116_u8, 117_u8, 236_u8,
            206_u8, 120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8, 126_u8, 127_u8, 128_u8, 129_u8,
            130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8, 140_u8,
            141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8, 148_u8, 149_u8, 150_u8, 151_u8,
            152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8, 111_u8, 160_u8, 161_u8, 162_u8,
            163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8, 170_u8, 171_u8, 172_u8, 173_u8,
            174_u8, 175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8, 181_u8, 182_u8, 183_u8, 184_u8,
            185_u8, 186_u8, 187_u8, 188_u8, 189_u8, 190_u8, 191_u8, 192_u8, 193_u8, 194_u8, 195_u8,
            196_u8, 197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8,
            207_u8, 208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 215_u8, 216_u8, 217_u8,
            218_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8,
            229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8,
            240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8,
            251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
        ]
    })
}

/// The static, initialised exactly once.
pub static RemapCiv6_31: std::sync::OnceLock<RemapCiv6_31_SyncCell<[u8; 256]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv6_31_get() -> &'static [u8; 256] {
    &RemapCiv6_31
        .get_or_init(|| unsafe { __static_init_RemapCiv6_31() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv6_31_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapCiv6_31.get_or_init(|| unsafe { __static_init_RemapCiv6_31() });
    &mut (*(cell as *const RemapCiv6_31_SyncCell<[u8; 256]>
        as *mut RemapCiv6_31_SyncCell<[u8; 256]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapCiv7_32_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapCiv7_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for RemapCiv7_32_SyncCell<T> {}
unsafe impl<T> Send for RemapCiv7_32_SyncCell<T> {}

unsafe fn __static_init_RemapCiv7_32() -> RemapCiv7_32_SyncCell<[u8; 256]> {
    RemapCiv7_32_SyncCell(unsafe {
        [
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
            131_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8, 25_u8,
            26_u8, 27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8, 37_u8,
            38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8, 49_u8,
            50_u8, 51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8, 61_u8,
            62_u8, 63_u8, 64_u8, 65_u8, 66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8, 73_u8,
            74_u8, 75_u8, 76_u8, 77_u8, 78_u8, 79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8, 85_u8,
            86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8, 96_u8, 97_u8,
            98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8, 104_u8, 105_u8, 106_u8, 107_u8, 108_u8,
            109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8, 115_u8, 116_u8, 117_u8, 157_u8, 212_u8,
            120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8, 126_u8, 127_u8, 128_u8, 129_u8, 130_u8,
            131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8, 140_u8, 141_u8,
            142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8, 148_u8, 149_u8, 150_u8, 151_u8, 152_u8,
            153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8, 7_u8, 160_u8, 161_u8, 162_u8, 163_u8,
            164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8, 170_u8, 171_u8, 172_u8, 173_u8, 174_u8,
            175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8, 181_u8, 182_u8, 183_u8, 184_u8, 185_u8,
            186_u8, 118_u8, 119_u8, 189_u8, 190_u8, 191_u8, 192_u8, 193_u8, 194_u8, 195_u8, 196_u8,
            197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8, 207_u8,
            208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 215_u8, 216_u8, 217_u8, 218_u8,
            219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8, 229_u8,
            230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8, 240_u8,
            241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8, 251_u8,
            252_u8, 253_u8, 254_u8, 255_u8,
        ]
    })
}

/// The static, initialised exactly once.
pub static RemapCiv7_32: std::sync::OnceLock<RemapCiv7_32_SyncCell<[u8; 256]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv7_32_get() -> &'static [u8; 256] {
    &RemapCiv7_32
        .get_or_init(|| unsafe { __static_init_RemapCiv7_32() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv7_32_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapCiv7_32.get_or_init(|| unsafe { __static_init_RemapCiv7_32() });
    &mut (*(cell as *const RemapCiv7_32_SyncCell<[u8; 256]>
        as *mut RemapCiv7_32_SyncCell<[u8; 256]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapCiv8_33_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapCiv8_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for RemapCiv8_33_SyncCell<T> {}
unsafe impl<T> Send for RemapCiv8_33_SyncCell<T> {}

unsafe fn __static_init_RemapCiv8_33() -> RemapCiv8_33_SyncCell<[u8; 256]> {
    RemapCiv8_33_SyncCell(unsafe {
        [
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 182_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8,
            13_u8, 131_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8,
            25_u8, 26_u8, 27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8,
            37_u8, 38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8,
            49_u8, 50_u8, 51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8,
            61_u8, 62_u8, 63_u8, 64_u8, 65_u8, 66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8,
            73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8, 79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8,
            85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8, 96_u8,
            97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8, 104_u8, 105_u8, 106_u8, 107_u8,
            108_u8, 109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8, 115_u8, 116_u8, 117_u8, 215_u8,
            7_u8, 120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8, 126_u8, 127_u8, 128_u8, 129_u8,
            130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8, 140_u8,
            141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8, 148_u8, 149_u8, 150_u8, 151_u8,
            152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8, 182_u8, 160_u8, 161_u8, 162_u8,
            163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8, 170_u8, 171_u8, 172_u8, 173_u8,
            174_u8, 175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8, 181_u8, 182_u8, 183_u8, 184_u8,
            185_u8, 186_u8, 198_u8, 199_u8, 189_u8, 190_u8, 191_u8, 192_u8, 193_u8, 194_u8, 195_u8,
            196_u8, 197_u8, 198_u8, 199_u8, 111_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8,
            207_u8, 208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 215_u8, 216_u8, 217_u8,
            218_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8,
            229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8,
            240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8,
            251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
        ]
    })
}

/// The static, initialised exactly once.
pub static RemapCiv8_33: std::sync::OnceLock<RemapCiv8_33_SyncCell<[u8; 256]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv8_33_get() -> &'static [u8; 256] {
    &RemapCiv8_33
        .get_or_init(|| unsafe { __static_init_RemapCiv8_33() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv8_33_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapCiv8_33.get_or_init(|| unsafe { __static_init_RemapCiv8_33() });
    &mut (*(cell as *const RemapCiv8_33_SyncCell<[u8; 256]>
        as *mut RemapCiv8_33_SyncCell<[u8; 256]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapCiv9_34_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapCiv9_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for RemapCiv9_34_SyncCell<T> {}
unsafe impl<T> Send for RemapCiv9_34_SyncCell<T> {}

unsafe fn __static_init_RemapCiv9_34() -> RemapCiv9_34_SyncCell<[u8; 256]> {
    RemapCiv9_34_SyncCell(unsafe {
        [
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
            7_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8, 25_u8,
            26_u8, 27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8, 37_u8,
            38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8, 49_u8,
            50_u8, 51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8, 61_u8,
            62_u8, 63_u8, 64_u8, 65_u8, 66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8, 73_u8,
            74_u8, 75_u8, 76_u8, 77_u8, 78_u8, 79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8, 85_u8,
            86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8, 96_u8, 97_u8,
            98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8, 104_u8, 105_u8, 106_u8, 107_u8, 108_u8,
            109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8, 115_u8, 116_u8, 117_u8, 163_u8, 165_u8,
            120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8, 126_u8, 127_u8, 128_u8, 129_u8, 130_u8,
            131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8, 140_u8, 141_u8,
            142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8, 148_u8, 149_u8, 150_u8, 151_u8, 152_u8,
            153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8, 200_u8, 160_u8, 161_u8, 162_u8, 163_u8,
            164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8, 170_u8, 171_u8, 172_u8, 173_u8, 174_u8,
            175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8, 181_u8, 182_u8, 183_u8, 184_u8, 185_u8,
            186_u8, 111_u8, 13_u8, 189_u8, 190_u8, 191_u8, 192_u8, 193_u8, 194_u8, 195_u8, 196_u8,
            197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8, 207_u8,
            208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 215_u8, 216_u8, 217_u8, 218_u8,
            219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8, 229_u8,
            230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8, 240_u8,
            241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8, 251_u8,
            252_u8, 253_u8, 254_u8, 255_u8,
        ]
    })
}

/// The static, initialised exactly once.
pub static RemapCiv9_34: std::sync::OnceLock<RemapCiv9_34_SyncCell<[u8; 256]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv9_34_get() -> &'static [u8; 256] {
    &RemapCiv9_34
        .get_or_init(|| unsafe { __static_init_RemapCiv9_34() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv9_34_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapCiv9_34.get_or_init(|| unsafe { __static_init_RemapCiv9_34() });
    &mut (*(cell as *const RemapCiv9_34_SyncCell<[u8; 256]>
        as *mut RemapCiv9_34_SyncCell<[u8; 256]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapCiv10_35_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapCiv10_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for RemapCiv10_35_SyncCell<T> {}
unsafe impl<T> Send for RemapCiv10_35_SyncCell<T> {}

unsafe fn __static_init_RemapCiv10_35() -> RemapCiv10_35_SyncCell<[u8; 256]> {
    RemapCiv10_35_SyncCell(unsafe {
        [
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 137_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8,
            13_u8, 15_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8,
            25_u8, 26_u8, 27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8,
            37_u8, 38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8,
            49_u8, 50_u8, 51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8,
            61_u8, 62_u8, 63_u8, 64_u8, 65_u8, 66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8,
            73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8, 79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8,
            85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8, 96_u8,
            97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8, 104_u8, 105_u8, 106_u8, 107_u8,
            108_u8, 109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8, 115_u8, 116_u8, 117_u8, 129_u8,
            131_u8, 120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8, 126_u8, 127_u8, 128_u8, 129_u8,
            130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8, 140_u8,
            141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8, 148_u8, 149_u8, 150_u8, 151_u8,
            152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8, 137_u8, 160_u8, 161_u8, 162_u8,
            163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8, 170_u8, 171_u8, 172_u8, 173_u8,
            174_u8, 175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8, 181_u8, 182_u8, 183_u8, 184_u8,
            185_u8, 186_u8, 163_u8, 165_u8, 189_u8, 190_u8, 191_u8, 192_u8, 193_u8, 194_u8, 195_u8,
            196_u8, 197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8,
            207_u8, 208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 215_u8, 216_u8, 217_u8,
            218_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8,
            229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8,
            240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8,
            251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
        ]
    })
}

/// The static, initialised exactly once.
pub static RemapCiv10_35: std::sync::OnceLock<RemapCiv10_35_SyncCell<[u8; 256]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv10_35_get() -> &'static [u8; 256] {
    &RemapCiv10_35
        .get_or_init(|| unsafe { __static_init_RemapCiv10_35() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv10_35_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapCiv10_35.get_or_init(|| unsafe { __static_init_RemapCiv10_35() });
    &mut (*(cell as *const RemapCiv10_35_SyncCell<[u8; 256]>
        as *mut RemapCiv10_35_SyncCell<[u8; 256]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapEmber_36_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapEmber_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for RemapEmber_36_SyncCell<T> {}
unsafe impl<T> Send for RemapEmber_36_SyncCell<T> {}

unsafe fn __static_init_RemapEmber_36() -> RemapEmber_36_SyncCell<[u8; 256]> {
    RemapEmber_36_SyncCell(unsafe {
        [
            0_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 12_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8,
        ]
    })
}

/// The static, initialised exactly once.
pub static RemapEmber_36: std::sync::OnceLock<RemapEmber_36_SyncCell<[u8; 256]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapEmber_36_get() -> &'static [u8; 256] {
    &RemapEmber_36
        .get_or_init(|| unsafe { __static_init_RemapEmber_36() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapEmber_36_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapEmber_36.get_or_init(|| unsafe { __static_init_RemapEmber_36() });
    &mut (*(cell as *const RemapEmber_36_SyncCell<[u8; 256]>
        as *mut RemapEmber_36_SyncCell<[u8; 256]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Keys_37_SyncCell<T>(T);
impl<T> std::ops::Deref for Keys_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for Keys_37_SyncCell<T> {}
unsafe impl<T> Send for Keys_37_SyncCell<T> {}

unsafe fn __static_init_Keys_37() -> Keys_37_SyncCell<[c_char; 73]> {
    Keys_37_SyncCell(unsafe {
        std::mem::transmute(
            *b"[PublicKey]\n1=AihRvNoIbTn85FZRYNZRcT+i6KpU+maCsEqr3Q5q+LDB5tH7Tz2qQ38V\n\n\0",
        )
    })
}

/// The static, initialised exactly once.
pub static Keys_37: std::sync::OnceLock<Keys_37_SyncCell<[c_char; 73]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keys_37_get() -> &'static [c_char; 73] {
    &Keys_37.get_or_init(|| unsafe { __static_init_Keys_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keys_37_get_mut() -> &'static mut [c_char; 73] {
    let cell = Keys_37.get_or_init(|| unsafe { __static_init_Keys_37() });
    &mut (*(cell as *const Keys_37_SyncCell<[c_char; 73]> as *mut Keys_37_SyncCell<[c_char; 73]>)).0
}
pub unsafe fn __cpp2rust_init_globals() {
    *PlayCodes_0_get();
    *CheatCodes_1_get();
    *EditorCodes_2_get();
    *Missions_3_get();
    *SpecialWeaponHelp_4_get();
    *SpecialWeaponFile_5_get();
    *QuarryName_6_get();
    *FormationName_7_get();
    *SourceName_8_get();
    *ArmorName_9_get();
    *__test___10_get();
    *VQName_11_get();
    *StoppingCoordAbs_12_get();
    *Pixel2Lepton_13_get();
    *AdjacentCell_14_get();
    *AdjacentCoord_15_get();
    *CrateShares_16_get();
    *CrateAnims_17_get();
    *CrateData_18_get();
    *CrateNames_19_get();
    *Facing8_20_get();
    *Facing16_21_get();
    *Rotation16_22_get();
    *Facing32_23_get();
    *GroundColor_24_get();
    *SnowColor_25_get();
    *Ground_26_get();
    *Theaters_27_get();
    *RemapCiv2_28_get();
    *RemapCiv4_29_get();
    *RemapCiv5_30_get();
    *RemapCiv6_31_get();
    *RemapCiv7_32_get();
    *RemapCiv8_33_get();
    *RemapCiv9_34_get();
    *RemapCiv10_35_get();
    *RemapEmber_36_get();
    *Keys_37_get();
}
