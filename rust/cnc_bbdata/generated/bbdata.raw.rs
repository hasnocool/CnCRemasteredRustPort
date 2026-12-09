extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn _makepath_0(
    mut path: *mut libc::c_char,
    mut _a1: *const libc::c_char,
    mut _a2: *const libc::c_char,
    mut name: *const libc::c_char,
    mut ext: *const libc::c_char,
) {
    (*path.offset((0) as isize)) = ('\0' as libc::c_char);
    (unsafe { strncat_1(path, name, (((260) - (1)) as usize)) });
    if (!(ext).is_null()) && ((*ext.offset((0) as isize)) != 0) {
        (unsafe {
            let ___dest: *mut libc::c_char = path;
            let ___n: usize =
                ((260_usize).wrapping_sub(libc::strlen((path).cast_const()))).wrapping_sub(1_usize);
            strncat_1(___dest, ext, ___n)
        });
    }
}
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
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub const ArmorType_ARMOR_FIRST: ArmorType = 0;
pub type BulletType = libc::c_char;
pub const BulletType_BULLET_NONE: BulletType = -1;
pub const BulletType_BULLET_INVISIBLE: BulletType = 0;
pub const BulletType_BULLET_CANNON: BulletType = 1;
pub const BulletType_BULLET_ACK: BulletType = 2;
pub const BulletType_BULLET_TORPEDO: BulletType = 3;
pub const BulletType_BULLET_FROG: BulletType = 4;
pub const BulletType_BULLET_HEAT_SEEKER: BulletType = 5;
pub const BulletType_BULLET_LASER_GUIDED: BulletType = 6;
pub const BulletType_BULLET_LOBBED: BulletType = 7;
pub const BulletType_BULLET_BOMBLET: BulletType = 8;
pub const BulletType_BULLET_BALLISTIC: BulletType = 9;
pub const BulletType_BULLET_PARACHUTE: BulletType = 10;
pub const BulletType_BULLET_FIREBALL: BulletType = 11;
pub const BulletType_BULLET_DOG: BulletType = 12;
pub const BulletType_BULLET_CATAPULT: BulletType = 13;
pub const BulletType_BULLET_AAMISSILE: BulletType = 14;
pub const BulletType_BULLET_GPS_SATELLITE: BulletType = 15;
pub const BulletType_BULLET_NUKE_UP: BulletType = 16;
pub const BulletType_BULLET_NUKE_DOWN: BulletType = 17;
pub const BulletType_BULLET_COUNT: BulletType = 18;
pub const BulletType_BULLET_FIRST: BulletType = 0;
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
pub struct MFCD {}
impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const libc::c_char) -> *const ::libc::c_void {
        let mut hash: u32 = 2166136261_u32;
        'loop_: while ((*filename) != 0) {
            hash ^= (((*filename) as u8) as u32);
            hash = (hash).wrapping_mul((16777619_u32 as u32));
            filename.postfix_inc();
        }
        return ((((hash) | (1_u32)) as usize) as *const ::libc::c_void);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct ObjectTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [libc::c_char; 24],
    pub FullName: i32,
    pub GraphicName: [libc::c_char; 256],
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsSentient: u32,
    pub IsFootprint: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const ::libc::c_void,
    pub DimensionData: *mut Rect,
    pub RadarIcon: *const ::libc::c_void,
}
impl ObjectTypeClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 24]);
        (&raw mut (*this).FullName).write(0_i32);
        (&raw mut (*this).GraphicName).write([(0 as libc::c_char); 256]);
        (&raw mut (*this).IsCrushable).write(0_u32);
        (&raw mut (*this).IsStealthy).write(0_u32);
        (&raw mut (*this).IsSelectable).write(0_u32);
        (&raw mut (*this).IsLegalTarget).write(0_u32);
        (&raw mut (*this).IsInsignificant).write(0_u32);
        (&raw mut (*this).IsImmune).write(0_u32);
        (&raw mut (*this).IsSentient).write(0_u32);
        (&raw mut (*this).IsFootprint).write(0_u32);
        (&raw mut (*this).Armor).write(0_u8);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).DimensionData).write(std::ptr::null_mut());
        (&raw mut (*this).RadarIcon).write(std::ptr::null());
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut is_sentient: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut is_footprint: bool,
        mut fullname: i32,
        mut name: *const libc::c_char,
    ) {
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 24]);
        (&raw mut (*this).FullName).write(fullname);
        (&raw mut (*this).GraphicName).write([(0 as libc::c_char); 256]);
        (&raw mut (*this).IsCrushable).write((false as u32));
        (&raw mut (*this).IsStealthy).write((is_stealthy as u32));
        (&raw mut (*this).IsSelectable).write((is_selectable as u32));
        (&raw mut (*this).IsLegalTarget).write((is_legal_target as u32));
        (&raw mut (*this).IsInsignificant).write((is_insignificant as u32));
        (&raw mut (*this).IsImmune).write((is_immune as u32));
        (&raw mut (*this).IsSentient).write((is_sentient as u32));
        (&raw mut (*this).IsFootprint).write((is_footprint as u32));
        (&raw mut (*this).Armor).write(ArmorType_ARMOR_NONE);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).DimensionData).write(std::ptr::null_mut());
        (&raw mut (*this).RadarIcon).write(std::ptr::null());
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[libc::c_char; 24]>();
            strncpy_2(___dest, name, ___n)
        });
        (*this).IniName
            [((::std::mem::size_of::<[libc::c_char; 24]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as libc::c_char);
    }
    pub unsafe fn Name(this: *const Self) -> *const libc::c_char {
        return ((*this).IniName).as_ptr();
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe { <ObjectTypeClass>::zero_init() }
    }
}
impl ObjectTypeClass {}
pub type anon_3 = u32;
pub const anon_3_MAX_BULLET_INI_ENTRIES: anon_3 = 32;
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
pub struct CCINIClass_BulletIniEntry {
    pub Section: *const libc::c_char,
    pub Name: *const libc::c_char,
    pub Value: *const libc::c_char,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CCINIClass {
    pub Entries: [CCINIClass_BulletIniEntry; 32],
    pub Count: i32,
}
impl CCINIClass {
    pub unsafe fn Put_String(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut value: *const libc::c_char,
    ) -> bool {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).Count)) {
                'for_body: {
                    if ((libc::strcmp((*this).Entries[(index) as usize].Section, section)) == (0))
                        && ((libc::strcmp((*this).Entries[(index) as usize].Name, entry)) == (0))
                    {
                        (*this).Entries[(index) as usize].Value = value;
                        return true;
                    }
                }
                index.postfix_inc();
            }
        }
        if (((*this).Count) >= (anon_3_MAX_BULLET_INI_ENTRIES as i32)) {
            return false;
        }
        (*this).Entries[((*this).Count) as usize].Section = section;
        (*this).Entries[((*this).Count) as usize].Name = entry;
        (*this).Entries[((*this).Count) as usize].Value = value;
        (*this).Count.postfix_inc();
        return true;
    }
    pub unsafe fn Find_Entry(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
    ) -> *const CCINIClass_BulletIniEntry {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).Count)) {
                'for_body: {
                    if ((libc::strcmp((*this).Entries[(index) as usize].Section, section)) == (0)) {
                        if ((entry).is_null())
                            || ((libc::strcmp((*this).Entries[(index) as usize].Name, entry))
                                == (0))
                        {
                            return (&(*this).Entries[(index) as usize]
                                as *const CCINIClass_BulletIniEntry);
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
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
    ) -> bool {
        if (entry).is_null() {
            return (!((unsafe { CCINIClass::Find_Entry(this, section, std::ptr::null()) })
                .is_null()));
        }
        return (!((unsafe { CCINIClass::Find_Entry(this, section, entry) }).is_null()));
    }
    pub unsafe fn Get_Int(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: i32,
    ) -> i32 {
        if ((section).is_null()) || ((entry).is_null()) {
            return (defvalue);
        }
        let mut entryptr: *const CCINIClass_BulletIniEntry =
            (unsafe { CCINIClass::Find_Entry(this, section, entry) });
        if (!(entryptr).is_null()) && (!(((*entryptr).Value).is_null())) {
            defvalue = (unsafe { CCINIClass::Parse_Int((*entryptr).Value) });
        }
        return (defvalue);
    }
    pub unsafe fn Parse_Hex(mut text: *const libc::c_char, mut count: i32) -> i32 {
        let mut value: i32 = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (count)) && ((*text.offset((index) as isize)) != 0) {
                'for_body: {
                    let mut digit: libc::c_char = (*text.offset((index) as isize));
                    let mut number: i32 = 0_i32;
                    if ((digit as i32) >= (('0' as libc::c_char) as i32))
                        && ((digit as i32) <= (('9' as libc::c_char) as i32))
                    {
                        number = ((digit as i32) - (('0' as libc::c_char) as i32));
                    } else if ((digit as i32) >= (('a' as libc::c_char) as i32))
                        && ((digit as i32) <= (('f' as libc::c_char) as i32))
                    {
                        number = (((digit as i32) - (('a' as libc::c_char) as i32)) + (10));
                    } else if ((digit as i32) >= (('A' as libc::c_char) as i32))
                        && ((digit as i32) <= (('F' as libc::c_char) as i32))
                    {
                        number = (((digit as i32) - (('A' as libc::c_char) as i32)) + (10));
                    } else {
                        break 'loop_;
                    }
                    value = (((value) * (16)) + (number));
                }
                index.postfix_inc();
            }
        }
        return (value);
    }
    pub unsafe fn Parse_Int(mut text: *const libc::c_char) -> i32 {
        if (((*text) as i32) == (('$' as libc::c_char) as i32)) {
            return (unsafe { CCINIClass::Parse_Hex(text.offset((1) as isize), 64) });
        }
        let mut length: i32 = ((libc::strlen(text)) as i32);
        if ((length) > (0))
            && ((((*text.offset(((length) - (1)) as isize)) as i32)
                == (('h' as libc::c_char) as i32))
                || (((*text.offset(((length) - (1)) as isize)) as i32)
                    == (('H' as libc::c_char) as i32)))
        {
            return (unsafe { CCINIClass::Parse_Hex(text, ((length) - (1))) });
        }
        return (unsafe { atoi_4(text) });
    }
    pub unsafe fn Get_Bool(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: bool,
    ) -> bool {
        if ((section).is_null()) || ((entry).is_null()) {
            return (defvalue);
        }
        let mut entryptr: *const CCINIClass_BulletIniEntry =
            (unsafe { CCINIClass::Find_Entry(this, section, entry) });
        if (!(entryptr).is_null()) && (!(((*entryptr).Value).is_null())) {
            'switch: {
                match { ((*(*entryptr).Value) as i32) } {
                    __v if __v == (('Y' as libc::c_char) as i32)
                        || __v == (('y' as libc::c_char) as i32)
                        || __v == (('T' as libc::c_char) as i32)
                        || __v == (('t' as libc::c_char) as i32)
                        || __v == (('1' as libc::c_char) as i32) =>
                    {
                        return (true);
                    }
                    __v if __v == (('N' as libc::c_char) as i32)
                        || __v == (('n' as libc::c_char) as i32)
                        || __v == (('F' as libc::c_char) as i32)
                        || __v == (('f' as libc::c_char) as i32)
                        || __v == (('0' as libc::c_char) as i32) =>
                    {
                        return (false);
                    }
                    _ => {}
                }
            };
        }
        return (defvalue);
    }
    pub unsafe fn Get_String(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: *const libc::c_char,
        mut buffer: *mut libc::c_char,
        mut size: i32,
    ) -> i32 {
        if ((section).is_null()) || ((entry).is_null()) {
            if (!((buffer).is_null())) && ((size) > (0)) {
                (*buffer.offset((0) as isize)) = ('\0' as libc::c_char);
            }
            return (0);
        }
        let mut entryptr: *const CCINIClass_BulletIniEntry =
            (unsafe { CCINIClass::Find_Entry(this, section, entry) });
        if !(entryptr).is_null() {
            if !((*entryptr).Value).is_null() {
                defvalue = (*entryptr).Value;
            }
        }
        if ((buffer).is_null()) || (!(size != 0)) {
            return (0);
        } else if (defvalue).is_null() {
            (*buffer.offset((0) as isize)) = ('\0' as libc::c_char);
            return (0);
        } else if (((buffer).cast_const()) == (defvalue)) {
            return ((libc::strlen((buffer).cast_const())) as i32);
        } else {
            (unsafe { strncpy_2(buffer, defvalue, (size as usize)) });
            (*buffer.offset(((size) - (1)) as isize)) = ('\0' as libc::c_char);
            let mut first: i32 = 0;
            'loop_: while ((*buffer.offset((first) as isize)) != 0)
                && ((unsafe { isspace_5(((*buffer.offset((first) as isize)) as i32)) }) != 0)
            {
                first.postfix_inc();
            }
            if (first != 0) {
                let mut index: i32 = 0;
                'loop_: while ((*buffer.offset(((first) + (index)) as isize)) != 0) {
                    (*buffer.offset((index) as isize)) =
                        (*buffer.offset(((first) + (index)) as isize));
                    index.postfix_inc();
                }
                (*buffer.offset((index) as isize)) = ('\0' as libc::c_char);
            }
            let mut last: i32 = (((libc::strlen((buffer).cast_const())) as i32) - (1));
            'loop_: while ((last) >= (0))
                && ((unsafe { isspace_5(((*buffer.offset((last) as isize)) as i32)) }) != 0)
            {
                (*buffer.offset((last) as isize)) = ('\0' as libc::c_char);
                last.postfix_dec();
            }
            return ((libc::strlen((buffer).cast_const())) as i32);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl DefaultConstructibleUnsafe for CCINIClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Entries).write([<CCINIClass_BulletIniEntry>::default(); 32]);
        (&raw mut (*this).Count).write(0);
    }
}
impl Default for CCINIClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCINIClass = <CCINIClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type anon_6 = u32;
pub const anon_6_BULLET_HEAP_CAPACITY: anon_6 = 18;
pub const anon_6_BULLET_HEAP_SLOT: anon_6 = 512;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union BulletHeapStorage {
    pub Bytes: [u8; 9216],
    pub Alignment: *mut ::libc::c_void,
}
impl Default for BulletHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct TFixedIHeapClass {
    Storage: BulletHeapStorage,
    FreeFlag: [bool; 18],
    ActivePointers: [*mut BulletTypeClass; 18],
    ActiveCount: i32,
    Size: i32,
}
impl TFixedIHeapClass {
    pub unsafe fn ID(this: *const Self, mut pointer: *const BulletTypeClass) -> i32 {
        if (!(pointer).is_null()) && ((*this).Size != 0) {
            return ((((((pointer as *const libc::c_char) as usize
                - ((*this).Storage.Bytes.as_ptr() as *const libc::c_char) as usize)
                / ::std::mem::size_of::<libc::c_char>()) as i64)
                / ((*this).Size as i64)) as i32);
        }
        return (-1_i32);
    }
    pub unsafe fn Alloc(this: *mut Self) -> *mut BulletTypeClass {
        if (((*this).ActiveCount) < (anon_6_BULLET_HEAP_CAPACITY as i32)) {
            let mut index: i32 = -1_i32;
            {
                let mut scan: i32 = 0;
                'loop_: while ((scan) < (anon_6_BULLET_HEAP_CAPACITY as i32)) {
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
                let mut pointer: *mut BulletTypeClass = (((*this)
                    .Storage
                    .Bytes
                    .as_mut_ptr()
                    .offset(((index) * ((*this).Size)) as isize))
                    as *mut BulletTypeClass);
                (*this).ActivePointers[(((*this).ActiveCount) - (1)) as usize] = pointer;
                {
                    let mut __tmp_0 = { (pointer as *mut ::libc::c_void) };
                    let byte_0 = __tmp_0 as *mut u8;
                    for offset in 0..((*this).Size as usize) {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_0
                };
                return (pointer);
            }
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn Free(this: *mut Self, mut pointer: *mut BulletTypeClass) -> i32 {
        if (!(pointer).is_null()) && ((*this).ActiveCount != 0) {
            let mut index: i32 =
                (unsafe { TFixedIHeapClass::ID((this).cast_const(), (pointer).cast_const()) });
            if ((index) >= (0)) && ((index) < (anon_6_BULLET_HEAP_CAPACITY as i32)) {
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
                                        'loop_: while ((shift) < ((*this).ActiveCount)) {
                                            'for_body: {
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
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut BulletTypeClass {
        return (*this).ActivePointers[(index) as usize];
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Capacity(this: *const Self) -> i32 {
        return (anon_6_BULLET_HEAP_CAPACITY as i32);
    }
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Storage).write(<BulletHeapStorage>::default());
        (&raw mut (*this).FreeFlag).write([false; 18]);
        (&raw mut (*this).ActivePointers).write([std::ptr::null_mut(); 18]);
        (&raw mut (*this).ActiveCount).write(0);
        (&raw mut (*this).Size).write((anon_6_BULLET_HEAP_SLOT as i32));
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_6_BULLET_HEAP_CAPACITY as i32)) {
                'for_body: {
                    (*this).FreeFlag[(index) as usize] = false;
                    (*this).ActivePointers[(index) as usize] = std::ptr::null_mut();
                }
                index.postfix_inc();
            }
        }
    }
}
impl DestructibleUnsafe for TFixedIHeapClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct NoInitClass {}
impl DefaultConstructibleUnsafe for NoInitClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for NoInitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NoInitClass = <NoInitClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
#[cpp_from(*const libc::c_char , construct_2, value)]
pub struct BulletTypeClass {
    pub IsHigh: u32,
    pub IsShadow: u32,
    pub IsArcing: u32,
    pub IsDropping: u32,
    pub IsInvisible: u32,
    pub IsProximityArmed: u32,
    pub IsFlameEquipped: u32,
    pub IsFueled: u32,
    pub IsFaceless: u32,
    pub IsInaccurate: u32,
    pub IsTranslucent: u32,
    pub IsAntiAircraft: u32,
    pub IsAntiGround: u32,
    pub IsAntiSub: u32,
    pub IsDegenerate: u32,
    pub IsSubSurface: u32,
    pub IsParachuted: u32,
    pub IsGigundo: u32,
    pub Type: BulletType,
    pub ROT: u8,
    pub Arming: i32,
    pub Tumble: i32,
}
impl BulletTypeClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).IsHigh).write(0_u32);
        (&raw mut (*this).IsShadow).write(0_u32);
        (&raw mut (*this).IsArcing).write(0_u32);
        (&raw mut (*this).IsDropping).write(0_u32);
        (&raw mut (*this).IsInvisible).write(0_u32);
        (&raw mut (*this).IsProximityArmed).write(0_u32);
        (&raw mut (*this).IsFlameEquipped).write(0_u32);
        (&raw mut (*this).IsFueled).write(0_u32);
        (&raw mut (*this).IsFaceless).write(0_u32);
        (&raw mut (*this).IsInaccurate).write(0_u32);
        (&raw mut (*this).IsTranslucent).write(0_u32);
        (&raw mut (*this).IsAntiAircraft).write(0_u32);
        (&raw mut (*this).IsAntiGround).write(0_u32);
        (&raw mut (*this).IsAntiSub).write(0_u32);
        (&raw mut (*this).IsDegenerate).write(0_u32);
        (&raw mut (*this).IsSubSurface).write(0_u32);
        (&raw mut (*this).IsParachuted).write(0_u32);
        (&raw mut (*this).IsGigundo).write(0_u32);
        (&raw mut (*this).Type).write((0 as libc::c_char));
        (&raw mut (*this).ROT).write(0_u8);
        (&raw mut (*this).Arming).write(0_i32);
        (&raw mut (*this).Tumble).write(0_i32);
    }
    pub unsafe fn construct_2(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).IsHigh).write((false as u32));
        (&raw mut (*this).IsShadow).write((true as u32));
        (&raw mut (*this).IsArcing).write((false as u32));
        (&raw mut (*this).IsDropping).write((false as u32));
        (&raw mut (*this).IsInvisible).write((false as u32));
        (&raw mut (*this).IsProximityArmed).write((false as u32));
        (&raw mut (*this).IsFlameEquipped).write((false as u32));
        (&raw mut (*this).IsFueled).write((false as u32));
        (&raw mut (*this).IsFaceless).write((true as u32));
        (&raw mut (*this).IsInaccurate).write((false as u32));
        (&raw mut (*this).IsTranslucent).write((false as u32));
        (&raw mut (*this).IsAntiAircraft).write((false as u32));
        (&raw mut (*this).IsAntiGround).write((true as u32));
        (&raw mut (*this).IsAntiSub).write((false as u32));
        (&raw mut (*this).IsDegenerate).write((false as u32));
        (&raw mut (*this).IsSubSurface).write((false as u32));
        (&raw mut (*this).IsParachuted).write((false as u32));
        (&raw mut (*this).IsGigundo).write((false as u32));
        (&raw mut (*this).Type).write((((*this).ID) as BulletType));
        (&raw mut (*this).ROT).write(0_u8);
        (&raw mut (*this).Arming).write(0);
        (&raw mut (*this).Tumble).write(0);
    }
    pub unsafe fn operator_new_4(
        mut _a0: usize,
        mut ptr: *mut ::libc::c_void,
    ) -> *mut ::libc::c_void {
        return (ptr);
    }
}
pub static mut BulletTypes_7: std::cell::LazyCell<TFixedIHeapClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: TFixedIHeapClass = <TFixedIHeapClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut BulletTypes_7,
                ))
            });
            __static
        }
    });
