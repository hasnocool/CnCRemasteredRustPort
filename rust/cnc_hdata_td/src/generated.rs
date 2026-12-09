use std::ffi::{c_char};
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
pub type PlayerColorType = c_char;
pub const PlayerColorType_REMAP_NONE: PlayerColorType = -1;
pub const PlayerColorType_REMAP_GOLD: PlayerColorType = 0;
pub const PlayerColorType_REMAP_FIRST: PlayerColorType = 0;
pub const PlayerColorType_REMAP_LTBLUE: PlayerColorType = 1;
pub const PlayerColorType_REMAP_RED: PlayerColorType = 2;
pub const PlayerColorType_REMAP_GREEN: PlayerColorType = 3;
pub const PlayerColorType_REMAP_ORANGE: PlayerColorType = 4;
pub const PlayerColorType_REMAP_BLUE: PlayerColorType = 5;
pub const PlayerColorType_REMAP_LAST: PlayerColorType = 5;
pub const PlayerColorType_REMAP_COUNT: PlayerColorType = 6;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseTypeClass {
    pub House: HousesType,
    pub IniName: *const c_char,
    pub FullName: i32,
    pub Suffix: [c_char; 4],
    pub Lemon: u32,
    pub Color: u8,
    pub BrightColor: u8,
    pub RemapTable: *const u8,
    pub RemapColor: PlayerColorType,
    pub Prefix: c_char,
    pub FirepowerBias: f32,
    pub GroundspeedBias: f32,
    pub AirspeedBias: f32,
    pub ArmorBias: f32,
    pub ROFBias: f32,
    pub CostBias: f32,
    pub BuildSpeedBias: f32,
}
impl HouseTypeClass {
pub unsafe fn construct(
        this: *mut Self,
        mut house: HousesType,
        mut ini: *const c_char,
        mut fullname: i32,
        mut ext: *const c_char,
        mut lemon: i32,
        mut color: i32,
        mut bright_color: i32,
        mut remapcolor: PlayerColorType,
        mut remap: *const u8,
        mut prefix: c_char,
    ) {
        (&raw mut (*this).House).write((0 as c_char));
        (&raw mut (*this).IniName).write(std::ptr::null());
        (&raw mut (*this).FullName).write(0_i32);
        (&raw mut (*this).Suffix).write([(0 as c_char); 4]);
        (&raw mut (*this).Lemon).write(0_u32);
        (&raw mut (*this).Color).write(0_u8);
        (&raw mut (*this).BrightColor).write(0_u8);
        (&raw mut (*this).RemapTable).write(std::ptr::null());
        (&raw mut (*this).RemapColor).write((0 as c_char));
        (&raw mut (*this).Prefix).write((0 as c_char));
        (&raw mut (*this).FirepowerBias).write(0_f32);
        (&raw mut (*this).GroundspeedBias).write(0_f32);
        (&raw mut (*this).AirspeedBias).write(0_f32);
        (&raw mut (*this).ArmorBias).write(0_f32);
        (&raw mut (*this).ROFBias).write(0_f32);
        (&raw mut (*this).CostBias).write(0_f32);
        (&raw mut (*this).BuildSpeedBias).write(0_f32);
        (*this).RemapTable = remap;
        (*this).RemapColor = remapcolor;
        (*this).House = house;
        (*this).IniName = ini;
        (*this).FullName = fullname;
        (unsafe { cnc_strncpy((*this).Suffix.as_mut_ptr(), ext, 3_usize) });
        (*this).Suffix[(3) as usize] = ('\0' as c_char);
        (*this).Lemon = (lemon as u32);
        (*this).Color = (color as u8);
        (*this).BrightColor = (bright_color as u8);
        (*this).Prefix = prefix;
        (*this).FirepowerBias = 1_f32;
        (*this).GroundspeedBias = 1_f32;
        (*this).AirspeedBias = 1_f32;
        (*this).ArmorBias = 1_f32;
        (*this).ROFBias = 1_f32;
        (*this).CostBias = 1_f32;
        (*this).BuildSpeedBias = 1_f32;
    }
pub unsafe fn From_Name(mut name: *const c_char) -> HousesType {
        if !(name).is_null() {
            {
                let mut house: HousesType = HousesType_HOUSE_FIRST;
                'loop_: while ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            cnc_strcasecmp(
                                (*(*Pointers_7_get_mut())
                                    [(house) as usize])
                                    .IniName,
                                name,
                            )
                        }) == (0))
                        {
                            return (house);
                        }
                    }
                    house = (((house as i32) + (1)) as HousesType);
                }
            }
        }
        return (HousesType_HOUSE_NONE);
    }
