use std::ffi::{c_char, c_void};
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 1;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 2;
pub const RTTIType_RTTI_ANIM: RTTIType = 3;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 4;
pub const RTTIType_RTTI_BUILDING: RTTIType = 5;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BULLET: RTTIType = 7;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 8;
pub const RTTIType_RTTI_CELL: RTTIType = 9;
pub const RTTIType_RTTI_FACTORY: RTTIType = 10;
pub const RTTIType_RTTI_HOUSE: RTTIType = 11;
pub const RTTIType_RTTI_HOUSETYPE: RTTIType = 12;
pub type HousesType = c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_SPAIN: HousesType = 0;
pub const HousesType_HOUSE_GREECE: HousesType = 1;
pub const HousesType_HOUSE_USSR: HousesType = 2;
pub const HousesType_HOUSE_ENGLAND: HousesType = 3;
pub const HousesType_HOUSE_UKRAINE: HousesType = 4;
pub const HousesType_HOUSE_GERMANY: HousesType = 5;
pub const HousesType_HOUSE_FRANCE: HousesType = 6;
pub const HousesType_HOUSE_TURKEY: HousesType = 7;
pub const HousesType_HOUSE_GOOD: HousesType = 8;
pub const HousesType_HOUSE_BAD: HousesType = 9;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 10;
pub const HousesType_HOUSE_JP: HousesType = 11;
pub const HousesType_HOUSE_MULTI1: HousesType = 12;
pub const HousesType_HOUSE_MULTI2: HousesType = 13;
pub const HousesType_HOUSE_MULTI3: HousesType = 14;
pub const HousesType_HOUSE_MULTI4: HousesType = 15;
pub const HousesType_HOUSE_MULTI5: HousesType = 16;
pub const HousesType_HOUSE_MULTI6: HousesType = 17;
pub const HousesType_HOUSE_MULTI7: HousesType = 18;
pub const HousesType_HOUSE_MULTI8: HousesType = 19;
pub const HousesType_HOUSE_COUNT: HousesType = 20;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type PlayerColorType = c_char;
pub const PlayerColorType_PCOLOR_NONE: PlayerColorType = -1;
pub const PlayerColorType_PCOLOR_GOLD: PlayerColorType = 0;
pub const PlayerColorType_PCOLOR_LTBLUE: PlayerColorType = 1;
pub const PlayerColorType_PCOLOR_RED: PlayerColorType = 2;
pub const PlayerColorType_PCOLOR_GREEN: PlayerColorType = 3;
pub const PlayerColorType_PCOLOR_ORANGE: PlayerColorType = 4;
pub const PlayerColorType_PCOLOR_BLUE: PlayerColorType = 5;
pub const PlayerColorType_PCOLOR_GREY: PlayerColorType = 6;
pub const PlayerColorType_PCOLOR_BROWN: PlayerColorType = 7;
pub const PlayerColorType_PCOLOR_TYPE: PlayerColorType = 8;
pub const PlayerColorType_PCOLOR_REALLY_BLUE: PlayerColorType = 9;
pub const PlayerColorType_PCOLOR_DIALOG_BLUE: PlayerColorType = 10;
pub const PlayerColorType_PCOLOR_COUNT: PlayerColorType = 11;
pub const PlayerColorType_PCOLOR_FIRST: PlayerColorType = 0;
pub const PlayerColorType_PCOLOR_LAST: PlayerColorType = 10;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RemapControlType {
    pub BrightColor: u8,
    pub Color: u8,
    pub RemapTable: *const u8,
    pub FontRemap: [u8; 16],
    pub Shadow: u8,
    pub Background: u8,
    pub Corners: u8,
    pub Highlight: u8,
    pub Box: u8,
    pub Bright: u8,
    pub Underline: u8,
    pub Bar: u8,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCINIClass_Entry {
    pub Section: [c_char; 32],
    pub Name: [c_char; 32],
    pub Value: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCINIClass {
    pub Entries: [CCINIClass_Entry; 64],
    pub Count: i32,
}
impl CCINIClass {
    pub unsafe fn Put_Fixed(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: i32,
    ) -> bool {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).Count)) {
                'for_body: {
                    if ((cnc_strcmp(
                        ((*this).Entries[(index) as usize].Section.as_mut_ptr()).cast_const(),
                        section,
                    )) == (0))
                        && ((cnc_strcmp(
                            ((*this).Entries[(index) as usize].Name.as_mut_ptr()).cast_const(),
                            entry,
                        )) == (0))
                    {
                        (*this).Entries[(index) as usize].Value = value;
                        return (true);
                    }
                }
                index.postfix_inc();
            }
        }
        if (((*this).Count) >= (64)) {
            return (false);
        }
        (unsafe {
            let ___dest: *mut c_char = (*this).Entries[((*this).Count) as usize]
                .Section
                .as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 32]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(___dest, section, ___n)
        });
        (*this).Entries[((*this).Count) as usize].Section
            [((::std::mem::size_of::<[c_char; 32]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as c_char);
        (unsafe {
            let ___dest: *mut c_char =
                (*this).Entries[((*this).Count) as usize].Name.as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 32]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(___dest, entry, ___n)
        });
        (*this).Entries[((*this).Count) as usize].Name
            [((::std::mem::size_of::<[c_char; 32]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as c_char);
        (*this).Entries[((*this).Count) as usize].Value = value;
        (*this).Count.postfix_inc();
        return (true);
    }
    pub unsafe fn Find_Entry(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
    ) -> *const CCINIClass_Entry {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).Count)) {
                'for_body: {
                    if ((cnc_strcmp((*this).Entries[(index) as usize].Section.as_ptr(), section))
                        == (0))
                    {
                        if ((entry).is_null())
                            || ((cnc_strcmp(
                                (*this).Entries[(index) as usize].Name.as_ptr(),
                                entry,
                            )) == (0))
                        {
                            return (&(*this).Entries[(index) as usize] as *const CCINIClass_Entry);
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        return std::ptr::null();
    }
    pub unsafe fn Is_Present(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
    ) -> bool {
        if (entry).is_null() {
            return (!((unsafe { CCINIClass::Find_Entry(this, section, std::ptr::null()) })
                .is_null()));
        }
        return (!((unsafe { CCINIClass::Find_Entry(this, section, entry) }).is_null()));
    }
    pub unsafe fn Get_Fixed(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: i32,
    ) -> i32 {
        let mut found: *const CCINIClass_Entry =
            (unsafe { CCINIClass::Find_Entry(this, section, entry) });
        if !(found).is_null() {
            return ((*found).Value);
        }
        return (defvalue);
    }
}
impl Default for CCINIClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCINIClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type anon_2 = u32;
pub const anon_2_HOUSE_HEAP_CAPACITY: anon_2 = 32;
pub const anon_2_HOUSE_HEAP_SLOT: anon_2 = 512;
#[repr(C)]
#[derive(Copy, Clone)]
pub union HouseHeapStorage {
    pub Bytes: [u8; 16384],
    pub Alignment: *mut c_void,
}
impl Default for HouseHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass {
    Storage: HouseHeapStorage,
    FreeFlag: [bool; 32],
    ActivePointers: [*mut HouseTypeClass; 32],
    ActiveCount: i32,
}
impl TFixedIHeapClass {
pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut HouseTypeClass {
        return ((*this).ActivePointers[(index) as usize]);
    }
pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
pub unsafe fn Alloc(this: *mut Self) -> *mut HouseTypeClass {
        if (((*this).ActiveCount) < (anon_2_HOUSE_HEAP_CAPACITY as i32)) {
            let mut index: i32 = -1_i32;
            {
                let mut scan: i32 = 0;
                'loop_: while ((scan) < (anon_2_HOUSE_HEAP_CAPACITY as i32)) {
                    'for_body: {
                        if !((*this).FreeFlag[(scan) as usize]) {
                            index = scan;
                            break 'loop_;
                        }
                    }
                    scan.postfix_inc();
                }
            }
            if ((index) != (-1_i32)) {
                (*this).ActiveCount.postfix_inc();
                (*this).FreeFlag[(index) as usize] = true;
                let mut pointer: *mut HouseTypeClass =
                    (((*this).Storage.Bytes.as_mut_ptr().offset(
                        ((index) * (::std::mem::size_of::<HouseTypeClass>() as i32)) as isize,
                    )) as *mut HouseTypeClass);
                (*this).ActivePointers[(((*this).ActiveCount) - (1)) as usize] = pointer;
                return (pointer);
            }
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Free(this: *mut Self, mut pointer: *mut HouseTypeClass) -> i32 {
        if (!(pointer).is_null()) && ((*this).ActiveCount != 0) {
            let mut index: i32 = ((((((pointer as *mut u8) as usize
                - (*this).Storage.Bytes.as_mut_ptr() as usize)
                / ::std::mem::size_of::<u8>()) as i64)
                / ((::std::mem::size_of::<HouseTypeClass>() as i32) as i64))
                as i32);
            if ((index) >= (0)) && ((index) < (anon_2_HOUSE_HEAP_CAPACITY as i32)) {
                if (*this).FreeFlag[(index) as usize] {
                    let mut oldcount: i32 = (*this).ActiveCount;
                    (*this).ActiveCount.postfix_dec();
                    (*this).FreeFlag[(index) as usize] = false;
                    {
                        let mut slot: i32 = 0;
                        'loop_: while ((slot) < (oldcount)) {
                            'for_body: {
                                if (((*this).ActivePointers[(slot) as usize]) == (pointer)) {
                                    {
                                        let mut shift: i32 = slot;
                                        'loop__2: while ((shift) < ((*this).ActiveCount)) {
                                            'for_body_2: {
                                                (*this).ActivePointers[(shift) as usize] = (*this)
                                                    .ActivePointers
                                                    [((shift) + (1)) as usize];
                                            }
                                            shift.postfix_inc();
                                        }
                                    }
                                    break 'loop_;
                                }
                            }
                            slot.postfix_inc();
                        }
                    }
                }
            }
        }
        return ((false) as i32);
    }
}
impl Default for TFixedIHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AbstractTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut name: i32,
        mut ini: *const c_char,
    ) {
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).IniName).write([(0 as c_char); 24]);
        (&raw mut (*this).FullName).write(name);
        (unsafe {
            let ___dest: *mut c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 24]>();
            cnc_strncpy(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[c_char; 24]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as c_char);
    }
    pub unsafe fn Name(this: *const Self) -> *const c_char {
        return ((*this).IniName).as_ptr();
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub House: HousesType,
    pub Suffix: [c_char; 256],
    pub Lemon: u32,
    pub RemapColor: PlayerColorType,
    pub Prefix: c_char,
    pub FirepowerBias: i32,
    pub GroundspeedBias: i32,
    pub AirspeedBias: i32,
    pub ArmorBias: i32,
    pub ROFBias: i32,
    pub CostBias: i32,
    pub BuildSpeedBias: i32,
}
impl HouseTypeClass {
pub unsafe fn construct(
        this: *mut Self,
        mut house: HousesType,
        mut ini: *const c_char,
        mut fullname: i32,
        mut ext: *const c_char,
        mut lemon: i32,
        mut remapcolor: PlayerColorType,
        mut prefix: c_char,
    ) {
        AbstractTypeClass::construct(
            this.cast(),
            RTTIType_RTTI_HOUSETYPE,
            house as i32,
            fullname,
            ini,
        );
        (&raw mut (*this).House).write(house);
        (&raw mut (*this).Suffix).write([(0 as c_char); 256]);
        (&raw mut (*this).Lemon).write((lemon as u32));
        (&raw mut (*this).RemapColor).write(remapcolor);
        (&raw mut (*this).Prefix).write(prefix);
        (&raw mut (*this).FirepowerBias).write(1);
        (&raw mut (*this).GroundspeedBias).write(1);
        (&raw mut (*this).AirspeedBias).write(1);
        (&raw mut (*this).ArmorBias).write(1);
        (&raw mut (*this).ROFBias).write(1);
        (&raw mut (*this).CostBias).write(1);
        (&raw mut (*this).BuildSpeedBias).write(1);
        (unsafe { cnc_strncpy((*this).Suffix.as_mut_ptr(), ext, 3_usize) });
        (*this).Suffix[(3) as usize] = ('\0' as c_char);
    }
pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {
        return ((unsafe {
            TFixedIHeapClass::Alloc(
                &raw mut (*&raw mut HouseTypes_3),
            )
        }) as *mut c_void);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        (unsafe {
            TFixedIHeapClass::Free(
                &raw mut (*&raw mut HouseTypes_3),
                (ptr as *mut HouseTypeClass),
            )
        });
    }
pub unsafe fn Init_Heap() {
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut HouseTypes_3)
                as *mut HouseTypeClass;
            if !__p.is_null() {
                *__p = *HouseSpain_11_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut HouseTypes_3)
                as *mut HouseTypeClass;
            if !__p.is_null() {
                *__p = *HouseGreece_9_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut HouseTypes_3)
                as *mut HouseTypeClass;
            if !__p.is_null() {
                *__p = *HouseUSSR_8_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut HouseTypes_3)
                as *mut HouseTypeClass;
            if !__p.is_null() {
                *__p = *HouseEngland_4_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut HouseTypes_3)
                as *mut HouseTypeClass;
            if !__p.is_null() {
                *__p = *HouseUkraine_7_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut HouseTypes_3)
                as *mut HouseTypeClass;
            if !__p.is_null() {
                *__p = *HouseGermany_5_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut HouseTypes_3)
                as *mut HouseTypeClass;
            if !__p.is_null() {
                *__p = *HouseFrance_6_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut HouseTypes_3)
                as *mut HouseTypeClass;
            if !__p.is_null() {
                *__p = *HouseTurkey_10_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut HouseTypes_3)
                as *mut HouseTypeClass;
            if !__p.is_null() {
                *__p = *HouseGood_12_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut HouseTypes_3)
                as *mut HouseTypeClass;
            if !__p.is_null() {
                *__p = *HouseBad_13_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut HouseTypes_3)
                as *mut HouseTypeClass;
            if !__p.is_null() {
                *__p = *HouseCivilian_14_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut HouseTypes_3)
                as *mut HouseTypeClass;
            if !__p.is_null() {
                *__p = *HouseJP_15_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut HouseTypes_3)
                as *mut HouseTypeClass;
            if !__p.is_null() {
                *__p = *HouseMulti1_16_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut HouseTypes_3)
                as *mut HouseTypeClass;
            if !__p.is_null() {
                *__p = *HouseMulti2_17_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut HouseTypes_3)
                as *mut HouseTypeClass;
            if !__p.is_null() {
                *__p = *HouseMulti3_18_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut HouseTypes_3)
                as *mut HouseTypeClass;
            if !__p.is_null() {
                *__p = *HouseMulti4_19_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut HouseTypes_3)
                as *mut HouseTypeClass;
            if !__p.is_null() {
                *__p = *HouseMulti5_20_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut HouseTypes_3)
                as *mut HouseTypeClass;
            if !__p.is_null() {
                *__p = *HouseMulti6_21_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut HouseTypes_3)
                as *mut HouseTypeClass;
            if !__p.is_null() {
                *__p = *HouseMulti7_22_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut HouseTypes_3)
                as *mut HouseTypeClass;
            if !__p.is_null() {
                *__p = *HouseMulti8_23_get_mut();
            }
        }
    }
