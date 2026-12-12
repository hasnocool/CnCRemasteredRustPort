extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 1;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 2;
pub const RTTIType_RTTI_UNIT: RTTIType = 3;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 4;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 5;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BUILDING: RTTIType = 7;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 8;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 9;
pub const RTTIType_RTTI_ABSTRACTTYPE: RTTIType = 10;
pub const RTTIType_RTTI_ANIM: RTTIType = 11;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 12;
pub const RTTIType_RTTI_BULLET: RTTIType = 13;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 14;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 15;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;
pub const RTTIType_RTTI_SMUDGE: RTTIType = 17;
pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 18;
pub const RTTIType_RTTI_TEAM: RTTIType = 19;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 20;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 21;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 22;
pub const RTTIType_RTTI_OBJECT: RTTIType = 23;
pub const RTTIType_RTTI_SPECIAL: RTTIType = 24;
pub type HousesType = libc::c_char;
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
pub type MoveType = u8;
pub const MoveType_MOVE_OK: MoveType = 0;
pub const MoveType_MOVE_CLOAK: MoveType = 1;
pub const MoveType_MOVE_MOVING_BLOCK: MoveType = 2;
pub const MoveType_MOVE_DESTROYABLE: MoveType = 3;
pub const MoveType_MOVE_TEMP: MoveType = 4;
pub const MoveType_MOVE_NO: MoveType = 5;
pub const MoveType_MOVE_COUNT: MoveType = 6;
pub type FacingType = libc::c_char;
pub const FacingType_FACING_NONE: FacingType = -1;
pub const FacingType_FACING_N: FacingType = 0;
pub const FacingType_FACING_NE: FacingType = 1;
pub const FacingType_FACING_E: FacingType = 2;
pub const FacingType_FACING_SE: FacingType = 3;
pub const FacingType_FACING_S: FacingType = 4;
pub const FacingType_FACING_SW: FacingType = 5;
pub const FacingType_FACING_W: FacingType = 6;
pub const FacingType_FACING_NW: FacingType = 7;
pub const FacingType_FACING_COUNT: FacingType = 8;
pub const FacingType_FACING_FIRST: FacingType = 0;
pub type DirType = u8;
pub const DirType_DIR_MIN: DirType = 0;
pub const DirType_DIR_N: DirType = 0;
pub const DirType_DIR_NE: DirType = 32;
pub const DirType_DIR_E: DirType = 64;
pub const DirType_DIR_SE: DirType = 96;
pub const DirType_DIR_S: DirType = 128;
pub const DirType_DIR_SW: DirType = 160;
pub const DirType_DIR_SW_X1: DirType = 152;
pub const DirType_DIR_SW_X2: DirType = 144;
pub const DirType_DIR_W: DirType = 192;
pub const DirType_DIR_NW: DirType = 224;
pub const DirType_DIR_MAX: DirType = 254;
pub unsafe fn Coord_X_0(mut coord: u32) -> i32 {
    return (((((((coord) as i32) as i64) & (65535_i64)) as u16) as i16) as i32);
}
pub unsafe fn Coord_Y_1(mut coord: u32) -> i32 {
    return (((((coord) as u32) >> (16)) as i16) as i32);
}
pub unsafe fn Cell_X_2(mut cell: i16) -> i32 {
    return (((cell as u32) & (63_u32)) as i32);
}
pub unsafe fn Cell_Y_3(mut cell: i16) -> i32 {
    return (((cell as u32) >> (6)) as i32);
}
pub unsafe fn Coord_Cell_4(mut coord: u32) -> i16 {
    return ((((((*(((&mut coord as *mut u32) as *mut u16).offset((1) as isize))) as i32)
        & (65280))
        >> (2))
        | ((*(((&mut coord as *mut u32) as *mut u8).offset((1) as isize))) as i32))
        as i16);
}
pub unsafe fn Distance_5(mut coord1: u32, mut coord2: u32) -> i32 {
    let mut diff1: i32 = 0_i32;
    let mut diff2: i32 = 0_i32;
    diff1 = ((unsafe { Coord_Y_1(coord1) }) - (unsafe { Coord_Y_1(coord2) }));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    diff2 = ((unsafe { Coord_X_0(coord1) }) - (unsafe { Coord_X_0(coord2) }));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return ((diff1) + ((diff2) >> (1)));
    }
    return ((diff2) + ((diff1) >> (1)));
}
pub unsafe fn Distance_6(mut coord1: i16, mut coord2: i16) -> i32 {
    let mut diff1: i32 = 0_i32;
    let mut diff2: i32 = 0_i32;
    diff1 = ((unsafe { Cell_Y_3(coord1) }) - (unsafe { Cell_Y_3(coord2) }));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    diff2 = ((unsafe { Cell_X_2(coord1) }) - (unsafe { Cell_X_2(coord2) }));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return ((diff1) + ((diff2) >> (1)));
    }
    return ((diff2) + ((diff1) >> (1)));
}
pub type BSizeType = libc::c_char;
pub const BSizeType_BSIZE_NONE: BSizeType = -1;
pub const BSizeType_BSIZE_11: BSizeType = 0;
pub const BSizeType_BSIZE_21: BSizeType = 1;
pub const BSizeType_BSIZE_12: BSizeType = 2;
pub const BSizeType_BSIZE_22: BSizeType = 3;
pub const BSizeType_BSIZE_23: BSizeType = 4;
pub const BSizeType_BSIZE_32: BSizeType = 5;
pub const BSizeType_BSIZE_33: BSizeType = 6;
pub const BSizeType_BSIZE_42: BSizeType = 7;
pub const BSizeType_BSIZE_55: BSizeType = 8;
pub const BSizeType_BSIZE_COUNT: BSizeType = 9;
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
pub struct BuildingTypeClass {
    pub Size: i32,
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
pub struct BuildingClass {
    pub IsActive: u32,
    pub Class: *const BuildingTypeClass,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign, move_assign)]
