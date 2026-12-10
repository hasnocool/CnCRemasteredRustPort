use std::ffi::{c_char, c_void};
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub type SmudgeType = c_char;
pub const SmudgeType_SMUDGE_NONE: SmudgeType = -1;
pub const SmudgeType_SMUDGE_CRATER1: SmudgeType = 0;
pub const SmudgeType_SMUDGE_CRATER2: SmudgeType = 1;
pub const SmudgeType_SMUDGE_CRATER3: SmudgeType = 2;
pub const SmudgeType_SMUDGE_CRATER4: SmudgeType = 3;
pub const SmudgeType_SMUDGE_CRATER5: SmudgeType = 4;
pub const SmudgeType_SMUDGE_CRATER6: SmudgeType = 5;
pub const SmudgeType_SMUDGE_SCORCH1: SmudgeType = 6;
pub const SmudgeType_SMUDGE_SCORCH2: SmudgeType = 7;
pub const SmudgeType_SMUDGE_SCORCH3: SmudgeType = 8;
pub const SmudgeType_SMUDGE_SCORCH4: SmudgeType = 9;
pub const SmudgeType_SMUDGE_SCORCH5: SmudgeType = 10;
pub const SmudgeType_SMUDGE_SCORCH6: SmudgeType = 11;
pub const SmudgeType_SMUDGE_BIB1: SmudgeType = 12;
pub const SmudgeType_SMUDGE_BIB2: SmudgeType = 13;
pub const SmudgeType_SMUDGE_BIB3: SmudgeType = 14;
pub const SmudgeType_SMUDGE_COUNT: SmudgeType = 15;
pub const SmudgeType_SMUDGE_FIRST: SmudgeType = 0;
pub unsafe fn operator_inc_0(n: *mut SmudgeType) -> SmudgeType {
    (*n) = ((((*n) as i32) + (1)) as SmudgeType);
    return (*n);
}
pub unsafe fn operator_post_inc_1(n: *mut SmudgeType, mut _a1: i32) -> SmudgeType {
    let mut old: SmudgeType = (*n);
    (*n) = ((((*n) as i32) + (1)) as SmudgeType);
    return old;
}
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
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TheaterDataType {
    pub Name: [c_char; 16],
    pub Root: [c_char; 10],
    pub Suffix: [c_char; 4],
}
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub const WindowNumberType_WINDOW_EDITOR: WindowNumberType = 5;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 7;
pub type anon_4 = u32;
pub const anon_4_SHAPE_WIN_REL: anon_4 = 16;
pub unsafe fn Cell_Coord_6(mut cell: i16) -> u32 {
    return (((((((cell as i32) & (4032)) << (2)) | (128)) << (16)) as u32)
        | (((((((cell as i32) & (63)) << (1)) + (1)) << (7)) & (65535)) as u32));
}
pub unsafe fn _makepath_7(
    mut path: *mut c_char,
    mut _a1: *const c_char,
    mut _a2: *const c_char,
    mut name: *const c_char,
    mut ext: *const c_char,
) {
    (*path.offset((0) as isize)) = ('\0' as c_char);
    (unsafe { cnc_strncat(path, name, (((260) - (1)) as usize)) });
    if (!(ext).is_null()) && ((*ext.offset((0) as isize)) != 0) {
        (unsafe {
            let ___dest: *mut c_char = path;
            let ___n: usize =
                ((260_usize).wrapping_sub(cnc_strlen((path).cast_const()))).wrapping_sub(1_usize);
            cnc_strncat(___dest, ext, ___n)
        });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MixFileClass {}
impl MixFileClass {
    pub unsafe fn Retrieve(mut filename: *const c_char) -> *const c_void {
        let mut hash: u32 = 2166136261_u32;
        'loop_: while ((*filename) != 0) {
            hash ^= (((*filename) as u8) as u32);
            hash = (hash).wrapping_mul((16777619_u32 as u32));
            filename.postfix_inc();
        }
        return ((((hash) | (1_u32)) as usize) as *const c_void);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {}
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
#[derive(Copy, Clone, Default)]
pub struct SmudgeClass {
    pub Type: SmudgeType,
    pub Pos: u32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AbstractTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct(this: *mut Self, mut name: i32, mut ini: *const c_char) {
        (&raw mut (*this).IniName).write([(0 as c_char); 9]);
        (&raw mut (*this).Name).write(0_i32);
        (*this).Name = name;
        (unsafe {
            let ___dest: *mut c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 9]>();
            cnc_strncpy(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[c_char; 9]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as c_char);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ObjectTypeClass {
    // `TYPE.H:232-270`, the flattened `AbstractTypeClass` prefix.

    pub IniName: [c_char; 9],
    pub Name: i32,
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsFlammable: u32,
    pub IsSentient: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
}
impl ObjectTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut is_sentient: bool,
        mut is_flammable: bool,
        mut is_crushable: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut fullname: i32,
        mut name: *const c_char,
        mut armor: ArmorType,
        mut strength: u16,
    ) {
        AbstractTypeClass::construct(this.cast(), fullname, name);

        (&raw mut (*this).IsCrushable).write(0_u32);
        (&raw mut (*this).IsStealthy).write(0_u32);
        (&raw mut (*this).IsSelectable).write(0_u32);
        (&raw mut (*this).IsLegalTarget).write(0_u32);
        (&raw mut (*this).IsInsignificant).write(0_u32);
        (&raw mut (*this).IsImmune).write(0_u32);
        (&raw mut (*this).IsFlammable).write(0_u32);
        (&raw mut (*this).IsSentient).write(0_u32);
        (&raw mut (*this).Armor).write(0_u8);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).RadarIcon).write(std::ptr::null());
        (*this).IsSentient = (is_sentient as u32);
        (*this).IsFlammable = (is_flammable as u32);
        (*this).IsCrushable = (is_crushable as u32);
        (*this).IsStealthy = (is_stealthy as u32);
        (*this).IsSelectable = (is_selectable as u32);
        (*this).IsLegalTarget = (is_legal_target as u32);
        (*this).IsInsignificant = (is_insignificant as u32);
        (*this).IsImmune = (is_immune as u32);
        (*this).Armor = armor;
        (*this).MaxStrength = strength;
        (*this).ImageData = std::ptr::null();
    }
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return (*this).ImageData;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SmudgeTypeClass {
    // `TYPE.H:232-365`, the flattened base prefix.

    pub IniName: [c_char; 9],
    pub Name: i32,
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsFlammable: u32,
    pub IsSentient: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
    pub Type: SmudgeType,
    pub FullName: i32,
    pub Width: i32,
    pub Height: i32,
    pub IsCrater: u32,
    pub IsBib: u32,
}
impl SmudgeTypeClass {
pub unsafe fn construct(
        this: *mut Self,
        mut smudge: SmudgeType,
        mut ininame: *const c_char,
        mut fullname: i32,
        mut width: i32,
        mut height: i32,
        mut isbib: bool,
        mut iscrater: bool,
    ) {
        ObjectTypeClass::construct(
            this.cast(),
            false,
            false,
            false,
            true,
            false,
            false,
            true,
            true,
            fullname,
            ininame,
            ArmorType_ARMOR_NONE,
            0,
        );

        (&raw mut (*this).Type).write((0 as c_char));
        (&raw mut (*this).FullName).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).IsCrater).write(0_u32);
        (&raw mut (*this).IsBib).write(0_u32);
        (*this).IsBib = (isbib as u32);
        (*this).Width = width;
        (*this).Height = height;
        (*this).IsCrater = (iscrater as u32);
        (*this).Type = smudge;
    }
pub unsafe fn As_Reference(mut type_: SmudgeType) -> *const SmudgeTypeClass {
        return &(*(*Pointers_21_get_mut())[(type_) as usize]);
    }
pub unsafe fn From_Name(mut name: *const c_char) -> SmudgeType {
        if !(name).is_null() {
            {
                let mut index: SmudgeType = SmudgeType_SMUDGE_FIRST;
                'loop_: while ((index as i32) < (SmudgeType_SMUDGE_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_37(
                                (*(unsafe { SmudgeTypeClass::As_Reference(index) }))
                                    .IniName
                                    .as_ptr(),
                                name,
                            )
                        }) == (0))
                        {
                            return (index);
                        }
                    }
                    (unsafe {
                        let _n: *mut SmudgeType = &mut index;
                        operator_post_inc_1(_n, 0)
                    });
                }
            }
        }
        return (SmudgeType_SMUDGE_NONE);
    }