pub unsafe fn From_Name(mut name: *const c_char) -> HousesType {
        if !((name).is_null()) {
            {
                let mut house: HousesType = HousesType_HOUSE_FIRST;
                'loop_: while ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_24(
                                ((*(unsafe { HouseTypeClass::As_Reference(house) }))
                                    .IniName
                                    .as_mut_ptr())
                                .cast_const(),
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
pub unsafe fn One_Time() {}
pub unsafe fn As_Reference(mut house: HousesType) -> *mut HouseTypeClass {
        return &mut (*(unsafe {
            TFixedIHeapClass::Ptr(
                &raw const (*&raw mut HouseTypes_3),
                (house as i32),
            )
        }));
    }
pub unsafe fn Remap_Table(this: *const Self) -> *const u8 {
        return ((*&raw mut ColorRemaps_0)
            [((*this).RemapColor) as usize]
            .RemapTable);
    }
pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present(
                &raw const (*ini),
                (unsafe { AbstractTypeClass::Name(this.cast()) }),
                std::ptr::null(),
            )
        }) {
            (*this).FirepowerBias = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this.cast()) });
                let _defvalue: i32 = (*this).FirepowerBias;
                CCINIClass::Get_Fixed(
                    &raw const (*ini),
                    _section,
                    c"Firepower".as_ptr(),
                    _defvalue,
                )
            });
            (*this).GroundspeedBias = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this.cast()) });
                let _defvalue: i32 = (*this).GroundspeedBias;
                CCINIClass::Get_Fixed(
                    &raw const (*ini),
                    _section,
                    c"Groundspeed".as_ptr(),
                    _defvalue,
                )
            });
            (*this).AirspeedBias = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this.cast()) });
                let _defvalue: i32 = (*this).AirspeedBias;
                CCINIClass::Get_Fixed(&raw const (*ini), _section, c"Airspeed".as_ptr(), _defvalue)
            });
            (*this).ArmorBias = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this.cast()) });
                let _defvalue: i32 = (*this).ArmorBias;
                CCINIClass::Get_Fixed(&raw const (*ini), _section, c"Armor".as_ptr(), _defvalue)
            });
            (*this).ROFBias = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this.cast()) });
                let _defvalue: i32 = (*this).ROFBias;
                CCINIClass::Get_Fixed(&raw const (*ini), _section, c"ROF".as_ptr(), _defvalue)
            });
            (*this).CostBias = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this.cast()) });
                let _defvalue: i32 = (*this).CostBias;
                CCINIClass::Get_Fixed(&raw const (*ini), _section, c"Cost".as_ptr(), _defvalue)
            });
            (*this).BuildSpeedBias = (unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this.cast()) });
                let _defvalue: i32 = (*this).BuildSpeedBias;
                CCINIClass::Get_Fixed(
                    &raw const (*ini),
                    _section,
                    c"BuildTime".as_ptr(),
                    _defvalue,
                )
            });
            return (true);
        }
        return (false);
    }
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseEngland_4_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseEngland_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseEngland_4_SyncCell<T> {}
unsafe impl<T> Send for HouseEngland_4_SyncCell<T> {}