pub unsafe fn One_Time() {
        (*(&raw const (*HouseJP_18_get_mut()).Color)
            .cast_mut()) = ((*COLOR_BAD_11_get_mut()) as u8);
        (*(&raw const (*HouseJP_18_get_mut()).BrightColor)
            .cast_mut()) =
            ((*COLOR_BRIGHT_BAD_12_get_mut()) as u8);
    }
pub unsafe fn As_Reference(mut house: HousesType) -> *const HouseTypeClass {
        return &(*(*Pointers_7_get_mut())[(house) as usize]);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct COLOR_GOOD_9_SyncCell<T>(T);
impl<T> std::ops::Deref for COLOR_GOOD_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for COLOR_GOOD_9_SyncCell<T> {}
unsafe impl<T> Send for COLOR_GOOD_9_SyncCell<T> {}

unsafe fn __static_init_COLOR_GOOD_9() -> COLOR_GOOD_9_SyncCell<i32> {
    COLOR_GOOD_9_SyncCell(unsafe {  180 
    })
}

/// The static, initialised exactly once.
pub static COLOR_GOOD_9: std::sync::OnceLock<COLOR_GOOD_9_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn COLOR_GOOD_9_get() -> &'static i32 {
    &COLOR_GOOD_9.get_or_init(|| unsafe { __static_init_COLOR_GOOD_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn COLOR_GOOD_9_get_mut() -> &'static mut i32 {
    let cell = COLOR_GOOD_9.get_or_init(|| unsafe { __static_init_COLOR_GOOD_9() });
    &mut (*(cell as *const COLOR_GOOD_9_SyncCell<i32> as *mut COLOR_GOOD_9_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct COLOR_BRIGHT_GOOD_10_SyncCell<T>(T);
impl<T> std::ops::Deref for COLOR_BRIGHT_GOOD_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for COLOR_BRIGHT_GOOD_10_SyncCell<T> {}
unsafe impl<T> Send for COLOR_BRIGHT_GOOD_10_SyncCell<T> {}

unsafe fn __static_init_COLOR_BRIGHT_GOOD_10() -> COLOR_BRIGHT_GOOD_10_SyncCell<i32> {
    COLOR_BRIGHT_GOOD_10_SyncCell(unsafe {  176 
    })
}

/// The static, initialised exactly once.
pub static COLOR_BRIGHT_GOOD_10: std::sync::OnceLock<COLOR_BRIGHT_GOOD_10_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn COLOR_BRIGHT_GOOD_10_get() -> &'static i32 {
    &COLOR_BRIGHT_GOOD_10.get_or_init(|| unsafe { __static_init_COLOR_BRIGHT_GOOD_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn COLOR_BRIGHT_GOOD_10_get_mut() -> &'static mut i32 {
    let cell = COLOR_BRIGHT_GOOD_10.get_or_init(|| unsafe { __static_init_COLOR_BRIGHT_GOOD_10() });
    &mut (*(cell as *const COLOR_BRIGHT_GOOD_10_SyncCell<i32> as *mut COLOR_BRIGHT_GOOD_10_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct COLOR_BAD_11_SyncCell<T>(T);
impl<T> std::ops::Deref for COLOR_BAD_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for COLOR_BAD_11_SyncCell<T> {}
unsafe impl<T> Send for COLOR_BAD_11_SyncCell<T> {}

unsafe fn __static_init_COLOR_BAD_11() -> COLOR_BAD_11_SyncCell<i32> {
    COLOR_BAD_11_SyncCell(unsafe {  123 
    })
}

/// The static, initialised exactly once.
pub static COLOR_BAD_11: std::sync::OnceLock<COLOR_BAD_11_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn COLOR_BAD_11_get() -> &'static i32 {
    &COLOR_BAD_11.get_or_init(|| unsafe { __static_init_COLOR_BAD_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn COLOR_BAD_11_get_mut() -> &'static mut i32 {
    let cell = COLOR_BAD_11.get_or_init(|| unsafe { __static_init_COLOR_BAD_11() });
    &mut (*(cell as *const COLOR_BAD_11_SyncCell<i32> as *mut COLOR_BAD_11_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct COLOR_BRIGHT_BAD_12_SyncCell<T>(T);
impl<T> std::ops::Deref for COLOR_BRIGHT_BAD_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for COLOR_BRIGHT_BAD_12_SyncCell<T> {}
unsafe impl<T> Send for COLOR_BRIGHT_BAD_12_SyncCell<T> {}

unsafe fn __static_init_COLOR_BRIGHT_BAD_12() -> COLOR_BRIGHT_BAD_12_SyncCell<i32> {
    COLOR_BRIGHT_BAD_12_SyncCell(unsafe {  127 
    })
}

/// The static, initialised exactly once.
pub static COLOR_BRIGHT_BAD_12: std::sync::OnceLock<COLOR_BRIGHT_BAD_12_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn COLOR_BRIGHT_BAD_12_get() -> &'static i32 {
    &COLOR_BRIGHT_BAD_12.get_or_init(|| unsafe { __static_init_COLOR_BRIGHT_BAD_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn COLOR_BRIGHT_BAD_12_get_mut() -> &'static mut i32 {
    let cell = COLOR_BRIGHT_BAD_12.get_or_init(|| unsafe { __static_init_COLOR_BRIGHT_BAD_12() });
    &mut (*(cell as *const COLOR_BRIGHT_BAD_12_SyncCell<i32> as *mut COLOR_BRIGHT_BAD_12_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct COLOR_NEUTRAL_13_SyncCell<T>(T);
impl<T> std::ops::Deref for COLOR_NEUTRAL_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for COLOR_NEUTRAL_13_SyncCell<T> {}
unsafe impl<T> Send for COLOR_NEUTRAL_13_SyncCell<T> {}

unsafe fn __static_init_COLOR_NEUTRAL_13() -> COLOR_NEUTRAL_13_SyncCell<i32> {
    COLOR_NEUTRAL_13_SyncCell(unsafe {  205 
    })
}

/// The static, initialised exactly once.
pub static COLOR_NEUTRAL_13: std::sync::OnceLock<COLOR_NEUTRAL_13_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn COLOR_NEUTRAL_13_get() -> &'static i32 {
    &COLOR_NEUTRAL_13.get_or_init(|| unsafe { __static_init_COLOR_NEUTRAL_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn COLOR_NEUTRAL_13_get_mut() -> &'static mut i32 {
    let cell = COLOR_NEUTRAL_13.get_or_init(|| unsafe { __static_init_COLOR_NEUTRAL_13() });
    &mut (*(cell as *const COLOR_NEUTRAL_13_SyncCell<i32> as *mut COLOR_NEUTRAL_13_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct COLOR_BRIGHT_NEUTRAL_14_SyncCell<T>(T);
impl<T> std::ops::Deref for COLOR_BRIGHT_NEUTRAL_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for COLOR_BRIGHT_NEUTRAL_14_SyncCell<T> {}
unsafe impl<T> Send for COLOR_BRIGHT_NEUTRAL_14_SyncCell<T> {}

unsafe fn __static_init_COLOR_BRIGHT_NEUTRAL_14() -> COLOR_BRIGHT_NEUTRAL_14_SyncCell<i32> {
    COLOR_BRIGHT_NEUTRAL_14_SyncCell(unsafe {  202 
    })
}

/// The static, initialised exactly once.
pub static COLOR_BRIGHT_NEUTRAL_14: std::sync::OnceLock<COLOR_BRIGHT_NEUTRAL_14_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn COLOR_BRIGHT_NEUTRAL_14_get() -> &'static i32 {
    &COLOR_BRIGHT_NEUTRAL_14.get_or_init(|| unsafe { __static_init_COLOR_BRIGHT_NEUTRAL_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn COLOR_BRIGHT_NEUTRAL_14_get_mut() -> &'static mut i32 {
    let cell = COLOR_BRIGHT_NEUTRAL_14.get_or_init(|| unsafe { __static_init_COLOR_BRIGHT_NEUTRAL_14() });
    &mut (*(cell as *const COLOR_BRIGHT_NEUTRAL_14_SyncCell<i32> as *mut COLOR_BRIGHT_NEUTRAL_14_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseGood_15_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseGood_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseGood_15_SyncCell<T> {}
unsafe impl<T> Send for HouseGood_15_SyncCell<T> {}

unsafe fn __static_init_HouseGood_15() -> HouseGood_15_SyncCell<HouseTypeClass> {
    HouseGood_15_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_GOOD,
                c"GoodGuy".as_ptr(),
                33,
                c"GDI".as_ptr(),
                0,
                (*COLOR_GOOD_9_get_mut()),
                (*COLOR_BRIGHT_GOOD_10_get_mut()),
                PlayerColorType_REMAP_GOLD,
                REMAP_GOLD.as_ptr(),
                ('G' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseGood_15: std::sync::OnceLock<HouseGood_15_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseGood_15_get() -> &'static HouseTypeClass {
    &HouseGood_15.get_or_init(|| unsafe { __static_init_HouseGood_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseGood_15_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseGood_15.get_or_init(|| unsafe { __static_init_HouseGood_15() });
    &mut (*(cell as *const HouseGood_15_SyncCell<HouseTypeClass> as *mut HouseGood_15_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseBad_16_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseBad_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseBad_16_SyncCell<T> {}
unsafe impl<T> Send for HouseBad_16_SyncCell<T> {}

unsafe fn __static_init_HouseBad_16() -> HouseBad_16_SyncCell<HouseTypeClass> {
    HouseBad_16_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_BAD,
                c"BadGuy".as_ptr(),
                34,
                c"NOD".as_ptr(),
                0,
                (*COLOR_BAD_11_get_mut()),
                (*COLOR_BRIGHT_BAD_12_get_mut()),
                PlayerColorType_REMAP_LTBLUE,
                REMAP_LTBLUE.as_ptr(),
                ('B' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseBad_16: std::sync::OnceLock<HouseBad_16_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseBad_16_get() -> &'static HouseTypeClass {
    &HouseBad_16.get_or_init(|| unsafe { __static_init_HouseBad_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseBad_16_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseBad_16.get_or_init(|| unsafe { __static_init_HouseBad_16() });
    &mut (*(cell as *const HouseBad_16_SyncCell<HouseTypeClass> as *mut HouseBad_16_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseCivilian_17_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseCivilian_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseCivilian_17_SyncCell<T> {}
unsafe impl<T> Send for HouseCivilian_17_SyncCell<T> {}

unsafe fn __static_init_HouseCivilian_17() -> HouseCivilian_17_SyncCell<HouseTypeClass> {
    HouseCivilian_17_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_NEUTRAL,
                c"Neutral".as_ptr(),
                35,
                c"CIV".as_ptr(),
                0,
                (*COLOR_NEUTRAL_13_get_mut()),
                (*COLOR_BRIGHT_NEUTRAL_14_get_mut()),
                PlayerColorType_REMAP_GOLD,
                REMAP_NONE.as_ptr(),
                ('C' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseCivilian_17: std::sync::OnceLock<HouseCivilian_17_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseCivilian_17_get() -> &'static HouseTypeClass {
    &HouseCivilian_17.get_or_init(|| unsafe { __static_init_HouseCivilian_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseCivilian_17_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseCivilian_17.get_or_init(|| unsafe { __static_init_HouseCivilian_17() });
    &mut (*(cell as *const HouseCivilian_17_SyncCell<HouseTypeClass> as *mut HouseCivilian_17_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseJP_18_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseJP_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseJP_18_SyncCell<T> {}
unsafe impl<T> Send for HouseJP_18_SyncCell<T> {}

unsafe fn __static_init_HouseJP_18() -> HouseJP_18_SyncCell<HouseTypeClass> {
    HouseJP_18_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_JP,
                c"Special".as_ptr(),
                36,
                c"JP".as_ptr(),
                0,
                (*COLOR_NEUTRAL_13_get_mut()),
                (*COLOR_BRIGHT_NEUTRAL_14_get_mut()),
                PlayerColorType_REMAP_GOLD,
                REMAP_NONE.as_ptr(),
                ('J' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseJP_18: std::sync::OnceLock<HouseJP_18_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseJP_18_get() -> &'static HouseTypeClass {
    &HouseJP_18.get_or_init(|| unsafe { __static_init_HouseJP_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseJP_18_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseJP_18.get_or_init(|| unsafe { __static_init_HouseJP_18() });
    &mut (*(cell as *const HouseJP_18_SyncCell<HouseTypeClass> as *mut HouseJP_18_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseMulti1_19_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseMulti1_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseMulti1_19_SyncCell<T> {}
unsafe impl<T> Send for HouseMulti1_19_SyncCell<T> {}

unsafe fn __static_init_HouseMulti1_19() -> HouseMulti1_19_SyncCell<HouseTypeClass> {
    HouseMulti1_19_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI1,
                c"Multi1".as_ptr(),
                35,
                c"MP1".as_ptr(),
                0,
                (*COLOR_NEUTRAL_13_get_mut()),
                (*COLOR_BRIGHT_NEUTRAL_14_get_mut()),
                PlayerColorType_REMAP_LTBLUE,
                REMAP_LTBLUE.as_ptr(),
                ('M' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseMulti1_19: std::sync::OnceLock<HouseMulti1_19_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti1_19_get() -> &'static HouseTypeClass {
    &HouseMulti1_19.get_or_init(|| unsafe { __static_init_HouseMulti1_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti1_19_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseMulti1_19.get_or_init(|| unsafe { __static_init_HouseMulti1_19() });
    &mut (*(cell as *const HouseMulti1_19_SyncCell<HouseTypeClass> as *mut HouseMulti1_19_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseMulti2_20_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseMulti2_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseMulti2_20_SyncCell<T> {}
unsafe impl<T> Send for HouseMulti2_20_SyncCell<T> {}

unsafe fn __static_init_HouseMulti2_20() -> HouseMulti2_20_SyncCell<HouseTypeClass> {
    HouseMulti2_20_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI2,
                c"Multi2".as_ptr(),
                35,
                c"MP2".as_ptr(),
                0,
                (*COLOR_NEUTRAL_13_get_mut()),
                (*COLOR_BRIGHT_NEUTRAL_14_get_mut()),
                PlayerColorType_REMAP_ORANGE,
                REMAP_ORANGE.as_ptr(),
                ('M' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseMulti2_20: std::sync::OnceLock<HouseMulti2_20_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti2_20_get() -> &'static HouseTypeClass {
    &HouseMulti2_20.get_or_init(|| unsafe { __static_init_HouseMulti2_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti2_20_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseMulti2_20.get_or_init(|| unsafe { __static_init_HouseMulti2_20() });
    &mut (*(cell as *const HouseMulti2_20_SyncCell<HouseTypeClass> as *mut HouseMulti2_20_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseMulti3_21_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseMulti3_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseMulti3_21_SyncCell<T> {}
unsafe impl<T> Send for HouseMulti3_21_SyncCell<T> {}

unsafe fn __static_init_HouseMulti3_21() -> HouseMulti3_21_SyncCell<HouseTypeClass> {
    HouseMulti3_21_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI3,
                c"Multi3".as_ptr(),
                35,
                c"MP3".as_ptr(),
                0,
                (*COLOR_NEUTRAL_13_get_mut()),
                (*COLOR_BRIGHT_NEUTRAL_14_get_mut()),
                PlayerColorType_REMAP_GREEN,
                REMAP_GREEN.as_ptr(),
                ('M' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseMulti3_21: std::sync::OnceLock<HouseMulti3_21_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti3_21_get() -> &'static HouseTypeClass {
    &HouseMulti3_21.get_or_init(|| unsafe { __static_init_HouseMulti3_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti3_21_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseMulti3_21.get_or_init(|| unsafe { __static_init_HouseMulti3_21() });
    &mut (*(cell as *const HouseMulti3_21_SyncCell<HouseTypeClass> as *mut HouseMulti3_21_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseMulti4_22_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseMulti4_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseMulti4_22_SyncCell<T> {}
unsafe impl<T> Send for HouseMulti4_22_SyncCell<T> {}

unsafe fn __static_init_HouseMulti4_22() -> HouseMulti4_22_SyncCell<HouseTypeClass> {
    HouseMulti4_22_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI4,
                c"Multi4".as_ptr(),
                35,
                c"MP4".as_ptr(),
                0,
                (*COLOR_NEUTRAL_13_get_mut()),
                (*COLOR_BRIGHT_NEUTRAL_14_get_mut()),
                PlayerColorType_REMAP_BLUE,
                REMAP_BLUE.as_ptr(),
                ('M' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseMulti4_22: std::sync::OnceLock<HouseMulti4_22_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti4_22_get() -> &'static HouseTypeClass {
    &HouseMulti4_22.get_or_init(|| unsafe { __static_init_HouseMulti4_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti4_22_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseMulti4_22.get_or_init(|| unsafe { __static_init_HouseMulti4_22() });
    &mut (*(cell as *const HouseMulti4_22_SyncCell<HouseTypeClass> as *mut HouseMulti4_22_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseMulti5_23_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseMulti5_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseMulti5_23_SyncCell<T> {}
unsafe impl<T> Send for HouseMulti5_23_SyncCell<T> {}

unsafe fn __static_init_HouseMulti5_23() -> HouseMulti5_23_SyncCell<HouseTypeClass> {
    HouseMulti5_23_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI5,
                c"Multi5".as_ptr(),
                35,
                c"MP5".as_ptr(),
                0,
                (*COLOR_NEUTRAL_13_get_mut()),
                (*COLOR_BRIGHT_NEUTRAL_14_get_mut()),
                PlayerColorType_REMAP_GOLD,
                REMAP_GOLD.as_ptr(),
                ('M' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseMulti5_23: std::sync::OnceLock<HouseMulti5_23_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti5_23_get() -> &'static HouseTypeClass {
    &HouseMulti5_23.get_or_init(|| unsafe { __static_init_HouseMulti5_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti5_23_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseMulti5_23.get_or_init(|| unsafe { __static_init_HouseMulti5_23() });
    &mut (*(cell as *const HouseMulti5_23_SyncCell<HouseTypeClass> as *mut HouseMulti5_23_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseMulti6_24_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseMulti6_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseMulti6_24_SyncCell<T> {}
unsafe impl<T> Send for HouseMulti6_24_SyncCell<T> {}

unsafe fn __static_init_HouseMulti6_24() -> HouseMulti6_24_SyncCell<HouseTypeClass> {
    HouseMulti6_24_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI6,
                c"Multi6".as_ptr(),
                35,
                c"MP6".as_ptr(),
                0,
                (*COLOR_NEUTRAL_13_get_mut()),
                (*COLOR_BRIGHT_NEUTRAL_14_get_mut()),
                PlayerColorType_REMAP_RED,
                REMAP_RED.as_ptr(),
                ('M' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseMulti6_24: std::sync::OnceLock<HouseMulti6_24_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti6_24_get() -> &'static HouseTypeClass {
    &HouseMulti6_24.get_or_init(|| unsafe { __static_init_HouseMulti6_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti6_24_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseMulti6_24.get_or_init(|| unsafe { __static_init_HouseMulti6_24() });
    &mut (*(cell as *const HouseMulti6_24_SyncCell<HouseTypeClass> as *mut HouseMulti6_24_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Pointers_7_SyncCell<T>(T);
impl<T> std::ops::Deref for Pointers_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Pointers_7_SyncCell<T> {}
unsafe impl<T> Send for Pointers_7_SyncCell<T> {}

unsafe fn __static_init_Pointers_7() -> Pointers_7_SyncCell<[*const HouseTypeClass; 10]> {
    Pointers_7_SyncCell(unsafe { 
        [
            (&raw const (*HouseGood_15_get_mut())
                as *const HouseTypeClass),
            (&raw const (*HouseBad_16_get_mut())
                as *const HouseTypeClass),
            (&raw const (*HouseCivilian_17_get_mut())
                as *const HouseTypeClass),
            (&raw const (*HouseJP_18_get_mut())
                as *const HouseTypeClass),
            (&raw const (*HouseMulti1_19_get_mut())
                as *const HouseTypeClass),
            (&raw const (*HouseMulti2_20_get_mut())
                as *const HouseTypeClass),
            (&raw const (*HouseMulti3_21_get_mut())
                as *const HouseTypeClass),
            (&raw const (*HouseMulti4_22_get_mut())
                as *const HouseTypeClass),
            (&raw const (*HouseMulti5_23_get_mut())
                as *const HouseTypeClass),
            (&raw const (*HouseMulti6_24_get_mut())
                as *const HouseTypeClass),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Pointers_7: std::sync::OnceLock<Pointers_7_SyncCell<[*const HouseTypeClass; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Pointers_7_get() -> &'static [*const HouseTypeClass; 10] {
    &Pointers_7.get_or_init(|| unsafe { __static_init_Pointers_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Pointers_7_get_mut() -> &'static mut [*const HouseTypeClass; 10] {
    let cell = Pointers_7.get_or_init(|| unsafe { __static_init_Pointers_7() });
    &mut (*(cell as *const Pointers_7_SyncCell<[*const HouseTypeClass; 10]> as *mut Pointers_7_SyncCell<[*const HouseTypeClass; 10]>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *COLOR_GOOD_9_get();
    *COLOR_BRIGHT_GOOD_10_get();
    *COLOR_BAD_11_get();
    *COLOR_BRIGHT_BAD_12_get();
    *COLOR_NEUTRAL_13_get();
    *COLOR_BRIGHT_NEUTRAL_14_get();
    *HouseGood_15_get();
    *HouseBad_16_get();
    *HouseCivilian_17_get();
    *HouseJP_18_get();
    *HouseMulti1_19_get();
    *HouseMulti2_20_get();
    *HouseMulti3_21_get();
    *HouseMulti4_22_get();
    *HouseMulti5_23_get();
    *HouseMulti6_24_get();
    *Pointers_7_get();
}

// ---------------------------------------------------------------------------
// The remap tables the static objects point at, verbatim from the shipped
// `CONST.CPP:294-427` (parsed out of `hdatastub.cpp` so there is one copy of
// the bytes). The static initialisers rebind `RemapTable` onto these.
// ---------------------------------------------------------------------------

/// The shipped `CONST.CPP:294-427` `RemapGold` bytes.
pub static REMAP_GOLD: [u8; 256] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
    16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
    32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47,
    48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63,
    64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79,
    80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95,
    96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111,
    112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127,
    128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143,
    144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159,
    160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175,
    176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191,
    192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207,
    208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223,
    224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239,
    240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255,
];

/// The shipped `CONST.CPP:294-427` `RemapRed` bytes.
pub static REMAP_RED: [u8; 256] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
    16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
    32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47,
    48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63,
    64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79,
    80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95,
    96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111,
    112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127,
    128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143,
    144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159,
    160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175,
    127, 126, 125, 124, 122, 46, 120, 47, 125, 124, 123, 122, 42, 121, 120, 120,
    192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207,
    208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223,
    224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239,
    240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255,
];

/// The shipped `CONST.CPP:294-427` `RemapBlue` bytes.
pub static REMAP_BLUE: [u8; 256] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
    16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
    32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47,
    48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63,
    64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79,
    80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95,
    96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111,
    112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127,
    128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143,
    144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159,
    160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175,
    2, 119, 118, 135, 136, 138, 112, 12, 118, 135, 136, 137, 138, 139, 114, 112,
    192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207,
    208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223,
    224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239,
    240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255,
];

/// The shipped `CONST.CPP:294-427` `RemapOrange` bytes.
pub static REMAP_ORANGE: [u8; 256] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
    16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
    32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47,
    48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63,
    64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79,
    80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95,
    96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111,
    112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127,
    128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143,
    144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159,
    160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175,
    24, 25, 26, 27, 29, 31, 46, 47, 26, 27, 28, 29, 30, 31, 43, 47,
    192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207,
    208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223,
    224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239,
    240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255,
];

/// The shipped `CONST.CPP:294-427` `RemapGreen` bytes.
pub static REMAP_GREEN: [u8; 256] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
    16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
    32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47,
    48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63,
    64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79,
    80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95,
    96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111,
    112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127,
    128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143,
    144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159,
    160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175,
    5, 165, 166, 167, 159, 142, 140, 199, 166, 167, 157, 3, 159, 143, 142, 141,
    192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207,
    208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223,
    224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239,
    240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255,
];

/// The shipped `CONST.CPP:294-427` `RemapLtBlue` bytes.
pub static REMAP_LTBLUE: [u8; 256] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
    16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
    32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47,
    48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63,
    64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79,
    80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95,
    96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111,
    112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127,
    128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143,
    144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159,
    160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175,
    161, 200, 201, 202, 204, 205, 206, 12, 201, 202, 203, 204, 205, 115, 198, 114,
    192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207,
    208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223,
    224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239,
    240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255,
];

/// The shipped `CONST.CPP:294-427` `RemapNone` bytes.
pub static REMAP_NONE: [u8; 256] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
    16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
    32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47,
    48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63,
    64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79,
    80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95,
    96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111,
    112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127,
    128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143,
    144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159,
    160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175,
    176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191,
    192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207,
    208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223,
    224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239,
    240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255,
];