pub unsafe fn Occupy_List(this: *const Self, mut _a0: bool) -> *const i16 {
        let mut ptr: *mut i16 = (&mut (*_occupy_38_get_mut())
            [(0) as usize] as *mut i16);
        {
            let mut x: i32 = 0;
            'loop_: while ((x) < ((*this).Width)) {
                'for_body: {
                    {
                        let mut y: i32 = 0;
                        'loop__2: while ((y) < ((*this).Height)) {
                            'for_body_2: {
                                (*ptr.postfix_inc()) = (((x) + ((y) * (64))) as i16);
                            }
                            y.postfix_inc();
                        }
                    }
                }
                x.postfix_inc();
            }
        }
        (*ptr) = 32767_i16;
        return ((*_occupy_38_get_mut()).as_mut_ptr())
            .cast_const();
    }
pub unsafe fn Init(mut theater: TheaterType) {
        if ((theater as i32)
            != ((*LastTheater_3_get_mut()) as i32))
        {
            {
                let mut index: SmudgeType = SmudgeType_SMUDGE_FIRST;
                'loop_: while ((index as i32) < (SmudgeType_SMUDGE_COUNT as i32)) {
                    'for_body: {
                        let smudge: *const SmudgeTypeClass =
                            (unsafe { SmudgeTypeClass::As_Reference(index) });
                        let mut fullname: [c_char; 512] = [(0 as c_char); 512];
                        (unsafe {
                            _makepath_7(
                                fullname.as_mut_ptr(),
                                std::ptr::null(),
                                std::ptr::null(),
                                (*smudge).IniName.as_ptr(),
                                (*Theaters_2_get_mut())
                                    [(theater) as usize]
                                    .Suffix
                                    .as_ptr(),
                            )
                        });
                        (*(&raw const (*smudge).ImageData).cast_mut()) = (unsafe {
                            MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const())
                        });
                    }
                    (unsafe {
                        let _n: *mut SmudgeType = &mut index;
                        operator_post_inc_1(_n, 0)
                    });
                }
            }
        }
    }
pub unsafe fn Create_And_Place(this: *const Self, mut cell: i16, mut _a1: HousesType) -> bool {
        if !({
            let __p: *mut SmudgeClass = Box::leak(Box::new(std::mem::zeroed()));
            SmudgeClass::construct(__p, (*this).Type, (unsafe { Cell_Coord_6(cell) }));
            __p
        })
        .is_null()
        {
            return (true);
        }
        return (false);
    }
pub unsafe fn Create_One_Of(
        this: *const Self,
        mut _a0: *mut SmudgeTypeClass_HouseClass,
    ) -> *mut ObjectClass {
        return ({
            let __p: *mut SmudgeClass = Box::leak(Box::new(std::mem::zeroed()));
            SmudgeClass::construct(__p, (*this).Type, (-1_i32 as u32));
            __p as *mut ObjectClass
        });
    }