unsafe fn __static_init_HouseEngland_4() -> HouseEngland_4_SyncCell<HouseTypeClass> {
    HouseEngland_4_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_ENGLAND,
                c"England".as_ptr(),
                369,
                c"ENG".as_ptr(),
                0,
                PlayerColorType_PCOLOR_GREEN,
                ('E' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseEngland_4: std::sync::OnceLock<HouseEngland_4_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseEngland_4_get() -> &'static HouseTypeClass {
    &HouseEngland_4.get_or_init(|| unsafe { __static_init_HouseEngland_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseEngland_4_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseEngland_4.get_or_init(|| unsafe { __static_init_HouseEngland_4() });
    &mut (*(cell as *const HouseEngland_4_SyncCell<HouseTypeClass> as *mut HouseEngland_4_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseGermany_5_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseGermany_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseGermany_5_SyncCell<T> {}
unsafe impl<T> Send for HouseGermany_5_SyncCell<T> {}

unsafe fn __static_init_HouseGermany_5() -> HouseGermany_5_SyncCell<HouseTypeClass> {
    HouseGermany_5_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_GERMANY,
                c"Germany".as_ptr(),
                370,
                c"GER".as_ptr(),
                0,
                PlayerColorType_PCOLOR_GREY,
                ('G' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseGermany_5: std::sync::OnceLock<HouseGermany_5_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseGermany_5_get() -> &'static HouseTypeClass {
    &HouseGermany_5.get_or_init(|| unsafe { __static_init_HouseGermany_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseGermany_5_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseGermany_5.get_or_init(|| unsafe { __static_init_HouseGermany_5() });
    &mut (*(cell as *const HouseGermany_5_SyncCell<HouseTypeClass> as *mut HouseGermany_5_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseFrance_6_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseFrance_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseFrance_6_SyncCell<T> {}
unsafe impl<T> Send for HouseFrance_6_SyncCell<T> {}

unsafe fn __static_init_HouseFrance_6() -> HouseFrance_6_SyncCell<HouseTypeClass> {
    HouseFrance_6_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_FRANCE,
                c"France".as_ptr(),
                375,
                c"FRA".as_ptr(),
                0,
                PlayerColorType_PCOLOR_BLUE,
                ('F' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseFrance_6: std::sync::OnceLock<HouseFrance_6_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseFrance_6_get() -> &'static HouseTypeClass {
    &HouseFrance_6.get_or_init(|| unsafe { __static_init_HouseFrance_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseFrance_6_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseFrance_6.get_or_init(|| unsafe { __static_init_HouseFrance_6() });
    &mut (*(cell as *const HouseFrance_6_SyncCell<HouseTypeClass> as *mut HouseFrance_6_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseUkraine_7_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseUkraine_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseUkraine_7_SyncCell<T> {}
unsafe impl<T> Send for HouseUkraine_7_SyncCell<T> {}

unsafe fn __static_init_HouseUkraine_7() -> HouseUkraine_7_SyncCell<HouseTypeClass> {
    HouseUkraine_7_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_UKRAINE,
                c"Ukraine".as_ptr(),
                373,
                c"UKA".as_ptr(),
                0,
                PlayerColorType_PCOLOR_ORANGE,
                ('K' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseUkraine_7: std::sync::OnceLock<HouseUkraine_7_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseUkraine_7_get() -> &'static HouseTypeClass {
    &HouseUkraine_7.get_or_init(|| unsafe { __static_init_HouseUkraine_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseUkraine_7_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseUkraine_7.get_or_init(|| unsafe { __static_init_HouseUkraine_7() });
    &mut (*(cell as *const HouseUkraine_7_SyncCell<HouseTypeClass> as *mut HouseUkraine_7_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseUSSR_8_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseUSSR_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseUSSR_8_SyncCell<T> {}
unsafe impl<T> Send for HouseUSSR_8_SyncCell<T> {}

unsafe fn __static_init_HouseUSSR_8() -> HouseUSSR_8_SyncCell<HouseTypeClass> {
    HouseUSSR_8_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_USSR,
                c"USSR".as_ptr(),
                372,
                c"RED".as_ptr(),
                0,
                PlayerColorType_PCOLOR_RED,
                ('U' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseUSSR_8: std::sync::OnceLock<HouseUSSR_8_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseUSSR_8_get() -> &'static HouseTypeClass {
    &HouseUSSR_8.get_or_init(|| unsafe { __static_init_HouseUSSR_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseUSSR_8_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseUSSR_8.get_or_init(|| unsafe { __static_init_HouseUSSR_8() });
    &mut (*(cell as *const HouseUSSR_8_SyncCell<HouseTypeClass> as *mut HouseUSSR_8_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseGreece_9_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseGreece_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseGreece_9_SyncCell<T> {}
unsafe impl<T> Send for HouseGreece_9_SyncCell<T> {}

unsafe fn __static_init_HouseGreece_9() -> HouseGreece_9_SyncCell<HouseTypeClass> {
    HouseGreece_9_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_GREECE,
                c"Greece".as_ptr(),
                374,
                c"GRE".as_ptr(),
                0,
                PlayerColorType_PCOLOR_LTBLUE,
                ('G' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseGreece_9: std::sync::OnceLock<HouseGreece_9_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseGreece_9_get() -> &'static HouseTypeClass {
    &HouseGreece_9.get_or_init(|| unsafe { __static_init_HouseGreece_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseGreece_9_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseGreece_9.get_or_init(|| unsafe { __static_init_HouseGreece_9() });
    &mut (*(cell as *const HouseGreece_9_SyncCell<HouseTypeClass> as *mut HouseGreece_9_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTurkey_10_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTurkey_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTurkey_10_SyncCell<T> {}
unsafe impl<T> Send for HouseTurkey_10_SyncCell<T> {}

unsafe fn __static_init_HouseTurkey_10() -> HouseTurkey_10_SyncCell<HouseTypeClass> {
    HouseTurkey_10_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_TURKEY,
                c"Turkey".as_ptr(),
                376,
                c"TRK".as_ptr(),
                0,
                PlayerColorType_PCOLOR_BROWN,
                ('T' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseTurkey_10: std::sync::OnceLock<HouseTurkey_10_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTurkey_10_get() -> &'static HouseTypeClass {
    &HouseTurkey_10.get_or_init(|| unsafe { __static_init_HouseTurkey_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTurkey_10_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseTurkey_10.get_or_init(|| unsafe { __static_init_HouseTurkey_10() });
    &mut (*(cell as *const HouseTurkey_10_SyncCell<HouseTypeClass> as *mut HouseTurkey_10_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseSpain_11_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseSpain_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseSpain_11_SyncCell<T> {}
unsafe impl<T> Send for HouseSpain_11_SyncCell<T> {}

unsafe fn __static_init_HouseSpain_11() -> HouseSpain_11_SyncCell<HouseTypeClass> {
    HouseSpain_11_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_SPAIN,
                c"Spain".as_ptr(),
                371,
                c"SPN".as_ptr(),
                0,
                PlayerColorType_PCOLOR_GOLD,
                ('S' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseSpain_11: std::sync::OnceLock<HouseSpain_11_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseSpain_11_get() -> &'static HouseTypeClass {
    &HouseSpain_11.get_or_init(|| unsafe { __static_init_HouseSpain_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseSpain_11_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseSpain_11.get_or_init(|| unsafe { __static_init_HouseSpain_11() });
    &mut (*(cell as *const HouseSpain_11_SyncCell<HouseTypeClass> as *mut HouseSpain_11_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseGood_12_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseGood_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseGood_12_SyncCell<T> {}
unsafe impl<T> Send for HouseGood_12_SyncCell<T> {}

unsafe fn __static_init_HouseGood_12() -> HouseGood_12_SyncCell<HouseTypeClass> {
    HouseGood_12_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_GOOD,
                c"GoodGuy".as_ptr(),
                458,
                c"GDI".as_ptr(),
                0,
                PlayerColorType_PCOLOR_LTBLUE,
                ('G' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseGood_12: std::sync::OnceLock<HouseGood_12_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseGood_12_get() -> &'static HouseTypeClass {
    &HouseGood_12.get_or_init(|| unsafe { __static_init_HouseGood_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseGood_12_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseGood_12.get_or_init(|| unsafe { __static_init_HouseGood_12() });
    &mut (*(cell as *const HouseGood_12_SyncCell<HouseTypeClass> as *mut HouseGood_12_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseBad_13_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseBad_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseBad_13_SyncCell<T> {}
unsafe impl<T> Send for HouseBad_13_SyncCell<T> {}

unsafe fn __static_init_HouseBad_13() -> HouseBad_13_SyncCell<HouseTypeClass> {
    HouseBad_13_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_BAD,
                c"BadGuy".as_ptr(),
                459,
                c"NOD".as_ptr(),
                0,
                PlayerColorType_PCOLOR_RED,
                ('B' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseBad_13: std::sync::OnceLock<HouseBad_13_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseBad_13_get() -> &'static HouseTypeClass {
    &HouseBad_13.get_or_init(|| unsafe { __static_init_HouseBad_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseBad_13_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseBad_13.get_or_init(|| unsafe { __static_init_HouseBad_13() });
    &mut (*(cell as *const HouseBad_13_SyncCell<HouseTypeClass> as *mut HouseBad_13_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseCivilian_14_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseCivilian_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseCivilian_14_SyncCell<T> {}
unsafe impl<T> Send for HouseCivilian_14_SyncCell<T> {}

unsafe fn __static_init_HouseCivilian_14() -> HouseCivilian_14_SyncCell<HouseTypeClass> {
    HouseCivilian_14_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_NEUTRAL,
                c"Neutral".as_ptr(),
                21,
                c"CIV".as_ptr(),
                0,
                PlayerColorType_PCOLOR_GOLD,
                ('C' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseCivilian_14: std::sync::OnceLock<HouseCivilian_14_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseCivilian_14_get() -> &'static HouseTypeClass {
    &HouseCivilian_14.get_or_init(|| unsafe { __static_init_HouseCivilian_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseCivilian_14_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseCivilian_14.get_or_init(|| unsafe { __static_init_HouseCivilian_14() });
    &mut (*(cell as *const HouseCivilian_14_SyncCell<HouseTypeClass> as *mut HouseCivilian_14_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseJP_15_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseJP_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseJP_15_SyncCell<T> {}
unsafe impl<T> Send for HouseJP_15_SyncCell<T> {}

unsafe fn __static_init_HouseJP_15() -> HouseJP_15_SyncCell<HouseTypeClass> {
    HouseJP_15_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_JP,
                c"Special".as_ptr(),
                22,
                c"JP".as_ptr(),
                0,
                PlayerColorType_PCOLOR_GOLD,
                ('J' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseJP_15: std::sync::OnceLock<HouseJP_15_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseJP_15_get() -> &'static HouseTypeClass {
    &HouseJP_15.get_or_init(|| unsafe { __static_init_HouseJP_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseJP_15_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseJP_15.get_or_init(|| unsafe { __static_init_HouseJP_15() });
    &mut (*(cell as *const HouseJP_15_SyncCell<HouseTypeClass> as *mut HouseJP_15_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseMulti1_16_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseMulti1_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseMulti1_16_SyncCell<T> {}
unsafe impl<T> Send for HouseMulti1_16_SyncCell<T> {}

unsafe fn __static_init_HouseMulti1_16() -> HouseMulti1_16_SyncCell<HouseTypeClass> {
    HouseMulti1_16_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI1,
                c"Multi1".as_ptr(),
                21,
                c"MP1".as_ptr(),
                0,
                PlayerColorType_PCOLOR_GOLD,
                ('M' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseMulti1_16: std::sync::OnceLock<HouseMulti1_16_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti1_16_get() -> &'static HouseTypeClass {
    &HouseMulti1_16.get_or_init(|| unsafe { __static_init_HouseMulti1_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti1_16_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseMulti1_16.get_or_init(|| unsafe { __static_init_HouseMulti1_16() });
    &mut (*(cell as *const HouseMulti1_16_SyncCell<HouseTypeClass> as *mut HouseMulti1_16_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseMulti2_17_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseMulti2_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseMulti2_17_SyncCell<T> {}
unsafe impl<T> Send for HouseMulti2_17_SyncCell<T> {}

unsafe fn __static_init_HouseMulti2_17() -> HouseMulti2_17_SyncCell<HouseTypeClass> {
    HouseMulti2_17_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI2,
                c"Multi2".as_ptr(),
                21,
                c"MP2".as_ptr(),
                0,
                PlayerColorType_PCOLOR_LTBLUE,
                ('M' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseMulti2_17: std::sync::OnceLock<HouseMulti2_17_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti2_17_get() -> &'static HouseTypeClass {
    &HouseMulti2_17.get_or_init(|| unsafe { __static_init_HouseMulti2_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti2_17_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseMulti2_17.get_or_init(|| unsafe { __static_init_HouseMulti2_17() });
    &mut (*(cell as *const HouseMulti2_17_SyncCell<HouseTypeClass> as *mut HouseMulti2_17_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseMulti3_18_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseMulti3_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseMulti3_18_SyncCell<T> {}
unsafe impl<T> Send for HouseMulti3_18_SyncCell<T> {}

unsafe fn __static_init_HouseMulti3_18() -> HouseMulti3_18_SyncCell<HouseTypeClass> {
    HouseMulti3_18_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI3,
                c"Multi3".as_ptr(),
                21,
                c"MP3".as_ptr(),
                0,
                PlayerColorType_PCOLOR_RED,
                ('M' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseMulti3_18: std::sync::OnceLock<HouseMulti3_18_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti3_18_get() -> &'static HouseTypeClass {
    &HouseMulti3_18.get_or_init(|| unsafe { __static_init_HouseMulti3_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti3_18_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseMulti3_18.get_or_init(|| unsafe { __static_init_HouseMulti3_18() });
    &mut (*(cell as *const HouseMulti3_18_SyncCell<HouseTypeClass> as *mut HouseMulti3_18_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseMulti4_19_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseMulti4_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseMulti4_19_SyncCell<T> {}
unsafe impl<T> Send for HouseMulti4_19_SyncCell<T> {}

unsafe fn __static_init_HouseMulti4_19() -> HouseMulti4_19_SyncCell<HouseTypeClass> {
    HouseMulti4_19_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI4,
                c"Multi4".as_ptr(),
                21,
                c"MP4".as_ptr(),
                0,
                PlayerColorType_PCOLOR_GREEN,
                ('M' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseMulti4_19: std::sync::OnceLock<HouseMulti4_19_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti4_19_get() -> &'static HouseTypeClass {
    &HouseMulti4_19.get_or_init(|| unsafe { __static_init_HouseMulti4_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti4_19_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseMulti4_19.get_or_init(|| unsafe { __static_init_HouseMulti4_19() });
    &mut (*(cell as *const HouseMulti4_19_SyncCell<HouseTypeClass> as *mut HouseMulti4_19_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseMulti5_20_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseMulti5_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseMulti5_20_SyncCell<T> {}
unsafe impl<T> Send for HouseMulti5_20_SyncCell<T> {}

unsafe fn __static_init_HouseMulti5_20() -> HouseMulti5_20_SyncCell<HouseTypeClass> {
    HouseMulti5_20_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI5,
                c"Multi5".as_ptr(),
                21,
                c"MP5".as_ptr(),
                0,
                PlayerColorType_PCOLOR_ORANGE,
                ('M' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseMulti5_20: std::sync::OnceLock<HouseMulti5_20_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti5_20_get() -> &'static HouseTypeClass {
    &HouseMulti5_20.get_or_init(|| unsafe { __static_init_HouseMulti5_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti5_20_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseMulti5_20.get_or_init(|| unsafe { __static_init_HouseMulti5_20() });
    &mut (*(cell as *const HouseMulti5_20_SyncCell<HouseTypeClass> as *mut HouseMulti5_20_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseMulti6_21_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseMulti6_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseMulti6_21_SyncCell<T> {}
unsafe impl<T> Send for HouseMulti6_21_SyncCell<T> {}

unsafe fn __static_init_HouseMulti6_21() -> HouseMulti6_21_SyncCell<HouseTypeClass> {
    HouseMulti6_21_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI6,
                c"Multi6".as_ptr(),
                21,
                c"MP6".as_ptr(),
                0,
                PlayerColorType_PCOLOR_GREY,
                ('M' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseMulti6_21: std::sync::OnceLock<HouseMulti6_21_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti6_21_get() -> &'static HouseTypeClass {
    &HouseMulti6_21.get_or_init(|| unsafe { __static_init_HouseMulti6_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti6_21_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseMulti6_21.get_or_init(|| unsafe { __static_init_HouseMulti6_21() });
    &mut (*(cell as *const HouseMulti6_21_SyncCell<HouseTypeClass> as *mut HouseMulti6_21_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseMulti7_22_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseMulti7_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseMulti7_22_SyncCell<T> {}
unsafe impl<T> Send for HouseMulti7_22_SyncCell<T> {}

unsafe fn __static_init_HouseMulti7_22() -> HouseMulti7_22_SyncCell<HouseTypeClass> {
    HouseMulti7_22_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI7,
                c"Multi7".as_ptr(),
                21,
                c"MP7".as_ptr(),
                0,
                PlayerColorType_PCOLOR_BLUE,
                ('M' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseMulti7_22: std::sync::OnceLock<HouseMulti7_22_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti7_22_get() -> &'static HouseTypeClass {
    &HouseMulti7_22.get_or_init(|| unsafe { __static_init_HouseMulti7_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti7_22_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseMulti7_22.get_or_init(|| unsafe { __static_init_HouseMulti7_22() });
    &mut (*(cell as *const HouseMulti7_22_SyncCell<HouseTypeClass> as *mut HouseMulti7_22_SyncCell<HouseTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseMulti8_23_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseMulti8_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseMulti8_23_SyncCell<T> {}
unsafe impl<T> Send for HouseMulti8_23_SyncCell<T> {}

unsafe fn __static_init_HouseMulti8_23() -> HouseMulti8_23_SyncCell<HouseTypeClass> {
    HouseMulti8_23_SyncCell(unsafe { 
        {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI8,
                c"Multi8".as_ptr(),
                21,
                c"MP8".as_ptr(),
                0,
                PlayerColorType_PCOLOR_BROWN,
                ('M' as c_char),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseMulti8_23: std::sync::OnceLock<HouseMulti8_23_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti8_23_get() -> &'static HouseTypeClass {
    &HouseMulti8_23.get_or_init(|| unsafe { __static_init_HouseMulti8_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseMulti8_23_get_mut() -> &'static mut HouseTypeClass {
    let cell = HouseMulti8_23.get_or_init(|| unsafe { __static_init_HouseMulti8_23() });
    &mut (*(cell as *const HouseMulti8_23_SyncCell<HouseTypeClass> as *mut HouseMulti8_23_SyncCell<HouseTypeClass>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *HouseEngland_4_get();
    *HouseGermany_5_get();
    *HouseFrance_6_get();
    *HouseUkraine_7_get();
    *HouseUSSR_8_get();
    *HouseGreece_9_get();
    *HouseTurkey_10_get();
    *HouseSpain_11_get();
    *HouseGood_12_get();
    *HouseBad_13_get();
    *HouseCivilian_14_get();
    *HouseJP_15_get();
    *HouseMulti1_16_get();
    *HouseMulti2_17_get();
    *HouseMulti3_18_get();
    *HouseMulti4_19_get();
    *HouseMulti5_20_get();
    *HouseMulti6_21_get();
    *HouseMulti7_22_get();
    *HouseMulti8_23_get();
}

// ---------------------------------------------------------------------------
// The closure state cpp2rust cannot declare.
//
// `EXTERNS.H:224` (`HouseTypes`), `EXTERNS.H:165` (`ColorRemaps`) and the CRT
// `stricmp` are defined outside the unit. `hdatastub.cpp` carries the same
// state; the harness compares both sides.
pub static mut HouseTypes_3: TFixedIHeapClass = unsafe { std::mem::zeroed() };

static REMAP_MARKER_0: [u8; 256] = { let mut m = [0u8; 256]; m[0] = 1; m };
static REMAP_MARKER_1: [u8; 256] = { let mut m = [0u8; 256]; m[0] = 2; m };
static REMAP_MARKER_2: [u8; 256] = { let mut m = [0u8; 256]; m[0] = 3; m };
static REMAP_MARKER_3: [u8; 256] = { let mut m = [0u8; 256]; m[0] = 4; m };
static REMAP_MARKER_4: [u8; 256] = { let mut m = [0u8; 256]; m[0] = 5; m };
static REMAP_MARKER_5: [u8; 256] = { let mut m = [0u8; 256]; m[0] = 6; m };
static REMAP_MARKER_6: [u8; 256] = { let mut m = [0u8; 256]; m[0] = 7; m };
static REMAP_MARKER_7: [u8; 256] = { let mut m = [0u8; 256]; m[0] = 8; m };
static REMAP_MARKER_8: [u8; 256] = { let mut m = [0u8; 256]; m[0] = 9; m };
static REMAP_MARKER_9: [u8; 256] = { let mut m = [0u8; 256]; m[0] = 10; m };
static REMAP_MARKER_10: [u8; 256] = { let mut m = [0u8; 256]; m[0] = 11; m };

/// `DEFINES.H:3498-3512`'s eleven colour schemes. The real `RemapTable`
/// bytes come from `GLOBALS.CPP`; the unit only stores the address, so the
/// markers stand in and pin the per-colour identity.
pub static mut ColorRemaps_0: [RemapControlType; 11] = [
    RemapControlType { BrightColor: 0, Color: 0, RemapTable: REMAP_MARKER_0.as_ptr(),
        FontRemap: [0; 16], Shadow: 0, Background: 0, Corners: 0, Highlight: 0,
        Box: 0, Bright: 0, Underline: 0, Bar: 0 },
    RemapControlType { BrightColor: 0, Color: 1, RemapTable: REMAP_MARKER_1.as_ptr(),
        FontRemap: [0; 16], Shadow: 0, Background: 0, Corners: 0, Highlight: 0,
        Box: 0, Bright: 0, Underline: 0, Bar: 0 },
    RemapControlType { BrightColor: 0, Color: 2, RemapTable: REMAP_MARKER_2.as_ptr(),
        FontRemap: [0; 16], Shadow: 0, Background: 0, Corners: 0, Highlight: 0,
        Box: 0, Bright: 0, Underline: 0, Bar: 0 },
    RemapControlType { BrightColor: 0, Color: 3, RemapTable: REMAP_MARKER_3.as_ptr(),
        FontRemap: [0; 16], Shadow: 0, Background: 0, Corners: 0, Highlight: 0,
        Box: 0, Bright: 0, Underline: 0, Bar: 0 },
    RemapControlType { BrightColor: 0, Color: 4, RemapTable: REMAP_MARKER_4.as_ptr(),
        FontRemap: [0; 16], Shadow: 0, Background: 0, Corners: 0, Highlight: 0,
        Box: 0, Bright: 0, Underline: 0, Bar: 0 },
    RemapControlType { BrightColor: 0, Color: 5, RemapTable: REMAP_MARKER_5.as_ptr(),
        FontRemap: [0; 16], Shadow: 0, Background: 0, Corners: 0, Highlight: 0,
        Box: 0, Bright: 0, Underline: 0, Bar: 0 },
    RemapControlType { BrightColor: 0, Color: 6, RemapTable: REMAP_MARKER_6.as_ptr(),
        FontRemap: [0; 16], Shadow: 0, Background: 0, Corners: 0, Highlight: 0,
        Box: 0, Bright: 0, Underline: 0, Bar: 0 },
    RemapControlType { BrightColor: 0, Color: 7, RemapTable: REMAP_MARKER_7.as_ptr(),
        FontRemap: [0; 16], Shadow: 0, Background: 0, Corners: 0, Highlight: 0,
        Box: 0, Bright: 0, Underline: 0, Bar: 0 },
    RemapControlType { BrightColor: 0, Color: 8, RemapTable: REMAP_MARKER_8.as_ptr(),
        FontRemap: [0; 16], Shadow: 0, Background: 0, Corners: 0, Highlight: 0,
        Box: 0, Bright: 0, Underline: 0, Bar: 0 },
    RemapControlType { BrightColor: 0, Color: 9, RemapTable: REMAP_MARKER_9.as_ptr(),
        FontRemap: [0; 16], Shadow: 0, Background: 0, Corners: 0, Highlight: 0,
        Box: 0, Bright: 0, Underline: 0, Bar: 0 },
    RemapControlType { BrightColor: 0, Color: 10, RemapTable: REMAP_MARKER_10.as_ptr(),
        FontRemap: [0; 16], Shadow: 0, Background: 0, Corners: 0, Highlight: 0,
        Box: 0, Bright: 0, Underline: 0, Bar: 0 },
];

/// The MSVC CRT `char` case-insensitive compare.
pub unsafe fn stricmp_24(a: *const c_char, b: *const c_char) -> i32 {
    crate::libcshim::cnc_strcasecmp(a, b)
}