impl BulletTypeClass {}
impl BulletTypeClass {
    pub unsafe fn operator_new_3(mut _a0: usize) -> *mut ::libc::c_void {
        return ((unsafe {
            TFixedIHeapClass::Alloc(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BulletTypes_7)),
            )
        }) as *mut ::libc::c_void);
    }
}
impl BulletTypeClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        (unsafe {
            TFixedIHeapClass::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BulletTypes_7)),
                (ptr as *mut BulletTypeClass),
            )
        });
    }
}
impl BulletTypeClass {
    pub unsafe fn Init_Heap() {
        {
            let __p: *mut BulletTypeClass = Box::leak(Box::new(<BulletTypeClass>::zero_init()));
            BulletTypeClass::construct_3(__p, c"Invisible".as_ptr());
            __p
        };
        {
            let __p: *mut BulletTypeClass = Box::leak(Box::new(<BulletTypeClass>::zero_init()));
            BulletTypeClass::construct_3(__p, c"Cannon".as_ptr());
            __p
        };
        {
            let __p: *mut BulletTypeClass = Box::leak(Box::new(<BulletTypeClass>::zero_init()));
            BulletTypeClass::construct_3(__p, c"Ack".as_ptr());
            __p
        };
        {
            let __p: *mut BulletTypeClass = Box::leak(Box::new(<BulletTypeClass>::zero_init()));
            BulletTypeClass::construct_3(__p, c"Torpedo".as_ptr());
            __p
        };
        {
            let __p: *mut BulletTypeClass = Box::leak(Box::new(<BulletTypeClass>::zero_init()));
            BulletTypeClass::construct_3(__p, c"FROG".as_ptr());
            __p
        };
        {
            let __p: *mut BulletTypeClass = Box::leak(Box::new(<BulletTypeClass>::zero_init()));
            BulletTypeClass::construct_3(__p, c"HeatSeeker".as_ptr());
            __p
        };
        {
            let __p: *mut BulletTypeClass = Box::leak(Box::new(<BulletTypeClass>::zero_init()));
            BulletTypeClass::construct_3(__p, c"LaserGuided".as_ptr());
            __p
        };
        {
            let __p: *mut BulletTypeClass = Box::leak(Box::new(<BulletTypeClass>::zero_init()));
            BulletTypeClass::construct_3(__p, c"Lobbed".as_ptr());
            __p
        };
        {
            let __p: *mut BulletTypeClass = Box::leak(Box::new(<BulletTypeClass>::zero_init()));
            BulletTypeClass::construct_3(__p, c"Bomblet".as_ptr());
            __p
        };
        {
            let __p: *mut BulletTypeClass = Box::leak(Box::new(<BulletTypeClass>::zero_init()));
            BulletTypeClass::construct_3(__p, c"Ballistic".as_ptr());
            __p
        };
        {
            let __p: *mut BulletTypeClass = Box::leak(Box::new(<BulletTypeClass>::zero_init()));
            BulletTypeClass::construct_3(__p, c"Parachute".as_ptr());
            __p
        };
        {
            let __p: *mut BulletTypeClass = Box::leak(Box::new(<BulletTypeClass>::zero_init()));
            BulletTypeClass::construct_3(__p, c"Fireball".as_ptr());
            __p
        };
        {
            let __p: *mut BulletTypeClass = Box::leak(Box::new(<BulletTypeClass>::zero_init()));
            BulletTypeClass::construct_3(__p, c"LeapDog".as_ptr());
            __p
        };
        {
            let __p: *mut BulletTypeClass = Box::leak(Box::new(<BulletTypeClass>::zero_init()));
            BulletTypeClass::construct_3(__p, c"Catapult".as_ptr());
            __p
        };
        {
            let __p: *mut BulletTypeClass = Box::leak(Box::new(<BulletTypeClass>::zero_init()));
            BulletTypeClass::construct_3(__p, c"AAMissile".as_ptr());
            __p
        };
        {
            let __p: *mut BulletTypeClass = Box::leak(Box::new(<BulletTypeClass>::zero_init()));
            BulletTypeClass::construct_3(__p, c"GPSSatellite".as_ptr());
            __p
        };
        {
            let __p: *mut BulletTypeClass = Box::leak(Box::new(<BulletTypeClass>::zero_init()));
            BulletTypeClass::construct_3(__p, c"NukeUp".as_ptr());
            __p
        };
        {
            let __p: *mut BulletTypeClass = Box::leak(Box::new(<BulletTypeClass>::zero_init()));
            BulletTypeClass::construct_3(__p, c"NukeDown".as_ptr());
            __p
        };
    }
}
impl BulletTypeClass {
    pub unsafe fn One_Time() {
        {
            let mut index: i32 = (BulletType_BULLET_FIRST as i32);
            'loop_: while ((index) < (BulletType_BULLET_COUNT as i32)) {
                'for_body: {
                    let bullet: *const BulletTypeClass =
                        (unsafe { BulletTypeClass::As_Reference(((index) as BulletType)) });
                    let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
                    if !((*bullet).IsInvisible != 0) {
                        (unsafe {
                            _makepath_0(
                                fullname.as_mut_ptr(),
                                std::ptr::null(),
                                std::ptr::null(),
                                (*bullet).GraphicName.as_ptr(),
                                c".SHP".as_ptr(),
                            )
                        });
                        (*(&raw const (*bullet).ImageData).cast_mut()) =
                            (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                    }
                }
                index.postfix_inc();
            }
        }
    }
}
impl BulletTypeClass {
    pub unsafe fn As_Reference(mut type_: BulletType) -> *mut BulletTypeClass {
        return &mut (*(unsafe {
            TFixedIHeapClass::Ptr(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut BulletTypes_7)),
                (type_ as i32),
            )
        }));
    }
}
impl BulletTypeClass {
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present(
                &raw const (*ini),
                (unsafe { ObjectTypeClass::Name(this) }),
                std::ptr::null(),
            )
        }) {
            (*this).Arming = (unsafe {
                let _section: *const libc::c_char = (unsafe { ObjectTypeClass::Name(this) });
                let _defvalue: i32 = (*this).Arming;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"Arm".as_ptr(), _defvalue)
            });
            (*this).ROT = ((unsafe {
                let _section: *const libc::c_char = (unsafe { ObjectTypeClass::Name(this) });
                let _defvalue: i32 = ((*this).ROT as i32);
                CCINIClass::Get_Int(&raw const (*ini), _section, c"ROT".as_ptr(), _defvalue)
            }) as u8);
            (*this).Tumble = (unsafe {
                let _section: *const libc::c_char = (unsafe { ObjectTypeClass::Name(this) });
                let _defvalue: i32 = (*this).Tumble;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"Frames".as_ptr(), _defvalue)
            });
            (*this).IsHigh = ((unsafe {
                let _section: *const libc::c_char = (unsafe { ObjectTypeClass::Name(this) });
                let _defvalue: bool = ((*this).IsHigh != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"High".as_ptr(), _defvalue)
            }) as u32);
            (*this).IsShadow = ((unsafe {
                let _section: *const libc::c_char = (unsafe { ObjectTypeClass::Name(this) });
                let _defvalue: bool = ((*this).IsShadow != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Shadow".as_ptr(), _defvalue)
            }) as u32);
            (*this).IsArcing = ((unsafe {
                let _section: *const libc::c_char = (unsafe { ObjectTypeClass::Name(this) });
                let _defvalue: bool = ((*this).IsArcing != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Arcing".as_ptr(), _defvalue)
            }) as u32);
            (*this).IsDropping = ((unsafe {
                let _section: *const libc::c_char = (unsafe { ObjectTypeClass::Name(this) });
                let _defvalue: bool = ((*this).IsDropping != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Dropping".as_ptr(), _defvalue)
            }) as u32);
            (*this).IsInvisible = ((unsafe {
                let _section: *const libc::c_char = (unsafe { ObjectTypeClass::Name(this) });
                let _defvalue: bool = ((*this).IsInvisible != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Inviso".as_ptr(), _defvalue)
            }) as u32);
            (*this).IsProximityArmed = ((unsafe {
                let _section: *const libc::c_char = (unsafe { ObjectTypeClass::Name(this) });
                let _defvalue: bool = ((*this).IsProximityArmed != 0);
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    _section,
                    c"Proximity".as_ptr(),
                    _defvalue,
                )
            }) as u32);
            (*this).IsFlameEquipped = ((unsafe {
                let _section: *const libc::c_char = (unsafe { ObjectTypeClass::Name(this) });
                let _defvalue: bool = ((*this).IsFlameEquipped != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Animates".as_ptr(), _defvalue)
            }) as u32);
            (*this).IsFueled = ((unsafe {
                let _section: *const libc::c_char = (unsafe { ObjectTypeClass::Name(this) });
                let _defvalue: bool = ((*this).IsFueled != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Ranged".as_ptr(), _defvalue)
            }) as u32);
            (*this).IsInaccurate = ((unsafe {
                let _section: *const libc::c_char = (unsafe { ObjectTypeClass::Name(this) });
                let _defvalue: bool = ((*this).IsInaccurate != 0);
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    _section,
                    c"Inaccuate".as_ptr(),
                    _defvalue,
                )
            }) as u32);
            (*this).IsAntiAircraft = ((unsafe {
                let _section: *const libc::c_char = (unsafe { ObjectTypeClass::Name(this) });
                let _defvalue: bool = ((*this).IsAntiAircraft != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"AA".as_ptr(), _defvalue)
            }) as u32);
            (*this).IsAntiGround = ((unsafe {
                let _section: *const libc::c_char = (unsafe { ObjectTypeClass::Name(this) });
                let _defvalue: bool = ((*this).IsAntiGround != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"AG".as_ptr(), _defvalue)
            }) as u32);
            (*this).IsAntiSub = ((unsafe {
                let _section: *const libc::c_char = (unsafe { ObjectTypeClass::Name(this) });
                let _defvalue: bool = ((*this).IsAntiSub != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"ASW".as_ptr(), _defvalue)
            }) as u32);
            (*this).IsDegenerate = ((unsafe {
                let _section: *const libc::c_char = (unsafe { ObjectTypeClass::Name(this) });
                let _defvalue: bool = ((*this).IsDegenerate != 0);
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    _section,
                    c"Degenerates".as_ptr(),
                    _defvalue,
                )
            }) as u32);
            (*this).IsSubSurface = ((unsafe {
                let _section: *const libc::c_char = (unsafe { ObjectTypeClass::Name(this) });
                let _defvalue: bool = ((*this).IsSubSurface != 0);
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    _section,
                    c"UnderWater".as_ptr(),
                    _defvalue,
                )
            }) as u32);
            (*this).IsParachuted = ((unsafe {
                let _section: *const libc::c_char = (unsafe { ObjectTypeClass::Name(this) });
                let _defvalue: bool = ((*this).IsParachuted != 0);
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    _section,
                    c"Parachuted".as_ptr(),
                    _defvalue,
                )
            }) as u32);
            (*this).IsFaceless = (!(unsafe {
                let _section: *const libc::c_char = (unsafe { ObjectTypeClass::Name(this) });
                let _defvalue: bool = !((*this).IsFaceless != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Rotates".as_ptr(), _defvalue)
            }) as u32);
            (*this).IsTranslucent = ((unsafe {
                let _section: *const libc::c_char = (unsafe { ObjectTypeClass::Name(this) });
                let _defvalue: bool = ((*this).IsTranslucent != 0);
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    _section,
                    c"Translucent".as_ptr(),
                    _defvalue,
                )
            }) as u32);
            (*this).IsGigundo = ((unsafe {
                let _section: *const libc::c_char = (unsafe { ObjectTypeClass::Name(this) });
                let _defvalue: bool = ((*this).IsGigundo != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Gigundo".as_ptr(), _defvalue)
            }) as u32);
            (unsafe {
                let _section: *const libc::c_char = (unsafe { ObjectTypeClass::Name(this) });
                let _defvalue: *const libc::c_char =
                    ((*this).GraphicName.as_mut_ptr()).cast_const();
                let _buffer: *mut libc::c_char = (*this).GraphicName.as_mut_ptr();
                let _size: i32 = (::std::mem::size_of::<[libc::c_char; 256]>() as i32);
                CCINIClass::Get_String(
                    &raw const (*ini),
                    _section,
                    c"Image".as_ptr(),
                    _defvalue,
                    _buffer,
                    _size,
                )
            });
            return (true);
        }
        return (false);
    }
}
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct Rect;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const BulletTypes_7);
}