pub struct AbstractTypeClass {
    pub IniName: [libc::c_char; 9],
    pub Name: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut name: i32, mut ini: *const libc::c_char) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).Name).write(0_i32);
        (*this).Name = name;
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[libc::c_char; 9]>();
            strncpy_7(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[libc::c_char; 9]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as libc::c_char);
    }
    pub unsafe fn Set_Name(this: *const Self, mut buf: *const libc::c_char) {
        (unsafe {
            let ___dest: *mut libc::c_char = ((*this).IniName.as_ptr() as *mut libc::c_char);
            let ___n: usize = ::std::mem::size_of::<[libc::c_char; 9]>();
            strncpy_7(___dest, buf, ___n)
        });
        (*(&raw const (*this).IniName
            [((::std::mem::size_of::<[libc::c_char; 9]>() as usize).wrapping_sub(1_usize))])
            .cast_mut()) = ('\0' as libc::c_char);
    }
}
impl DefaultConstructibleUnsafe for AbstractTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).Name).write(0_i32);
    }
}
impl Default for AbstractTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AbstractTypeClass = <AbstractTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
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
pub struct AbstractClass {
    pub Coord: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding: [u8; 8],
}
impl AbstractClass {
    pub unsafe fn Direction_6(this: *const Self, mut object: *const AbstractClass) -> DirType {
        return (unsafe {
            Direction_8(
                (unsafe { (*this).Center_Coord() }),
                (unsafe { (*object).Target_Coord() }),
            )
        });
    }
    pub unsafe fn Direction_7(this: *const Self, mut coord: u32) -> DirType {
        return (unsafe { Direction_8((unsafe { (*this).Center_Coord() }), coord) });
    }
    pub unsafe fn Direction_8(this: *const Self, mut target: u16) -> DirType {
        return (unsafe {
            Direction_8(
                (unsafe { (*this).Center_Coord() }),
                (unsafe { As_Coord_9(target) }),
            )
        });
    }
    pub unsafe fn Direction_9(this: *const Self, mut cell: i16) -> DirType {
        return (unsafe {
            Direction_10(
                (unsafe { Coord_Cell_4((unsafe { (*this).Center_Coord() })) }),
                cell,
            )
        });
    }
    pub unsafe fn Distance_11(this: *const Self, mut coord: u32) -> i32 {
        return (unsafe { Distance_5((unsafe { (*this).Center_Coord() }), coord) });
    }
    pub unsafe fn Distance_12(this: *const Self, mut cell: i16) -> i32 {
        return (unsafe {
            Distance_6(
                (unsafe { Coord_Cell_4((unsafe { (*this).Center_Coord() })) }),
                cell,
            )
        });
    }
    pub unsafe fn Distance_13(this: *const Self, mut object: *const AbstractClass) -> i32 {
        return (unsafe {
            Distance_5(
                (unsafe { (*this).Center_Coord() }),
                (unsafe { (*object).Target_Coord() }),
            )
        });
    }
    pub unsafe fn Set_Active(this: *mut Self) {
        (*this).IsActive = (true as u32);
        (*this).IsRecentlyCreated = (true as u32);
    }
}
impl DefaultConstructibleUnsafe for AbstractClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsRecentlyCreated).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        (*this).Coord = 0_u32;
    }
}
impl DestructibleUnsafe for AbstractClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl AbstractClass {
    pub unsafe fn Distance_10(this: *const Self, mut target: u16) -> i32 {
        let mut obj: *mut BuildingClass = (unsafe { As_Building_11(target, true) });
        let mut dist: i32 =
            (unsafe { AbstractClass::Distance_11(this, (unsafe { As_Coord_9(target) })) });
        if (!(obj).is_null()) && ((*obj).IsActive != 0) {
            dist -= (((unsafe { BuildingTypeClass::Width(&raw const (*(*obj).Class)) })
                + (unsafe { BuildingTypeClass::Height(&raw const (*(*obj).Class)) }))
                * ((256) / (4)));
            if ((dist) < (0)) {
                dist = 0;
            }
        }
        return (dist);
    }
}
impl AbstractTypeClass {}
impl AbstractTypeClass {
    unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_ABSTRACTTYPE;
    }
}
impl AbstractTypeClass {
    unsafe fn Coord_Fixup(&self, coord: u32) -> u32 {
        return coord;
    }
}
impl AbstractTypeClass {
    unsafe fn Full_Name(&self) -> i32 {
        return self.Name;
    }
}
impl AbstractTypeClass {
    unsafe fn Get_Ownable(&self) -> u16 {
        return 65535_u16;
    }
}
impl AbstractClass {
    pub unsafe fn Delete_This(this: *mut Self) {
        let mut this_ptr: *mut u32 = (this as *mut u32);
        let mut vtable_ptr: u32 = (*this_ptr);
        (unsafe { CNC_Abstract_Destruct_12((this as *mut ::libc::c_void)) });
        (*this_ptr) = vtable_ptr;
    }
}
impl AbstractClass {
    unsafe fn Owner(&self) -> HousesType {
        return HousesType_HOUSE_NONE;
    }
}
impl AbstractClass {
    unsafe fn Center_Coord(&self) -> u32 {
        return self.Coord;
    }
}
impl AbstractClass {
    unsafe fn Target_Coord(&self) -> u32 {
        return self.Coord;
    }
}
impl AbstractClass {
    unsafe fn Can_Enter_Cell(&self, _a0: i16, _a1: FacingType) -> MoveType {
        return MoveType_MOVE_OK;
    }
}
impl AbstractClass {
    unsafe fn AI(&mut self) {}
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
impl BuildingTypeClass {
    pub unsafe fn Width(this: *const Self) -> i32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut width_13))
            [((*this).Size) as usize]);
    }
}
static mut width_13: std::cell::LazyCell<[i32; 9]> =
    std::cell::LazyCell::new(|| unsafe { [1, 2, 1, 2, 2, 3, 3, 4, 5] });