pub unsafe fn Draw_It(this: *const Self, mut x: i32, mut y: i32, mut data: i32) {
        let mut ptr: *const c_void = (unsafe { ObjectTypeClass::Get_Image_Data(this.cast()) });
        if !(ptr).is_null() {
            (*IsTheaterShape_5_get_mut()) = true;
            (unsafe {
                CC_Draw_Shape_39(
                    ptr,
                    data,
                    x,
                    y,
                    WindowNumberType_WINDOW_TACTICAL,
                    (anon_4_SHAPE_WIN_REL as i32),
                )
            });
            (*IsTheaterShape_5_get_mut()) = false;
        }
    }
pub unsafe fn One_Time() {}
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Crater1_22_SyncCell<T>(T);
impl<T> std::ops::Deref for Crater1_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Crater1_22_SyncCell<T> {}
unsafe impl<T> Send for Crater1_22_SyncCell<T> {}

unsafe fn __static_init_Crater1_22() -> Crater1_22_SyncCell<SmudgeTypeClass> {
    Crater1_22_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER1,
                c"CR1".as_ptr(),
                70,
                1,
                1,
                false,
                true,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Crater1_22: std::sync::OnceLock<Crater1_22_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Crater1_22_get() -> &'static SmudgeTypeClass {
    &Crater1_22.get_or_init(|| unsafe { __static_init_Crater1_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Crater1_22_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Crater1_22.get_or_init(|| unsafe { __static_init_Crater1_22() });
    &mut (*(cell as *const Crater1_22_SyncCell<SmudgeTypeClass> as *mut Crater1_22_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Crater2_23_SyncCell<T>(T);
impl<T> std::ops::Deref for Crater2_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Crater2_23_SyncCell<T> {}
unsafe impl<T> Send for Crater2_23_SyncCell<T> {}

unsafe fn __static_init_Crater2_23() -> Crater2_23_SyncCell<SmudgeTypeClass> {
    Crater2_23_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER2,
                c"CR2".as_ptr(),
                70,
                1,
                1,
                false,
                true,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Crater2_23: std::sync::OnceLock<Crater2_23_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Crater2_23_get() -> &'static SmudgeTypeClass {
    &Crater2_23.get_or_init(|| unsafe { __static_init_Crater2_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Crater2_23_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Crater2_23.get_or_init(|| unsafe { __static_init_Crater2_23() });
    &mut (*(cell as *const Crater2_23_SyncCell<SmudgeTypeClass> as *mut Crater2_23_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Crater3_24_SyncCell<T>(T);
impl<T> std::ops::Deref for Crater3_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Crater3_24_SyncCell<T> {}
unsafe impl<T> Send for Crater3_24_SyncCell<T> {}

unsafe fn __static_init_Crater3_24() -> Crater3_24_SyncCell<SmudgeTypeClass> {
    Crater3_24_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER3,
                c"CR3".as_ptr(),
                70,
                1,
                1,
                false,
                true,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Crater3_24: std::sync::OnceLock<Crater3_24_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Crater3_24_get() -> &'static SmudgeTypeClass {
    &Crater3_24.get_or_init(|| unsafe { __static_init_Crater3_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Crater3_24_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Crater3_24.get_or_init(|| unsafe { __static_init_Crater3_24() });
    &mut (*(cell as *const Crater3_24_SyncCell<SmudgeTypeClass> as *mut Crater3_24_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Crater4_25_SyncCell<T>(T);
impl<T> std::ops::Deref for Crater4_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Crater4_25_SyncCell<T> {}
unsafe impl<T> Send for Crater4_25_SyncCell<T> {}

unsafe fn __static_init_Crater4_25() -> Crater4_25_SyncCell<SmudgeTypeClass> {
    Crater4_25_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER4,
                c"CR4".as_ptr(),
                70,
                1,
                1,
                false,
                true,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Crater4_25: std::sync::OnceLock<Crater4_25_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Crater4_25_get() -> &'static SmudgeTypeClass {
    &Crater4_25.get_or_init(|| unsafe { __static_init_Crater4_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Crater4_25_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Crater4_25.get_or_init(|| unsafe { __static_init_Crater4_25() });
    &mut (*(cell as *const Crater4_25_SyncCell<SmudgeTypeClass> as *mut Crater4_25_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Crater5_26_SyncCell<T>(T);
impl<T> std::ops::Deref for Crater5_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Crater5_26_SyncCell<T> {}
unsafe impl<T> Send for Crater5_26_SyncCell<T> {}

unsafe fn __static_init_Crater5_26() -> Crater5_26_SyncCell<SmudgeTypeClass> {
    Crater5_26_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER5,
                c"CR5".as_ptr(),
                70,
                1,
                1,
                false,
                true,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Crater5_26: std::sync::OnceLock<Crater5_26_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Crater5_26_get() -> &'static SmudgeTypeClass {
    &Crater5_26.get_or_init(|| unsafe { __static_init_Crater5_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Crater5_26_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Crater5_26.get_or_init(|| unsafe { __static_init_Crater5_26() });
    &mut (*(cell as *const Crater5_26_SyncCell<SmudgeTypeClass> as *mut Crater5_26_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Crater6_27_SyncCell<T>(T);
impl<T> std::ops::Deref for Crater6_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Crater6_27_SyncCell<T> {}
unsafe impl<T> Send for Crater6_27_SyncCell<T> {}

unsafe fn __static_init_Crater6_27() -> Crater6_27_SyncCell<SmudgeTypeClass> {
    Crater6_27_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER6,
                c"CR6".as_ptr(),
                70,
                1,
                1,
                false,
                true,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Crater6_27: std::sync::OnceLock<Crater6_27_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Crater6_27_get() -> &'static SmudgeTypeClass {
    &Crater6_27.get_or_init(|| unsafe { __static_init_Crater6_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Crater6_27_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Crater6_27.get_or_init(|| unsafe { __static_init_Crater6_27() });
    &mut (*(cell as *const Crater6_27_SyncCell<SmudgeTypeClass> as *mut Crater6_27_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scorch1_28_SyncCell<T>(T);
impl<T> std::ops::Deref for Scorch1_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scorch1_28_SyncCell<T> {}
unsafe impl<T> Send for Scorch1_28_SyncCell<T> {}

unsafe fn __static_init_Scorch1_28() -> Scorch1_28_SyncCell<SmudgeTypeClass> {
    Scorch1_28_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH1,
                c"SC1".as_ptr(),
                71,
                1,
                1,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Scorch1_28: std::sync::OnceLock<Scorch1_28_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scorch1_28_get() -> &'static SmudgeTypeClass {
    &Scorch1_28.get_or_init(|| unsafe { __static_init_Scorch1_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scorch1_28_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Scorch1_28.get_or_init(|| unsafe { __static_init_Scorch1_28() });
    &mut (*(cell as *const Scorch1_28_SyncCell<SmudgeTypeClass> as *mut Scorch1_28_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scorch2_29_SyncCell<T>(T);
impl<T> std::ops::Deref for Scorch2_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scorch2_29_SyncCell<T> {}
unsafe impl<T> Send for Scorch2_29_SyncCell<T> {}

unsafe fn __static_init_Scorch2_29() -> Scorch2_29_SyncCell<SmudgeTypeClass> {
    Scorch2_29_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH2,
                c"SC2".as_ptr(),
                71,
                1,
                1,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Scorch2_29: std::sync::OnceLock<Scorch2_29_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scorch2_29_get() -> &'static SmudgeTypeClass {
    &Scorch2_29.get_or_init(|| unsafe { __static_init_Scorch2_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scorch2_29_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Scorch2_29.get_or_init(|| unsafe { __static_init_Scorch2_29() });
    &mut (*(cell as *const Scorch2_29_SyncCell<SmudgeTypeClass> as *mut Scorch2_29_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scorch3_30_SyncCell<T>(T);
impl<T> std::ops::Deref for Scorch3_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scorch3_30_SyncCell<T> {}
unsafe impl<T> Send for Scorch3_30_SyncCell<T> {}

unsafe fn __static_init_Scorch3_30() -> Scorch3_30_SyncCell<SmudgeTypeClass> {
    Scorch3_30_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH3,
                c"SC3".as_ptr(),
                71,
                1,
                1,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Scorch3_30: std::sync::OnceLock<Scorch3_30_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scorch3_30_get() -> &'static SmudgeTypeClass {
    &Scorch3_30.get_or_init(|| unsafe { __static_init_Scorch3_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scorch3_30_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Scorch3_30.get_or_init(|| unsafe { __static_init_Scorch3_30() });
    &mut (*(cell as *const Scorch3_30_SyncCell<SmudgeTypeClass> as *mut Scorch3_30_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scorch4_31_SyncCell<T>(T);
impl<T> std::ops::Deref for Scorch4_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scorch4_31_SyncCell<T> {}
unsafe impl<T> Send for Scorch4_31_SyncCell<T> {}

unsafe fn __static_init_Scorch4_31() -> Scorch4_31_SyncCell<SmudgeTypeClass> {
    Scorch4_31_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH4,
                c"SC4".as_ptr(),
                71,
                1,
                1,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Scorch4_31: std::sync::OnceLock<Scorch4_31_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scorch4_31_get() -> &'static SmudgeTypeClass {
    &Scorch4_31.get_or_init(|| unsafe { __static_init_Scorch4_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scorch4_31_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Scorch4_31.get_or_init(|| unsafe { __static_init_Scorch4_31() });
    &mut (*(cell as *const Scorch4_31_SyncCell<SmudgeTypeClass> as *mut Scorch4_31_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scorch5_32_SyncCell<T>(T);
impl<T> std::ops::Deref for Scorch5_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scorch5_32_SyncCell<T> {}
unsafe impl<T> Send for Scorch5_32_SyncCell<T> {}

unsafe fn __static_init_Scorch5_32() -> Scorch5_32_SyncCell<SmudgeTypeClass> {
    Scorch5_32_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH5,
                c"SC5".as_ptr(),
                71,
                1,
                1,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Scorch5_32: std::sync::OnceLock<Scorch5_32_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scorch5_32_get() -> &'static SmudgeTypeClass {
    &Scorch5_32.get_or_init(|| unsafe { __static_init_Scorch5_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scorch5_32_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Scorch5_32.get_or_init(|| unsafe { __static_init_Scorch5_32() });
    &mut (*(cell as *const Scorch5_32_SyncCell<SmudgeTypeClass> as *mut Scorch5_32_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scorch6_33_SyncCell<T>(T);
impl<T> std::ops::Deref for Scorch6_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scorch6_33_SyncCell<T> {}
unsafe impl<T> Send for Scorch6_33_SyncCell<T> {}

unsafe fn __static_init_Scorch6_33() -> Scorch6_33_SyncCell<SmudgeTypeClass> {
    Scorch6_33_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH6,
                c"SC6".as_ptr(),
                71,
                1,
                1,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Scorch6_33: std::sync::OnceLock<Scorch6_33_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scorch6_33_get() -> &'static SmudgeTypeClass {
    &Scorch6_33.get_or_init(|| unsafe { __static_init_Scorch6_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scorch6_33_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Scorch6_33.get_or_init(|| unsafe { __static_init_Scorch6_33() });
    &mut (*(cell as *const Scorch6_33_SyncCell<SmudgeTypeClass> as *mut Scorch6_33_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bibx1_34_SyncCell<T>(T);
impl<T> std::ops::Deref for Bibx1_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bibx1_34_SyncCell<T> {}
unsafe impl<T> Send for Bibx1_34_SyncCell<T> {}

unsafe fn __static_init_Bibx1_34() -> Bibx1_34_SyncCell<SmudgeTypeClass> {
    Bibx1_34_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_BIB1,
                c"BIB1".as_ptr(),
                228,
                4,
                2,
                true,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Bibx1_34: std::sync::OnceLock<Bibx1_34_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bibx1_34_get() -> &'static SmudgeTypeClass {
    &Bibx1_34.get_or_init(|| unsafe { __static_init_Bibx1_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bibx1_34_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Bibx1_34.get_or_init(|| unsafe { __static_init_Bibx1_34() });
    &mut (*(cell as *const Bibx1_34_SyncCell<SmudgeTypeClass> as *mut Bibx1_34_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bibx2_35_SyncCell<T>(T);
impl<T> std::ops::Deref for Bibx2_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bibx2_35_SyncCell<T> {}
unsafe impl<T> Send for Bibx2_35_SyncCell<T> {}

unsafe fn __static_init_Bibx2_35() -> Bibx2_35_SyncCell<SmudgeTypeClass> {
    Bibx2_35_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_BIB2,
                c"BIB2".as_ptr(),
                228,
                3,
                2,
                true,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Bibx2_35: std::sync::OnceLock<Bibx2_35_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bibx2_35_get() -> &'static SmudgeTypeClass {
    &Bibx2_35.get_or_init(|| unsafe { __static_init_Bibx2_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bibx2_35_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Bibx2_35.get_or_init(|| unsafe { __static_init_Bibx2_35() });
    &mut (*(cell as *const Bibx2_35_SyncCell<SmudgeTypeClass> as *mut Bibx2_35_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bibx3_36_SyncCell<T>(T);
impl<T> std::ops::Deref for Bibx3_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bibx3_36_SyncCell<T> {}
unsafe impl<T> Send for Bibx3_36_SyncCell<T> {}

unsafe fn __static_init_Bibx3_36() -> Bibx3_36_SyncCell<SmudgeTypeClass> {
    Bibx3_36_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_BIB3,
                c"BIB3".as_ptr(),
                228,
                2,
                2,
                true,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Bibx3_36: std::sync::OnceLock<Bibx3_36_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bibx3_36_get() -> &'static SmudgeTypeClass {
    &Bibx3_36.get_or_init(|| unsafe { __static_init_Bibx3_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bibx3_36_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Bibx3_36.get_or_init(|| unsafe { __static_init_Bibx3_36() });
    &mut (*(cell as *const Bibx3_36_SyncCell<SmudgeTypeClass> as *mut Bibx3_36_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Pointers_21_SyncCell<T>(T);
impl<T> std::ops::Deref for Pointers_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Pointers_21_SyncCell<T> {}
unsafe impl<T> Send for Pointers_21_SyncCell<T> {}

unsafe fn __static_init_Pointers_21() -> Pointers_21_SyncCell<[*const SmudgeTypeClass; 15]> {
    Pointers_21_SyncCell(unsafe { 
        [
            (&raw const (*Crater1_22_get_mut())
                as *const SmudgeTypeClass),
            (&raw const (*Crater2_23_get_mut())
                as *const SmudgeTypeClass),
            (&raw const (*Crater3_24_get_mut())
                as *const SmudgeTypeClass),
            (&raw const (*Crater4_25_get_mut())
                as *const SmudgeTypeClass),
            (&raw const (*Crater5_26_get_mut())
                as *const SmudgeTypeClass),
            (&raw const (*Crater6_27_get_mut())
                as *const SmudgeTypeClass),
            (&raw const (*Scorch1_28_get_mut())
                as *const SmudgeTypeClass),
            (&raw const (*Scorch2_29_get_mut())
                as *const SmudgeTypeClass),
            (&raw const (*Scorch3_30_get_mut())
                as *const SmudgeTypeClass),
            (&raw const (*Scorch4_31_get_mut())
                as *const SmudgeTypeClass),
            (&raw const (*Scorch5_32_get_mut())
                as *const SmudgeTypeClass),
            (&raw const (*Scorch6_33_get_mut())
                as *const SmudgeTypeClass),
            (&raw const (*Bibx1_34_get_mut())
                as *const SmudgeTypeClass),
            (&raw const (*Bibx2_35_get_mut())
                as *const SmudgeTypeClass),
            ((&raw const (*Bibx3_36_get_mut())
                as *const SmudgeTypeClass) as *const SmudgeTypeClass),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Pointers_21: std::sync::OnceLock<Pointers_21_SyncCell<[*const SmudgeTypeClass; 15]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Pointers_21_get() -> &'static [*const SmudgeTypeClass; 15] {
    &Pointers_21.get_or_init(|| unsafe { __static_init_Pointers_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Pointers_21_get_mut() -> &'static mut [*const SmudgeTypeClass; 15] {
    let cell = Pointers_21.get_or_init(|| unsafe { __static_init_Pointers_21() });
    &mut (*(cell as *const Pointers_21_SyncCell<[*const SmudgeTypeClass; 15]> as *mut Pointers_21_SyncCell<[*const SmudgeTypeClass; 15]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _occupy_38_SyncCell<T>(T);
impl<T> std::ops::Deref for _occupy_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _occupy_38_SyncCell<T> {}
unsafe impl<T> Send for _occupy_38_SyncCell<T> {}

unsafe fn __static_init__occupy_38() -> _occupy_38_SyncCell<[i16; 16]> {
    _occupy_38_SyncCell(unsafe {  [0_i16; 16] 
    })
}

/// The static, initialised exactly once.
pub static _occupy_38: std::sync::OnceLock<_occupy_38_SyncCell<[i16; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _occupy_38_get() -> &'static [i16; 16] {
    &_occupy_38.get_or_init(|| unsafe { __static_init__occupy_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _occupy_38_get_mut() -> &'static mut [i16; 16] {
    let cell = _occupy_38.get_or_init(|| unsafe { __static_init__occupy_38() });
    &mut (*(cell as *const _occupy_38_SyncCell<[i16; 16]> as *mut _occupy_38_SyncCell<[i16; 16]>)).0
}

impl SmudgeClass {
    pub unsafe fn construct(this: *mut Self, mut type_: SmudgeType, mut pos: u32) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Pos).write(pos);
        let mut index: i32 = (*SdataCreateCalls_17_get_mut());
        if ((index) < (32)) {
            (*SdataCreateType_18_get_mut())
                [(index) as usize] = (type_ as i32);
            (*SdataCreateCoord_19_get_mut())
                [(index) as usize] = (pos as u32);
        }
        (*SdataCreateCalls_17_get_mut()).postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theaters_2_SyncCell<T>(T);
impl<T> std::ops::Deref for Theaters_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theaters_2_SyncCell<T> {}
unsafe impl<T> Send for Theaters_2_SyncCell<T> {}

unsafe fn __static_init_Theaters_2() -> Theaters_2_SyncCell<[TheaterDataType; 4]> {
    Theaters_2_SyncCell(unsafe { 
        [
            TheaterDataType {
                Name: std::mem::transmute(*b"DESERT\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"DESERT\0\0\0\0"),
                Suffix: std::mem::transmute(*b"DES\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"JUNGLE\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"JUNGLE\0\0\0\0"),
                Suffix: std::mem::transmute(*b"JUN\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"TEMPERATE\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"TEMPERAT\0\0"),
                Suffix: std::mem::transmute(*b"TEM\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"WINTER\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"WINTER\0\0\0\0"),
                Suffix: std::mem::transmute(*b"WIN\0"),
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Theaters_2: std::sync::OnceLock<Theaters_2_SyncCell<[TheaterDataType; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theaters_2_get() -> &'static [TheaterDataType; 4] {
    &Theaters_2.get_or_init(|| unsafe { __static_init_Theaters_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theaters_2_get_mut() -> &'static mut [TheaterDataType; 4] {
    let cell = Theaters_2.get_or_init(|| unsafe { __static_init_Theaters_2() });
    &mut (*(cell as *const Theaters_2_SyncCell<[TheaterDataType; 4]> as *mut Theaters_2_SyncCell<[TheaterDataType; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastTheater_3_SyncCell<T>(T);
impl<T> std::ops::Deref for LastTheater_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastTheater_3_SyncCell<T> {}
unsafe impl<T> Send for LastTheater_3_SyncCell<T> {}

unsafe fn __static_init_LastTheater_3() -> LastTheater_3_SyncCell<TheaterType> {
    LastTheater_3_SyncCell(unsafe {  TheaterType_THEATER_NONE 
    })
}

/// The static, initialised exactly once.
pub static LastTheater_3: std::sync::OnceLock<LastTheater_3_SyncCell<TheaterType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_3_get() -> &'static TheaterType {
    &LastTheater_3.get_or_init(|| unsafe { __static_init_LastTheater_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_3_get_mut() -> &'static mut TheaterType {
    let cell = LastTheater_3.get_or_init(|| unsafe { __static_init_LastTheater_3() });
    &mut (*(cell as *const LastTheater_3_SyncCell<TheaterType> as *mut LastTheater_3_SyncCell<TheaterType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsTheaterShape_5_SyncCell<T>(T);
impl<T> std::ops::Deref for IsTheaterShape_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsTheaterShape_5_SyncCell<T> {}
unsafe impl<T> Send for IsTheaterShape_5_SyncCell<T> {}

unsafe fn __static_init_IsTheaterShape_5() -> IsTheaterShape_5_SyncCell<bool> {
    IsTheaterShape_5_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static IsTheaterShape_5: std::sync::OnceLock<IsTheaterShape_5_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_5_get() -> &'static bool {
    &IsTheaterShape_5.get_or_init(|| unsafe { __static_init_IsTheaterShape_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_5_get_mut() -> &'static mut bool {
    let cell = IsTheaterShape_5.get_or_init(|| unsafe { __static_init_IsTheaterShape_5() });
    &mut (*(cell as *const IsTheaterShape_5_SyncCell<bool> as *mut IsTheaterShape_5_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SdataDrawCalls_9_SyncCell<T>(T);
impl<T> std::ops::Deref for SdataDrawCalls_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SdataDrawCalls_9_SyncCell<T> {}
unsafe impl<T> Send for SdataDrawCalls_9_SyncCell<T> {}

unsafe fn __static_init_SdataDrawCalls_9() -> SdataDrawCalls_9_SyncCell<i32> {
    SdataDrawCalls_9_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static SdataDrawCalls_9: std::sync::OnceLock<SdataDrawCalls_9_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawCalls_9_get() -> &'static i32 {
    &SdataDrawCalls_9.get_or_init(|| unsafe { __static_init_SdataDrawCalls_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawCalls_9_get_mut() -> &'static mut i32 {
    let cell = SdataDrawCalls_9.get_or_init(|| unsafe { __static_init_SdataDrawCalls_9() });
    &mut (*(cell as *const SdataDrawCalls_9_SyncCell<i32> as *mut SdataDrawCalls_9_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SdataDrawShape_10_SyncCell<T>(T);
impl<T> std::ops::Deref for SdataDrawShape_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SdataDrawShape_10_SyncCell<T> {}
unsafe impl<T> Send for SdataDrawShape_10_SyncCell<T> {}

unsafe fn __static_init_SdataDrawShape_10() -> SdataDrawShape_10_SyncCell<[i32; 32]> {
    SdataDrawShape_10_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static SdataDrawShape_10: std::sync::OnceLock<SdataDrawShape_10_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawShape_10_get() -> &'static [i32; 32] {
    &SdataDrawShape_10.get_or_init(|| unsafe { __static_init_SdataDrawShape_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawShape_10_get_mut() -> &'static mut [i32; 32] {
    let cell = SdataDrawShape_10.get_or_init(|| unsafe { __static_init_SdataDrawShape_10() });
    &mut (*(cell as *const SdataDrawShape_10_SyncCell<[i32; 32]> as *mut SdataDrawShape_10_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SdataDrawNum_11_SyncCell<T>(T);
impl<T> std::ops::Deref for SdataDrawNum_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SdataDrawNum_11_SyncCell<T> {}
unsafe impl<T> Send for SdataDrawNum_11_SyncCell<T> {}

unsafe fn __static_init_SdataDrawNum_11() -> SdataDrawNum_11_SyncCell<[i32; 32]> {
    SdataDrawNum_11_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static SdataDrawNum_11: std::sync::OnceLock<SdataDrawNum_11_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawNum_11_get() -> &'static [i32; 32] {
    &SdataDrawNum_11.get_or_init(|| unsafe { __static_init_SdataDrawNum_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawNum_11_get_mut() -> &'static mut [i32; 32] {
    let cell = SdataDrawNum_11.get_or_init(|| unsafe { __static_init_SdataDrawNum_11() });
    &mut (*(cell as *const SdataDrawNum_11_SyncCell<[i32; 32]> as *mut SdataDrawNum_11_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SdataDrawX_12_SyncCell<T>(T);
impl<T> std::ops::Deref for SdataDrawX_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SdataDrawX_12_SyncCell<T> {}
unsafe impl<T> Send for SdataDrawX_12_SyncCell<T> {}

unsafe fn __static_init_SdataDrawX_12() -> SdataDrawX_12_SyncCell<[i32; 32]> {
    SdataDrawX_12_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static SdataDrawX_12: std::sync::OnceLock<SdataDrawX_12_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawX_12_get() -> &'static [i32; 32] {
    &SdataDrawX_12.get_or_init(|| unsafe { __static_init_SdataDrawX_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawX_12_get_mut() -> &'static mut [i32; 32] {
    let cell = SdataDrawX_12.get_or_init(|| unsafe { __static_init_SdataDrawX_12() });
    &mut (*(cell as *const SdataDrawX_12_SyncCell<[i32; 32]> as *mut SdataDrawX_12_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SdataDrawY_13_SyncCell<T>(T);
impl<T> std::ops::Deref for SdataDrawY_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SdataDrawY_13_SyncCell<T> {}
unsafe impl<T> Send for SdataDrawY_13_SyncCell<T> {}

unsafe fn __static_init_SdataDrawY_13() -> SdataDrawY_13_SyncCell<[i32; 32]> {
    SdataDrawY_13_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static SdataDrawY_13: std::sync::OnceLock<SdataDrawY_13_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawY_13_get() -> &'static [i32; 32] {
    &SdataDrawY_13.get_or_init(|| unsafe { __static_init_SdataDrawY_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawY_13_get_mut() -> &'static mut [i32; 32] {
    let cell = SdataDrawY_13.get_or_init(|| unsafe { __static_init_SdataDrawY_13() });
    &mut (*(cell as *const SdataDrawY_13_SyncCell<[i32; 32]> as *mut SdataDrawY_13_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SdataDrawWindow_14_SyncCell<T>(T);
impl<T> std::ops::Deref for SdataDrawWindow_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SdataDrawWindow_14_SyncCell<T> {}
unsafe impl<T> Send for SdataDrawWindow_14_SyncCell<T> {}

unsafe fn __static_init_SdataDrawWindow_14() -> SdataDrawWindow_14_SyncCell<[i32; 32]> {
    SdataDrawWindow_14_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static SdataDrawWindow_14: std::sync::OnceLock<SdataDrawWindow_14_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawWindow_14_get() -> &'static [i32; 32] {
    &SdataDrawWindow_14.get_or_init(|| unsafe { __static_init_SdataDrawWindow_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawWindow_14_get_mut() -> &'static mut [i32; 32] {
    let cell = SdataDrawWindow_14.get_or_init(|| unsafe { __static_init_SdataDrawWindow_14() });
    &mut (*(cell as *const SdataDrawWindow_14_SyncCell<[i32; 32]> as *mut SdataDrawWindow_14_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SdataDrawFlags_15_SyncCell<T>(T);
impl<T> std::ops::Deref for SdataDrawFlags_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SdataDrawFlags_15_SyncCell<T> {}
unsafe impl<T> Send for SdataDrawFlags_15_SyncCell<T> {}

unsafe fn __static_init_SdataDrawFlags_15() -> SdataDrawFlags_15_SyncCell<[i32; 32]> {
    SdataDrawFlags_15_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static SdataDrawFlags_15: std::sync::OnceLock<SdataDrawFlags_15_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawFlags_15_get() -> &'static [i32; 32] {
    &SdataDrawFlags_15.get_or_init(|| unsafe { __static_init_SdataDrawFlags_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawFlags_15_get_mut() -> &'static mut [i32; 32] {
    let cell = SdataDrawFlags_15.get_or_init(|| unsafe { __static_init_SdataDrawFlags_15() });
    &mut (*(cell as *const SdataDrawFlags_15_SyncCell<[i32; 32]> as *mut SdataDrawFlags_15_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SdataDrawTheater_16_SyncCell<T>(T);
impl<T> std::ops::Deref for SdataDrawTheater_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SdataDrawTheater_16_SyncCell<T> {}
unsafe impl<T> Send for SdataDrawTheater_16_SyncCell<T> {}

unsafe fn __static_init_SdataDrawTheater_16() -> SdataDrawTheater_16_SyncCell<[i32; 32]> {
    SdataDrawTheater_16_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static SdataDrawTheater_16: std::sync::OnceLock<SdataDrawTheater_16_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawTheater_16_get() -> &'static [i32; 32] {
    &SdataDrawTheater_16.get_or_init(|| unsafe { __static_init_SdataDrawTheater_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawTheater_16_get_mut() -> &'static mut [i32; 32] {
    let cell = SdataDrawTheater_16.get_or_init(|| unsafe { __static_init_SdataDrawTheater_16() });
    &mut (*(cell as *const SdataDrawTheater_16_SyncCell<[i32; 32]> as *mut SdataDrawTheater_16_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SdataCreateCalls_17_SyncCell<T>(T);
impl<T> std::ops::Deref for SdataCreateCalls_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SdataCreateCalls_17_SyncCell<T> {}
unsafe impl<T> Send for SdataCreateCalls_17_SyncCell<T> {}

unsafe fn __static_init_SdataCreateCalls_17() -> SdataCreateCalls_17_SyncCell<i32> {
    SdataCreateCalls_17_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static SdataCreateCalls_17: std::sync::OnceLock<SdataCreateCalls_17_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SdataCreateCalls_17_get() -> &'static i32 {
    &SdataCreateCalls_17.get_or_init(|| unsafe { __static_init_SdataCreateCalls_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SdataCreateCalls_17_get_mut() -> &'static mut i32 {
    let cell = SdataCreateCalls_17.get_or_init(|| unsafe { __static_init_SdataCreateCalls_17() });
    &mut (*(cell as *const SdataCreateCalls_17_SyncCell<i32> as *mut SdataCreateCalls_17_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SdataCreateType_18_SyncCell<T>(T);
impl<T> std::ops::Deref for SdataCreateType_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SdataCreateType_18_SyncCell<T> {}
unsafe impl<T> Send for SdataCreateType_18_SyncCell<T> {}

unsafe fn __static_init_SdataCreateType_18() -> SdataCreateType_18_SyncCell<[i32; 32]> {
    SdataCreateType_18_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static SdataCreateType_18: std::sync::OnceLock<SdataCreateType_18_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SdataCreateType_18_get() -> &'static [i32; 32] {
    &SdataCreateType_18.get_or_init(|| unsafe { __static_init_SdataCreateType_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SdataCreateType_18_get_mut() -> &'static mut [i32; 32] {
    let cell = SdataCreateType_18.get_or_init(|| unsafe { __static_init_SdataCreateType_18() });
    &mut (*(cell as *const SdataCreateType_18_SyncCell<[i32; 32]> as *mut SdataCreateType_18_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SdataCreateCoord_19_SyncCell<T>(T);
impl<T> std::ops::Deref for SdataCreateCoord_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SdataCreateCoord_19_SyncCell<T> {}
unsafe impl<T> Send for SdataCreateCoord_19_SyncCell<T> {}

unsafe fn __static_init_SdataCreateCoord_19() -> SdataCreateCoord_19_SyncCell<[u32; 32]> {
    SdataCreateCoord_19_SyncCell(unsafe {  [0_u32; 32] 
    })
}

/// The static, initialised exactly once.
pub static SdataCreateCoord_19: std::sync::OnceLock<SdataCreateCoord_19_SyncCell<[u32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SdataCreateCoord_19_get() -> &'static [u32; 32] {
    &SdataCreateCoord_19.get_or_init(|| unsafe { __static_init_SdataCreateCoord_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SdataCreateCoord_19_get_mut() -> &'static mut [u32; 32] {
    let cell = SdataCreateCoord_19.get_or_init(|| unsafe { __static_init_SdataCreateCoord_19() });
    &mut (*(cell as *const SdataCreateCoord_19_SyncCell<[u32; 32]> as *mut SdataCreateCoord_19_SyncCell<[u32; 32]>)).0
}
pub unsafe fn CC_Draw_Shape_39(
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
) {
    let mut index: i32 = (*SdataDrawCalls_9_get_mut());
    if ((index) < (32)) {
        (*SdataDrawShape_10_get_mut())[(index) as usize] =
            ((shapefile as usize) as i32);
        (*SdataDrawNum_11_get_mut())[(index) as usize] =
            shapenum;
        (*SdataDrawX_12_get_mut())[(index) as usize] = x;
        (*SdataDrawY_13_get_mut())[(index) as usize] = y;
        (*SdataDrawWindow_14_get_mut())[(index) as usize] =
            (window as i32);
        (*SdataDrawFlags_15_get_mut())[(index) as usize] =
            flags;
        (*SdataDrawTheater_16_get_mut())[(index) as usize] =
            if (*IsTheaterShape_5_get_mut()) {
                1
            } else {
                0
            };
    }
    (*SdataDrawCalls_9_get_mut()).postfix_inc();
}
pub unsafe fn stricmp_37(mut a: *const c_char, mut b: *const c_char) -> i32 {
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
#[derive(Clone, Copy, Default)]
pub struct SmudgeTypeClass_HouseClass;
pub unsafe fn __cpp2rust_init_globals() {
    *Crater1_22_get();
    *Crater2_23_get();
    *Crater3_24_get();
    *Crater4_25_get();
    *Crater5_26_get();
    *Crater6_27_get();
    *Scorch1_28_get();
    *Scorch2_29_get();
    *Scorch3_30_get();
    *Scorch4_31_get();
    *Scorch5_32_get();
    *Scorch6_33_get();
    *Bibx1_34_get();
    *Bibx2_35_get();
    *Bibx3_36_get();
    *Pointers_21_get();
    *Theaters_2_get();
    *LastTheater_3_get();
    *IsTheaterShape_5_get();
    *SdataDrawCalls_9_get();
    *SdataDrawShape_10_get();
    *SdataDrawNum_11_get();
    *SdataDrawX_12_get();
    *SdataDrawY_13_get();
    *SdataDrawWindow_14_get();
    *SdataDrawFlags_15_get();
    *SdataDrawTheater_16_get();
    *SdataCreateCalls_17_get();
    *SdataCreateType_18_get();
    *SdataCreateCoord_19_get();
}
