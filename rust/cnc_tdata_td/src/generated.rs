use std::ffi::{c_char, c_void};
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub type TerrainType = c_char;
pub const TerrainType_TERRAIN_NONE: TerrainType = -1;
pub const TerrainType_TERRAIN_TREE1: TerrainType = 0;
pub const TerrainType_TERRAIN_TREE2: TerrainType = 1;
pub const TerrainType_TERRAIN_TREE3: TerrainType = 2;
pub const TerrainType_TERRAIN_TREE4: TerrainType = 3;
pub const TerrainType_TERRAIN_TREE5: TerrainType = 4;
pub const TerrainType_TERRAIN_TREE6: TerrainType = 5;
pub const TerrainType_TERRAIN_TREE7: TerrainType = 6;
pub const TerrainType_TERRAIN_TREE8: TerrainType = 7;
pub const TerrainType_TERRAIN_TREE9: TerrainType = 8;
pub const TerrainType_TERRAIN_TREE10: TerrainType = 9;
pub const TerrainType_TERRAIN_TREE11: TerrainType = 10;
pub const TerrainType_TERRAIN_TREE12: TerrainType = 11;
pub const TerrainType_TERRAIN_TREE13: TerrainType = 12;
pub const TerrainType_TERRAIN_TREE14: TerrainType = 13;
pub const TerrainType_TERRAIN_TREE15: TerrainType = 14;
pub const TerrainType_TERRAIN_TREE16: TerrainType = 15;
pub const TerrainType_TERRAIN_TREE17: TerrainType = 16;
pub const TerrainType_TERRAIN_TREE18: TerrainType = 17;
pub const TerrainType_TERRAIN_BLOSSOMTREE1: TerrainType = 18;
pub const TerrainType_TERRAIN_BLOSSOMTREE2: TerrainType = 19;
pub const TerrainType_TERRAIN_CLUMP1: TerrainType = 20;
pub const TerrainType_TERRAIN_CLUMP2: TerrainType = 21;
pub const TerrainType_TERRAIN_CLUMP3: TerrainType = 22;
pub const TerrainType_TERRAIN_CLUMP4: TerrainType = 23;
pub const TerrainType_TERRAIN_CLUMP5: TerrainType = 24;
pub const TerrainType_TERRAIN_ROCK1: TerrainType = 25;
pub const TerrainType_TERRAIN_ROCK2: TerrainType = 26;
pub const TerrainType_TERRAIN_ROCK3: TerrainType = 27;
pub const TerrainType_TERRAIN_ROCK4: TerrainType = 28;
pub const TerrainType_TERRAIN_ROCK5: TerrainType = 29;
pub const TerrainType_TERRAIN_ROCK6: TerrainType = 30;
pub const TerrainType_TERRAIN_ROCK7: TerrainType = 31;
pub const TerrainType_TERRAIN_COUNT: TerrainType = 32;
pub const TerrainType_TERRAIN_FIRST: TerrainType = 0;
pub unsafe fn operator_inc_0(n: *mut TerrainType) -> TerrainType {
    (*n) = ((((*n) as i32) + (1)) as TerrainType);
    return (*n);
}
pub unsafe fn operator_post_inc_1(n: *mut TerrainType, mut _a1: i32) -> TerrainType {
    let mut old: TerrainType = (*n);
    (*n) = ((((*n) as i32) + (1)) as TerrainType);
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
pub unsafe fn _makepath_5(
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
pub struct TerrainClass {
    pub Type: TerrainType,
    pub Cell: i16,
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
pub struct TerrainTypeClass {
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
    pub Type: TerrainType,
    pub IsDestroyable: u32,
    pub IsTransformable: u32,
    pub IsTiberiumSpawn: u32,
    pub FullName: i16,
    pub CenterBase: u32,
    pub Theater: u8,
    Occupy: *const i16,
    Overlap: *const i16,
}
impl TerrainTypeClass {
pub unsafe fn construct(
        this: *mut Self,
        mut terrain: TerrainType,
        mut theater: i32,
        mut centerbase: u32,
        mut is_spawn: bool,
        mut is_destroyable: bool,
        mut is_transformable: bool,
        mut is_flammable: bool,
        mut is_crushable: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut ininame: *const c_char,
        mut fullname: i32,
        mut strength: u16,
        mut armor: ArmorType,
        mut occupy: *const i16,
        mut overlap: *const i16,
    ) {
        ObjectTypeClass::construct(
            this.cast(),
            true,
            is_flammable,
            is_crushable,
            true,
            is_selectable,
            is_legal_target,
            is_insignificant,
            is_immune,
            fullname,
            ininame,
            armor,
            strength,
        );

        (&raw mut (*this).Type).write((0 as c_char));
        (&raw mut (*this).IsDestroyable).write(0_u32);
        (&raw mut (*this).IsTransformable).write(0_u32);
        (&raw mut (*this).IsTiberiumSpawn).write(0_u32);
        (&raw mut (*this).FullName).write(0_i16);
        (&raw mut (*this).CenterBase).write(0_u32);
        (&raw mut (*this).Theater).write(0_u8);
        (&raw mut (*this).Occupy).write(std::ptr::null());
        (&raw mut (*this).Overlap).write(std::ptr::null());
        (*this).CenterBase = centerbase;
        (*this).IsTiberiumSpawn = (is_spawn as u32);
        (*this).IsDestroyable = (is_destroyable as u32);
        (*this).IsTransformable = (is_transformable as u32);
        (*this).Theater = (theater as u8);
        (*this).Type = terrain;
        (*this).Occupy = occupy;
        (*this).Overlap = overlap;
    }
pub unsafe fn As_Reference(mut type_: TerrainType) -> *const TerrainTypeClass {
        return &(*(*Pointers_16_get_mut())[(type_) as usize]);
    }
pub unsafe fn One_Time() {}
pub unsafe fn Coord_Fixup(this: *const Self, mut coord: u32) -> u32 {
        return (((coord as i64) & (4278255360_i64)) as u32);
    }
pub unsafe fn Init(mut theater: TheaterType) {
        if ((theater as i32)
            != ((*LastTheater_3_get_mut()) as i32))
        {
            {
                let mut index: TerrainType = TerrainType_TERRAIN_FIRST;
                'loop_: while ((index as i32) < (TerrainType_TERRAIN_COUNT as i32)) {
                    'for_body: {
                        let terrain: *const TerrainTypeClass =
                            (unsafe { TerrainTypeClass::As_Reference(index) });
                        let mut fullname: [c_char; 512] = [(0 as c_char); 512];
                        (*(&raw const (*terrain).ImageData).cast_mut()) = std::ptr::null();
                        if ((((*terrain).Theater as i32) & ((1) << (theater as i32))) != 0) {
                            (unsafe {
                                _makepath_5(
                                    fullname.as_mut_ptr(),
                                    std::ptr::null(),
                                    std::ptr::null(),
                                    (*terrain).IniName.as_ptr(),
                                    (*Theaters_2_get_mut())
                                        [(theater) as usize]
                                        .Suffix
                                        .as_ptr(),
                                )
                            });
                            (*(&raw const (*terrain).ImageData).cast_mut()) = (unsafe {
                                MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const())
                            });
                            (*IsTheaterShape_4_get_mut()) =
                                true;
                            if !((*terrain).RadarIcon).is_null() {
                                {
                                    let mut __p = ((*terrain).RadarIcon as *mut c_char);
                                    if !__p.is_null() {
                                        ::std::mem::drop(Box::from_raw(
                                            ::std::slice::from_raw_parts_mut(
                                                __p,
                                                cnc_malloc_usable_size(
                                                    __p as *mut c_void,
                                                ) / ::std::mem::size_of::<c_char>(),
                                            ),
                                        ))
                                    }
                                };
                            }
                            (*(&raw const (*terrain).RadarIcon).cast_mut()) = (unsafe {
                                Get_Radar_Icon_74(
                                    (unsafe {
                                        ObjectTypeClass::Get_Image_Data((&raw const (*terrain)).cast())
                                    }),
                                    0,
                                    1,
                                    3,
                                )
                            });
                            (*IsTheaterShape_4_get_mut()) =
                                false;
                        }
                    }
                    (unsafe {
                        let _n: *mut TerrainType = &mut index;
                        operator_post_inc_1(_n, 0)
                    });
                }
            }
        }
    }
pub unsafe fn From_Name(mut name: *const c_char) -> TerrainType {
        let mut index: TerrainType = (0 as c_char);
        if !(name).is_null() {
            index = TerrainType_TERRAIN_FIRST;
            'loop_: while ((index as i32) < (TerrainType_TERRAIN_COUNT as i32)) {
                'for_body: {
                    if ((unsafe {
                        stricmp_75(
                            name,
                            (*(*Pointers_16_get_mut())
                                [(index) as usize])
                                .IniName
                                .as_ptr(),
                        )
                    }) == (0))
                    {
                        return (index);
                    }
                }
                (unsafe {
                    let _n: *mut TerrainType = &mut index;
                    operator_post_inc_1(_n, 0)
                });
            }
        }
        return (TerrainType_TERRAIN_NONE);
    }