impl BuildingTypeClass {
    pub unsafe fn Height(this: *const Self) -> i32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut height_14))
            [((*this).Size) as usize]);
    }
}
static mut height_14: std::cell::LazyCell<[i32; 9]> =
    std::cell::LazyCell::new(|| unsafe { [1, 1, 2, 2, 3, 2, 3, 2, 5] });
pub static mut SLOTS_15: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 4 });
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
pub struct Fixture_16 {
    pub Target: [u16; 4],
    pub Coord: [u32; 4],
    pub Kind: [i32; 4],
    pub BuildingActive: [i32; 4],
    pub BuildingSize: [i32; 4],
    pub Types: [BuildingTypeClass; 4],
    pub Buildings: [BuildingClass; 4],
}
pub static mut World_17: std::cell::LazyCell<Fixture_16> =
    std::cell::LazyCell::new(|| unsafe { <Fixture_16>::default() });
pub static mut DestructCalls_18: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn Clear_World_19() {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut SLOTS_15))) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Target[(i) as usize] =
                    0_u16;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Coord[(i) as usize] =
                    0_u32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Kind[(i) as usize] = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).BuildingActive
                    [(i) as usize] = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).BuildingSize
                    [(i) as usize] = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Buildings
                    [(i) as usize]
                    .IsActive = 0_u32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Buildings
                    [(i) as usize]
                    .Class = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Types
                    [(i) as usize] as *mut BuildingTypeClass)
                    .cast_const();
                (*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Types[(i) as usize]
                    .Size = 0;
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn As_Building_11(mut target: u16, mut check_active: bool) -> *mut BuildingClass {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut SLOTS_15))) {
            'for_body: {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Kind[(i) as usize])
                    == (2))
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Target
                        [(i) as usize] as i32)
                        == (target as i32))
                {
                    let mut building: *mut BuildingClass =
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Buildings
                            [(i) as usize] as *mut BuildingClass);
                    if (check_active) && (!((*building).IsActive != 0)) {
                        building = std::ptr::null_mut();
                    }
                    return (building);
                }
            }
            i.postfix_inc();
        }
    }
    return std::ptr::null_mut();
}
pub unsafe fn As_Coord_9(mut target: u16) -> u32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut SLOTS_15))) {
            'for_body: {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Target[(i) as usize]
                    as i32)
                    == (target as i32))
                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Kind
                        [(i) as usize])
                        != (0))
                {
                    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Coord
                        [(i) as usize]);
                }
            }
            i.postfix_inc();
        }
    }
    return ((0) as u32);
}
pub unsafe fn Direction_8(mut _a0: u32, mut _a1: u32) -> DirType {
    return (DirType_DIR_N);
}
pub unsafe fn Direction_10(mut _a0: i16, mut _a1: i16) -> DirType {
    return (DirType_DIR_N);
}
pub unsafe fn CNC_Abstract_Destruct_12(mut object: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DestructCalls_18)).postfix_inc();
    (*(object as *mut u32)) = 1515870810_u32;
}
pub unsafe fn CNC_AbstractCpp_World_Reset_20() {
    (unsafe { Clear_World_19() });
}
pub unsafe fn CNC_AbstractCpp_Set_Coord_Target_21(mut slot: i32, mut target: u16, mut coord: u32) {
    if ((slot) < (0)) || ((slot) >= (*std::cell::LazyCell::force_mut(&mut *&raw mut SLOTS_15))) {
        return;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Target[(slot) as usize] = target;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Coord[(slot) as usize] = coord;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Kind[(slot) as usize] = 1;
}
pub unsafe fn CNC_AbstractCpp_Set_Building_Target_22(
    mut slot: i32,
    mut target: u16,
    mut active: i32,
    mut size: i32,
    mut coord: u32,
) {
    if ((slot) < (0)) || ((slot) >= (*std::cell::LazyCell::force_mut(&mut *&raw mut SLOTS_15))) {
        return;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Target[(slot) as usize] = target;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Coord[(slot) as usize] = coord;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Kind[(slot) as usize] = 2;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).BuildingActive[(slot) as usize] =
        active;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).BuildingSize[(slot) as usize] = size;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Types[(slot) as usize].Size = size;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Buildings[(slot) as usize]
        .IsActive = if (active != 0) { 1_u32 } else { 0_u32 };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Buildings[(slot) as usize].Class =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut World_17)).Types[(slot) as usize]
            as *mut BuildingTypeClass)
            .cast_const();
}
pub unsafe fn CNC_AbstractCpp_Destruct_Calls_23() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DestructCalls_18));
}
pub unsafe fn CNC_AbstractCpp_Destruct_Reset_24() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DestructCalls_18)) = 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const SLOTS_15);
    std::cell::LazyCell::force(&*&raw const World_17);
    std::cell::LazyCell::force(&*&raw const DestructCalls_18);
}