pub unsafe fn Create_And_Place(this: *const Self, mut cell: i16, mut _a1: HousesType) -> bool {
        if !({
            let mut __p: *mut TerrainClass = Box::leak(Box::new(std::mem::zeroed()));
            TerrainClass::construct(__p, (*this).Type, cell);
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
        mut _a0: *mut TerrainTypeClass_HouseClass,
    ) -> *mut ObjectClass {
        return ({
            let mut __p: *mut TerrainClass = Box::leak(Box::new(std::mem::zeroed()));
            TerrainClass::construct(__p, (*this).Type, (-1_i32 as i16));
            __p as *mut ObjectClass
        });
    }
pub unsafe fn Occupy_List(this: *const Self, mut _a0: bool) -> *const i16 {
        if !((*this).Occupy).is_null() {
            return ((*this).Occupy);
        };
        return (&(*_simple_76_get_mut())[(0) as usize]
            as *const i16);
    }
pub unsafe fn Overlap_List(this: *const Self) -> *const i16 {
        if !((*this).Overlap).is_null() {
            return ((*this).Overlap);
        };
        return (&(*_simple_77_get_mut())[(0) as usize]
            as *const i16);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List1_17_SyncCell<T>(T);
impl<T> std::ops::Deref for _List1_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List1_17_SyncCell<T> {}
unsafe impl<T> Send for _List1_17_SyncCell<T> {}

unsafe fn __static_init__List1_17() -> _List1_17_SyncCell<[i16; 2]> {
    _List1_17_SyncCell(unsafe {  [0_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List1_17: std::sync::OnceLock<_List1_17_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List1_17_get() -> &'static [i16; 2] {
    &_List1_17.get_or_init(|| unsafe { __static_init__List1_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List1_17_get_mut() -> &'static mut [i16; 2] {
    let cell = _List1_17.get_or_init(|| unsafe { __static_init__List1_17() });
    &mut (*(cell as *const _List1_17_SyncCell<[i16; 2]> as *mut _List1_17_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List000010_18_SyncCell<T>(T);
impl<T> std::ops::Deref for _List000010_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List000010_18_SyncCell<T> {}
unsafe impl<T> Send for _List000010_18_SyncCell<T> {}

unsafe fn __static_init__List000010_18() -> _List000010_18_SyncCell<[i16; 2]> {
    _List000010_18_SyncCell(unsafe {  [(((64) + (1)) as i16), 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List000010_18: std::sync::OnceLock<_List000010_18_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List000010_18_get() -> &'static [i16; 2] {
    &_List000010_18.get_or_init(|| unsafe { __static_init__List000010_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List000010_18_get_mut() -> &'static mut [i16; 2] {
    let cell = _List000010_18.get_or_init(|| unsafe { __static_init__List000010_18() });
    &mut (*(cell as *const _List000010_18_SyncCell<[i16; 2]> as *mut _List000010_18_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List000011101000_19_SyncCell<T>(T);
impl<T> std::ops::Deref for _List000011101000_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List000011101000_19_SyncCell<T> {}
unsafe impl<T> Send for _List000011101000_19_SyncCell<T> {}

unsafe fn __static_init__List000011101000_19() -> _List000011101000_19_SyncCell<[i16; 5]> {
    _List000011101000_19_SyncCell(unsafe { 
        [
            64_i16,
            (((64) + (1)) as i16),
            (((64) + (2)) as i16),
            (((64) * (2)) as i16),
            32767_i16,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _List000011101000_19: std::sync::OnceLock<_List000011101000_19_SyncCell<[i16; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List000011101000_19_get() -> &'static [i16; 5] {
    &_List000011101000_19.get_or_init(|| unsafe { __static_init__List000011101000_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List000011101000_19_get_mut() -> &'static mut [i16; 5] {
    let cell = _List000011101000_19.get_or_init(|| unsafe { __static_init__List000011101000_19() });
    &mut (*(cell as *const _List000011101000_19_SyncCell<[i16; 5]> as *mut _List000011101000_19_SyncCell<[i16; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List00001_20_SyncCell<T>(T);
impl<T> std::ops::Deref for _List00001_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List00001_20_SyncCell<T> {}
unsafe impl<T> Send for _List00001_20_SyncCell<T> {}

unsafe fn __static_init__List00001_20() -> _List00001_20_SyncCell<[i16; 2]> {
    _List00001_20_SyncCell(unsafe {  [4_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List00001_20: std::sync::OnceLock<_List00001_20_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List00001_20_get() -> &'static [i16; 2] {
    &_List00001_20.get_or_init(|| unsafe { __static_init__List00001_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List00001_20_get_mut() -> &'static mut [i16; 2] {
    let cell = _List00001_20.get_or_init(|| unsafe { __static_init__List00001_20() });
    &mut (*(cell as *const _List00001_20_SyncCell<[i16; 2]> as *mut _List00001_20_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List000110_21_SyncCell<T>(T);
impl<T> std::ops::Deref for _List000110_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List000110_21_SyncCell<T> {}
unsafe impl<T> Send for _List000110_21_SyncCell<T> {}

unsafe fn __static_init__List000110_21() -> _List000110_21_SyncCell<[i16; 3]> {
    _List000110_21_SyncCell(unsafe {  [64_i16, (((64) + (1)) as i16), 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List000110_21: std::sync::OnceLock<_List000110_21_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List000110_21_get() -> &'static [i16; 3] {
    &_List000110_21.get_or_init(|| unsafe { __static_init__List000110_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List000110_21_get_mut() -> &'static mut [i16; 3] {
    let cell = _List000110_21.get_or_init(|| unsafe { __static_init__List000110_21() });
    &mut (*(cell as *const _List000110_21_SyncCell<[i16; 3]> as *mut _List000110_21_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List000111_22_SyncCell<T>(T);
impl<T> std::ops::Deref for _List000111_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List000111_22_SyncCell<T> {}
unsafe impl<T> Send for _List000111_22_SyncCell<T> {}

unsafe fn __static_init__List000111_22() -> _List000111_22_SyncCell<[i16; 4]> {
    _List000111_22_SyncCell(unsafe { 
        [
            64_i16,
            (((64) + (1)) as i16),
            (((64) + (2)) as i16),
            32767_i16,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _List000111_22: std::sync::OnceLock<_List000111_22_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List000111_22_get() -> &'static [i16; 4] {
    &_List000111_22.get_or_init(|| unsafe { __static_init__List000111_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List000111_22_get_mut() -> &'static mut [i16; 4] {
    let cell = _List000111_22.get_or_init(|| unsafe { __static_init__List000111_22() });
    &mut (*(cell as *const _List000111_22_SyncCell<[i16; 4]> as *mut _List000111_22_SyncCell<[i16; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List001011100110_23_SyncCell<T>(T);
impl<T> std::ops::Deref for _List001011100110_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List001011100110_23_SyncCell<T> {}
unsafe impl<T> Send for _List001011100110_23_SyncCell<T> {}

unsafe fn __static_init__List001011100110_23() -> _List001011100110_23_SyncCell<[i16; 7]> {
    _List001011100110_23_SyncCell(unsafe { 
        [
            2_i16,
            64_i16,
            (((64) + (1)) as i16),
            (((64) + (2)) as i16),
            ((((64) * (2)) + (1)) as i16),
            ((((64) * (2)) + (2)) as i16),
            32767_i16,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _List001011100110_23: std::sync::OnceLock<_List001011100110_23_SyncCell<[i16; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List001011100110_23_get() -> &'static [i16; 7] {
    &_List001011100110_23.get_or_init(|| unsafe { __static_init__List001011100110_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List001011100110_23_get_mut() -> &'static mut [i16; 7] {
    let cell = _List001011100110_23.get_or_init(|| unsafe { __static_init__List001011100110_23() });
    &mut (*(cell as *const _List001011100110_23_SyncCell<[i16; 7]> as *mut _List001011100110_23_SyncCell<[i16; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List0010_24_SyncCell<T>(T);
impl<T> std::ops::Deref for _List0010_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List0010_24_SyncCell<T> {}
unsafe impl<T> Send for _List0010_24_SyncCell<T> {}

unsafe fn __static_init__List0010_24() -> _List0010_24_SyncCell<[i16; 2]> {
    _List0010_24_SyncCell(unsafe {  [64_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List0010_24: std::sync::OnceLock<_List0010_24_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List0010_24_get() -> &'static [i16; 2] {
    &_List0010_24.get_or_init(|| unsafe { __static_init__List0010_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List0010_24_get_mut() -> &'static mut [i16; 2] {
    let cell = _List0010_24.get_or_init(|| unsafe { __static_init__List0010_24() });
    &mut (*(cell as *const _List0010_24_SyncCell<[i16; 2]> as *mut _List0010_24_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List0011_25_SyncCell<T>(T);
impl<T> std::ops::Deref for _List0011_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List0011_25_SyncCell<T> {}
unsafe impl<T> Send for _List0011_25_SyncCell<T> {}

unsafe fn __static_init__List0011_25() -> _List0011_25_SyncCell<[i16; 3]> {
    _List0011_25_SyncCell(unsafe {  [64_i16, (((64) + (1)) as i16), 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List0011_25: std::sync::OnceLock<_List0011_25_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List0011_25_get() -> &'static [i16; 3] {
    &_List0011_25.get_or_init(|| unsafe { __static_init__List0011_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List0011_25_get_mut() -> &'static mut [i16; 3] {
    let cell = _List0011_25.get_or_init(|| unsafe { __static_init__List0011_25() });
    &mut (*(cell as *const _List0011_25_SyncCell<[i16; 3]> as *mut _List0011_25_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List001_26_SyncCell<T>(T);
impl<T> std::ops::Deref for _List001_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List001_26_SyncCell<T> {}
unsafe impl<T> Send for _List001_26_SyncCell<T> {}

unsafe fn __static_init__List001_26() -> _List001_26_SyncCell<[i16; 2]> {
    _List001_26_SyncCell(unsafe {  [2_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List001_26: std::sync::OnceLock<_List001_26_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List001_26_get() -> &'static [i16; 2] {
    &_List001_26.get_or_init(|| unsafe { __static_init__List001_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List001_26_get_mut() -> &'static mut [i16; 2] {
    let cell = _List001_26.get_or_init(|| unsafe { __static_init__List001_26() });
    &mut (*(cell as *const _List001_26_SyncCell<[i16; 2]> as *mut _List001_26_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List010110_27_SyncCell<T>(T);
impl<T> std::ops::Deref for _List010110_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List010110_27_SyncCell<T> {}
unsafe impl<T> Send for _List010110_27_SyncCell<T> {}

unsafe fn __static_init__List010110_27() -> _List010110_27_SyncCell<[i16; 4]> {
    _List010110_27_SyncCell(unsafe {  [1_i16, 64_i16, (((64) + (1)) as i16), 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List010110_27: std::sync::OnceLock<_List010110_27_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List010110_27_get() -> &'static [i16; 4] {
    &_List010110_27.get_or_init(|| unsafe { __static_init__List010110_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List010110_27_get_mut() -> &'static mut [i16; 4] {
    let cell = _List010110_27.get_or_init(|| unsafe { __static_init__List010110_27() });
    &mut (*(cell as *const _List010110_27_SyncCell<[i16; 4]> as *mut _List010110_27_SyncCell<[i16; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List01_28_SyncCell<T>(T);
impl<T> std::ops::Deref for _List01_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List01_28_SyncCell<T> {}
unsafe impl<T> Send for _List01_28_SyncCell<T> {}

unsafe fn __static_init__List01_28() -> _List01_28_SyncCell<[i16; 2]> {
    _List01_28_SyncCell(unsafe {  [1_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List01_28: std::sync::OnceLock<_List01_28_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List01_28_get() -> &'static [i16; 2] {
    &_List01_28.get_or_init(|| unsafe { __static_init__List01_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List01_28_get_mut() -> &'static mut [i16; 2] {
    let cell = _List01_28.get_or_init(|| unsafe { __static_init__List01_28() });
    &mut (*(cell as *const _List01_28_SyncCell<[i16; 2]> as *mut _List01_28_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List1001_29_SyncCell<T>(T);
impl<T> std::ops::Deref for _List1001_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List1001_29_SyncCell<T> {}
unsafe impl<T> Send for _List1001_29_SyncCell<T> {}

unsafe fn __static_init__List1001_29() -> _List1001_29_SyncCell<[i16; 3]> {
    _List1001_29_SyncCell(unsafe {  [0_i16, (((64) + (1)) as i16), 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List1001_29: std::sync::OnceLock<_List1001_29_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List1001_29_get() -> &'static [i16; 3] {
    &_List1001_29.get_or_init(|| unsafe { __static_init__List1001_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List1001_29_get_mut() -> &'static mut [i16; 3] {
    let cell = _List1001_29.get_or_init(|| unsafe { __static_init__List1001_29() });
    &mut (*(cell as *const _List1001_29_SyncCell<[i16; 3]> as *mut _List1001_29_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List101001_30_SyncCell<T>(T);
impl<T> std::ops::Deref for _List101001_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List101001_30_SyncCell<T> {}
unsafe impl<T> Send for _List101001_30_SyncCell<T> {}

unsafe fn __static_init__List101001_30() -> _List101001_30_SyncCell<[i16; 4]> {
    _List101001_30_SyncCell(unsafe {  [0_i16, 2_i16, (((64) + (2)) as i16), 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List101001_30: std::sync::OnceLock<_List101001_30_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List101001_30_get() -> &'static [i16; 4] {
    &_List101001_30.get_or_init(|| unsafe { __static_init__List101001_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List101001_30_get_mut() -> &'static mut [i16; 4] {
    let cell = _List101001_30.get_or_init(|| unsafe { __static_init__List101001_30() });
    &mut (*(cell as *const _List101001_30_SyncCell<[i16; 4]> as *mut _List101001_30_SyncCell<[i16; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List10_31_SyncCell<T>(T);
impl<T> std::ops::Deref for _List10_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List10_31_SyncCell<T> {}
unsafe impl<T> Send for _List10_31_SyncCell<T> {}

unsafe fn __static_init__List10_31() -> _List10_31_SyncCell<[i16; 2]> {
    _List10_31_SyncCell(unsafe {  [0_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List10_31: std::sync::OnceLock<_List10_31_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List10_31_get() -> &'static [i16; 2] {
    &_List10_31.get_or_init(|| unsafe { __static_init__List10_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List10_31_get_mut() -> &'static mut [i16; 2] {
    let cell = _List10_31.get_or_init(|| unsafe { __static_init__List10_31() });
    &mut (*(cell as *const _List10_31_SyncCell<[i16; 2]> as *mut _List10_31_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List110000011001_32_SyncCell<T>(T);
impl<T> std::ops::Deref for _List110000011001_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List110000011001_32_SyncCell<T> {}
unsafe impl<T> Send for _List110000011001_32_SyncCell<T> {}

unsafe fn __static_init__List110000011001_32() -> _List110000011001_32_SyncCell<[i16; 6]> {
    _List110000011001_32_SyncCell(unsafe { 
        [
            0_i16,
            1_i16,
            (((64) + (3)) as i16),
            (((64) * (2)) as i16),
            ((((64) * (2)) + (3)) as i16),
            32767_i16,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _List110000011001_32: std::sync::OnceLock<_List110000011001_32_SyncCell<[i16; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List110000011001_32_get() -> &'static [i16; 6] {
    &_List110000011001_32.get_or_init(|| unsafe { __static_init__List110000011001_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List110000011001_32_get_mut() -> &'static mut [i16; 6] {
    let cell = _List110000011001_32.get_or_init(|| unsafe { __static_init__List110000011001_32() });
    &mut (*(cell as *const _List110000011001_32_SyncCell<[i16; 6]> as *mut _List110000011001_32_SyncCell<[i16; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List110000_33_SyncCell<T>(T);
impl<T> std::ops::Deref for _List110000_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List110000_33_SyncCell<T> {}
unsafe impl<T> Send for _List110000_33_SyncCell<T> {}

unsafe fn __static_init__List110000_33() -> _List110000_33_SyncCell<[i16; 3]> {
    _List110000_33_SyncCell(unsafe {  [0_i16, 1_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List110000_33: std::sync::OnceLock<_List110000_33_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List110000_33_get() -> &'static [i16; 3] {
    &_List110000_33.get_or_init(|| unsafe { __static_init__List110000_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List110000_33_get_mut() -> &'static mut [i16; 3] {
    let cell = _List110000_33.get_or_init(|| unsafe { __static_init__List110000_33() });
    &mut (*(cell as *const _List110000_33_SyncCell<[i16; 3]> as *mut _List110000_33_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List110001_34_SyncCell<T>(T);
impl<T> std::ops::Deref for _List110001_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List110001_34_SyncCell<T> {}
unsafe impl<T> Send for _List110001_34_SyncCell<T> {}

unsafe fn __static_init__List110001_34() -> _List110001_34_SyncCell<[i16; 4]> {
    _List110001_34_SyncCell(unsafe {  [0_i16, 1_i16, (((64) + (2)) as i16), 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List110001_34: std::sync::OnceLock<_List110001_34_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List110001_34_get() -> &'static [i16; 4] {
    &_List110001_34.get_or_init(|| unsafe { __static_init__List110001_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List110001_34_get_mut() -> &'static mut [i16; 4] {
    let cell = _List110001_34.get_or_init(|| unsafe { __static_init__List110001_34() });
    &mut (*(cell as *const _List110001_34_SyncCell<[i16; 4]> as *mut _List110001_34_SyncCell<[i16; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List1100_35_SyncCell<T>(T);
impl<T> std::ops::Deref for _List1100_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List1100_35_SyncCell<T> {}
unsafe impl<T> Send for _List1100_35_SyncCell<T> {}

unsafe fn __static_init__List1100_35() -> _List1100_35_SyncCell<[i16; 3]> {
    _List1100_35_SyncCell(unsafe {  [0_i16, 1_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List1100_35: std::sync::OnceLock<_List1100_35_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List1100_35_get() -> &'static [i16; 3] {
    &_List1100_35.get_or_init(|| unsafe { __static_init__List1100_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List1100_35_get_mut() -> &'static mut [i16; 3] {
    let cell = _List1100_35.get_or_init(|| unsafe { __static_init__List1100_35() });
    &mut (*(cell as *const _List1100_35_SyncCell<[i16; 3]> as *mut _List1100_35_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List110110_36_SyncCell<T>(T);
impl<T> std::ops::Deref for _List110110_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List110110_36_SyncCell<T> {}
unsafe impl<T> Send for _List110110_36_SyncCell<T> {}

unsafe fn __static_init__List110110_36() -> _List110110_36_SyncCell<[i16; 5]> {
    _List110110_36_SyncCell(unsafe { 
        [0_i16, 1_i16, 64_i16, (((64) + (1)) as i16), 32767_i16]
    
    })
}

/// The static, initialised exactly once.
pub static _List110110_36: std::sync::OnceLock<_List110110_36_SyncCell<[i16; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List110110_36_get() -> &'static [i16; 5] {
    &_List110110_36.get_or_init(|| unsafe { __static_init__List110110_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List110110_36_get_mut() -> &'static mut [i16; 5] {
    let cell = _List110110_36.get_or_init(|| unsafe { __static_init__List110110_36() });
    &mut (*(cell as *const _List110110_36_SyncCell<[i16; 5]> as *mut _List110110_36_SyncCell<[i16; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List1101_37_SyncCell<T>(T);
impl<T> std::ops::Deref for _List1101_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List1101_37_SyncCell<T> {}
unsafe impl<T> Send for _List1101_37_SyncCell<T> {}

unsafe fn __static_init__List1101_37() -> _List1101_37_SyncCell<[i16; 4]> {
    _List1101_37_SyncCell(unsafe {  [0_i16, 1_i16, (((64) + (1)) as i16), 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List1101_37: std::sync::OnceLock<_List1101_37_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List1101_37_get() -> &'static [i16; 4] {
    &_List1101_37.get_or_init(|| unsafe { __static_init__List1101_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List1101_37_get_mut() -> &'static mut [i16; 4] {
    let cell = _List1101_37.get_or_init(|| unsafe { __static_init__List1101_37() });
    &mut (*(cell as *const _List1101_37_SyncCell<[i16; 4]> as *mut _List1101_37_SyncCell<[i16; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List111000010110_38_SyncCell<T>(T);
impl<T> std::ops::Deref for _List111000010110_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List111000010110_38_SyncCell<T> {}
unsafe impl<T> Send for _List111000010110_38_SyncCell<T> {}

unsafe fn __static_init__List111000010110_38() -> _List111000010110_38_SyncCell<[i16; 7]> {
    _List111000010110_38_SyncCell(unsafe { 
        [
            0_i16,
            1_i16,
            2_i16,
            (((64) + (3)) as i16),
            ((((64) * (2)) + (1)) as i16),
            ((((64) * (2)) + (2)) as i16),
            32767_i16,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _List111000010110_38: std::sync::OnceLock<_List111000010110_38_SyncCell<[i16; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List111000010110_38_get() -> &'static [i16; 7] {
    &_List111000010110_38.get_or_init(|| unsafe { __static_init__List111000010110_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List111000010110_38_get_mut() -> &'static mut [i16; 7] {
    let cell = _List111000010110_38.get_or_init(|| unsafe { __static_init__List111000010110_38() });
    &mut (*(cell as *const _List111000010110_38_SyncCell<[i16; 7]> as *mut _List111000010110_38_SyncCell<[i16; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List111001_39_SyncCell<T>(T);
impl<T> std::ops::Deref for _List111001_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List111001_39_SyncCell<T> {}
unsafe impl<T> Send for _List111001_39_SyncCell<T> {}

unsafe fn __static_init__List111001_39() -> _List111001_39_SyncCell<[i16; 5]> {
    _List111001_39_SyncCell(unsafe {  [0_i16, 1_i16, 2_i16, (((64) + (2)) as i16), 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List111001_39: std::sync::OnceLock<_List111001_39_SyncCell<[i16; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List111001_39_get() -> &'static [i16; 5] {
    &_List111001_39.get_or_init(|| unsafe { __static_init__List111001_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List111001_39_get_mut() -> &'static mut [i16; 5] {
    let cell = _List111001_39.get_or_init(|| unsafe { __static_init__List111001_39() });
    &mut (*(cell as *const _List111001_39_SyncCell<[i16; 5]> as *mut _List111001_39_SyncCell<[i16; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List111101_40_SyncCell<T>(T);
impl<T> std::ops::Deref for _List111101_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List111101_40_SyncCell<T> {}
unsafe impl<T> Send for _List111101_40_SyncCell<T> {}

unsafe fn __static_init__List111101_40() -> _List111101_40_SyncCell<[i16; 6]> {
    _List111101_40_SyncCell(unsafe { 
        [
            0_i16,
            1_i16,
            2_i16,
            64_i16,
            (((64) + (2)) as i16),
            32767_i16,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _List111101_40: std::sync::OnceLock<_List111101_40_SyncCell<[i16; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List111101_40_get() -> &'static [i16; 6] {
    &_List111101_40.get_or_init(|| unsafe { __static_init__List111101_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List111101_40_get_mut() -> &'static mut [i16; 6] {
    let cell = _List111101_40.get_or_init(|| unsafe { __static_init__List111101_40() });
    &mut (*(cell as *const _List111101_40_SyncCell<[i16; 6]> as *mut _List111101_40_SyncCell<[i16; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List11110_41_SyncCell<T>(T);
impl<T> std::ops::Deref for _List11110_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List11110_41_SyncCell<T> {}
unsafe impl<T> Send for _List11110_41_SyncCell<T> {}

unsafe fn __static_init__List11110_41() -> _List11110_41_SyncCell<[i16; 5]> {
    _List11110_41_SyncCell(unsafe {  [0_i16, 1_i16, 2_i16, 3_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List11110_41: std::sync::OnceLock<_List11110_41_SyncCell<[i16; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List11110_41_get() -> &'static [i16; 5] {
    &_List11110_41.get_or_init(|| unsafe { __static_init__List11110_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List11110_41_get_mut() -> &'static mut [i16; 5] {
    let cell = _List11110_41.get_or_init(|| unsafe { __static_init__List11110_41() });
    &mut (*(cell as *const _List11110_41_SyncCell<[i16; 5]> as *mut _List11110_41_SyncCell<[i16; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree1Class_42_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree1Class_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree1Class_42_SyncCell<T> {}
unsafe impl<T> Send for Tree1Class_42_SyncCell<T> {}

unsafe fn __static_init_Tree1Class_42() -> Tree1Class_42_SyncCell<TerrainTypeClass> {
    Tree1Class_42_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE1,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((11) * (256)) / (24)) + ((((41) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T01".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List0010_24_get_mut()).as_ptr(),
                (*_List1001_29_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree1Class_42: std::sync::OnceLock<Tree1Class_42_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree1Class_42_get() -> &'static TerrainTypeClass {
    &Tree1Class_42.get_or_init(|| unsafe { __static_init_Tree1Class_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree1Class_42_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree1Class_42.get_or_init(|| unsafe { __static_init_Tree1Class_42() });
    &mut (*(cell as *const Tree1Class_42_SyncCell<TerrainTypeClass> as *mut Tree1Class_42_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree2Class_43_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree2Class_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree2Class_43_SyncCell<T> {}
unsafe impl<T> Send for Tree2Class_43_SyncCell<T> {}

unsafe fn __static_init_Tree2Class_43() -> Tree2Class_43_SyncCell<TerrainTypeClass> {
    Tree2Class_43_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE2,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((11) * (256)) / (24)) + ((((44) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T02".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List0010_24_get_mut()).as_ptr(),
                (*_List1001_29_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree2Class_43: std::sync::OnceLock<Tree2Class_43_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree2Class_43_get() -> &'static TerrainTypeClass {
    &Tree2Class_43.get_or_init(|| unsafe { __static_init_Tree2Class_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree2Class_43_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree2Class_43.get_or_init(|| unsafe { __static_init_Tree2Class_43() });
    &mut (*(cell as *const Tree2Class_43_SyncCell<TerrainTypeClass> as *mut Tree2Class_43_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree3Class_44_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree3Class_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree3Class_44_SyncCell<T> {}
unsafe impl<T> Send for Tree3Class_44_SyncCell<T> {}

unsafe fn __static_init_Tree3Class_44() -> Tree3Class_44_SyncCell<TerrainTypeClass> {
    Tree3Class_44_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE3,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((12) * (256)) / (24)) + ((((45) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T03".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List0010_24_get_mut()).as_ptr(),
                (*_List1001_29_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree3Class_44: std::sync::OnceLock<Tree3Class_44_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree3Class_44_get() -> &'static TerrainTypeClass {
    &Tree3Class_44.get_or_init(|| unsafe { __static_init_Tree3Class_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree3Class_44_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree3Class_44.get_or_init(|| unsafe { __static_init_Tree3Class_44() });
    &mut (*(cell as *const Tree3Class_44_SyncCell<TerrainTypeClass> as *mut Tree3Class_44_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree4Class_45_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree4Class_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree4Class_45_SyncCell<T> {}
unsafe impl<T> Send for Tree4Class_45_SyncCell<T> {}

unsafe fn __static_init_Tree4Class_45() -> Tree4Class_45_SyncCell<TerrainTypeClass> {
    Tree4Class_45_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE4,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                ((((((8) * (256)) / (24)) + ((((9) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T04".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List1_17_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree4Class_45: std::sync::OnceLock<Tree4Class_45_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree4Class_45_get() -> &'static TerrainTypeClass {
    &Tree4Class_45.get_or_init(|| unsafe { __static_init_Tree4Class_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree4Class_45_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree4Class_45.get_or_init(|| unsafe { __static_init_Tree4Class_45() });
    &mut (*(cell as *const Tree4Class_45_SyncCell<TerrainTypeClass> as *mut Tree4Class_45_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree5Class_46_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree5Class_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree5Class_46_SyncCell<T> {}
unsafe impl<T> Send for Tree5Class_46_SyncCell<T> {}

unsafe fn __static_init_Tree5Class_46() -> Tree5Class_46_SyncCell<TerrainTypeClass> {
    Tree5Class_46_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE5,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((15) * (256)) / (24)) + ((((41) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T05".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List0010_24_get_mut()).as_ptr(),
                (*_List1001_29_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree5Class_46: std::sync::OnceLock<Tree5Class_46_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree5Class_46_get() -> &'static TerrainTypeClass {
    &Tree5Class_46.get_or_init(|| unsafe { __static_init_Tree5Class_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree5Class_46_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree5Class_46.get_or_init(|| unsafe { __static_init_Tree5Class_46() });
    &mut (*(cell as *const Tree5Class_46_SyncCell<TerrainTypeClass> as *mut Tree5Class_46_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree6Class_47_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree6Class_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree6Class_47_SyncCell<T> {}
unsafe impl<T> Send for Tree6Class_47_SyncCell<T> {}

unsafe fn __static_init_Tree6Class_47() -> Tree6Class_47_SyncCell<TerrainTypeClass> {
    Tree6Class_47_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE6,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((16) * (256)) / (24)) + ((((37) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T06".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List0010_24_get_mut()).as_ptr(),
                (*_List1001_29_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree6Class_47: std::sync::OnceLock<Tree6Class_47_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree6Class_47_get() -> &'static TerrainTypeClass {
    &Tree6Class_47.get_or_init(|| unsafe { __static_init_Tree6Class_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree6Class_47_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree6Class_47.get_or_init(|| unsafe { __static_init_Tree6Class_47() });
    &mut (*(cell as *const Tree6Class_47_SyncCell<TerrainTypeClass> as *mut Tree6Class_47_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree7Class_48_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree7Class_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree7Class_48_SyncCell<T> {}
unsafe impl<T> Send for Tree7Class_48_SyncCell<T> {}

unsafe fn __static_init_Tree7Class_48() -> Tree7Class_48_SyncCell<TerrainTypeClass> {
    Tree7Class_48_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE7,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((15) * (256)) / (24)) + ((((41) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T07".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List0010_24_get_mut()).as_ptr(),
                (*_List1001_29_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree7Class_48: std::sync::OnceLock<Tree7Class_48_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree7Class_48_get() -> &'static TerrainTypeClass {
    &Tree7Class_48.get_or_init(|| unsafe { __static_init_Tree7Class_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree7Class_48_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree7Class_48.get_or_init(|| unsafe { __static_init_Tree7Class_48() });
    &mut (*(cell as *const Tree7Class_48_SyncCell<TerrainTypeClass> as *mut Tree7Class_48_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree8Class_49_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree8Class_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree8Class_49_SyncCell<T> {}
unsafe impl<T> Send for Tree8Class_49_SyncCell<T> {}

unsafe fn __static_init_Tree8Class_49() -> Tree8Class_49_SyncCell<TerrainTypeClass> {
    Tree8Class_49_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE8,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32)))
                    | ((1) << (TheaterType_THEATER_DESERT as i32))),
                ((((((14) * (256)) / (24)) + ((((22) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T08".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List10_31_get_mut()).as_ptr(),
                (*_List01_28_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree8Class_49: std::sync::OnceLock<Tree8Class_49_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree8Class_49_get() -> &'static TerrainTypeClass {
    &Tree8Class_49.get_or_init(|| unsafe { __static_init_Tree8Class_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree8Class_49_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree8Class_49.get_or_init(|| unsafe { __static_init_Tree8Class_49() });
    &mut (*(cell as *const Tree8Class_49_SyncCell<TerrainTypeClass> as *mut Tree8Class_49_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree9Class_50_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree9Class_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree9Class_50_SyncCell<T> {}
unsafe impl<T> Send for Tree9Class_50_SyncCell<T> {}

unsafe fn __static_init_Tree9Class_50() -> Tree9Class_50_SyncCell<TerrainTypeClass> {
    Tree9Class_50_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE9,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                ((((((11) * (256)) / (24)) + ((((22) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T09".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List10_31_get_mut()).as_ptr(),
                (*_List01_28_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree9Class_50: std::sync::OnceLock<Tree9Class_50_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree9Class_50_get() -> &'static TerrainTypeClass {
    &Tree9Class_50.get_or_init(|| unsafe { __static_init_Tree9Class_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree9Class_50_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree9Class_50.get_or_init(|| unsafe { __static_init_Tree9Class_50() });
    &mut (*(cell as *const Tree9Class_50_SyncCell<TerrainTypeClass> as *mut Tree9Class_50_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree10Class_51_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree10Class_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree10Class_51_SyncCell<T> {}
unsafe impl<T> Send for Tree10Class_51_SyncCell<T> {}

unsafe fn __static_init_Tree10Class_51() -> Tree10Class_51_SyncCell<TerrainTypeClass> {
    Tree10Class_51_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE10,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((25) * (256)) / (24)) + ((((43) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T10".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List0011_25_get_mut()).as_ptr(),
                (*_List1100_35_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree10Class_51: std::sync::OnceLock<Tree10Class_51_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree10Class_51_get() -> &'static TerrainTypeClass {
    &Tree10Class_51.get_or_init(|| unsafe { __static_init_Tree10Class_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree10Class_51_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree10Class_51.get_or_init(|| unsafe { __static_init_Tree10Class_51() });
    &mut (*(cell as *const Tree10Class_51_SyncCell<TerrainTypeClass> as *mut Tree10Class_51_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree11Class_52_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree11Class_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree11Class_52_SyncCell<T> {}
unsafe impl<T> Send for Tree11Class_52_SyncCell<T> {}

unsafe fn __static_init_Tree11Class_52() -> Tree11Class_52_SyncCell<TerrainTypeClass> {
    Tree11Class_52_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE11,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((23) * (256)) / (24)) + ((((44) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T11".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List0011_25_get_mut()).as_ptr(),
                (*_List1100_35_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree11Class_52: std::sync::OnceLock<Tree11Class_52_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree11Class_52_get() -> &'static TerrainTypeClass {
    &Tree11Class_52.get_or_init(|| unsafe { __static_init_Tree11Class_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree11Class_52_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree11Class_52.get_or_init(|| unsafe { __static_init_Tree11Class_52() });
    &mut (*(cell as *const Tree11Class_52_SyncCell<TerrainTypeClass> as *mut Tree11Class_52_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree12Class_53_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree12Class_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree12Class_53_SyncCell<T> {}
unsafe impl<T> Send for Tree12Class_53_SyncCell<T> {}

unsafe fn __static_init_Tree12Class_53() -> Tree12Class_53_SyncCell<TerrainTypeClass> {
    Tree12Class_53_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE12,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((14) * (256)) / (24)) + ((((36) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T12".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List0010_24_get_mut()).as_ptr(),
                (*_List1001_29_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree12Class_53: std::sync::OnceLock<Tree12Class_53_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree12Class_53_get() -> &'static TerrainTypeClass {
    &Tree12Class_53.get_or_init(|| unsafe { __static_init_Tree12Class_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree12Class_53_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree12Class_53.get_or_init(|| unsafe { __static_init_Tree12Class_53() });
    &mut (*(cell as *const Tree12Class_53_SyncCell<TerrainTypeClass> as *mut Tree12Class_53_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree13Class_54_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree13Class_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree13Class_54_SyncCell<T> {}
unsafe impl<T> Send for Tree13Class_54_SyncCell<T> {}

unsafe fn __static_init_Tree13Class_54() -> Tree13Class_54_SyncCell<TerrainTypeClass> {
    Tree13Class_54_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE13,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((19) * (256)) / (24)) + ((((40) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T13".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List0010_24_get_mut()).as_ptr(),
                (*_List1101_37_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree13Class_54: std::sync::OnceLock<Tree13Class_54_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree13Class_54_get() -> &'static TerrainTypeClass {
    &Tree13Class_54.get_or_init(|| unsafe { __static_init_Tree13Class_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree13Class_54_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree13Class_54.get_or_init(|| unsafe { __static_init_Tree13Class_54() });
    &mut (*(cell as *const Tree13Class_54_SyncCell<TerrainTypeClass> as *mut Tree13Class_54_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree14Class_55_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree14Class_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree14Class_55_SyncCell<T> {}
unsafe impl<T> Send for Tree14Class_55_SyncCell<T> {}

unsafe fn __static_init_Tree14Class_55() -> Tree14Class_55_SyncCell<TerrainTypeClass> {
    Tree14Class_55_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE14,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((19) * (256)) / (24)) + ((((40) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T14".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List0011_25_get_mut()).as_ptr(),
                (*_List1100_35_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree14Class_55: std::sync::OnceLock<Tree14Class_55_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree14Class_55_get() -> &'static TerrainTypeClass {
    &Tree14Class_55.get_or_init(|| unsafe { __static_init_Tree14Class_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree14Class_55_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree14Class_55.get_or_init(|| unsafe { __static_init_Tree14Class_55() });
    &mut (*(cell as *const Tree14Class_55_SyncCell<TerrainTypeClass> as *mut Tree14Class_55_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree15Class_56_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree15Class_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree15Class_56_SyncCell<T> {}
unsafe impl<T> Send for Tree15Class_56_SyncCell<T> {}

unsafe fn __static_init_Tree15Class_56() -> Tree15Class_56_SyncCell<TerrainTypeClass> {
    Tree15Class_56_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE15,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((19) * (256)) / (24)) + ((((40) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T15".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List0011_25_get_mut()).as_ptr(),
                (*_List1100_35_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree15Class_56: std::sync::OnceLock<Tree15Class_56_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree15Class_56_get() -> &'static TerrainTypeClass {
    &Tree15Class_56.get_or_init(|| unsafe { __static_init_Tree15Class_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree15Class_56_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree15Class_56.get_or_init(|| unsafe { __static_init_Tree15Class_56() });
    &mut (*(cell as *const Tree15Class_56_SyncCell<TerrainTypeClass> as *mut Tree15Class_56_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree16Class_57_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree16Class_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree16Class_57_SyncCell<T> {}
unsafe impl<T> Send for Tree16Class_57_SyncCell<T> {}

unsafe fn __static_init_Tree16Class_57() -> Tree16Class_57_SyncCell<TerrainTypeClass> {
    Tree16Class_57_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE16,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((13) * (256)) / (24)) + ((((36) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T16".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List0010_24_get_mut()).as_ptr(),
                (*_List1001_29_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree16Class_57: std::sync::OnceLock<Tree16Class_57_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree16Class_57_get() -> &'static TerrainTypeClass {
    &Tree16Class_57.get_or_init(|| unsafe { __static_init_Tree16Class_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree16Class_57_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree16Class_57.get_or_init(|| unsafe { __static_init_Tree16Class_57() });
    &mut (*(cell as *const Tree16Class_57_SyncCell<TerrainTypeClass> as *mut Tree16Class_57_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree17Class_58_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree17Class_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree17Class_58_SyncCell<T> {}
unsafe impl<T> Send for Tree17Class_58_SyncCell<T> {}

unsafe fn __static_init_Tree17Class_58() -> Tree17Class_58_SyncCell<TerrainTypeClass> {
    Tree17Class_58_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE17,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((18) * (256)) / (24)) + ((((44) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T17".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List0010_24_get_mut()).as_ptr(),
                (*_List1001_29_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree17Class_58: std::sync::OnceLock<Tree17Class_58_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree17Class_58_get() -> &'static TerrainTypeClass {
    &Tree17Class_58.get_or_init(|| unsafe { __static_init_Tree17Class_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree17Class_58_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree17Class_58.get_or_init(|| unsafe { __static_init_Tree17Class_58() });
    &mut (*(cell as *const Tree17Class_58_SyncCell<TerrainTypeClass> as *mut Tree17Class_58_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree18Class_59_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree18Class_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree18Class_59_SyncCell<T> {}
unsafe impl<T> Send for Tree18Class_59_SyncCell<T> {}

unsafe fn __static_init_Tree18Class_59() -> Tree18Class_59_SyncCell<TerrainTypeClass> {
    Tree18Class_59_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE18,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                ((((((33) * (256)) / (24)) + ((((40) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T18".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List000010_18_get_mut()).as_ptr(),
                (*_List111101_40_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree18Class_59: std::sync::OnceLock<Tree18Class_59_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree18Class_59_get() -> &'static TerrainTypeClass {
    &Tree18Class_59.get_or_init(|| unsafe { __static_init_Tree18Class_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree18Class_59_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree18Class_59.get_or_init(|| unsafe { __static_init_Tree18Class_59() });
    &mut (*(cell as *const Tree18Class_59_SyncCell<TerrainTypeClass> as *mut Tree18Class_59_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Split1Class_60_SyncCell<T>(T);
impl<T> std::ops::Deref for Split1Class_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Split1Class_60_SyncCell<T> {}
unsafe impl<T> Send for Split1Class_60_SyncCell<T> {}

unsafe fn __static_init_Split1Class_60() -> Split1Class_60_SyncCell<TerrainTypeClass> {
    Split1Class_60_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_BLOSSOMTREE1,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_WINTER as i32))),
                ((((((18) * (256)) / (24)) + ((((44) * (256)) / (24)) << (16))) as u64) as u32),
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                true,
                c"SPLIT2".as_ptr(),
                635,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List0010_24_get_mut()).as_ptr(),
                (*_List1101_37_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Split1Class_60: std::sync::OnceLock<Split1Class_60_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Split1Class_60_get() -> &'static TerrainTypeClass {
    &Split1Class_60.get_or_init(|| unsafe { __static_init_Split1Class_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Split1Class_60_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Split1Class_60.get_or_init(|| unsafe { __static_init_Split1Class_60() });
    &mut (*(cell as *const Split1Class_60_SyncCell<TerrainTypeClass> as *mut Split1Class_60_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Split2Class_61_SyncCell<T>(T);
impl<T> std::ops::Deref for Split2Class_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Split2Class_61_SyncCell<T> {}
unsafe impl<T> Send for Split2Class_61_SyncCell<T> {}

unsafe fn __static_init_Split2Class_61() -> Split2Class_61_SyncCell<TerrainTypeClass> {
    Split2Class_61_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_BLOSSOMTREE2,
                ((((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_WINTER as i32)))
                    | ((1) << (TheaterType_THEATER_DESERT as i32))),
                ((((((18) * (256)) / (24)) + ((((44) * (256)) / (24)) << (16))) as u64) as u32),
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                true,
                c"SPLIT3".as_ptr(),
                635,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List0010_24_get_mut()).as_ptr(),
                (*_List1101_37_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Split2Class_61: std::sync::OnceLock<Split2Class_61_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Split2Class_61_get() -> &'static TerrainTypeClass {
    &Split2Class_61.get_or_init(|| unsafe { __static_init_Split2Class_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Split2Class_61_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Split2Class_61.get_or_init(|| unsafe { __static_init_Split2Class_61() });
    &mut (*(cell as *const Split2Class_61_SyncCell<TerrainTypeClass> as *mut Split2Class_61_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Clump1Class_62_SyncCell<T>(T);
impl<T> std::ops::Deref for Clump1Class_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Clump1Class_62_SyncCell<T> {}
unsafe impl<T> Send for Clump1Class_62_SyncCell<T> {}

unsafe fn __static_init_Clump1Class_62() -> Clump1Class_62_SyncCell<TerrainTypeClass> {
    Clump1Class_62_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_CLUMP1,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((28) * (256)) / (24)) + ((((41) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"TC01".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List000110_21_get_mut()).as_ptr(),
                (*_List110001_34_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Clump1Class_62: std::sync::OnceLock<Clump1Class_62_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Clump1Class_62_get() -> &'static TerrainTypeClass {
    &Clump1Class_62.get_or_init(|| unsafe { __static_init_Clump1Class_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Clump1Class_62_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Clump1Class_62.get_or_init(|| unsafe { __static_init_Clump1Class_62() });
    &mut (*(cell as *const Clump1Class_62_SyncCell<TerrainTypeClass> as *mut Clump1Class_62_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Clump2Class_63_SyncCell<T>(T);
impl<T> std::ops::Deref for Clump2Class_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Clump2Class_63_SyncCell<T> {}
unsafe impl<T> Send for Clump2Class_63_SyncCell<T> {}

unsafe fn __static_init_Clump2Class_63() -> Clump2Class_63_SyncCell<TerrainTypeClass> {
    Clump2Class_63_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_CLUMP2,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((38) * (256)) / (24)) + ((((41) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"TC02".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List010110_27_get_mut()).as_ptr(),
                (*_List101001_30_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Clump2Class_63: std::sync::OnceLock<Clump2Class_63_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Clump2Class_63_get() -> &'static TerrainTypeClass {
    &Clump2Class_63.get_or_init(|| unsafe { __static_init_Clump2Class_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Clump2Class_63_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Clump2Class_63.get_or_init(|| unsafe { __static_init_Clump2Class_63() });
    &mut (*(cell as *const Clump2Class_63_SyncCell<TerrainTypeClass> as *mut Clump2Class_63_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Clump3Class_64_SyncCell<T>(T);
impl<T> std::ops::Deref for Clump3Class_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Clump3Class_64_SyncCell<T> {}
unsafe impl<T> Send for Clump3Class_64_SyncCell<T> {}

unsafe fn __static_init_Clump3Class_64() -> Clump3Class_64_SyncCell<TerrainTypeClass> {
    Clump3Class_64_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_CLUMP3,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((33) * (256)) / (24)) + ((((35) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"TC03".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List110110_36_get_mut()).as_ptr(),
                (*_List001_26_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Clump3Class_64: std::sync::OnceLock<Clump3Class_64_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Clump3Class_64_get() -> &'static TerrainTypeClass {
    &Clump3Class_64.get_or_init(|| unsafe { __static_init_Clump3Class_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Clump3Class_64_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Clump3Class_64.get_or_init(|| unsafe { __static_init_Clump3Class_64() });
    &mut (*(cell as *const Clump3Class_64_SyncCell<TerrainTypeClass> as *mut Clump3Class_64_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Clump4Class_65_SyncCell<T>(T);
impl<T> std::ops::Deref for Clump4Class_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Clump4Class_65_SyncCell<T> {}
unsafe impl<T> Send for Clump4Class_65_SyncCell<T> {}

unsafe fn __static_init_Clump4Class_65() -> Clump4Class_65_SyncCell<TerrainTypeClass> {
    Clump4Class_65_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_CLUMP4,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((44) * (256)) / (24)) + ((((49) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"TC04".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List000011101000_19_get_mut()).as_ptr(),
                (*_List111000010110_38_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Clump4Class_65: std::sync::OnceLock<Clump4Class_65_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Clump4Class_65_get() -> &'static TerrainTypeClass {
    &Clump4Class_65.get_or_init(|| unsafe { __static_init_Clump4Class_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Clump4Class_65_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Clump4Class_65.get_or_init(|| unsafe { __static_init_Clump4Class_65() });
    &mut (*(cell as *const Clump4Class_65_SyncCell<TerrainTypeClass> as *mut Clump4Class_65_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Clump5Class_66_SyncCell<T>(T);
impl<T> std::ops::Deref for Clump5Class_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Clump5Class_66_SyncCell<T> {}
unsafe impl<T> Send for Clump5Class_66_SyncCell<T> {}

unsafe fn __static_init_Clump5Class_66() -> Clump5Class_66_SyncCell<TerrainTypeClass> {
    Clump5Class_66_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_CLUMP5,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((49) * (256)) / (24)) + ((((58) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"TC05".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*_List001011100110_23_get_mut()).as_ptr(),
                (*_List110000011001_32_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Clump5Class_66: std::sync::OnceLock<Clump5Class_66_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Clump5Class_66_get() -> &'static TerrainTypeClass {
    &Clump5Class_66.get_or_init(|| unsafe { __static_init_Clump5Class_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Clump5Class_66_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Clump5Class_66.get_or_init(|| unsafe { __static_init_Clump5Class_66() });
    &mut (*(cell as *const Clump5Class_66_SyncCell<TerrainTypeClass> as *mut Clump5Class_66_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rock1Class_67_SyncCell<T>(T);
impl<T> std::ops::Deref for Rock1Class_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rock1Class_67_SyncCell<T> {}
unsafe impl<T> Send for Rock1Class_67_SyncCell<T> {}

unsafe fn __static_init_Rock1Class_67() -> Rock1Class_67_SyncCell<TerrainTypeClass> {
    Rock1Class_67_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ROCK1,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                ((((((33) * (256)) / (24)) + ((((41) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"ROCK1".as_ptr(),
                28,
                1000_u16,
                ArmorType_ARMOR_STEEL,
                (*_List0011_25_get_mut()).as_ptr(),
                (*_List111001_39_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Rock1Class_67: std::sync::OnceLock<Rock1Class_67_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rock1Class_67_get() -> &'static TerrainTypeClass {
    &Rock1Class_67.get_or_init(|| unsafe { __static_init_Rock1Class_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rock1Class_67_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Rock1Class_67.get_or_init(|| unsafe { __static_init_Rock1Class_67() });
    &mut (*(cell as *const Rock1Class_67_SyncCell<TerrainTypeClass> as *mut Rock1Class_67_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rock2Class_68_SyncCell<T>(T);
impl<T> std::ops::Deref for Rock2Class_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rock2Class_68_SyncCell<T> {}
unsafe impl<T> Send for Rock2Class_68_SyncCell<T> {}

unsafe fn __static_init_Rock2Class_68() -> Rock2Class_68_SyncCell<TerrainTypeClass> {
    Rock2Class_68_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ROCK2,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                ((((((24) * (256)) / (24)) + ((((23) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"ROCK2".as_ptr(),
                28,
                1000_u16,
                ArmorType_ARMOR_STEEL,
                (*_List1100_35_get_mut()).as_ptr(),
                (*_List001_26_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Rock2Class_68: std::sync::OnceLock<Rock2Class_68_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rock2Class_68_get() -> &'static TerrainTypeClass {
    &Rock2Class_68.get_or_init(|| unsafe { __static_init_Rock2Class_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rock2Class_68_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Rock2Class_68.get_or_init(|| unsafe { __static_init_Rock2Class_68() });
    &mut (*(cell as *const Rock2Class_68_SyncCell<TerrainTypeClass> as *mut Rock2Class_68_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rock3Class_69_SyncCell<T>(T);
impl<T> std::ops::Deref for Rock3Class_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rock3Class_69_SyncCell<T> {}
unsafe impl<T> Send for Rock3Class_69_SyncCell<T> {}

unsafe fn __static_init_Rock3Class_69() -> Rock3Class_69_SyncCell<TerrainTypeClass> {
    Rock3Class_69_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ROCK3,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                ((((((20) * (256)) / (24)) + ((((39) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"ROCK3".as_ptr(),
                28,
                1000_u16,
                ArmorType_ARMOR_STEEL,
                (*_List000110_21_get_mut()).as_ptr(),
                (*_List110001_34_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Rock3Class_69: std::sync::OnceLock<Rock3Class_69_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rock3Class_69_get() -> &'static TerrainTypeClass {
    &Rock3Class_69.get_or_init(|| unsafe { __static_init_Rock3Class_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rock3Class_69_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Rock3Class_69.get_or_init(|| unsafe { __static_init_Rock3Class_69() });
    &mut (*(cell as *const Rock3Class_69_SyncCell<TerrainTypeClass> as *mut Rock3Class_69_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rock4Class_70_SyncCell<T>(T);
impl<T> std::ops::Deref for Rock4Class_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rock4Class_70_SyncCell<T> {}
unsafe impl<T> Send for Rock4Class_70_SyncCell<T> {}

unsafe fn __static_init_Rock4Class_70() -> Rock4Class_70_SyncCell<TerrainTypeClass> {
    Rock4Class_70_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ROCK4,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                ((((((12) * (256)) / (24)) + ((((20) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"ROCK4".as_ptr(),
                28,
                1000_u16,
                ArmorType_ARMOR_STEEL,
                (*_List10_31_get_mut()).as_ptr(),
                (*_List01_28_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Rock4Class_70: std::sync::OnceLock<Rock4Class_70_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rock4Class_70_get() -> &'static TerrainTypeClass {
    &Rock4Class_70.get_or_init(|| unsafe { __static_init_Rock4Class_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rock4Class_70_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Rock4Class_70.get_or_init(|| unsafe { __static_init_Rock4Class_70() });
    &mut (*(cell as *const Rock4Class_70_SyncCell<TerrainTypeClass> as *mut Rock4Class_70_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rock5Class_71_SyncCell<T>(T);
impl<T> std::ops::Deref for Rock5Class_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rock5Class_71_SyncCell<T> {}
unsafe impl<T> Send for Rock5Class_71_SyncCell<T> {}

unsafe fn __static_init_Rock5Class_71() -> Rock5Class_71_SyncCell<TerrainTypeClass> {
    Rock5Class_71_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ROCK5,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                ((((((17) * (256)) / (24)) + ((((19) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"ROCK5".as_ptr(),
                28,
                1000_u16,
                ArmorType_ARMOR_STEEL,
                (*_List10_31_get_mut()).as_ptr(),
                (*_List01_28_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Rock5Class_71: std::sync::OnceLock<Rock5Class_71_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rock5Class_71_get() -> &'static TerrainTypeClass {
    &Rock5Class_71.get_or_init(|| unsafe { __static_init_Rock5Class_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rock5Class_71_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Rock5Class_71.get_or_init(|| unsafe { __static_init_Rock5Class_71() });
    &mut (*(cell as *const Rock5Class_71_SyncCell<TerrainTypeClass> as *mut Rock5Class_71_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rock6Class_72_SyncCell<T>(T);
impl<T> std::ops::Deref for Rock6Class_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rock6Class_72_SyncCell<T> {}
unsafe impl<T> Send for Rock6Class_72_SyncCell<T> {}

unsafe fn __static_init_Rock6Class_72() -> Rock6Class_72_SyncCell<TerrainTypeClass> {
    Rock6Class_72_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ROCK6,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                ((((((28) * (256)) / (24)) + ((((40) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"ROCK6".as_ptr(),
                28,
                1000_u16,
                ArmorType_ARMOR_STEEL,
                (*_List000111_22_get_mut()).as_ptr(),
                (*_List110000_33_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Rock6Class_72: std::sync::OnceLock<Rock6Class_72_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rock6Class_72_get() -> &'static TerrainTypeClass {
    &Rock6Class_72.get_or_init(|| unsafe { __static_init_Rock6Class_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rock6Class_72_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Rock6Class_72.get_or_init(|| unsafe { __static_init_Rock6Class_72() });
    &mut (*(cell as *const Rock6Class_72_SyncCell<TerrainTypeClass> as *mut Rock6Class_72_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rock7Class_73_SyncCell<T>(T);
impl<T> std::ops::Deref for Rock7Class_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rock7Class_73_SyncCell<T> {}
unsafe impl<T> Send for Rock7Class_73_SyncCell<T> {}

unsafe fn __static_init_Rock7Class_73() -> Rock7Class_73_SyncCell<TerrainTypeClass> {
    Rock7Class_73_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ROCK7,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                ((((((57) * (256)) / (24)) + ((((22) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"ROCK7".as_ptr(),
                28,
                1000_u16,
                ArmorType_ARMOR_STEEL,
                (*_List11110_41_get_mut()).as_ptr(),
                (*_List00001_20_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Rock7Class_73: std::sync::OnceLock<Rock7Class_73_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rock7Class_73_get() -> &'static TerrainTypeClass {
    &Rock7Class_73.get_or_init(|| unsafe { __static_init_Rock7Class_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rock7Class_73_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Rock7Class_73.get_or_init(|| unsafe { __static_init_Rock7Class_73() });
    &mut (*(cell as *const Rock7Class_73_SyncCell<TerrainTypeClass> as *mut Rock7Class_73_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Pointers_16_SyncCell<T>(T);
impl<T> std::ops::Deref for Pointers_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Pointers_16_SyncCell<T> {}
unsafe impl<T> Send for Pointers_16_SyncCell<T> {}

unsafe fn __static_init_Pointers_16() -> Pointers_16_SyncCell<[*const TerrainTypeClass; 32]> {
    Pointers_16_SyncCell(unsafe { 
        [
            (&raw const (*Tree1Class_42_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Tree2Class_43_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Tree3Class_44_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Tree4Class_45_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Tree5Class_46_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Tree6Class_47_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Tree7Class_48_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Tree8Class_49_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Tree9Class_50_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Tree10Class_51_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Tree11Class_52_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Tree12Class_53_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Tree13Class_54_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Tree14Class_55_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Tree15Class_56_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Tree16Class_57_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Tree17Class_58_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Tree18Class_59_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Split1Class_60_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Split2Class_61_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Clump1Class_62_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Clump2Class_63_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Clump3Class_64_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Clump4Class_65_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Clump5Class_66_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Rock1Class_67_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Rock2Class_68_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Rock3Class_69_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Rock4Class_70_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Rock5Class_71_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Rock6Class_72_get_mut())
                as *const TerrainTypeClass),
            (&raw const (*Rock7Class_73_get_mut())
                as *const TerrainTypeClass),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Pointers_16: std::sync::OnceLock<Pointers_16_SyncCell<[*const TerrainTypeClass; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Pointers_16_get() -> &'static [*const TerrainTypeClass; 32] {
    &Pointers_16.get_or_init(|| unsafe { __static_init_Pointers_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Pointers_16_get_mut() -> &'static mut [*const TerrainTypeClass; 32] {
    let cell = Pointers_16.get_or_init(|| unsafe { __static_init_Pointers_16() });
    &mut (*(cell as *const Pointers_16_SyncCell<[*const TerrainTypeClass; 32]> as *mut Pointers_16_SyncCell<[*const TerrainTypeClass; 32]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _simple_76_SyncCell<T>(T);
impl<T> std::ops::Deref for _simple_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _simple_76_SyncCell<T> {}
unsafe impl<T> Send for _simple_76_SyncCell<T> {}

unsafe fn __static_init__simple_76() -> _simple_76_SyncCell<[i16; 1]> {
    _simple_76_SyncCell(unsafe {  [32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _simple_76: std::sync::OnceLock<_simple_76_SyncCell<[i16; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _simple_76_get() -> &'static [i16; 1] {
    &_simple_76.get_or_init(|| unsafe { __static_init__simple_76() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _simple_76_get_mut() -> &'static mut [i16; 1] {
    let cell = _simple_76.get_or_init(|| unsafe { __static_init__simple_76() });
    &mut (*(cell as *const _simple_76_SyncCell<[i16; 1]> as *mut _simple_76_SyncCell<[i16; 1]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _simple_77_SyncCell<T>(T);
impl<T> std::ops::Deref for _simple_77_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _simple_77_SyncCell<T> {}
unsafe impl<T> Send for _simple_77_SyncCell<T> {}

unsafe fn __static_init__simple_77() -> _simple_77_SyncCell<[i16; 1]> {
    _simple_77_SyncCell(unsafe {  [32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _simple_77: std::sync::OnceLock<_simple_77_SyncCell<[i16; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _simple_77_get() -> &'static [i16; 1] {
    &_simple_77.get_or_init(|| unsafe { __static_init__simple_77() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _simple_77_get_mut() -> &'static mut [i16; 1] {
    let cell = _simple_77.get_or_init(|| unsafe { __static_init__simple_77() });
    &mut (*(cell as *const _simple_77_SyncCell<[i16; 1]> as *mut _simple_77_SyncCell<[i16; 1]>)).0
}
impl TerrainClass {
    pub unsafe fn construct(this: *mut Self, mut type_: TerrainType, mut cell: i16) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Cell).write(cell);
        let mut index: i32 = (*TdataCreateCalls_12_get_mut());
        if ((index) < (32)) {
            (*TdataCreateType_13_get_mut())
                [(index) as usize] = (type_ as i32);
            (*TdataCreateCell_14_get_mut())
                [(index) as usize] = (cell as i32);
        }
        (*TdataCreateCalls_12_get_mut()).postfix_inc();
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
struct IsTheaterShape_4_SyncCell<T>(T);
impl<T> std::ops::Deref for IsTheaterShape_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsTheaterShape_4_SyncCell<T> {}
unsafe impl<T> Send for IsTheaterShape_4_SyncCell<T> {}

unsafe fn __static_init_IsTheaterShape_4() -> IsTheaterShape_4_SyncCell<bool> {
    IsTheaterShape_4_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static IsTheaterShape_4: std::sync::OnceLock<IsTheaterShape_4_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_4_get() -> &'static bool {
    &IsTheaterShape_4.get_or_init(|| unsafe { __static_init_IsTheaterShape_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_4_get_mut() -> &'static mut bool {
    let cell = IsTheaterShape_4.get_or_init(|| unsafe { __static_init_IsTheaterShape_4() });
    &mut (*(cell as *const IsTheaterShape_4_SyncCell<bool> as *mut IsTheaterShape_4_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TdataRadarCalls_7_SyncCell<T>(T);
impl<T> std::ops::Deref for TdataRadarCalls_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TdataRadarCalls_7_SyncCell<T> {}
unsafe impl<T> Send for TdataRadarCalls_7_SyncCell<T> {}

unsafe fn __static_init_TdataRadarCalls_7() -> TdataRadarCalls_7_SyncCell<i32> {
    TdataRadarCalls_7_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static TdataRadarCalls_7: std::sync::OnceLock<TdataRadarCalls_7_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TdataRadarCalls_7_get() -> &'static i32 {
    &TdataRadarCalls_7.get_or_init(|| unsafe { __static_init_TdataRadarCalls_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TdataRadarCalls_7_get_mut() -> &'static mut i32 {
    let cell = TdataRadarCalls_7.get_or_init(|| unsafe { __static_init_TdataRadarCalls_7() });
    &mut (*(cell as *const TdataRadarCalls_7_SyncCell<i32> as *mut TdataRadarCalls_7_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TdataRadarShape_8_SyncCell<T>(T);
impl<T> std::ops::Deref for TdataRadarShape_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TdataRadarShape_8_SyncCell<T> {}
unsafe impl<T> Send for TdataRadarShape_8_SyncCell<T> {}

unsafe fn __static_init_TdataRadarShape_8() -> TdataRadarShape_8_SyncCell<[i32; 32]> {
    TdataRadarShape_8_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static TdataRadarShape_8: std::sync::OnceLock<TdataRadarShape_8_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TdataRadarShape_8_get() -> &'static [i32; 32] {
    &TdataRadarShape_8.get_or_init(|| unsafe { __static_init_TdataRadarShape_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TdataRadarShape_8_get_mut() -> &'static mut [i32; 32] {
    let cell = TdataRadarShape_8.get_or_init(|| unsafe { __static_init_TdataRadarShape_8() });
    &mut (*(cell as *const TdataRadarShape_8_SyncCell<[i32; 32]> as *mut TdataRadarShape_8_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TdataRadarNum_9_SyncCell<T>(T);
impl<T> std::ops::Deref for TdataRadarNum_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TdataRadarNum_9_SyncCell<T> {}
unsafe impl<T> Send for TdataRadarNum_9_SyncCell<T> {}

unsafe fn __static_init_TdataRadarNum_9() -> TdataRadarNum_9_SyncCell<[i32; 32]> {
    TdataRadarNum_9_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static TdataRadarNum_9: std::sync::OnceLock<TdataRadarNum_9_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TdataRadarNum_9_get() -> &'static [i32; 32] {
    &TdataRadarNum_9.get_or_init(|| unsafe { __static_init_TdataRadarNum_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TdataRadarNum_9_get_mut() -> &'static mut [i32; 32] {
    let cell = TdataRadarNum_9.get_or_init(|| unsafe { __static_init_TdataRadarNum_9() });
    &mut (*(cell as *const TdataRadarNum_9_SyncCell<[i32; 32]> as *mut TdataRadarNum_9_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TdataRadarFrames_10_SyncCell<T>(T);
impl<T> std::ops::Deref for TdataRadarFrames_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TdataRadarFrames_10_SyncCell<T> {}
unsafe impl<T> Send for TdataRadarFrames_10_SyncCell<T> {}

unsafe fn __static_init_TdataRadarFrames_10() -> TdataRadarFrames_10_SyncCell<[i32; 32]> {
    TdataRadarFrames_10_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static TdataRadarFrames_10: std::sync::OnceLock<TdataRadarFrames_10_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TdataRadarFrames_10_get() -> &'static [i32; 32] {
    &TdataRadarFrames_10.get_or_init(|| unsafe { __static_init_TdataRadarFrames_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TdataRadarFrames_10_get_mut() -> &'static mut [i32; 32] {
    let cell = TdataRadarFrames_10.get_or_init(|| unsafe { __static_init_TdataRadarFrames_10() });
    &mut (*(cell as *const TdataRadarFrames_10_SyncCell<[i32; 32]> as *mut TdataRadarFrames_10_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TdataRadarZoom_11_SyncCell<T>(T);
impl<T> std::ops::Deref for TdataRadarZoom_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TdataRadarZoom_11_SyncCell<T> {}
unsafe impl<T> Send for TdataRadarZoom_11_SyncCell<T> {}

unsafe fn __static_init_TdataRadarZoom_11() -> TdataRadarZoom_11_SyncCell<[i32; 32]> {
    TdataRadarZoom_11_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static TdataRadarZoom_11: std::sync::OnceLock<TdataRadarZoom_11_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TdataRadarZoom_11_get() -> &'static [i32; 32] {
    &TdataRadarZoom_11.get_or_init(|| unsafe { __static_init_TdataRadarZoom_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TdataRadarZoom_11_get_mut() -> &'static mut [i32; 32] {
    let cell = TdataRadarZoom_11.get_or_init(|| unsafe { __static_init_TdataRadarZoom_11() });
    &mut (*(cell as *const TdataRadarZoom_11_SyncCell<[i32; 32]> as *mut TdataRadarZoom_11_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TdataCreateCalls_12_SyncCell<T>(T);
impl<T> std::ops::Deref for TdataCreateCalls_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TdataCreateCalls_12_SyncCell<T> {}
unsafe impl<T> Send for TdataCreateCalls_12_SyncCell<T> {}

unsafe fn __static_init_TdataCreateCalls_12() -> TdataCreateCalls_12_SyncCell<i32> {
    TdataCreateCalls_12_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static TdataCreateCalls_12: std::sync::OnceLock<TdataCreateCalls_12_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TdataCreateCalls_12_get() -> &'static i32 {
    &TdataCreateCalls_12.get_or_init(|| unsafe { __static_init_TdataCreateCalls_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TdataCreateCalls_12_get_mut() -> &'static mut i32 {
    let cell = TdataCreateCalls_12.get_or_init(|| unsafe { __static_init_TdataCreateCalls_12() });
    &mut (*(cell as *const TdataCreateCalls_12_SyncCell<i32> as *mut TdataCreateCalls_12_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TdataCreateType_13_SyncCell<T>(T);
impl<T> std::ops::Deref for TdataCreateType_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TdataCreateType_13_SyncCell<T> {}
unsafe impl<T> Send for TdataCreateType_13_SyncCell<T> {}

unsafe fn __static_init_TdataCreateType_13() -> TdataCreateType_13_SyncCell<[i32; 32]> {
    TdataCreateType_13_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static TdataCreateType_13: std::sync::OnceLock<TdataCreateType_13_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TdataCreateType_13_get() -> &'static [i32; 32] {
    &TdataCreateType_13.get_or_init(|| unsafe { __static_init_TdataCreateType_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TdataCreateType_13_get_mut() -> &'static mut [i32; 32] {
    let cell = TdataCreateType_13.get_or_init(|| unsafe { __static_init_TdataCreateType_13() });
    &mut (*(cell as *const TdataCreateType_13_SyncCell<[i32; 32]> as *mut TdataCreateType_13_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TdataCreateCell_14_SyncCell<T>(T);
impl<T> std::ops::Deref for TdataCreateCell_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TdataCreateCell_14_SyncCell<T> {}
unsafe impl<T> Send for TdataCreateCell_14_SyncCell<T> {}

unsafe fn __static_init_TdataCreateCell_14() -> TdataCreateCell_14_SyncCell<[i32; 32]> {
    TdataCreateCell_14_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static TdataCreateCell_14: std::sync::OnceLock<TdataCreateCell_14_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TdataCreateCell_14_get() -> &'static [i32; 32] {
    &TdataCreateCell_14.get_or_init(|| unsafe { __static_init_TdataCreateCell_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TdataCreateCell_14_get_mut() -> &'static mut [i32; 32] {
    let cell = TdataCreateCell_14.get_or_init(|| unsafe { __static_init_TdataCreateCell_14() });
    &mut (*(cell as *const TdataCreateCell_14_SyncCell<[i32; 32]> as *mut TdataCreateCell_14_SyncCell<[i32; 32]>)).0
}
pub unsafe fn Get_Radar_Icon_74(
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut frames: i32,
    mut zoomfactor: i32,
) -> *const c_void {
    let mut index: i32 = (*TdataRadarCalls_7_get_mut());
    if ((index) < (32)) {
        (*TdataRadarShape_8_get_mut())[(index) as usize] =
            ((shapefile as usize) as i32);
        (*TdataRadarNum_9_get_mut())[(index) as usize] =
            shapenum;
        (*TdataRadarFrames_10_get_mut())[(index) as usize] =
            frames;
        (*TdataRadarZoom_11_get_mut())[(index) as usize] =
            zoomfactor;
    }
    (*TdataRadarCalls_7_get_mut()).postfix_inc();
    return std::ptr::null();
}
pub unsafe fn stricmp_75(mut a: *const c_char, mut b: *const c_char) -> i32 {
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
pub struct TerrainTypeClass_HouseClass;
pub unsafe fn __cpp2rust_init_globals() {
    *_List1_17_get();
    *_List000010_18_get();
    *_List000011101000_19_get();
    *_List00001_20_get();
    *_List000110_21_get();
    *_List000111_22_get();
    *_List001011100110_23_get();
    *_List0010_24_get();
    *_List0011_25_get();
    *_List001_26_get();
    *_List010110_27_get();
    *_List01_28_get();
    *_List1001_29_get();
    *_List101001_30_get();
    *_List10_31_get();
    *_List110000011001_32_get();
    *_List110000_33_get();
    *_List110001_34_get();
    *_List1100_35_get();
    *_List110110_36_get();
    *_List1101_37_get();
    *_List111000010110_38_get();
    *_List111001_39_get();
    *_List111101_40_get();
    *_List11110_41_get();
    *Tree1Class_42_get();
    *Tree2Class_43_get();
    *Tree3Class_44_get();
    *Tree4Class_45_get();
    *Tree5Class_46_get();
    *Tree6Class_47_get();
    *Tree7Class_48_get();
    *Tree8Class_49_get();
    *Tree9Class_50_get();
    *Tree10Class_51_get();
    *Tree11Class_52_get();
    *Tree12Class_53_get();
    *Tree13Class_54_get();
    *Tree14Class_55_get();
    *Tree15Class_56_get();
    *Tree16Class_57_get();
    *Tree17Class_58_get();
    *Tree18Class_59_get();
    *Split1Class_60_get();
    *Split2Class_61_get();
    *Clump1Class_62_get();
    *Clump2Class_63_get();
    *Clump3Class_64_get();
    *Clump4Class_65_get();
    *Clump5Class_66_get();
    *Rock1Class_67_get();
    *Rock2Class_68_get();
    *Rock3Class_69_get();
    *Rock4Class_70_get();
    *Rock5Class_71_get();
    *Rock6Class_72_get();
    *Rock7Class_73_get();
    *Pointers_16_get();
    *Theaters_2_get();
    *LastTheater_3_get();
    *IsTheaterShape_4_get();
    *TdataRadarCalls_7_get();
    *TdataRadarShape_8_get();
    *TdataRadarNum_9_get();
    *TdataRadarFrames_10_get();
    *TdataRadarZoom_11_get();
    *TdataCreateCalls_12_get();
    *TdataCreateType_13_get();
    *TdataCreateCell_14_get();
}
