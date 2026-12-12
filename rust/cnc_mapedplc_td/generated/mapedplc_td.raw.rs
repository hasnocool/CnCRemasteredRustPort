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
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub unsafe fn XY_Coord_0(mut x: i16, mut y: i16) -> i32 {
    return (((((y as u16) as i32) << (16)) | ((x as u16) as i32)) as i32);
}
pub unsafe fn Coord_X_1(mut coord: i32) -> i16 {
    return ((((coord) & (65535)) as i16) as i16);
}
pub unsafe fn Coord_Y_2(mut coord: i32) -> i16 {
    return (((((coord) >> (16)) & (65535)) as i16) as i16);
}
pub unsafe fn XY_Cell_3(mut x: i32, mut y: i32) -> i32 {
    return ((((x) & (255)) | (((y) & (255)) << (8))) as i32);
}
pub unsafe fn Cell_X_4(mut cell: i32) -> i32 {
    return ((cell) & (255));
}
pub unsafe fn Cell_Y_5(mut cell: i32) -> i32 {
    return (((cell) >> (8)) & (255));
}
pub unsafe fn Cell_To_Lepton_6(mut cell_distance: i32) -> i16 {
    return ((((cell_distance) & (255)) << (8)) as i16);
}
pub unsafe fn Lepton_To_Cell_7(mut lepton_distance: i16) -> i32 {
    let mut cell: i32 = (((lepton_distance as i32) >> (8)) & (255));
    if (((lepton_distance as i32) & (255)) >= ((256) / (2))) {
        cell.postfix_inc();
    }
    return cell;
}
pub unsafe fn Coord_XCell_8(mut coord: i32) -> i32 {
    return (((((unsafe { Coord_X_1(coord) }) as i32) >> (8)) as u8) as i32);
}
pub unsafe fn Coord_YCell_9(mut coord: i32) -> i32 {
    return (((((unsafe { Coord_Y_2(coord) }) as i32) >> (8)) as u8) as i32);
}
pub unsafe fn Coord_Cell_10(mut coord: i32) -> i32 {
    return (unsafe {
        let _x: i32 = (unsafe { Coord_XCell_8(coord) });
        let _y: i32 = (unsafe { Coord_YCell_9(coord) });
        XY_Cell_3(_x, _y)
    });
}
pub unsafe fn Cell_Coord_11(mut cell: i32) -> i32 {
    return (unsafe {
        let _x: i16 = ((((unsafe { Cell_X_4(cell) }) << (8)) + ((256) / (2))) as i16);
        let _y: i16 = ((((unsafe { Cell_Y_5(cell) }) << (8)) + ((256) / (2))) as i16);
        XY_Coord_0(_x, _y)
    });
}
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
pub unsafe fn operator_inc_12(h: *mut HousesType) -> *mut HousesType {
    return match (
        { ((((*h) as i32) + (1)) as HousesType) },
        (h as *mut HousesType),
    ) {
        (__tmp_1, __tmp_0) => {
            __tmp_0.write(__tmp_1);
            __tmp_0
        }
    };
}
pub unsafe fn operator_post_inc_13(h: *mut HousesType, mut _a1: i32) -> HousesType {
    let mut o: HousesType = (*h);
    (unsafe {
        let _h: *mut HousesType = h;
        operator_inc_12(_h)
    });
    return (o);
}
pub type ScenarioPlayerType = libc::c_char;
pub const ScenarioPlayerType_SCEN_PLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCEN_PLAYER_GDI: ScenarioPlayerType = 0;
pub const ScenarioPlayerType_SCEN_PLAYER_NOD: ScenarioPlayerType = 1;
pub const ScenarioPlayerType_SCEN_PLAYER_JP: ScenarioPlayerType = 2;
pub const ScenarioPlayerType_SCEN_PLAYER_2PLAYER: ScenarioPlayerType = 3;
pub const ScenarioPlayerType_SCEN_PLAYER_MPLAYER: ScenarioPlayerType = 4;
pub const ScenarioPlayerType_SCEN_PLAYER_COUNT: ScenarioPlayerType = 5;
pub const ScenarioPlayerType_SCEN_PLAYER_FIRST: ScenarioPlayerType = 0;
pub type TextPrintType = u16;
pub const TextPrintType_TPF_CENTER_T: TextPrintType = 32768;
pub const TextPrintType_TPF_EFNT: TextPrintType = 9;
pub const TextPrintType_TPF_NOSHADOW: TextPrintType = 16;
pub const TextPrintType_TPF_6PT_GRAD: TextPrintType = 6;
pub const TextPrintType_TPF_USE_GRAD_PAL: TextPrintType = 16384;
pub const TextPrintType_TPF_MEDIUM_COLOR: TextPrintType = 4096;
pub const TextPrintType_TPF_BRIGHT_COLOR: TextPrintType = 8192;
pub unsafe fn operator_bitor_15(mut a: TextPrintType, mut b: TextPrintType) -> TextPrintType {
    return ((((a as u16) as i32) | ((b as u16) as i32)) as TextPrintType);
}
pub type anon_16 = i32;
pub const anon_16_RTTI_NONE_STUB: anon_16 = -1;
pub const anon_16_RTTI_TEMPLATETYPE: anon_16 = 11;
pub const anon_16_RTTI_OVERLAYTYPE: anon_16 = 21;
pub const anon_16_RTTI_SMUDGETYPE: anon_16 = 31;
pub const anon_16_RTTI_TERRAINTYPE: anon_16 = 41;
pub const anon_16_RTTI_UNITTYPE: anon_16 = 51;
pub const anon_16_RTTI_INFANTRYTYPE: anon_16 = 61;
pub const anon_16_RTTI_VESSELTYPE: anon_16 = 71;
pub const anon_16_RTTI_BUILDINGTYPE: anon_16 = 81;
pub const anon_16_RTTI_AIRCRAFTTYPE: anon_16 = 91;
pub const anon_16_RTTI_BUILDING: anon_16 = 50;
pub const anon_16_RTTI_INFANTRY: anon_16 = 20;
pub type AttachType = u32;
pub const AttachType_ATTACH_NONE: AttachType = 0;
pub const AttachType_ATTACH_OBJECT: AttachType = 1;
pub const AttachType_ATTACH_CELL: AttachType = 2;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {
    pub Idx: i32,
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
    }
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = <HouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseTypeClass {
    pub IniName: [libc::c_char; 24],
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 24]);
        (*this).IniName[(0) as usize] = (0 as libc::c_char);
    }
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectTypeClass {
    pub RTTI_: i32,
    pub Occupy: [i16; 16],
    pub FullNameBuf: [libc::c_char; 32],
    pub Type: i32,
    pub Width: i32,
    pub IsTiberium: bool,
    pub CreateFail: i32,
    pub TemplateIdx: i32,
}
impl ObjectTypeClass {
    pub unsafe fn What_Am_I(this: *const Self) -> i32 {
        return ((*this).RTTI_);
    }
}
impl DefaultConstructibleUnsafe for ObjectTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).RTTI_).write(0);
        (&raw mut (*this).Occupy).write([0_i16; 16]);
        (&raw mut (*this).FullNameBuf).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).Type).write(0);
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).IsTiberium).write(false);
        (&raw mut (*this).CreateFail).write(0);
        (&raw mut (*this).TemplateIdx).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (16)) {
                'for_body: {
                    (*this).Occupy[(i) as usize] = ((-1_i32) as i16);
                }
                i.postfix_inc();
            }
        }
        (*this).FullNameBuf[(0) as usize] = (0 as libc::c_char);
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectTypeClass = <ObjectTypeClass>::zero_init();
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TemplateTypeClass {}
impl TemplateTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(0) });
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct OverlayTypeClass {}
impl OverlayTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(1) });
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct SmudgeTypeClass {}
impl SmudgeTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(2) });
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TerrainTypeClass {}
impl TerrainTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(3) });
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct UnitTypeClass {}
impl UnitTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(4) });
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct InfantryTypeClass {}
impl InfantryTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(5) });
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct VesselTypeClass {}
impl VesselTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(6) });
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct BuildingTypeClass {}
impl BuildingTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(7) });
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct AircraftTypeClass {}
impl AircraftTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(8) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerClass {
    pub Idx: i32,
    pub Attaches: i32,
    pub Event: i32,
}
impl DefaultConstructibleUnsafe for TriggerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
        (&raw mut (*this).Attaches).write(0);
        (&raw mut (*this).Event).write(0);
    }
}
impl Default for TriggerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerClass = <TriggerClass>::zero_init();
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
pub struct ObjectClass {
    pub Idx: i32,
    pub TemplateIdx: i32,
    pub IsTechnoFlag: bool,
    pub Coord: i32,
    pub OwnerHouse: HousesType,
    pub Trigger: *mut TriggerClass,
    pub UnlimboResult: i32,
}
impl ObjectClass {
    pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return ((*this).IsTechnoFlag);
    }
    pub unsafe fn Owner(this: *const Self) -> HousesType {
        return ((*this).OwnerHouse);
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
        (&raw mut (*this).TemplateIdx).write(0);
        (&raw mut (*this).IsTechnoFlag).write(false);
        (&raw mut (*this).Coord).write(0);
        (&raw mut (*this).OwnerHouse).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Trigger).write(std::ptr::null_mut());
        (&raw mut (*this).UnlimboResult).write(1);
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct TechnoClass {
    pub House: *mut HouseClass,
}
impl DefaultConstructibleUnsafe for TechnoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(std::ptr::null_mut());
    }
}
impl Default for TechnoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoClass = <TechnoClass>::zero_init();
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
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct BuildingClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct InfantryClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub TType: i32,
    pub TIcon: u8,
    pub Overlay: u8,
    pub OverlayData: i32,
    pub Smudge: u8,
    pub Trigger: *mut TriggerClass,
    pub Occupier: *mut ObjectClass,
    pub IsTrigger: i32,
}
impl CellClass {
    pub unsafe fn Spot_Index(mut coord: i32) -> i32 {
        return (0);
    }
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TType).write(0);
        (&raw mut (*this).TIcon).write(0_u8);
        (&raw mut (*this).Overlay).write(0_u8);
        (&raw mut (*this).OverlayData).write(0);
        (&raw mut (*this).Smudge).write(0_u8);
        (&raw mut (*this).Trigger).write(std::ptr::null_mut());
        (&raw mut (*this).Occupier).write(std::ptr::null_mut());
        (&raw mut (*this).IsTrigger).write(0);
    }
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = <CellClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BaseNodeClass {
    pub Type: i32,
    pub Coord: i32,
}
impl BaseNodeClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: i32, mut coord: i32) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Coord).write(coord);
    }
}
impl DefaultConstructibleUnsafe for BaseNodeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(0);
        (&raw mut (*this).Coord).write(0);
    }
}
impl Default for BaseNodeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BaseNodeClass = <BaseNodeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_BaseNodeClass_ {
    Items: [BaseNodeClass; 64],
    ActiveCount: i32,
}
impl DynamicVectorClass_BaseNodeClass_ {
    pub unsafe fn Add(this: *mut Self, object: *const BaseNodeClass) -> i32 {
        if (((*this).ActiveCount) >= (64)) {
            return ((false) as i32);
        }
        (*this).Items[((*this).ActiveCount.postfix_inc()) as usize] = (*object);
        return ((true) as i32);
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_BaseNodeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write(std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: BaseNodeClass = <BaseNodeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for DynamicVectorClass_BaseNodeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_BaseNodeClass_ =
                    <DynamicVectorClass_BaseNodeClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BaseClass {
    pub Nodes: DynamicVectorClass_BaseNodeClass_,
    pub House: HousesType,
}
impl DefaultConstructibleUnsafe for BaseClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Nodes);
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
    }
}
impl Default for BaseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BaseClass = <BaseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ScenarioClass {
    pub Percent: i32,
}
impl DefaultConstructibleUnsafe for ScenarioClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Percent).write(100);
    }
}
impl Default for ScenarioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScenarioClass = <ScenarioClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RemapControlType {
    pub Bright: i32,
    pub Shadow: i32,
}
impl DefaultConstructibleUnsafe for RemapControlType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Bright).write(0);
        (&raw mut (*this).Shadow).write(0);
    }
}
impl Default for RemapControlType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RemapControlType = <RemapControlType>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GadgetClass {
    pub Id: i32,
    pub OnOff: i32,
}
impl DefaultConstructibleUnsafe for GadgetClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).OnOff).write(0);
    }
}
impl Default for GadgetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GadgetClass = <GadgetClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ControlClass {
    pub Next: *mut ControlClass,
}
impl DefaultConstructibleUnsafe for ControlClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
    }
}
impl Default for ControlClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ControlClass = <ControlClass>::zero_init();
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TextButtonClass {}
impl TextButtonClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut id: i32,
        mut text: i32,
        mut flags: TextPrintType,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .TextButtonCtorCalls
            .postfix_inc();
        (*this).Id = id;
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut id: i32,
        mut text: *const libc::c_char,
        mut flags: TextPrintType,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .TextButtonCtorCalls
            .postfix_inc();
        (*this).Id = id;
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct ListClass {
    pub CurrentIndex: i32,
    pub SelectedIndex: i32,
}
impl ListClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: TextPrintType,
        mut up: *const ::libc::c_void,
        mut down: *const ::libc::c_void,
    ) {
        (&raw mut (*this).CurrentIndex).write(0_i32);
        (&raw mut (*this).SelectedIndex).write(0_i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .ListCtorCalls
            .postfix_inc();
        (*this).Id = id;
        (*this).CurrentIndex = 0;
        (*this).SelectedIndex = 0;
    }
    pub unsafe fn Set_Selected_Index(this: *mut Self, mut idx: i32) {
        (*this).SelectedIndex = idx;
    }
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
pub struct MFCD {}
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
pub struct GraphicBufferClass {}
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
pub struct GraphicPageClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct KeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
}
impl DefaultConstructibleUnsafe for KeyboardClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MouseQX).write(0);
        (&raw mut (*this).MouseQY).write(0);
    }
}
impl Default for KeyboardClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: KeyboardClass = <KeyboardClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AllSurfacesType {
    pub SurfacesRestored: bool,
}
impl DefaultConstructibleUnsafe for AllSurfacesType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SurfacesRestored).write(false);
    }
}
impl Default for AllSurfacesType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AllSurfacesType = <AllSurfacesType>::zero_init();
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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct CCMessageBox {}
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
pub struct WWMessageBox {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MouseClass {
    pub TacticalCoord: i32,
    pub ZoneCell: i32,
    pub ZoneOffset: i16,
    pub TacPixelX: i32,
    pub TacPixelY: i32,
    pub TacLeptonWidth: i16,
    pub TacLeptonHeight: i16,
    pub PendingObjectPtr: *mut ObjectClass,
    pub PendingObject: *const ObjectTypeClass,
    pub PendingHouse: HousesType,
    pub TotalValue: i32,
}
impl MouseClass {
    pub unsafe fn operator_index(this: *mut Self, mut cell: i32) -> *mut CellClass {
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_20))
            [((cell) & (255)) as usize]);
    }
}
impl DefaultConstructibleUnsafe for MouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TacticalCoord).write(0);
        (&raw mut (*this).ZoneCell).write(0);
        (&raw mut (*this).ZoneOffset).write(0_i16);
        (&raw mut (*this).TacPixelX).write(0);
        (&raw mut (*this).TacPixelY).write(0);
        (&raw mut (*this).TacLeptonWidth).write(0_i16);
        (&raw mut (*this).TacLeptonHeight).write(0_i16);
        (&raw mut (*this).PendingObjectPtr).write(std::ptr::null_mut());
        (&raw mut (*this).PendingObject).write(std::ptr::null());
        (&raw mut (*this).PendingHouse).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).TotalValue).write(0);
    }
}
impl Default for MouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MouseClass = <MouseClass>::zero_init();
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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct MapClass {}
impl MapClass {
    pub unsafe fn operator_index(this: *mut Self, mut cell: i32) -> *mut CellClass {
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_20))
            [((cell) & (255)) as usize]);
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapEditClass {
    pub Objects: [*const ObjectTypeClass; 64],
    pub ObjCount: i32,
    pub LastChoice: i32,
    pub LastHouse: HousesType,
    pub NumType: [i32; 9],
    pub TypeOffset: [i32; 9],
    pub CurTrigger: *mut TriggerClass,
    pub BaseBuilding: u32,
    pub BasePercent: i32,
    pub HouseList: *mut ListClass,
}
impl DefaultConstructibleUnsafe for MapEditClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Objects).write([std::ptr::null(); 64]);
        (&raw mut (*this).ObjCount).write(0);
        (&raw mut (*this).LastChoice).write(0);
        (&raw mut (*this).LastHouse).write(HousesType_HOUSE_GOOD);
        (&raw mut (*this).NumType).write([0_i32; 9]);
        (&raw mut (*this).TypeOffset).write([0_i32; 9]);
        (&raw mut (*this).CurTrigger).write(std::ptr::null_mut());
        (&raw mut (*this).BaseBuilding).write(0_u32);
        (&raw mut (*this).BasePercent).write(0);
        (&raw mut (*this).HouseList).write(std::ptr::null_mut());
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).Objects[(i) as usize] = std::ptr::null();
                }
                i.postfix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (9)) {
                'for_body: {
                    (*this).NumType[(i) as usize] = {
                        (*this).TypeOffset[(i) as usize] = 0;
                        (*this).TypeOffset[(i) as usize]
                    };
                }
                i.postfix_inc();
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_37)) = this;
    }
}
impl Default for MapEditClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapEditClass = <MapEditClass>::zero_init();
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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct MapedplcTdStubRecord {
    pub PrepForAddCalls: [i32; 9],
    pub TypeCounts: [i32; 9],
    pub ClearListCalls: i32,
    pub CreateOneOfCalls: i32,
    pub LastCreateHouse: i32,
    pub UnlimboCalls: i32,
    pub LastUnlimboCoord: i32,
    pub UnlimboScenarioInit: i32,
    pub MarkCalls: i32,
    pub LastMark: i32,
    pub LastMarkIdx: i32,
    pub CanEnterCalls: i32,
    pub LastCanEnterCell: i32,
    pub CanEnterResult: i32,
    pub CellOccupierCalls: i32,
    pub RecalcCalls: i32,
    pub WallUpdateCalls: i32,
    pub ConcreteCalcCalls: i32,
    pub SetOccupyBitCalls: i32,
    pub LastSetOccupyCoord: i64,
    pub SpotFreeCalls: i32,
    pub SpotFreeResult: i32,
    pub ClosestCalls: i32,
    pub ClosestSpot: i64,
    pub PixelCoord: i64,
    pub SetCursorPosCalls: i32,
    pub SetCursorShapeCalls: i32,
    pub LastCursorShapeNull: i32,
    pub LastCursorShapeFirst: i32,
    pub DefaultMouseCalls: i32,
    pub LastDefaultMouse: i32,
    pub OverrideMouseCalls: i32,
    pub LastOverrideMouse: i32,
    pub HidClearCalls: i32,
    pub FlagRedrawCalls: i32,
    pub LastFlagRedraw: i32,
    pub RenderCalls: i32,
    pub OverpassCalls: i32,
    pub OverpassValue: i32,
    pub VerifyHouseCalls: i32,
    pub LastVerifyHouse: i32,
    pub VerifyHouseResult: i32,
    pub CycleHouseCalls: i32,
    pub LastCycleHouse: i32,
    pub CycleHouseResult: i32,
    pub HouseAsPointerCalls: i32,
    pub LastHouseArg: i32,
    pub HouseNull: i32,
    pub InputCalls: i32,
    pub InputQueue: [i32; 32],
    pub InputLen: i32,
    pub InputPos: i32,
    pub AddTailCalls: i32,
    pub DrawAllCalls: i32,
    pub TurnOnCalls: i32,
    pub TurnOffCalls: i32,
    pub ListAddItemCalls: i32,
    pub ListCurrentIndex: i32,
    pub ListCtorCalls: i32,
    pub TextButtonCtorCalls: i32,
    pub MFCDRetrieveCalls: i32,
    pub LastMFCDName: [libc::c_char; 32],
    pub DialogBoxCalls: i32,
    pub LastDialogX: i32,
    pub LastDialogY: i32,
    pub LastDialogW: i32,
    pub LastDialogH: i32,
    pub DrawCaptionCalls: i32,
    pub LastCaptionId: i32,
    pub DrawBoxCalls: i32,
    pub ChangeWindowCalls: i32,
    pub SetLogicPageCalls: i32,
    pub HideMouseCalls: i32,
    pub ShowMouseCalls: i32,
    pub CallBackCalls: i32,
    pub FancyTextCalls: i32,
    pub LastFancyText: [libc::c_char; 64],
    pub LastFancyFlags: i32,
    pub FillRectCalls: i32,
    pub DrawLineCalls: i32,
    pub GetColorSchemeCalls: i32,
    pub WWMessageBoxCalls: i32,
    pub LastMessageBoxText: [libc::c_char; 64],
    pub FindOrMakeCalls: i32,
    pub FindOrMakeNull: i32,
    pub ObjectDeleteCalls: i32,
    pub LastDeletedTemplate: i32,
    pub DisplayCalls: i32,
    pub LastDisplayX: i32,
    pub LastDisplayY: i32,
    pub LastDisplayWindow: i32,
    pub LastDisplayHouse: i32,
    pub OccupyListCalls: i32,
    pub FullNameCalls: i32,
    pub AttachCalls: i32,
    pub ClickCellCalcCalls: i32,
    pub CellObjectCalls: i32,
    pub CellObjectIdx: i32,
    pub ClickCell: i32,
    pub BaseIsBuiltCalls: i32,
    pub BaseGetBuildingCalls: i32,
    pub LastDrawBoxStyle: i32,
    pub LastWindow: i32,
}
impl Default for MapedplcTdStubRecord {
    fn default() -> Self {
        unsafe {
            MapedplcTdStubRecord {
                PrepForAddCalls: [0_i32; 9],
                TypeCounts: [0_i32; 9],
                ClearListCalls: 0_i32,
                CreateOneOfCalls: 0_i32,
                LastCreateHouse: 0_i32,
                UnlimboCalls: 0_i32,
                LastUnlimboCoord: 0_i32,
                UnlimboScenarioInit: 0_i32,
                MarkCalls: 0_i32,
                LastMark: 0_i32,
                LastMarkIdx: 0_i32,
                CanEnterCalls: 0_i32,
                LastCanEnterCell: 0_i32,
                CanEnterResult: 0_i32,
                CellOccupierCalls: 0_i32,
                RecalcCalls: 0_i32,
                WallUpdateCalls: 0_i32,
                ConcreteCalcCalls: 0_i32,
                SetOccupyBitCalls: 0_i32,
                LastSetOccupyCoord: 0_i64,
                SpotFreeCalls: 0_i32,
                SpotFreeResult: 0_i32,
                ClosestCalls: 0_i32,
                ClosestSpot: 0_i64,
                PixelCoord: 0_i64,
                SetCursorPosCalls: 0_i32,
                SetCursorShapeCalls: 0_i32,
                LastCursorShapeNull: 0_i32,
                LastCursorShapeFirst: 0_i32,
                DefaultMouseCalls: 0_i32,
                LastDefaultMouse: 0_i32,
                OverrideMouseCalls: 0_i32,
                LastOverrideMouse: 0_i32,
                HidClearCalls: 0_i32,
                FlagRedrawCalls: 0_i32,
                LastFlagRedraw: 0_i32,
                RenderCalls: 0_i32,
                OverpassCalls: 0_i32,
                OverpassValue: 0_i32,
                VerifyHouseCalls: 0_i32,
                LastVerifyHouse: 0_i32,
                VerifyHouseResult: 0_i32,
                CycleHouseCalls: 0_i32,
                LastCycleHouse: 0_i32,
                CycleHouseResult: 0_i32,
                HouseAsPointerCalls: 0_i32,
                LastHouseArg: 0_i32,
                HouseNull: 0_i32,
                InputCalls: 0_i32,
                InputQueue: [0_i32; 32],
                InputLen: 0_i32,
                InputPos: 0_i32,
                AddTailCalls: 0_i32,
                DrawAllCalls: 0_i32,
                TurnOnCalls: 0_i32,
                TurnOffCalls: 0_i32,
                ListAddItemCalls: 0_i32,
                ListCurrentIndex: 0_i32,
                ListCtorCalls: 0_i32,
                TextButtonCtorCalls: 0_i32,
                MFCDRetrieveCalls: 0_i32,
                LastMFCDName: [(0 as libc::c_char); 32],
                DialogBoxCalls: 0_i32,
                LastDialogX: 0_i32,
                LastDialogY: 0_i32,
                LastDialogW: 0_i32,
                LastDialogH: 0_i32,
                DrawCaptionCalls: 0_i32,
                LastCaptionId: 0_i32,
                DrawBoxCalls: 0_i32,
                ChangeWindowCalls: 0_i32,
                SetLogicPageCalls: 0_i32,
                HideMouseCalls: 0_i32,
                ShowMouseCalls: 0_i32,
                CallBackCalls: 0_i32,
                FancyTextCalls: 0_i32,
                LastFancyText: [(0 as libc::c_char); 64],
                LastFancyFlags: 0_i32,
                FillRectCalls: 0_i32,
                DrawLineCalls: 0_i32,
                GetColorSchemeCalls: 0_i32,
                WWMessageBoxCalls: 0_i32,
                LastMessageBoxText: [(0 as libc::c_char); 64],
                FindOrMakeCalls: 0_i32,
                FindOrMakeNull: 0_i32,
                ObjectDeleteCalls: 0_i32,
                LastDeletedTemplate: 0_i32,
                DisplayCalls: 0_i32,
                LastDisplayX: 0_i32,
                LastDisplayY: 0_i32,
                LastDisplayWindow: 0_i32,
                LastDisplayHouse: 0_i32,
                OccupyListCalls: 0_i32,
                FullNameCalls: 0_i32,
                AttachCalls: 0_i32,
                ClickCellCalcCalls: 0_i32,
                CellObjectCalls: 0_i32,
                CellObjectIdx: 0_i32,
                ClickCell: 0_i32,
                BaseIsBuiltCalls: 0_i32,
                BaseGetBuildingCalls: 0_i32,
                LastDrawBoxStyle: 0_i32,
                LastWindow: 0_i32,
            }
        }
    }
}
pub static mut record_25: std::cell::LazyCell<MapedplcTdStubRecord> =
    std::cell::LazyCell::new(|| unsafe { <MapedplcTdStubRecord>::default() });
pub static mut ObjectTable_38: std::cell::LazyCell<[TemplateTypeClass; 64]> =
    std::cell::LazyCell::new(|| unsafe { [<TemplateTypeClass>::default(); 64] });
pub static mut BldgRefTable_39: std::cell::LazyCell<[BuildingTypeClass; 8]> =
    std::cell::LazyCell::new(|| unsafe { [<BuildingTypeClass>::default(); 8] });
pub static mut PooledObjects_40: std::cell::LazyCell<[ObjectClass; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: ObjectClass = <ObjectClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut HouseTable_41: std::cell::LazyCell<[HouseClass; 32]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: HouseClass = <HouseClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut KeyboardInstance_42: std::cell::LazyCell<KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: KeyboardClass = <KeyboardClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SeenInstance_43: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicBufferClass>::default() });
pub static mut LogicPageInstance_44: std::cell::LazyCell<GraphicPageClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicPageClass>::default() });
pub static mut SchemeInstance_45: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: RemapControlType = <RemapControlType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut ObjectCursor_46: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BaseBuiltTable_47: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
pub static mut PlayerPtr_17: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut HouseTypeTable_18: std::cell::LazyCell<[HouseTypeClass; 32]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut TriggerTable_19: std::cell::LazyCell<[TriggerClass; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: TriggerClass = <TriggerClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut CellTable_20: std::cell::LazyCell<[CellClass; 256]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut Base_22: std::cell::LazyCell<BaseClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: BaseClass = <BaseClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Scen_23: std::cell::LazyCell<ScenarioClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: ScenarioClass = <ScenarioClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut GadgetTable_24: std::cell::LazyCell<[GadgetClass; 32]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: GadgetClass = <GadgetClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut HiddenPage_26: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicBufferClass>::default() });
pub static mut ScenPlayer_14: std::cell::LazyCell<ScenarioPlayerType> =
    std::cell::LazyCell::new(|| unsafe { ScenarioPlayerType_SCEN_PLAYER_GDI });
pub static mut AllSurfaces_31: std::cell::LazyCell<AllSurfacesType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AllSurfacesType = <AllSurfacesType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut GreenSchemeInstance_48: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: RemapControlType = <RemapControlType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut CC_GREEN_30: std::cell::LazyCell<*mut RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GreenSchemeInstance_48))
            as *mut RemapControlType)
    });
pub static mut CellTriggers_21: std::cell::LazyCell<[*mut TriggerClass; 1024]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 1024] });
pub static mut SeenBuff_27: std::cell::LazyCell<*mut GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenInstance_43))
            as *mut GraphicBufferClass)
    });
pub static mut LogicPage_28: std::cell::LazyCell<*mut GraphicPageClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPageInstance_44))
            as *mut GraphicPageClass)
    });
pub static mut _Kbd_29: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_42))
            as *mut KeyboardClass)
    });
pub static mut Map_36: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { <MapClass>::default() });
pub static mut ActiveEditor_37: std::cell::LazyCell<*mut MapEditClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ScenarioInit_32: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut WindowList_33: std::cell::LazyCell<[[i32; 4]; 4]> =
    std::cell::LazyCell::new(|| unsafe { [[0_i32; 4]; 4] });
pub static mut WinW_34: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 152 });
pub static mut WinH_35: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 105 });
pub unsafe fn copy_str_49(mut dst: *mut libc::c_char, mut src: *const libc::c_char, mut size: i32) {
    if !(!(src).is_null()) {
        src = c"".as_ptr();
    }
    (unsafe { strncpy_50(dst, src, (((size) - (1)) as usize)) });
    (*dst.offset(((size) - (1)) as isize)) = (0 as libc::c_char);
}
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: i32) -> *mut HouseClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .HouseAsPointerCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastHouseArg = house;
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).HouseNull != 0)
            || ((house) < (0)))
            || ((house) >= (32))
        {
            return std::ptr::null_mut();
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_41))
            [(house) as usize] as *mut HouseClass);
    }
}
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: HousesType) -> *mut HouseTypeClass {
        let mut idx: i32 = ((house as i32) + (1));
        if ((idx) < (0)) {
            idx = 0;
        }
        if ((idx) >= (32)) {
            idx = 31;
        }
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_18))
            [(idx) as usize]);
    }
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut BuildingTypeClass {
        let mut idx: i32 = ((type_) & (7));
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut BldgRefTable_39))
            [(idx) as usize]);
    }
}
impl ObjectTypeClass {
    pub unsafe fn Occupy_List(this: *const Self) -> *const i16 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .OccupyListCalls
            .postfix_inc();
        return ((*this).Occupy).as_ptr();
    }
}
impl ObjectTypeClass {
    pub unsafe fn Full_Name(this: *const Self) -> *const libc::c_char {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .FullNameCalls
            .postfix_inc();
        return ((*this).FullNameBuf).as_ptr();
    }
}
impl ObjectTypeClass {
    pub unsafe fn Display(
        this: *const Self,
        mut x: i32,
        mut y: i32,
        mut window: i32,
        mut house: HousesType,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .DisplayCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastDisplayX = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastDisplayY = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastDisplayWindow = window;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastDisplayHouse =
            (house as i32);
    }
}
impl ObjectTypeClass {
    pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .CreateOneOfCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastCreateHouse =
            if !(house).is_null() {
                (*house).Idx
            } else {
                -1_i32
            };
        if ((*this).CreateFail != 0) {
            return std::ptr::null_mut();
        }
        let mut obj: *mut TechnoClass = {
            let __p: *mut TechnoClass = Box::leak(Box::new(<TechnoClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        let mut t: i32 = (((*this).TemplateIdx) & (7));
        (*obj).Idx =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_40))[(t) as usize].Idx;
        (*obj).TemplateIdx = (*this).TemplateIdx;
        (*obj).IsTechnoFlag = (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_40))
            [(t) as usize]
            .IsTechnoFlag;
        (*obj).Coord =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_40))[(t) as usize].Coord;
        (*obj).OwnerHouse = (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_40))
            [(t) as usize]
            .OwnerHouse;
        (*obj).UnlimboResult = (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_40))
            [(t) as usize]
            .UnlimboResult;
        return (obj);
    }
}
impl ObjectTypeClass {
    pub unsafe fn Prep_For_Add_Category(mut category: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).PrepForAddCalls
            [(category) as usize]
            .postfix_inc();
        let mut count: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).TypeCounts
            [(category) as usize];
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_37)).is_null() {
            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_37))).NumType
                [(category) as usize] = count;
            {
                let mut k: i32 = 0;
                'loop_: while ((k) < (count)) {
                    'for_body: {
                        let mut idx: i32 =
                            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_37)))
                                .ObjCount;
                        if ((idx) >= (0)) && ((idx) < (64)) {
                            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_37)))
                                .Objects[(idx) as usize] = (&mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut ObjectTable_38,
                            ))[(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut ObjectCursor_46,
                            )) as usize]
                                as *mut TemplateTypeClass);
                            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_37)))
                                .ObjCount
                                .postfix_inc();
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectCursor_46))
                            .postfix_inc();
                    }
                    k.postfix_inc();
                }
            }
        }
    }
}
impl TriggerClass {
    pub unsafe fn Attaches_To(this: *mut Self) -> AttachType {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .AttachCalls
            .postfix_inc();
        return (((*this).Attaches) as AttachType);
    }
}
pub unsafe fn Find_Or_Make_51(mut trigger: *mut TriggerClass) -> *mut TriggerClass {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
        .FindOrMakeCalls
        .postfix_inc();
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).FindOrMakeNull != 0) {
        return std::ptr::null_mut();
    }
    if !(!(trigger).is_null()) {
        return std::ptr::null_mut();
    }
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_19))
        [(((*trigger).Idx) & (7)) as usize] as *mut TriggerClass);
}
impl DestructibleUnsafe for ObjectClass {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .ObjectDeleteCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastDeletedTemplate =
            (*this).TemplateIdx;
    }
}
impl ObjectClass {
    pub unsafe fn Mark(this: *mut Self, mut mark: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .MarkCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastMark = mark;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastMarkIdx = (*this).Idx;
        return (0);
    }
}
impl ObjectClass {
    pub unsafe fn Can_Enter_Cell(this: *mut Self, mut cell: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .CanEnterCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastCanEnterCell = cell;
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).CanEnterResult);
    }
}
impl ObjectClass {
    pub unsafe fn Unlimbo(this: *mut Self, mut coord: i32) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .UnlimboCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastUnlimboCoord =
            ((coord as i64) as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).UnlimboScenarioInit =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_32));
        return (((*this).UnlimboResult) != (0));
    }
}
impl InfantryClass {
    pub unsafe fn Set_Occupy_Bit(this: *mut Self, mut coord: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .SetOccupyBitCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastSetOccupyCoord =
            (coord as i64);
    }
}
impl CellClass {
    pub unsafe fn Cell_Occupier(this: *mut Self) -> *mut ObjectClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .CellOccupierCalls
            .postfix_inc();
        return ((*this).Occupier);
    }
}
impl CellClass {
    pub unsafe fn Recalc_Attributes(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .RecalcCalls
            .postfix_inc();
    }
}
impl CellClass {
    pub unsafe fn Wall_Update(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .WallUpdateCalls
            .postfix_inc();
    }
}
impl CellClass {
    pub unsafe fn Concrete_Calc(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .ConcreteCalcCalls
            .postfix_inc();
    }
}
impl BaseClass {
    pub unsafe fn Is_Built(this: *mut Self, mut index: i32) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .BaseIsBuiltCalls
            .postfix_inc();
        return ((((index) >= (0)) && ((index) < (16)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut BaseBuiltTable_47))
                [(index) as usize])
                != (0)));
    }
}
impl BaseClass {
    pub unsafe fn Get_Building(this: *mut Self, mut index: i32) -> *mut BuildingClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .BaseGetBuildingCalls
            .postfix_inc();
        return (Box::leak(Box::new(<BuildingClass>::default())) as *mut BuildingClass);
    }
}
impl GadgetClass {
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .GetColorSchemeCalls
            .postfix_inc();
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SchemeInstance_45))
            as *mut RemapControlType);
    }
}
impl GadgetClass {
    pub unsafe fn Turn_On(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .TurnOnCalls
            .postfix_inc();
        (*this).OnOff = 1;
    }
}
impl GadgetClass {
    pub unsafe fn Turn_Off(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .TurnOffCalls
            .postfix_inc();
        (*this).OnOff = 0;
    }
}
impl GadgetClass {
    pub unsafe fn Extract_Gadget(this: *mut Self, mut id: i32) -> *mut GadgetClass {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (32)) {
                'for_body: {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GadgetTable_24))
                        [(i) as usize]
                        .Id)
                        == (id))
                    {
                        return (&mut (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut GadgetTable_24,
                        ))[(i) as usize] as *mut GadgetClass);
                    }
                }
                i.postfix_inc();
            }
        }
        return std::ptr::null_mut();
    }
}
impl ControlClass {
    pub unsafe fn Add_Tail(this: *mut Self, control: *mut ControlClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .AddTailCalls
            .postfix_inc();
        (*this).Next = (control);
    }
}
impl ControlClass {
    pub unsafe fn Draw_All(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .DrawAllCalls
            .postfix_inc();
    }
}
impl ControlClass {
    pub unsafe fn Input(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .InputCalls
            .postfix_inc();
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).InputPos)
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).InputLen))
        {
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).InputQueue
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
                    .InputPos
                    .postfix_inc()) as usize]);
        }
        return (258);
    }
}
impl TextButtonClass {}
impl TextButtonClass {}
impl ListClass {}
impl ListClass {
    pub unsafe fn Add_Item(this: *mut Self, mut text: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .ListAddItemCalls
            .postfix_inc();
    }
}
impl ListClass {
    pub unsafe fn Current_Index(this: *mut Self) -> i32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).ListCurrentIndex);
    }
}
impl MFCD {
    pub unsafe fn Retrieve(mut name: *const libc::c_char) -> *const ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .MFCDRetrieveCalls
            .postfix_inc();
        (unsafe {
            let _dst: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
                    .LastMFCDName
                    .as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 32]>() as i32);
            copy_str_49(_dst, name, _size)
        });
        return ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut dummy_52)) as *mut i32)
            as *const ::libc::c_void);
    }
}
static mut dummy_52: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .HidClearCalls
            .postfix_inc();
    }
}
impl GraphicPageClass {
    pub unsafe fn Fill_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .FillRectCalls
            .postfix_inc();
    }
}
impl GraphicPageClass {
    pub unsafe fn Draw_Line(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .DrawLineCalls
            .postfix_inc();
    }
}
impl WWMessageBox {
    pub unsafe fn Process(this: *mut Self, mut text: *const libc::c_char) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .WWMessageBoxCalls
            .postfix_inc();
        (unsafe {
            let _dst: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
                    .LastMessageBoxText
                    .as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
            copy_str_49(_dst, text, _size)
        });
        return (0);
    }
}
pub unsafe fn Hide_Mouse_53() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse_54() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Call_Back_55() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
        .CallBackCalls
        .postfix_inc();
}
pub unsafe fn Dialog_Box_56(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
        .DialogBoxCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastDialogX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastDialogY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastDialogW = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastDialogH = h;
}
pub unsafe fn Draw_Caption_57(mut id: i32, mut x: i32, mut y: i32, mut w: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
        .DrawCaptionCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastCaptionId = id;
}
pub unsafe fn Draw_Box_58(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut style: i32,
    mut filled: bool,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
        .DrawBoxCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastDrawBoxStyle = style;
}
pub unsafe fn Change_Window_59(mut window: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
        .ChangeWindowCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastWindow = window;
}
pub unsafe fn Set_Logic_Page_60(mut page: *mut GraphicBufferClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
        .SetLogicPageCalls
        .postfix_inc();
}
pub unsafe fn Fancy_Text_Print_61(
    mut text: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut scheme: *mut RemapControlType,
    mut color: i32,
    mut flags: TextPrintType,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
        .FancyTextCalls
        .postfix_inc();
    (unsafe {
        let _dst: *mut libc::c_char = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .LastFancyText
            .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
        copy_str_49(_dst, text, _size)
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastFancyFlags = (flags as i32);
}
pub unsafe fn Flag_To_Redraw_62(mut redraw: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
        .FlagRedrawCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastFlagRedraw =
        if redraw { 1 } else { 0 };
}
pub unsafe fn Click_Cell_Calc_63(mut x: i32, mut y: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
        .ClickCellCalcCalls
        .postfix_inc();
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).ClickCell);
}
pub unsafe fn Cell_Object_64(mut cell: i32, mut x: i32, mut y: i32) -> *mut ObjectClass {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
        .CellObjectCalls
        .postfix_inc();
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).CellObjectIdx) < (0))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).CellObjectIdx) >= (8))
    {
        return std::ptr::null_mut();
    }
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_40))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).CellObjectIdx) as usize]
        as *mut ObjectClass);
}
pub unsafe fn Pixel_To_Coord_65(mut x: i32, mut y: i32) -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).PixelCoord as i32);
}
pub unsafe fn Get_Mouse_X_66() -> i32 {
    return ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_29))).MouseQX);
}
pub unsafe fn Get_Mouse_Y_67() -> i32 {
    return ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_29))).MouseQY);
}
pub unsafe fn Is_Spot_Free_68(mut coord: i32) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
        .SpotFreeCalls
        .postfix_inc();
    return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).SpotFreeResult) != (0));
}
pub unsafe fn Closest_Free_Spot_69(mut coord: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
        .ClosestCalls
        .postfix_inc();
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).ClosestSpot as i32);
}
pub unsafe fn Set_Default_Mouse_70(mut shape: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
        .DefaultMouseCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastDefaultMouse = shape;
}
pub unsafe fn Override_Mouse_Shape_71(mut shape: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
        .OverrideMouseCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastOverrideMouse = shape;
}
impl MouseClass {
    pub unsafe fn Render(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .RenderCalls
            .postfix_inc();
    }
}
impl MouseClass {
    pub unsafe fn Set_Cursor_Pos(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .SetCursorPosCalls
            .postfix_inc();
    }
}
impl MouseClass {
    pub unsafe fn Set_Cursor_Shape(this: *mut Self, mut shape: *const i16) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .SetCursorShapeCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastCursorShapeNull =
            if !(shape).is_null() { 0 } else { 1 };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastCursorShapeFirst =
            if !(shape).is_null() {
                ((*shape.offset((0) as isize)) as i32)
            } else {
                -99_i32
            };
    }
}
impl MouseClass {
    pub unsafe fn Overpass(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .OverpassCalls
            .postfix_inc();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).OverpassValue);
    }
}
impl MapEditClass {
    pub unsafe fn Clear_List(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .ClearListCalls
            .postfix_inc();
        (*this).ObjCount = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectCursor_46)) = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).Objects[(i) as usize] = std::ptr::null();
                }
                i.postfix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (9)) {
                'for_body: {
                    (*this).NumType[(i) as usize] = 0;
                }
                i.postfix_inc();
            }
        }
    }
}
impl MapEditClass {
    pub unsafe fn Verify_House(
        this: *mut Self,
        mut house: HousesType,
        mut objtype: *const ObjectTypeClass,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .VerifyHouseCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastVerifyHouse =
            (house as i32);
        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).VerifyHouseResult)
            != (0));
    }
}
impl MapEditClass {
    pub unsafe fn Cycle_House(
        this: *mut Self,
        mut curhouse: HousesType,
        mut objtype: *const ObjectTypeClass,
    ) -> HousesType {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .CycleHouseCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).LastCycleHouse =
            (curhouse as i32);
        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).CycleHouseResult)
            as HousesType);
    }
}
impl TriggerClass {
    pub unsafe fn Event_Need_Object(mut event: i32) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .AttachCalls
            .postfix_inc();
        return ((event) > (1000));
    }
}
impl CCMessageBox {
    pub unsafe fn Process(this: *mut Self, mut text: *const libc::c_char) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            .WWMessageBoxCalls
            .postfix_inc();
        (unsafe {
            let _dst: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
                    .LastMessageBoxText
                    .as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
            copy_str_49(_dst, text, _size)
        });
        return (0);
    }
}
pub unsafe fn CNC_MAPEDPLC_TD_Record_Get_72() -> *mut MapedplcTdStubRecord {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
        as *mut MapedplcTdStubRecord);
}
pub unsafe fn CNC_MAPEDPLC_TD_Record_Reset_73() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            as *mut MapedplcTdStubRecord) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MapedplcTdStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25))
            as *mut MapedplcTdStubRecord) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_38)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TemplateTypeClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_38)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_38))[(i) as usize]
                    .TemplateIdx = i;
                {
                    let mut k: i32 = 0;
                    'loop_: while ((k) < (16)) {
                        'for_body: {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_38))
                                [(i) as usize]
                                .Occupy[(k) as usize] = ((-1_i32) as i16);
                        }
                        k.postfix_inc();
                    }
                }
            }
            i.postfix_inc();
        }
    }
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut BldgRefTable_39)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[BuildingTypeClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut BldgRefTable_39)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BldgRefTable_39))[(i) as usize]
                    .TemplateIdx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_40))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[ObjectClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_40)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_40))[(i) as usize]
                    .Idx = i;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_40))[(i) as usize]
                    .TemplateIdx = i;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_40))[(i) as usize]
                    .UnlimboResult = 1;
            }
            i.postfix_inc();
        }
    }
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_41)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 32]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_41)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (32)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_41))[(i) as usize].Idx =
                    i;
            }
            i.postfix_inc();
        }
    }
    {
        let byte_0 =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_42))
                as *mut KeyboardClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<KeyboardClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_42))
            as *mut KeyboardClass) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_20)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[CellClass; 256]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_20)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_22))
            as *mut BaseClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<BaseClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_22)) as *mut BaseClass)
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_22)).House = HousesType_HOUSE_NONE;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut BaseBuiltTable_47))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[i32; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut BaseBuiltTable_47)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_23)).Percent = 100;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_19)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TriggerClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_19)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_19))[(i) as usize]
                    .Idx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut GadgetTable_24)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[GadgetClass; 32]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut GadgetTable_24)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_18))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseTypeClass; 32]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_18)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (32)) {
            'for_body: {
                (unsafe {
                    libc::snprintf(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_18))
                            [(i) as usize]
                            .IniName
                            .as_mut_ptr() as *mut libc::c_char,
                        24_usize as usize,
                        c"H%d".as_ptr() as *const libc::c_char,
                        ((i) - (1)),
                    )
                });
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SchemeInstance_45)).Bright = 55;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SchemeInstance_45)).Shadow = 77;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectCursor_46)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_32)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_17)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_14)) =
        ScenarioPlayerType_SCEN_PLAYER_GDI;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_31)).SurfacesRestored = false;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_21)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut TriggerClass; 1024]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_21)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GreenSchemeInstance_48)).Bright = 55;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GreenSchemeInstance_48)).Shadow = 77;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinW_34)) = 152;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinH_35)) = 105;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_33)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[[i32; 4]; 4]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_33)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_37)).is_null() {
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_37))).ObjCount = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_37))).Objects
                        [(i) as usize] = std::ptr::null();
                }
                i.postfix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (9)) {
                'for_body: {
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_37))).NumType
                        [(i) as usize] = {
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_37)))
                            .TypeOffset[(i) as usize] = 0;
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_37)))
                            .TypeOffset[(i) as usize]
                    };
                }
                i.postfix_inc();
            }
        }
    }
}
pub unsafe fn CNC_MAPEDPLC_TD_TypeCount_Set_74(mut category: i32, mut count: i32) {
    if ((category) >= (0)) && ((category) < (9)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).TypeCounts
            [(category) as usize] = count;
    }
}
pub unsafe fn CNC_MAPEDPLC_TD_Object_Set_75(mut idx: i32, mut field: i32, mut value: i64) {
    if ((idx) < (0)) || ((idx) >= (64)) {
        return;
    }
    let mut o: *mut TemplateTypeClass =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_38))[(idx) as usize]
            as *mut TemplateTypeClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*o).RTTI_ = (value as i32);
                break 'switch;
            }
            __v if __v == 1 => {
                (*o).Type = (value as i32);
                break 'switch;
            }
            __v if __v == 2 => {
                (*o).Width = (value as i32);
                break 'switch;
            }
            __v if __v == 3 => {
                (*o).IsTiberium = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 4 => {
                (*o).CreateFail = (value as i32);
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDPLC_TD_Object_Occupy_Set_76(mut idx: i32, mut pos: i32, mut value: i64) {
    if ((((idx) < (0)) || ((idx) >= (64))) || ((pos) < (0))) || ((pos) >= (16)) {
        return;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_38))[(idx) as usize].Occupy
        [(pos) as usize] = (value as i16);
}
pub unsafe fn CNC_MAPEDPLC_TD_Object_Name_Set_77(mut idx: i32, mut name: *const libc::c_char) {
    if ((idx) < (0)) || ((idx) >= (64)) {
        return;
    }
    (unsafe {
        let _dst: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_38))[(idx) as usize]
                .FullNameBuf
                .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 32]>() as i32);
        copy_str_49(_dst, name, _size)
    });
}
pub unsafe fn CNC_MAPEDPLC_TD_Input_Set_78(mut pos: i32, mut key: i32) {
    if ((pos) < (0)) || ((pos) >= (32)) {
        return;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).InputQueue[(pos) as usize] = key;
    if (((pos) + (1)) > ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).InputLen)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).InputLen = ((pos) + (1));
    }
}
pub unsafe fn CNC_MAPEDPLC_TD_ListIndex_Set_79(mut idx: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).ListCurrentIndex = idx;
}
pub unsafe fn CNC_MAPEDPLC_TD_Cell_Set_80(mut cell: i32, mut field: i32, mut value: i64) {
    if ((cell) < (0)) || ((cell) >= (256)) {
        return;
    }
    let mut c: *mut CellClass = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_20))
        [(cell) as usize] as *mut CellClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*c).Occupier = if (((value) >= (0_i64)) && ((value) < (8_i64))) {
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_40))
                        [(value) as usize] as *mut ObjectClass)
                } else {
                    std::ptr::null_mut()
                };
                break 'switch;
            }
            __v if __v == 1 => {
                (*c).TType = (value as i32);
                break 'switch;
            }
            __v if __v == 2 => {
                (*c).TIcon = (value as u8);
                break 'switch;
            }
            __v if __v == 3 => {
                (*c).Overlay = (value as u8);
                break 'switch;
            }
            __v if __v == 4 => {
                (*c).OverlayData = (value as i32);
                break 'switch;
            }
            __v if __v == 5 => {
                (*c).Smudge = (value as u8);
                break 'switch;
            }
            __v if __v == 6 => {
                (*c).Trigger = if (((value) >= (0_i64)) && ((value) < (8_i64))) {
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_19))
                        [(value) as usize] as *mut TriggerClass)
                } else {
                    std::ptr::null_mut()
                };
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDPLC_TD_Pooled_Set_81(mut idx: i32, mut field: i32, mut value: i64) {
    if ((idx) < (0)) || ((idx) >= (8)) {
        return;
    }
    let mut o: *mut ObjectClass =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_40))[(idx) as usize]
            as *mut ObjectClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*o).IsTechnoFlag = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 1 => {
                (*o).Coord = (value as i32);
                break 'switch;
            }
            __v if __v == 2 => {
                (*o).OwnerHouse = ((value) as HousesType);
                break 'switch;
            }
            __v if __v == 3 => {
                (*o).UnlimboResult = (value as i32);
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDPLC_TD_BaseNode_Set_82(mut pos: i32, mut type_: i32, mut cell: i64) {
    (unsafe {
        let mut _object: BaseNodeClass = <BaseNodeClass>::zero_init();
        BaseNodeClass::construct_1(&raw mut _object, type_, (cell as i32));
        DynamicVectorClass_BaseNodeClass_::Add(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_22)).Nodes,
            &mut _object,
        )
    });
}
pub unsafe fn CNC_MAPEDPLC_TD_BaseHouse_Set_83(mut house: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_22)).House = ((house) as HousesType);
}
pub unsafe fn CNC_MAPEDPLC_TD_BaseBuilt_Set_84(mut pos: i32, mut built: i32) {
    if ((pos) >= (0)) && ((pos) < (16)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseBuiltTable_47))[(pos) as usize] = built;
    }
}
pub unsafe fn CNC_MAPEDPLC_TD_ScenPercent_Set_85(mut percent: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_23)).Percent = percent;
}
pub unsafe fn CNC_MAPEDPLC_TD_VerifyHouse_Set_86(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).VerifyHouseResult = result;
}
pub unsafe fn CNC_MAPEDPLC_TD_CycleHouse_Set_87(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).CycleHouseResult = result;
}
pub unsafe fn CNC_MAPEDPLC_TD_HouseNull_Set_88(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).HouseNull = value;
}
pub unsafe fn CNC_MAPEDPLC_TD_CanEnter_Set_89(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).CanEnterResult = result;
}
pub unsafe fn CNC_MAPEDPLC_TD_SpotFree_Set_90(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).SpotFreeResult = result;
}
pub unsafe fn CNC_MAPEDPLC_TD_ClosestSpot_Set_91(mut coord: i64) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).ClosestSpot = coord;
}
pub unsafe fn CNC_MAPEDPLC_TD_PixelCoord_Set_92(mut coord: i64) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).PixelCoord = coord;
}
pub unsafe fn CNC_MAPEDPLC_TD_CellObject_Set_93(mut idx: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).CellObjectIdx = idx;
}
pub unsafe fn CNC_MAPEDPLC_TD_ClickCell_Set_94(mut cell: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).ClickCell = cell;
}
pub unsafe fn CNC_MAPEDPLC_TD_Mouse_Set_95(mut x: i32, mut y: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_42)).MouseQX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_42)).MouseQY = y;
}
pub unsafe fn CNC_MAPEDPLC_TD_FindOrMake_Set_96(mut is_null: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).FindOrMakeNull = is_null;
}
pub unsafe fn CNC_MAPEDPLC_TD_Trigger_Set_97(mut idx: i32, mut attaches: i32) {
    if ((idx) >= (0)) && ((idx) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_19))[(idx) as usize]
            .Attaches = attaches;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_19))[(idx) as usize].Event =
            attaches;
    }
}
pub unsafe fn CNC_MAPEDPLC_TD_CurTrigger_Set_98(mut idx: i32) {
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_37)).is_null() {
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_37))).CurTrigger =
            if (((idx) >= (0)) && ((idx) < (8))) {
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_19))
                    [(idx) as usize] as *mut TriggerClass)
            } else {
                std::ptr::null_mut()
            };
    }
}
pub unsafe fn CNC_MAPEDPLC_TD_Overpass_Set_99(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_25)).OverpassValue = value;
}
pub unsafe fn CNC_MAPEDPLC_TD_ScenPlayer_Set_100(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_14)) =
        ((value) as ScenarioPlayerType);
}
pub unsafe fn CNC_MAPEDPLC_TD_Gadget_Set_101(mut pos: i32, mut id: i32) {
    if ((pos) >= (0)) && ((pos) < (32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GadgetTable_24))[(pos) as usize].Id = id;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GadgetTable_24))[(pos) as usize].OnOff = 0;
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl DynamicVectorClass_BaseNodeClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn operator_index_5(this: *mut Self, mut index: i32) -> *mut BaseNodeClass {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl MapEditClass {
    pub unsafe fn Placement_Dialog(this: *mut Self) -> i32 {
        let mut house: HousesType = (0 as libc::c_char);
        let mut display: RedrawType = 0_u32;
        let mut process: bool = false;
        let mut cancel: bool = false;
        let mut curobj: *const ObjectTypeClass = std::ptr::null();
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut input: i32 = 0_i32;
        let mut occupy: *const i16 = std::ptr::null();
        let mut cell: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut typeindex: i32 = 0_i32;
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        object_unsafe!(
            gdibtn,
            TextButtonClass::construct_2(
                (anon_104_BUTTON_GDI as i32),
                c"GDI".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_GDI_X as i32),
                (anon_102_D_GDI_Y as i32),
                (anon_102_D_GDI_W as i32),
                (anon_102_D_GDI_H as i32)
            )
        );
        object_unsafe!(
            nodbtn,
            TextButtonClass::construct_2(
                (anon_104_BUTTON_NOD as i32),
                c"NOD".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_NOD_X as i32),
                (anon_102_D_NOD_Y as i32),
                (anon_102_D_NOD_W as i32),
                (anon_102_D_NOD_H as i32)
            )
        );
        object_unsafe!(
            neutbtn,
            TextButtonClass::construct_2(
                (anon_104_BUTTON_NEUTRAL as i32),
                c"Neutral".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_NEUTRAL_X as i32),
                (anon_102_D_NEUTRAL_Y as i32),
                (anon_102_D_NEUTRAL_W as i32),
                (anon_102_D_NEUTRAL_H as i32)
            )
        );
        object_unsafe!(
            multi1btn,
            TextButtonClass::construct_2(
                (anon_104_BUTTON_MULTI1 as i32),
                c"M1".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_MULTI1_X as i32),
                (anon_102_D_MULTI1_Y as i32),
                (anon_102_D_MULTI1_W as i32),
                (anon_102_D_MULTI1_H as i32)
            )
        );
        object_unsafe!(
            multi2btn,
            TextButtonClass::construct_2(
                (anon_104_BUTTON_MULTI2 as i32),
                c"M2".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_MULTI2_X as i32),
                (anon_102_D_MULTI2_Y as i32),
                (anon_102_D_MULTI2_W as i32),
                (anon_102_D_MULTI2_H as i32)
            )
        );
        object_unsafe!(
            multi3btn,
            TextButtonClass::construct_2(
                (anon_104_BUTTON_MULTI3 as i32),
                c"M3".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_MULTI3_X as i32),
                (anon_102_D_MULTI3_Y as i32),
                (anon_102_D_MULTI3_W as i32),
                (anon_102_D_MULTI3_H as i32)
            )
        );
        object_unsafe!(
            multi4btn,
            TextButtonClass::construct_2(
                (anon_104_BUTTON_MULTI4 as i32),
                c"M4".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_MULTI4_X as i32),
                (anon_102_D_MULTI4_Y as i32),
                (anon_102_D_MULTI4_W as i32),
                (anon_102_D_MULTI4_H as i32)
            )
        );
        object_unsafe!(
            nextbtn,
            TextButtonClass::construct_1(
                (anon_104_BUTTON_NEXT as i32),
                901,
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_RIGHT_X as i32),
                (anon_102_D_RIGHT_Y as i32),
                (anon_102_D_RIGHT_W as i32),
                (anon_102_D_RIGHT_H as i32)
            )
        );
        object_unsafe!(
            prevbtn,
            TextButtonClass::construct_1(
                (anon_104_BUTTON_PREV as i32),
                902,
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_LEFT_X as i32),
                (anon_102_D_LEFT_Y as i32),
                (anon_102_D_LEFT_W as i32),
                (anon_102_D_LEFT_H as i32)
            )
        );
        object_unsafe!(
            okbtn,
            TextButtonClass::construct_1(
                (anon_104_BUTTON_OK as i32),
                917,
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_OK_X as i32),
                (anon_102_D_OK_Y as i32),
                (anon_102_D_OK_W as i32),
                (anon_102_D_OK_H as i32)
            )
        );
        object_unsafe!(
            cancelbtn,
            TextButtonClass::construct_1(
                (anon_104_BUTTON_CANCEL as i32),
                918,
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_CANCEL_X as i32),
                (anon_102_D_CANCEL_Y as i32),
                (anon_102_D_CANCEL_W as i32),
                (anon_102_D_CANCEL_H as i32)
            )
        );
        object_unsafe!(
            templatebtn,
            TextButtonClass::construct_2(
                (anon_104_BUTTON_TEMPLATE as i32),
                c"Template".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_TEMPLATE_X as i32),
                (anon_102_D_TEMPLATE_Y as i32),
                (anon_102_D_TEMPLATE_W as i32),
                (anon_102_D_TEMPLATE_H as i32)
            )
        );
        object_unsafe!(
            overlaybtn,
            TextButtonClass::construct_2(
                (anon_104_BUTTON_OVERLAY as i32),
                c"Overlay".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_OVERLAY_X as i32),
                (anon_102_D_OVERLAY_Y as i32),
                (anon_102_D_OVERLAY_W as i32),
                (anon_102_D_OVERLAY_H as i32)
            )
        );
        object_unsafe!(
            smudgebtn,
            TextButtonClass::construct_2(
                (anon_104_BUTTON_SMUDGE as i32),
                c"Smudge".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_SMUDGE_X as i32),
                (anon_102_D_SMUDGE_Y as i32),
                (anon_102_D_SMUDGE_W as i32),
                (anon_102_D_SMUDGE_H as i32)
            )
        );
        object_unsafe!(
            terrainbtn,
            TextButtonClass::construct_2(
                (anon_104_BUTTON_TERRAIN as i32),
                c"Terrain".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_TERRAIN_X as i32),
                (anon_102_D_TERRAIN_Y as i32),
                (anon_102_D_TERRAIN_W as i32),
                (anon_102_D_TERRAIN_H as i32)
            )
        );
        object_unsafe!(
            unitbtn,
            TextButtonClass::construct_2(
                (anon_104_BUTTON_UNIT as i32),
                c"Unit".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_UNIT_X as i32),
                (anon_102_D_UNIT_Y as i32),
                (anon_102_D_UNIT_W as i32),
                (anon_102_D_UNIT_H as i32)
            )
        );
        object_unsafe!(
            infantrybtn,
            TextButtonClass::construct_2(
                (anon_104_BUTTON_INFANTRY as i32),
                c"Infantry".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_INFANTRY_X as i32),
                (anon_102_D_INFANTRY_Y as i32),
                (anon_102_D_INFANTRY_W as i32),
                (anon_102_D_INFANTRY_H as i32)
            )
        );
        object_unsafe!(
            aircraftbtn,
            TextButtonClass::construct_2(
                (anon_104_BUTTON_AIRCRAFT as i32),
                c"Aircraft".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_AIRCRAFT_X as i32),
                (anon_102_D_AIRCRAFT_Y as i32),
                (anon_102_D_AIRCRAFT_W as i32),
                (anon_102_D_AIRCRAFT_H as i32)
            )
        );
        object_unsafe!(
            buildingbtn,
            TextButtonClass::construct_2(
                (anon_104_BUTTON_BUILDING as i32),
                c"Building".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_BUILDING_X as i32),
                (anon_102_D_BUILDING_Y as i32),
                (anon_102_D_BUILDING_W as i32),
                (anon_102_D_BUILDING_H as i32)
            )
        );
        (unsafe { MapEditClass::Clear_List(this) });
        (unsafe { TemplateTypeClass::Prep_For_Add() });
        (unsafe { OverlayTypeClass::Prep_For_Add() });
        (unsafe { SmudgeTypeClass::Prep_For_Add() });
        (unsafe { TerrainTypeClass::Prep_For_Add() });
        (unsafe { UnitTypeClass::Prep_For_Add() });
        (unsafe { InfantryTypeClass::Prep_For_Add() });
        (unsafe { BuildingTypeClass::Prep_For_Add() });
        (*this).TypeOffset[(0) as usize] = 0;
        i = 1;
        'loop_: while ((i) < (9)) {
            'for_body: {
                (*this).TypeOffset[(i) as usize] = (((*this).TypeOffset[((i) - (1)) as usize])
                    + ((*this).NumType[((i) - (1)) as usize]));
            }
            i.postfix_inc();
        }
        if !((*this).ObjCount != 0) {
            return (-1_i32);
        }
        (unsafe {
            Set_Logic_Page_60((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_27)))
        });
        if (((*this).LastChoice) >= ((*this).ObjCount)) {
            (*this).LastChoice = 0;
        }
        curobj = (*this).Objects[((*this).LastChoice) as usize];
        commands = (&mut neutbtn as *mut TextButtonClass);
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_14)) as i32)
            == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32))
        {
            (unsafe { ControlClass::Add_Tail(&raw mut multi1btn, &mut (*commands)) });
            (unsafe { ControlClass::Add_Tail(&raw mut multi2btn, &mut (*commands)) });
            (unsafe { ControlClass::Add_Tail(&raw mut multi3btn, &mut (*commands)) });
            (unsafe { ControlClass::Add_Tail(&raw mut multi4btn, &mut (*commands)) });
        } else {
            (unsafe { ControlClass::Add_Tail(&raw mut gdibtn, &mut (*commands)) });
            (unsafe { ControlClass::Add_Tail(&raw mut nodbtn, &mut (*commands)) });
        }
        (unsafe { ControlClass::Add_Tail(&raw mut nextbtn, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail(&raw mut prevbtn, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail(&raw mut okbtn, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail(&raw mut cancelbtn, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail(&raw mut templatebtn, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail(&raw mut overlaybtn, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail(&raw mut smudgebtn, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail(&raw mut terrainbtn, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail(&raw mut unitbtn, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail(&raw mut infantrybtn, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail(&raw mut aircraftbtn, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail(&raw mut buildingbtn, &mut (*commands)) });
        if !(unsafe {
            let _house: HousesType = (*this).LastHouse;
            MapEditClass::Verify_House(this, _house, curobj)
        }) {
            (*this).LastHouse = (unsafe {
                let _curhouse: HousesType = (*this).LastHouse;
                MapEditClass::Cycle_House(this, _curhouse, curobj)
            });
        }
        (unsafe {
            let _house: HousesType = (*this).LastHouse;
            MapEditClass::Set_House_Buttons(this, _house, commands, (anon_104_BUTTON_GDI as i32))
        });
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_31)).SurfacesRestored {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_31)).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back_55() });
            if ((display as i32) > (RedrawType_REDRAW_NONE as i32)) {
                (unsafe { Hide_Mouse_53() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box_56(
                            (anon_102_D_DIALOG_X as i32),
                            (anon_102_D_DIALOG_Y as i32),
                            (anon_102_D_DIALOG_W as i32),
                            (anon_102_D_DIALOG_H as i32),
                        )
                    });
                    (unsafe {
                        Draw_Caption_57(
                            916,
                            (anon_102_D_DIALOG_X as i32),
                            (anon_102_D_DIALOG_Y as i32),
                            (anon_102_D_DIALOG_W as i32),
                        )
                    });
                }
                if ((display as i32) >= (RedrawType_REDRAW_OBJECT as i32)) {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_33))[(0) as usize]
                        [(0) as usize] = ((anon_102_D_PICTURE_X as i32) >> (3));
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_33))[(0) as usize]
                        [(1) as usize] = (anon_102_D_PICTURE_Y as i32);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_33))[(0) as usize]
                        [(2) as usize] = ((anon_102_D_PICTURE_W as i32) >> (3));
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_33))[(0) as usize]
                        [(3) as usize] = (anon_102_D_PICTURE_H as i32);
                    (unsafe { Change_Window_59(0) });
                    (unsafe {
                        Draw_Box_58(
                            (anon_102_D_PICTURE_X as i32),
                            (anon_102_D_PICTURE_Y as i32),
                            (anon_102_D_PICTURE_W as i32),
                            (anon_102_D_PICTURE_H as i32),
                            2,
                            true,
                        )
                    });
                    (unsafe {
                        ObjectTypeClass::Display(
                            &raw const (*curobj),
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinW_34)) << (2)),
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinH_35)) >> (1)),
                            0,
                            (*this).LastHouse,
                        )
                    });
                    (unsafe {
                        GraphicPageClass::Fill_Rect(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_28,
                            ))),
                            ((anon_103_D_GRID_X as i32) - ((anon_103_GRIDBLOCK_W as i32) * (2))),
                            (anon_103_D_GRID_Y as i32),
                            ((anon_103_D_GRID_X as i32)
                                + ((anon_103_GRIDSIZE as i32) * (anon_103_GRIDBLOCK_W as i32))),
                            ((anon_103_D_GRID_Y as i32)
                                + ((anon_103_GRIDSIZE as i32) * (anon_103_GRIDBLOCK_H as i32))),
                            0,
                        )
                    });
                    occupy = (unsafe { ObjectTypeClass::Occupy_List(&raw const (*curobj)) });
                    'loop_: while (((*occupy) as i32) != (-1_i32)) {
                        cell = ((*occupy) as i32);
                        occupy.postfix_inc();
                        x = ((anon_103_D_GRID_X as i32)
                            + (((cell) % (64)) * (anon_103_GRIDBLOCK_W as i32)));
                        y = ((anon_103_D_GRID_Y as i32)
                            + (((cell) / (64)) * (anon_103_GRIDBLOCK_H as i32)));
                        (unsafe {
                            let _x1: i32 = x;
                            let _y1: i32 = y;
                            let _x2: i32 = (((x) + (anon_103_GRIDBLOCK_W as i32)) - (1));
                            let _y2: i32 = (((y) + (anon_103_GRIDBLOCK_H as i32)) - (1));
                            GraphicPageClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_28,
                                ))),
                                _x1,
                                _y1,
                                _x2,
                                _y2,
                                55,
                            )
                        });
                    }
                    y = 0;
                    'loop_: while ((y) <= (anon_103_GRIDSIZE as i32)) {
                        'for_body: {
                            x = 0;
                            'loop_: while ((x) <= (anon_103_GRIDSIZE as i32)) {
                                'for_body: {
                                    (unsafe {
                                        let _x1: i32 = ((anon_103_D_GRID_X as i32)
                                            + ((x) * (anon_103_GRIDBLOCK_W as i32)));
                                        let _x2: i32 = ((anon_103_D_GRID_X as i32)
                                            + ((x) * (anon_103_GRIDBLOCK_W as i32)));
                                        GraphicPageClass::Draw_Line(
                                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut LogicPage_28,
                                            ))),
                                            _x1,
                                            (anon_103_D_GRID_Y as i32),
                                            _x2,
                                            ((anon_103_D_GRID_Y as i32)
                                                + ((anon_103_GRIDSIZE as i32)
                                                    * (anon_103_GRIDBLOCK_H as i32))),
                                            66,
                                        )
                                    });
                                }
                                x.postfix_inc();
                            }
                            (unsafe {
                                let _y1: i32 = ((anon_103_D_GRID_Y as i32)
                                    + ((y) * (anon_103_GRIDBLOCK_H as i32)));
                                let _y2: i32 = ((anon_103_D_GRID_Y as i32)
                                    + ((y) * (anon_103_GRIDBLOCK_H as i32)));
                                GraphicPageClass::Draw_Line(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut LogicPage_28,
                                    ))),
                                    (anon_103_D_GRID_X as i32),
                                    _y1,
                                    ((anon_103_D_GRID_X as i32)
                                        + ((anon_103_GRIDSIZE as i32)
                                            * (anon_103_GRIDBLOCK_W as i32))),
                                    _y2,
                                    66,
                                )
                            });
                        }
                        y.postfix_inc();
                    }
                    (unsafe {
                        Fancy_Text_Print_61(
                            (unsafe { ObjectTypeClass::Full_Name(&raw const (*curobj)) }),
                            (anon_102_D_PICTURE_CX as i32),
                            ((anon_102_D_PICTURE_Y as i32) + (anon_102_D_MARGIN as i32)),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut CC_GREEN_30)),
                            0,
                            (unsafe {
                                let _a: TextPrintType = (unsafe {
                                    let _a: TextPrintType = (unsafe {
                                        operator_bitor_15(
                                            (TextPrintType_TPF_CENTER_T as TextPrintType),
                                            TextPrintType_TPF_6PT_GRAD,
                                        )
                                    });
                                    operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                                });
                                operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                            }),
                        )
                    });
                }
                if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                    i = 0;
                    typeindex = 0;
                    'loop_: while ((typeindex) < (9)) {
                        'for_body: {
                            i += (*this).NumType[(typeindex) as usize];
                            if (((*this).LastChoice) < (i)) {
                                break 'loop_;
                            }
                        }
                        typeindex.postfix_inc();
                    }
                    (unsafe { GadgetClass::Turn_Off(&raw mut templatebtn) });
                    (unsafe { GadgetClass::Turn_Off(&raw mut overlaybtn) });
                    (unsafe { GadgetClass::Turn_Off(&raw mut smudgebtn) });
                    (unsafe { GadgetClass::Turn_Off(&raw mut terrainbtn) });
                    (unsafe { GadgetClass::Turn_Off(&raw mut unitbtn) });
                    (unsafe { GadgetClass::Turn_Off(&raw mut infantrybtn) });
                    (unsafe { GadgetClass::Turn_Off(&raw mut aircraftbtn) });
                    (unsafe { GadgetClass::Turn_Off(&raw mut buildingbtn) });
                    'switch: {
                        match { ((typeindex) + (anon_104_BUTTON_TEMPLATE as i32)) } {
                            __v if __v == (anon_104_BUTTON_TEMPLATE as i32) => {
                                (unsafe { GadgetClass::Turn_On(&raw mut templatebtn) });
                                break 'switch;
                            }
                            __v if __v == (anon_104_BUTTON_OVERLAY as i32) => {
                                (unsafe { GadgetClass::Turn_On(&raw mut overlaybtn) });
                                break 'switch;
                            }
                            __v if __v == (anon_104_BUTTON_SMUDGE as i32) => {
                                (unsafe { GadgetClass::Turn_On(&raw mut smudgebtn) });
                                break 'switch;
                            }
                            __v if __v == (anon_104_BUTTON_TERRAIN as i32) => {
                                (unsafe { GadgetClass::Turn_On(&raw mut terrainbtn) });
                                break 'switch;
                            }
                            __v if __v == (anon_104_BUTTON_UNIT as i32) => {
                                (unsafe { GadgetClass::Turn_On(&raw mut unitbtn) });
                                break 'switch;
                            }
                            __v if __v == (anon_104_BUTTON_INFANTRY as i32) => {
                                (unsafe { GadgetClass::Turn_On(&raw mut infantrybtn) });
                                break 'switch;
                            }
                            __v if __v == (anon_104_BUTTON_AIRCRAFT as i32) => {
                                (unsafe { GadgetClass::Turn_On(&raw mut aircraftbtn) });
                                break 'switch;
                            }
                            __v if __v == (anon_104_BUTTON_BUILDING as i32) => {
                                (unsafe { GadgetClass::Turn_On(&raw mut buildingbtn) });
                                break 'switch;
                            }
                            _ => {}
                        }
                    };
                }
                (unsafe { ControlClass::Draw_All(&raw mut (*commands)) });
                (unsafe { Show_Mouse_54() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { ControlClass::Input(&raw mut (*commands)) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_104_BUTTON_GDI as i32) | (4096))
                        || __v == ((anon_104_BUTTON_NOD as i32) | (4096))
                        || __v == ((anon_104_BUTTON_NEUTRAL as i32) | (4096))
                        || __v == ((anon_104_BUTTON_MULTI1 as i32) | (4096))
                        || __v == ((anon_104_BUTTON_MULTI2 as i32) | (4096))
                        || __v == ((anon_104_BUTTON_MULTI3 as i32) | (4096))
                        || __v == ((anon_104_BUTTON_MULTI4 as i32) | (4096)) =>
                    {
                        house =
                            ((((input) & (!4096)) - (anon_104_BUTTON_GDI as i32)) as HousesType);
                        if !(unsafe { MapEditClass::Verify_House(this, house, curobj) }) {
                            (unsafe {
                                let _house: HousesType = (*this).LastHouse;
                                MapEditClass::Set_House_Buttons(
                                    this,
                                    _house,
                                    commands,
                                    (anon_104_BUTTON_GDI as i32),
                                )
                            });
                            break 'switch;
                        }
                        (*this).LastHouse = house;
                        (unsafe {
                            let _house: HousesType = (*this).LastHouse;
                            MapEditClass::Set_House_Buttons(
                                this,
                                _house,
                                commands,
                                (anon_104_BUTTON_GDI as i32),
                            )
                        });
                        display = RedrawType_REDRAW_OBJECT;
                        break 'switch;
                    }
                    __v if __v == (260) || __v == ((anon_104_BUTTON_NEXT as i32) | (4096)) => {
                        (*this).LastChoice.postfix_inc();
                        if (((*this).LastChoice) == ((*this).ObjCount)) {
                            (*this).LastChoice = 0;
                        }
                        curobj = (*this).Objects[((*this).LastChoice) as usize];
                        if !(unsafe {
                            let _house: HousesType = (*this).LastHouse;
                            MapEditClass::Verify_House(this, _house, curobj)
                        }) {
                            (*this).LastHouse = (unsafe {
                                let _curhouse: HousesType = (*this).LastHouse;
                                MapEditClass::Cycle_House(this, _curhouse, curobj)
                            });
                            (unsafe {
                                let _house: HousesType = (*this).LastHouse;
                                MapEditClass::Set_House_Buttons(
                                    this,
                                    _house,
                                    commands,
                                    (anon_104_BUTTON_GDI as i32),
                                )
                            });
                        }
                        (unsafe { GadgetClass::Turn_Off(&raw mut nextbtn) });
                        display = RedrawType_REDRAW_OBJECT;
                        break 'switch;
                    }
                    __v if __v == (259) || __v == ((anon_104_BUTTON_PREV as i32) | (4096)) => {
                        (*this).LastChoice.postfix_dec();
                        if (((*this).LastChoice) < (0)) {
                            (*this).LastChoice = (((*this).ObjCount) - (1));
                        }
                        curobj = (*this).Objects[((*this).LastChoice) as usize];
                        if !(unsafe {
                            let _house: HousesType = (*this).LastHouse;
                            MapEditClass::Verify_House(this, _house, curobj)
                        }) {
                            (*this).LastHouse = (unsafe {
                                let _curhouse: HousesType = (*this).LastHouse;
                                MapEditClass::Cycle_House(this, _curhouse, curobj)
                            });
                            (unsafe {
                                let _house: HousesType = (*this).LastHouse;
                                MapEditClass::Set_House_Buttons(
                                    this,
                                    _house,
                                    commands,
                                    (anon_104_BUTTON_GDI as i32),
                                )
                            });
                        }
                        (unsafe { GadgetClass::Turn_Off(&raw mut prevbtn) });
                        display = RedrawType_REDRAW_OBJECT;
                        break 'switch;
                    }
                    __v if __v == ((anon_104_BUTTON_TEMPLATE as i32) | (4096))
                        || __v == ((anon_104_BUTTON_OVERLAY as i32) | (4096))
                        || __v == ((anon_104_BUTTON_SMUDGE as i32) | (4096))
                        || __v == ((anon_104_BUTTON_TERRAIN as i32) | (4096))
                        || __v == ((anon_104_BUTTON_UNIT as i32) | (4096))
                        || __v == ((anon_104_BUTTON_INFANTRY as i32) | (4096))
                        || __v == ((anon_104_BUTTON_AIRCRAFT as i32) | (4096))
                        || __v == ((anon_104_BUTTON_BUILDING as i32) | (4096)) =>
                    {
                        typeindex = ((input) - ((anon_104_BUTTON_TEMPLATE as i32) | (4096)));
                        if (((*this).NumType[(typeindex) as usize]) == (0)) {
                            display = RedrawType_REDRAW_BUTTONS;
                            break 'switch;
                        }
                        (*this).LastChoice = (*this).TypeOffset[(typeindex) as usize];
                        curobj = (*this).Objects[((*this).LastChoice) as usize];
                        if !(unsafe {
                            let _house: HousesType = (*this).LastHouse;
                            MapEditClass::Verify_House(this, _house, curobj)
                        }) {
                            (*this).LastHouse = (unsafe {
                                let _curhouse: HousesType = (*this).LastHouse;
                                MapEditClass::Cycle_House(this, _curhouse, curobj)
                            });
                            (unsafe {
                                let _house: HousesType = (*this).LastHouse;
                                MapEditClass::Set_House_Buttons(
                                    this,
                                    _house,
                                    commands,
                                    (anon_104_BUTTON_GDI as i32),
                                )
                            });
                        }
                        display = RedrawType_REDRAW_OBJECT;
                        break 'switch;
                    }
                    __v if __v == 262 => {
                        typeindex.postfix_inc();
                        if ((typeindex) == (9)) {
                            typeindex = 0;
                        }
                        (*this).LastChoice = (*this).TypeOffset[(typeindex) as usize];
                        curobj = (*this).Objects[((*this).LastChoice) as usize];
                        if !(unsafe {
                            let _house: HousesType = (*this).LastHouse;
                            MapEditClass::Verify_House(this, _house, curobj)
                        }) {
                            (*this).LastHouse = (unsafe {
                                let _curhouse: HousesType = (*this).LastHouse;
                                MapEditClass::Cycle_House(this, _curhouse, curobj)
                            });
                            (unsafe {
                                let _house: HousesType = (*this).LastHouse;
                                MapEditClass::Set_House_Buttons(
                                    this,
                                    _house,
                                    commands,
                                    (anon_104_BUTTON_GDI as i32),
                                )
                            });
                        }
                        display = RedrawType_REDRAW_OBJECT;
                        break 'switch;
                    }
                    __v if __v == 261 => {
                        typeindex.postfix_dec();
                        if ((typeindex) < (0)) {
                            typeindex = ((9) - (1));
                        }
                        (*this).LastChoice = (*this).TypeOffset[(typeindex) as usize];
                        curobj = (*this).Objects[((*this).LastChoice) as usize];
                        if !(unsafe {
                            let _house: HousesType = (*this).LastHouse;
                            MapEditClass::Verify_House(this, _house, curobj)
                        }) {
                            (*this).LastHouse = (unsafe {
                                let _curhouse: HousesType = (*this).LastHouse;
                                MapEditClass::Cycle_House(this, _curhouse, curobj)
                            });
                            (unsafe {
                                let _house: HousesType = (*this).LastHouse;
                                MapEditClass::Set_House_Buttons(
                                    this,
                                    _house,
                                    commands,
                                    (anon_104_BUTTON_GDI as i32),
                                )
                            });
                        }
                        display = RedrawType_REDRAW_OBJECT;
                        break 'switch;
                    }
                    __v if __v == 263 => {
                        (*this).LastChoice = 0;
                        curobj = (*this).Objects[((*this).LastChoice) as usize];
                        if !(unsafe {
                            let _house: HousesType = (*this).LastHouse;
                            MapEditClass::Verify_House(this, _house, curobj)
                        }) {
                            (*this).LastHouse = (unsafe {
                                let _curhouse: HousesType = (*this).LastHouse;
                                MapEditClass::Cycle_House(this, _curhouse, curobj)
                            });
                            (unsafe {
                                let _house: HousesType = (*this).LastHouse;
                                MapEditClass::Set_House_Buttons(
                                    this,
                                    _house,
                                    commands,
                                    (anon_104_BUTTON_GDI as i32),
                                )
                            });
                        }
                        display = RedrawType_REDRAW_OBJECT;
                        break 'switch;
                    }
                    __v if __v == (257) || __v == ((anon_104_BUTTON_OK as i32) | (4096)) => {
                        cancel = false;
                        process = false;
                        break 'switch;
                    }
                    __v if __v == (258) || __v == ((anon_104_BUTTON_CANCEL as i32) | (4096)) => {
                        cancel = true;
                        process = false;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_26)),
            )
        });
        (unsafe { Flag_To_Redraw_62(true) });
        (unsafe { MouseClass::Render(this) });
        if cancel {
            return (-1_i32);
        }
        return (0);
    }
}
pub type anon_102 = u32;
pub const anon_102_D_DIALOG_W: anon_102 = 480;
pub const anon_102_D_DIALOG_H: anon_102 = 360;
pub const anon_102_D_DIALOG_X: anon_102 = 80;
pub const anon_102_D_DIALOG_Y: anon_102 = 20;
pub const anon_102_D_DIALOG_CX: anon_102 = 320;
pub const anon_102_D_TXT8_H: anon_102 = 22;
pub const anon_102_D_MARGIN: anon_102 = 14;
pub const anon_102_D_PICTURE_W: anon_102 = 304;
pub const anon_102_D_PICTURE_H: anon_102 = 210;
pub const anon_102_D_PICTURE_X: anon_102 = 96;
pub const anon_102_D_PICTURE_Y: anon_102 = 70;
pub const anon_102_D_PICTURE_CX: anon_102 = 248;
pub const anon_102_D_GDI_W: anon_102 = 90;
pub const anon_102_D_GDI_H: anon_102 = 18;
pub const anon_102_D_GDI_X: anon_102 = 94;
pub const anon_102_D_GDI_Y: anon_102 = 34;
pub const anon_102_D_NOD_W: anon_102 = 90;
pub const anon_102_D_NOD_H: anon_102 = 18;
pub const anon_102_D_NOD_X: anon_102 = 184;
pub const anon_102_D_NOD_Y: anon_102 = 34;
pub const anon_102_D_NEUTRAL_W: anon_102 = 90;
pub const anon_102_D_NEUTRAL_H: anon_102 = 18;
pub const anon_102_D_NEUTRAL_X: anon_102 = 274;
pub const anon_102_D_NEUTRAL_Y: anon_102 = 34;
pub const anon_102_D_MULTI1_W: anon_102 = 44;
pub const anon_102_D_MULTI1_H: anon_102 = 18;
pub const anon_102_D_MULTI1_X: anon_102 = 94;
pub const anon_102_D_MULTI1_Y: anon_102 = 34;
pub const anon_102_D_MULTI2_W: anon_102 = 44;
pub const anon_102_D_MULTI2_H: anon_102 = 18;
pub const anon_102_D_MULTI2_X: anon_102 = 138;
pub const anon_102_D_MULTI2_Y: anon_102 = 34;
pub const anon_102_D_MULTI3_W: anon_102 = 44;
pub const anon_102_D_MULTI3_H: anon_102 = 18;
pub const anon_102_D_MULTI3_X: anon_102 = 182;
pub const anon_102_D_MULTI3_Y: anon_102 = 34;
pub const anon_102_D_MULTI4_W: anon_102 = 44;
pub const anon_102_D_MULTI4_H: anon_102 = 18;
pub const anon_102_D_MULTI4_X: anon_102 = 226;
pub const anon_102_D_MULTI4_Y: anon_102 = 34;
pub const anon_102_D_LEFT_W: anon_102 = 90;
pub const anon_102_D_LEFT_H: anon_102 = 18;
pub const anon_102_D_LEFT_X: anon_102 = 153;
pub const anon_102_D_LEFT_Y: anon_102 = 294;
pub const anon_102_D_RIGHT_W: anon_102 = 90;
pub const anon_102_D_RIGHT_H: anon_102 = 18;
pub const anon_102_D_RIGHT_X: anon_102 = 253;
pub const anon_102_D_RIGHT_Y: anon_102 = 294;
pub const anon_102_D_TEMPLATE_W: anon_102 = 140;
pub const anon_102_D_TEMPLATE_H: anon_102 = 18;
pub const anon_102_D_TEMPLATE_X: anon_102 = 406;
pub const anon_102_D_TEMPLATE_Y: anon_102 = 70;
pub const anon_102_D_OVERLAY_W: anon_102 = 140;
pub const anon_102_D_OVERLAY_H: anon_102 = 18;
pub const anon_102_D_OVERLAY_X: anon_102 = 406;
pub const anon_102_D_OVERLAY_Y: anon_102 = 88;
pub const anon_102_D_SMUDGE_W: anon_102 = 140;
pub const anon_102_D_SMUDGE_H: anon_102 = 18;
pub const anon_102_D_SMUDGE_X: anon_102 = 406;
pub const anon_102_D_SMUDGE_Y: anon_102 = 106;
pub const anon_102_D_TERRAIN_W: anon_102 = 140;
pub const anon_102_D_TERRAIN_H: anon_102 = 18;
pub const anon_102_D_TERRAIN_X: anon_102 = 406;
pub const anon_102_D_TERRAIN_Y: anon_102 = 124;
pub const anon_102_D_UNIT_W: anon_102 = 140;
pub const anon_102_D_UNIT_H: anon_102 = 18;
pub const anon_102_D_UNIT_X: anon_102 = 406;
pub const anon_102_D_UNIT_Y: anon_102 = 142;
pub const anon_102_D_INFANTRY_W: anon_102 = 140;
pub const anon_102_D_INFANTRY_H: anon_102 = 18;
pub const anon_102_D_INFANTRY_X: anon_102 = 406;
pub const anon_102_D_INFANTRY_Y: anon_102 = 160;
pub const anon_102_D_AIRCRAFT_W: anon_102 = 140;
pub const anon_102_D_AIRCRAFT_H: anon_102 = 18;
pub const anon_102_D_AIRCRAFT_X: anon_102 = 406;
pub const anon_102_D_AIRCRAFT_Y: anon_102 = 178;
pub const anon_102_D_BUILDING_W: anon_102 = 140;
pub const anon_102_D_BUILDING_H: anon_102 = 18;
pub const anon_102_D_BUILDING_X: anon_102 = 406;
pub const anon_102_D_BUILDING_Y: anon_102 = 196;
pub const anon_102_D_OK_W: anon_102 = 90;
pub const anon_102_D_OK_H: anon_102 = 18;
pub const anon_102_D_OK_X: anon_102 = 153;
pub const anon_102_D_OK_Y: anon_102 = 348;
pub const anon_102_D_CANCEL_W: anon_102 = 90;
pub const anon_102_D_CANCEL_H: anon_102 = 18;
pub const anon_102_D_CANCEL_X: anon_102 = 253;
pub const anon_102_D_CANCEL_Y: anon_102 = 348;
pub type anon_103 = u32;
pub const anon_103_GRIDSIZE: anon_103 = 10;
pub const anon_103_GRIDBLOCK_W: anon_103 = 6;
pub const anon_103_GRIDBLOCK_H: anon_103 = 6;
pub const anon_103_D_GRID_X: anon_103 = 486;
pub const anon_103_D_GRID_Y: anon_103 = 306;
pub type anon_104 = u32;
pub const anon_104_BUTTON_GDI: anon_104 = 100;
pub const anon_104_BUTTON_NOD: anon_104 = 101;
pub const anon_104_BUTTON_NEUTRAL: anon_104 = 102;
pub const anon_104_BUTTON_JP: anon_104 = 103;
pub const anon_104_BUTTON_MULTI1: anon_104 = 104;
pub const anon_104_BUTTON_MULTI2: anon_104 = 105;
pub const anon_104_BUTTON_MULTI3: anon_104 = 106;
pub const anon_104_BUTTON_MULTI4: anon_104 = 107;
pub const anon_104_BUTTON_NEXT: anon_104 = 108;
pub const anon_104_BUTTON_PREV: anon_104 = 109;
pub const anon_104_BUTTON_OK: anon_104 = 110;
pub const anon_104_BUTTON_CANCEL: anon_104 = 111;
pub const anon_104_BUTTON_TEMPLATE: anon_104 = 112;
pub const anon_104_BUTTON_OVERLAY: anon_104 = 113;
pub const anon_104_BUTTON_SMUDGE: anon_104 = 114;
pub const anon_104_BUTTON_TERRAIN: anon_104 = 115;
pub const anon_104_BUTTON_UNIT: anon_104 = 116;
pub const anon_104_BUTTON_INFANTRY: anon_104 = 117;
pub const anon_104_BUTTON_AIRCRAFT: anon_104 = 118;
pub const anon_104_BUTTON_BUILDING: anon_104 = 119;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 1;
pub const RedrawType_REDRAW_OBJECT: RedrawType = 2;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 3;
pub const RedrawType_REDRAW_ALL: RedrawType = 3;
impl MapEditClass {
    pub unsafe fn Start_Placement(this: *mut Self) {
        let mut i: i32 = 0_i32;
        (unsafe { MapEditClass::Clear_List(this) });
        (unsafe { TemplateTypeClass::Prep_For_Add() });
        (unsafe { OverlayTypeClass::Prep_For_Add() });
        (unsafe { SmudgeTypeClass::Prep_For_Add() });
        (unsafe { TerrainTypeClass::Prep_For_Add() });
        (unsafe { UnitTypeClass::Prep_For_Add() });
        (unsafe { InfantryTypeClass::Prep_For_Add() });
        (unsafe { BuildingTypeClass::Prep_For_Add() });
        (*this).TypeOffset[(0) as usize] = 0;
        i = 1;
        'loop_: while ((i) < (9)) {
            'for_body: {
                (*this).TypeOffset[(i) as usize] = (((*this).TypeOffset[((i) - (1)) as usize])
                    + ((*this).NumType[((i) - (1)) as usize]));
            }
            i.postfix_inc();
        }
        if !((*this).BaseBuilding != 0) {
            if (((*this).LastChoice) >= ((*this).ObjCount)) {
                (*this).LastChoice = (((*this).ObjCount) - (1));
            }
            (*this).PendingObject = (*this).Objects[((*this).LastChoice) as usize];
            (*this).PendingHouse = (*this).LastHouse;
            (*this).PendingObjectPtr = (unsafe {
                let _house: *mut HouseClass =
                    (unsafe { HouseClass::As_Pointer(((*this).LastHouse as i32)) });
                ObjectTypeClass::Create_One_Of(&raw const (*(*this).PendingObject), _house)
            });
        } else {
            if (((*this).LastChoice) < ((*this).TypeOffset[(7) as usize])) {
                (*this).LastChoice = (*this).TypeOffset[(7) as usize];
            }
            if (((*this).LastChoice) >= ((*this).ObjCount)) {
                (*this).LastChoice = (((*this).ObjCount) - (1));
            }
            (*this).PendingObject = (*this).Objects[((*this).LastChoice) as usize];
            (*this).PendingHouse = {
                (*this).LastHouse = (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_22)).House;
                (*this).LastHouse
            };
            (*this).PendingObjectPtr = (unsafe {
                let _house: *mut HouseClass =
                    (unsafe { HouseClass::As_Pointer(((*this).LastHouse as i32)) });
                ObjectTypeClass::Create_One_Of(&raw const (*(*this).PendingObject), _house)
            });
        }
        if !(!((*this).PendingObjectPtr).is_null()) {
            (unsafe {
                CCMessageBox::Process(
                    &mut <CCMessageBox>::default(),
                    c"No more objects of this type available.".as_ptr(),
                )
            });
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_26)),
                )
            });
            (unsafe { Flag_To_Redraw_62(true) });
            (unsafe { MouseClass::Render(this) });
            (*this).PendingObject = std::ptr::null();
            if ((*this).BaseBuilding != 0) {
                (unsafe { MapEditClass::Cancel_Base_Building(this) });
            };
            return;
        }
        (unsafe { MouseClass::Set_Cursor_Pos(this) });
        (unsafe {
            let _shape: *const i16 =
                (unsafe { ObjectTypeClass::Occupy_List(&raw const (*(*this).PendingObject)) });
            MouseClass::Set_Cursor_Shape(this, _shape)
        });
    }
}
impl MapEditClass {
    pub unsafe fn Place_Object(this: *mut Self) -> i32 {
        let mut template_cell: i32 = 0_i32;
        let mut obj_coord: i32 = 0_i32;
        let mut okflag: i32 = 0_i32;
        let mut occupy: *const i16 = std::ptr::null();
        let mut occupier: *mut ObjectClass = std::ptr::null_mut();
        let mut save_ttype: i32 = 0_i32;
        let mut save_ticon: u8 = 0_u8;
        object_unsafe!(node, BaseNodeClass);
        if ((unsafe { ObjectTypeClass::What_Am_I(&raw const (*(*this).PendingObject)) })
            == (anon_16_RTTI_TEMPLATETYPE as i32))
        {
            okflag = (true as i32);
            occupy = (unsafe { ObjectTypeClass::Occupy_List(&raw const (*(*this).PendingObject)) });
            'loop_: while (((*occupy) as i32) != (-1_i32)) {
                template_cell =
                    ((((*this).ZoneCell) + ((*this).ZoneOffset as i32)) + ((*occupy) as i32));
                if !(unsafe {
                    CellClass::Cell_Occupier(
                        &raw mut (*(unsafe {
                            MouseClass::operator_index(&raw mut (*this), template_cell)
                        })),
                    )
                })
                .is_null()
                {
                    occupier = (unsafe {
                        CellClass::Cell_Occupier(
                            &raw mut (*(unsafe {
                                MouseClass::operator_index(&raw mut (*this), template_cell)
                            })),
                        )
                    });
                    obj_coord = (*occupier).Coord;
                    (unsafe { ObjectClass::Mark(&raw mut (*occupier), 1) });
                    save_ttype =
                        (*(unsafe { MouseClass::operator_index(&raw mut (*this), template_cell) }))
                            .TType;
                    save_ticon =
                        (*(unsafe { MouseClass::operator_index(&raw mut (*this), template_cell) }))
                            .TIcon;
                    (*(unsafe { MouseClass::operator_index(&raw mut (*this), template_cell) }))
                        .TType = (*((*this).PendingObject as *mut TemplateTypeClass)).Type;
                    (*(unsafe { MouseClass::operator_index(&raw mut (*this), template_cell) }))
                        .TIcon = (((unsafe { Cell_X_4(((*occupy) as i32)) })
                        + ((unsafe { Cell_Y_5(((*occupy) as i32)) })
                            * ((*((*this).PendingObject as *mut TemplateTypeClass)).Width)))
                        as u8);
                    (unsafe {
                        CellClass::Recalc_Attributes(
                            &raw mut (*(unsafe {
                                MouseClass::operator_index(&raw mut (*this), template_cell)
                            })),
                        )
                    });
                    if ((unsafe {
                        ObjectClass::Can_Enter_Cell(
                            &raw mut (*occupier),
                            (unsafe { Coord_Cell_10(obj_coord) }),
                        )
                    }) != (0))
                    {
                        okflag = (false as i32);
                    }
                    (*(unsafe { MouseClass::operator_index(&raw mut (*this), template_cell) }))
                        .TType = save_ttype;
                    (*(unsafe { MouseClass::operator_index(&raw mut (*this), template_cell) }))
                        .TIcon = save_ticon;
                    (unsafe {
                        CellClass::Recalc_Attributes(
                            &raw mut (*(unsafe {
                                MouseClass::operator_index(&raw mut (*this), template_cell)
                            })),
                        )
                    });
                    (unsafe { ObjectClass::Mark(&raw mut (*occupier), 2) });
                }
                occupy.postfix_inc();
            }
            if (okflag != 0) {
                if (unsafe {
                    let _coord: i32 = (unsafe {
                        Cell_Coord_11((((*this).ZoneCell) + ((*this).ZoneOffset as i32)))
                    });
                    ObjectClass::Unlimbo(&raw mut (*(*this).PendingObjectPtr), _coord)
                }) {
                    occupy = (unsafe {
                        ObjectTypeClass::Occupy_List(&raw const (*(*this).PendingObject))
                    });
                    'loop_: while (((*occupy) as i32) != (-1_i32)) {
                        template_cell = ((((*this).ZoneCell) + ((*this).ZoneOffset as i32))
                            + ((*occupy) as i32));
                        (*(unsafe {
                            MouseClass::operator_index(&raw mut (*this), template_cell)
                        }))
                        .Overlay = 0_u8;
                        (*(unsafe {
                            MouseClass::operator_index(&raw mut (*this), template_cell)
                        }))
                        .OverlayData = 0;
                        (*(unsafe {
                            MouseClass::operator_index(&raw mut (*this), template_cell)
                        }))
                        .Smudge = 0_u8;
                        (unsafe {
                            CellClass::Recalc_Attributes(
                                &raw mut (*(unsafe {
                                    MouseClass::operator_index(&raw mut (*this), template_cell)
                                })),
                            )
                        });
                        (unsafe {
                            CellClass::Wall_Update(
                                &raw mut (*(unsafe {
                                    MouseClass::operator_index(&raw mut (*this), template_cell)
                                })),
                            )
                        });
                        (unsafe {
                            CellClass::Concrete_Calc(
                                &raw mut (*(unsafe {
                                    MouseClass::operator_index(&raw mut (*this), template_cell)
                                })),
                            )
                        });
                        occupy.postfix_inc();
                    }
                    (*this).PendingObjectPtr = std::ptr::null_mut();
                    (*this).PendingObject = std::ptr::null();
                    (*this).PendingHouse = HousesType_HOUSE_NONE;
                    (unsafe { MouseClass::Set_Cursor_Shape(this, std::ptr::null()) });
                    (*this).TotalValue = (unsafe { MouseClass::Overpass(this) });
                    (unsafe { Flag_To_Redraw_62(false) });
                    return (0);
                }
                return (-1_i32);
            }
            return (-1_i32);
        }
        if ((unsafe { ObjectTypeClass::What_Am_I(&raw const (*(*this).PendingObject)) })
            == (anon_16_RTTI_INFANTRYTYPE as i32))
        {
            if (unsafe {
                Is_Spot_Free_68(
                    (unsafe {
                        Pixel_To_Coord_65(
                            (unsafe { Get_Mouse_X_66() }),
                            (unsafe { Get_Mouse_Y_67() }),
                        )
                    }),
                )
            }) {
                obj_coord = (unsafe {
                    Closest_Free_Spot_69(
                        (unsafe {
                            Pixel_To_Coord_65(
                                (unsafe { Get_Mouse_X_66() }),
                                (unsafe { Get_Mouse_Y_67() }),
                            )
                        }),
                    )
                });
            } else {
                obj_coord = (Default::default() as i32);
            }
            if (obj_coord as i64).is_null() {
                return (-1_i32);
            }
            if (unsafe { ObjectClass::Unlimbo(&raw mut (*(*this).PendingObjectPtr), obj_coord) }) {
                (unsafe {
                    InfantryClass::Set_Occupy_Bit(
                        &raw mut (*((*this).PendingObjectPtr as *mut InfantryClass)),
                        obj_coord,
                    )
                });
                (*this).PendingObjectPtr = std::ptr::null_mut();
                (*this).PendingObject = std::ptr::null();
                (*this).PendingHouse = HousesType_HOUSE_NONE;
                (unsafe { MouseClass::Set_Cursor_Shape(this, std::ptr::null()) });
                return (0);
            }
            return (-1_i32);
        }
        if (unsafe {
            let _coord: i32 =
                (unsafe { Cell_Coord_11((((*this).ZoneCell) + ((*this).ZoneOffset as i32))) });
            ObjectClass::Unlimbo(&raw mut (*(*this).PendingObjectPtr), _coord)
        }) {
            if ((unsafe { ObjectTypeClass::What_Am_I(&raw const (*(*this).PendingObject)) })
                == (anon_16_RTTI_OVERLAYTYPE as i32))
                && ((*((*this).PendingObject as *mut OverlayTypeClass)).IsTiberium)
            {
                (*this).TotalValue = (unsafe { MouseClass::Overpass(this) });
                (unsafe { Flag_To_Redraw_62(false) });
            }
            if ((*this).BaseBuilding != 0)
                && ((unsafe { ObjectTypeClass::What_Am_I(&raw const (*(*this).PendingObject)) })
                    == (anon_16_RTTI_BUILDINGTYPE as i32))
            {
                node.Type = (*((*this).PendingObject as *mut BuildingTypeClass)).Type;
                node.Coord = (*(*this).PendingObjectPtr).Coord;
                (unsafe {
                    DynamicVectorClass_BaseNodeClass_::Add(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_22)).Nodes,
                        &node,
                    )
                });
            }
            (*this).PendingObjectPtr = std::ptr::null_mut();
            (*this).PendingObject = std::ptr::null();
            (*this).PendingHouse = HousesType_HOUSE_NONE;
            (unsafe { MouseClass::Set_Cursor_Shape(this, std::ptr::null()) });
            return (0);
        }
        return (-1_i32);
    }
}
impl MapEditClass {
    pub unsafe fn Cancel_Placement(this: *mut Self) {
        {
            let __p = (*this).PendingObjectPtr;
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).PendingObject = std::ptr::null();
        (*this).PendingObjectPtr = std::ptr::null_mut();
        (*this).PendingHouse = HousesType_HOUSE_NONE;
        (unsafe { MouseClass::Set_Cursor_Shape(this, std::ptr::null()) });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_26)),
            )
        });
        (unsafe { Flag_To_Redraw_62(true) });
        (unsafe { MouseClass::Render(this) });
    }
}
impl MapEditClass {
    pub unsafe fn Place_Next(this: *mut Self) {
        {
            let __p = (*this).PendingObjectPtr;
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).PendingObjectPtr = std::ptr::null_mut();
        (*this).PendingObject = std::ptr::null();
        'loop_: while !(!((*this).PendingObjectPtr).is_null()) {
            (*this).LastChoice.postfix_inc();
            if (((*this).LastChoice) == ((*this).ObjCount)) {
                if !((*this).BaseBuilding != 0) {
                    (*this).LastChoice = 0;
                } else {
                    (*this).LastChoice = (*this).TypeOffset[(7) as usize];
                }
            }
            if !(unsafe {
                let _house: HousesType = (*this).LastHouse;
                let _objtype: *const ObjectTypeClass =
                    (*this).Objects[((*this).LastChoice) as usize];
                MapEditClass::Verify_House(this, _house, _objtype)
            }) {
                if !((*this).BaseBuilding != 0) {
                    (*this).LastHouse = (unsafe {
                        let _curhouse: HousesType = (*this).LastHouse;
                        let _objtype: *const ObjectTypeClass =
                            (*this).Objects[((*this).LastChoice) as usize];
                        MapEditClass::Cycle_House(this, _curhouse, _objtype)
                    });
                } else {
                    continue 'loop_;
                }
            }
            (*this).PendingObject = (*this).Objects[((*this).LastChoice) as usize];
            (*this).PendingHouse = (*this).LastHouse;
            (*this).PendingObjectPtr = (unsafe {
                let _house: *mut HouseClass =
                    (unsafe { HouseClass::As_Pointer(((*this).PendingHouse as i32)) });
                ObjectTypeClass::Create_One_Of(&raw const (*(*this).PendingObject), _house)
            });
            if !(!((*this).PendingObjectPtr).is_null()) {
                (*this).PendingObject = std::ptr::null();
            }
        }
        (unsafe { MouseClass::Set_Cursor_Pos(this) });
        (unsafe { MouseClass::Set_Cursor_Shape(this, std::ptr::null()) });
        (unsafe {
            let _shape: *const i16 =
                (unsafe { ObjectTypeClass::Occupy_List(&raw const (*(*this).PendingObject)) });
            MouseClass::Set_Cursor_Shape(this, _shape)
        });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_26)),
            )
        });
        (unsafe { Flag_To_Redraw_62(true) });
        (unsafe { MouseClass::Render(this) });
    }
}
impl MapEditClass {
    pub unsafe fn Place_Prev(this: *mut Self) {
        {
            let __p = (*this).PendingObjectPtr;
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).PendingObjectPtr = std::ptr::null_mut();
        (*this).PendingObject = std::ptr::null();
        'loop_: while !(!((*this).PendingObjectPtr).is_null()) {
            (*this).LastChoice.postfix_dec();
            if !((*this).BaseBuilding != 0) {
                if (((*this).LastChoice) < (0)) {
                    (*this).LastChoice = (((*this).ObjCount) - (1));
                }
            } else {
                if (((*this).LastChoice) < ((*this).TypeOffset[(7) as usize])) {
                    (*this).LastChoice = (((*this).ObjCount) - (1));
                }
            }
            if !(unsafe {
                let _house: HousesType = (*this).LastHouse;
                let _objtype: *const ObjectTypeClass =
                    (*this).Objects[((*this).LastChoice) as usize];
                MapEditClass::Verify_House(this, _house, _objtype)
            }) {
                if !((*this).BaseBuilding != 0) {
                    (*this).LastHouse = (unsafe {
                        let _curhouse: HousesType = (*this).LastHouse;
                        let _objtype: *const ObjectTypeClass =
                            (*this).Objects[((*this).LastChoice) as usize];
                        MapEditClass::Cycle_House(this, _curhouse, _objtype)
                    });
                } else {
                    continue 'loop_;
                }
            }
            (*this).PendingObject = (*this).Objects[((*this).LastChoice) as usize];
            (*this).PendingHouse = (*this).LastHouse;
            (*this).PendingObjectPtr = (unsafe {
                let _house: *mut HouseClass =
                    (unsafe { HouseClass::As_Pointer(((*this).PendingHouse as i32)) });
                ObjectTypeClass::Create_One_Of(&raw const (*(*this).PendingObject), _house)
            });
            if !(!((*this).PendingObjectPtr).is_null()) {
                (*this).PendingObject = std::ptr::null();
            }
        }
        (unsafe { MouseClass::Set_Cursor_Pos(this) });
        (unsafe { MouseClass::Set_Cursor_Shape(this, std::ptr::null()) });
        (unsafe {
            let _shape: *const i16 =
                (unsafe { ObjectTypeClass::Occupy_List(&raw const (*(*this).PendingObject)) });
            MouseClass::Set_Cursor_Shape(this, _shape)
        });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_26)),
            )
        });
        (unsafe { Flag_To_Redraw_62(true) });
        (unsafe { MouseClass::Render(this) });
    }
}
impl MapEditClass {
    pub unsafe fn Place_Next_Category(this: *mut Self) {
        let mut i: i32 = 0_i32;
        if ((*this).BaseBuilding != 0) {
            return;
        }
        {
            let __p = (*this).PendingObjectPtr;
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).PendingObjectPtr = std::ptr::null_mut();
        (*this).PendingObject = std::ptr::null();
        i = (*this).LastChoice;
        'loop_: while ((unsafe {
            ObjectTypeClass::What_Am_I(&raw const (*(*this).Objects[(i) as usize]))
        }) == (unsafe {
            ObjectTypeClass::What_Am_I(&raw const (*(*this).Objects[((*this).LastChoice) as usize]))
        })) {
            i.postfix_inc();
            if ((i) == ((*this).ObjCount)) {
                i = 0;
            }
        }
        (*this).LastChoice = i;
        'loop_: while !(!((*this).PendingObjectPtr).is_null()) {
            if !(unsafe {
                let _house: HousesType = (*this).LastHouse;
                let _objtype: *const ObjectTypeClass =
                    (*this).Objects[((*this).LastChoice) as usize];
                MapEditClass::Verify_House(this, _house, _objtype)
            }) {
                (*this).LastHouse = (unsafe {
                    let _curhouse: HousesType = (*this).LastHouse;
                    let _objtype: *const ObjectTypeClass =
                        (*this).Objects[((*this).LastChoice) as usize];
                    MapEditClass::Cycle_House(this, _curhouse, _objtype)
                });
            }
            (*this).PendingObject = (*this).Objects[((*this).LastChoice) as usize];
            (*this).PendingHouse = (*this).LastHouse;
            (*this).PendingObjectPtr = (unsafe {
                let _house: *mut HouseClass =
                    (unsafe { HouseClass::As_Pointer(((*this).PendingHouse as i32)) });
                ObjectTypeClass::Create_One_Of(&raw const (*(*this).PendingObject), _house)
            });
            if !(!((*this).PendingObjectPtr).is_null()) {
                (*this).PendingObject = std::ptr::null();
                (*this).LastChoice.postfix_inc();
                if (((*this).LastChoice) == ((*this).ObjCount)) {
                    (*this).LastChoice = 0;
                }
            }
        }
        (unsafe { MouseClass::Set_Cursor_Pos(this) });
        (unsafe { MouseClass::Set_Cursor_Shape(this, std::ptr::null()) });
        (unsafe {
            let _shape: *const i16 =
                (unsafe { ObjectTypeClass::Occupy_List(&raw const (*(*this).PendingObject)) });
            MouseClass::Set_Cursor_Shape(this, _shape)
        });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_26)),
            )
        });
        (unsafe { Flag_To_Redraw_62(true) });
        (unsafe { MouseClass::Render(this) });
    }
}
impl MapEditClass {
    pub unsafe fn Place_Prev_Category(this: *mut Self) {
        let mut i: i32 = 0_i32;
        if ((*this).BaseBuilding != 0) {
            return;
        }
        {
            let __p = (*this).PendingObjectPtr;
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).PendingObjectPtr = std::ptr::null_mut();
        (*this).PendingObject = std::ptr::null();
        i = (*this).LastChoice;
        'loop_: while ((unsafe {
            ObjectTypeClass::What_Am_I(&raw const (*(*this).Objects[(i) as usize]))
        }) == (unsafe {
            ObjectTypeClass::What_Am_I(&raw const (*(*this).Objects[((*this).LastChoice) as usize]))
        })) {
            i.postfix_dec();
            if ((i) < (0)) {
                i = (((*this).ObjCount) - (1));
            }
        }
        (*this).LastChoice = i;
        'loop_: while ((unsafe {
            ObjectTypeClass::What_Am_I(&raw const (*(*this).Objects[(i) as usize]))
        }) == (unsafe {
            ObjectTypeClass::What_Am_I(&raw const (*(*this).Objects[((*this).LastChoice) as usize]))
        })) {
            (*this).LastChoice = i;
            i.postfix_dec();
            if ((i) < (0)) {
                i = (((*this).ObjCount) - (1));
            }
        }
        'loop_: while !(!((*this).PendingObjectPtr).is_null()) {
            if !(unsafe {
                let _house: HousesType = (*this).LastHouse;
                let _objtype: *const ObjectTypeClass =
                    (*this).Objects[((*this).LastChoice) as usize];
                MapEditClass::Verify_House(this, _house, _objtype)
            }) {
                (*this).LastHouse = (unsafe {
                    let _curhouse: HousesType = (*this).LastHouse;
                    let _objtype: *const ObjectTypeClass =
                        (*this).Objects[((*this).LastChoice) as usize];
                    MapEditClass::Cycle_House(this, _curhouse, _objtype)
                });
            }
            (*this).PendingObject = (*this).Objects[((*this).LastChoice) as usize];
            (*this).PendingHouse = (*this).LastHouse;
            (*this).PendingObjectPtr = (unsafe {
                let _house: *mut HouseClass =
                    (unsafe { HouseClass::As_Pointer(((*this).PendingHouse as i32)) });
                ObjectTypeClass::Create_One_Of(&raw const (*(*this).PendingObject), _house)
            });
            if !(!((*this).PendingObjectPtr).is_null()) {
                (*this).PendingObject = std::ptr::null();
                (*this).LastChoice.postfix_dec();
                if (((*this).LastChoice) < (0)) {
                    (*this).LastChoice = (((*this).ObjCount) - (1));
                }
            }
        }
        (unsafe { MouseClass::Set_Cursor_Pos(this) });
        (unsafe { MouseClass::Set_Cursor_Shape(this, std::ptr::null()) });
        (unsafe {
            let _shape: *const i16 =
                (unsafe { ObjectTypeClass::Occupy_List(&raw const (*(*this).PendingObject)) });
            MouseClass::Set_Cursor_Shape(this, _shape)
        });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_26)),
            )
        });
        (unsafe { Flag_To_Redraw_62(true) });
        (unsafe { MouseClass::Render(this) });
    }
}
impl MapEditClass {
    pub unsafe fn Place_Home(this: *mut Self) {
        {
            let __p = (*this).PendingObjectPtr;
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).PendingObjectPtr = std::ptr::null_mut();
        (*this).PendingObject = std::ptr::null();
        if ((*this).BaseBuilding != 0) {
            return;
        }
        (*this).LastChoice = 0;
        'loop_: while !(!((*this).PendingObjectPtr).is_null()) {
            if !(unsafe {
                let _house: HousesType = (*this).LastHouse;
                let _objtype: *const ObjectTypeClass =
                    (*this).Objects[((*this).LastChoice) as usize];
                MapEditClass::Verify_House(this, _house, _objtype)
            }) {
                (*this).LastHouse = (unsafe {
                    let _curhouse: HousesType = (*this).LastHouse;
                    let _objtype: *const ObjectTypeClass =
                        (*this).Objects[((*this).LastChoice) as usize];
                    MapEditClass::Cycle_House(this, _curhouse, _objtype)
                });
            }
            (*this).PendingObject = (*this).Objects[((*this).LastChoice) as usize];
            (*this).PendingHouse = (*this).LastHouse;
            (*this).PendingObjectPtr = (unsafe {
                let _house: *mut HouseClass =
                    (unsafe { HouseClass::As_Pointer(((*this).PendingHouse as i32)) });
                ObjectTypeClass::Create_One_Of(&raw const (*(*this).PendingObject), _house)
            });
            if !(!((*this).PendingObjectPtr).is_null()) {
                (*this).PendingObject = std::ptr::null();
                (*this).LastChoice.postfix_inc();
                if (((*this).LastChoice) == ((*this).ObjCount)) {
                    (*this).LastChoice = 0;
                }
            }
        }
        (unsafe { MouseClass::Set_Cursor_Pos(this) });
        (unsafe { MouseClass::Set_Cursor_Shape(this, std::ptr::null()) });
        (unsafe {
            let _shape: *const i16 =
                (unsafe { ObjectTypeClass::Occupy_List(&raw const (*(*this).PendingObject)) });
            MouseClass::Set_Cursor_Shape(this, _shape)
        });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_26)),
            )
        });
        (unsafe { Flag_To_Redraw_62(true) });
        (unsafe { MouseClass::Render(this) });
    }
}
impl MapEditClass {
    pub unsafe fn Toggle_House(this: *mut Self) {
        let mut tp: *mut TechnoClass = std::ptr::null_mut();
        if ((*this).BaseBuilding != 0) {
            return;
        }
        if !(unsafe {
            ObjectClass::Is_Techno(&raw const (*((*this).PendingObjectPtr).cast_const()))
        }) {
            return;
        }
        (*this).LastHouse = (unsafe {
            let _curhouse: HousesType = (unsafe {
                ObjectClass::Owner(&raw const (*((*this).PendingObjectPtr).cast_const()))
            });
            let _objtype: *const ObjectTypeClass = (*this).PendingObject;
            MapEditClass::Cycle_House(this, _curhouse, _objtype)
        });
        tp = ((*this).PendingObjectPtr as *mut TechnoClass);
        (*tp).House = (unsafe { HouseClass::As_Pointer(((*this).LastHouse as i32)) });
        (*this).PendingHouse = (*this).LastHouse;
    }
}
impl MapEditClass {
    pub unsafe fn Set_House_Buttons(
        this: *mut Self,
        mut house: HousesType,
        mut btnlist: *mut GadgetClass,
        mut base_id: i32,
    ) {
        let mut h: HousesType = (0 as libc::c_char);
        let mut id: i32 = 0_i32;
        let mut btn: *mut TextButtonClass = std::ptr::null_mut();
        h = HousesType_HOUSE_FIRST;
        'loop_: while ((h as i32) < (HousesType_HOUSE_COUNT as i32)) {
            'for_body: {
                id = ((h as i32) + (base_id));
                btn = ((unsafe { GadgetClass::Extract_Gadget(&raw mut (*btnlist), id) })
                    as *mut TextButtonClass);
                if !(btn).is_null() {
                    if ((h as i32) == (house as i32)) {
                        (unsafe { GadgetClass::Turn_On(&raw mut (*btn)) });
                    } else {
                        (unsafe { GadgetClass::Turn_Off(&raw mut (*btn)) });
                    }
                }
            }
            (unsafe {
                let _h: *mut HousesType = &mut h;
                operator_post_inc_13(_h, 0)
            });
        }
    }
}
impl MapEditClass {
    pub unsafe fn Start_Trigger_Placement(this: *mut Self) {
        (unsafe { Set_Default_Mouse_70(1) });
        (unsafe { Override_Mouse_Shape_71(1) });
    }
}
impl MapEditClass {
    pub unsafe fn Stop_Trigger_Placement(this: *mut Self) {
        (*this).CurTrigger = std::ptr::null_mut();
        (unsafe { Set_Default_Mouse_70(0) });
        (unsafe { Override_Mouse_Shape_71(0) });
    }
}
impl MapEditClass {
    pub unsafe fn Place_Trigger(this: *mut Self) {
        let mut object: *mut ObjectClass = std::ptr::null_mut();
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut cell: i32 = 0_i32;
        x = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_29))).MouseQX;
        y = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_29))).MouseQY;
        cell = (unsafe { Click_Cell_Calc_63(x, y) });
        x = (((x) - ((*this).TacPixelX)) % (24));
        y = (((y) - ((*this).TacPixelY)) % (24));
        object = (unsafe { Cell_Object_64(cell, x, y) });
        if (!(object).is_null())
            && (unsafe { TriggerClass::Event_Need_Object((*(*this).CurTrigger).Event) })
        {
            (*object).Trigger = (*this).CurTrigger;
        } else {
            if (((*(*this).CurTrigger).Event) <= (1000)) {
                (*(unsafe {
                    MapClass::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_36)),
                        cell,
                    )
                }))
                .IsTrigger = 1;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_21))
                    [(cell) as usize] = (*this).CurTrigger;
            }
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_26)),
            )
        });
        (unsafe { Flag_To_Redraw_62(true) });
    }
}
impl MapEditClass {
    pub unsafe fn Start_Base_Building(this: *mut Self) {
        (unsafe { MapEditClass::Build_Base_To(this, 100) });
        (*this).BaseBuilding = 1_u32;
        (unsafe { MapEditClass::Start_Placement(this) });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_26)),
            )
        });
        (unsafe { Flag_To_Redraw_62(true) });
    }
}
impl MapEditClass {
    pub unsafe fn Cancel_Base_Building(this: *mut Self) {
        (unsafe {
            let _percent: i32 = (*this).BasePercent;
            MapEditClass::Build_Base_To(this, _percent)
        });
        (unsafe { MapEditClass::Cancel_Placement(this) });
        (*this).BaseBuilding = 0_u32;
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_26)),
            )
        });
        (unsafe { Flag_To_Redraw_62(true) });
    }
}
impl MapEditClass {
    pub unsafe fn Build_Base_To(this: *mut Self, mut percent: i32) {
        let mut i: i32 = 0_i32;
        let mut num_buildings: i32 = 0_i32;
        let mut objtype: *const BuildingTypeClass = std::ptr::null();
        let mut obj: *mut BuildingClass = std::ptr::null_mut();
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_BaseNodeClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_22)).Nodes,
                )
            }))
        {
            'for_body: {
                if (unsafe {
                    BaseClass::Is_Built(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_22)),
                        i,
                    )
                }) {
                    obj = (unsafe {
                        BaseClass::Get_Building(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_22)),
                            i,
                        )
                    });
                    {
                        let __p = obj;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
            }
            i.postfix_inc();
        }
        num_buildings = (((unsafe {
            DynamicVectorClass_BaseNodeClass_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_22)).Nodes,
            )
        }) * (percent))
            / (100));
        i = 0;
        'loop_: while ((i) < (num_buildings)) {
            'for_body: {
                objtype = (unsafe {
                    BuildingTypeClass::As_Reference(
                        (*(unsafe {
                            DynamicVectorClass_BaseNodeClass_::operator_index_5(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_22))
                                    .Nodes,
                                i,
                            )
                        }))
                        .Type,
                    )
                })
                .cast_const();
                obj = ((unsafe {
                    ObjectTypeClass::Create_One_Of(
                        &raw const (*objtype),
                        (unsafe {
                            HouseClass::As_Pointer(
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Base_22)).House
                                    as i32),
                            )
                        }),
                    )
                }) as *mut BuildingClass);
                if !(unsafe {
                    ObjectClass::Unlimbo(
                        &raw mut (*obj),
                        (*(unsafe {
                            DynamicVectorClass_BaseNodeClass_::operator_index_5(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_22))
                                    .Nodes,
                                i,
                            )
                        }))
                        .Coord,
                    )
                }) {
                    {
                        let __p = obj;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    (unsafe {
                        CCMessageBox::Process(
                            &mut <CCMessageBox>::default(),
                            c"Unable to build base!".as_ptr(),
                        )
                    });
                    return;
                }
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const record_25);
    std::cell::LazyCell::force(&*&raw const ObjectTable_38);
    std::cell::LazyCell::force(&*&raw const BldgRefTable_39);
    std::cell::LazyCell::force(&*&raw const PooledObjects_40);
    std::cell::LazyCell::force(&*&raw const HouseTable_41);
    std::cell::LazyCell::force(&*&raw const KeyboardInstance_42);
    std::cell::LazyCell::force(&*&raw const SeenInstance_43);
    std::cell::LazyCell::force(&*&raw const LogicPageInstance_44);
    std::cell::LazyCell::force(&*&raw const SchemeInstance_45);
    std::cell::LazyCell::force(&*&raw const ObjectCursor_46);
    std::cell::LazyCell::force(&*&raw const BaseBuiltTable_47);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_17);
    std::cell::LazyCell::force(&*&raw const HouseTypeTable_18);
    std::cell::LazyCell::force(&*&raw const TriggerTable_19);
    std::cell::LazyCell::force(&*&raw const CellTable_20);
    std::cell::LazyCell::force(&*&raw const Base_22);
    std::cell::LazyCell::force(&*&raw const Scen_23);
    std::cell::LazyCell::force(&*&raw const GadgetTable_24);
    std::cell::LazyCell::force(&*&raw const HiddenPage_26);
    std::cell::LazyCell::force(&*&raw const ScenPlayer_14);
    std::cell::LazyCell::force(&*&raw const AllSurfaces_31);
    std::cell::LazyCell::force(&*&raw const GreenSchemeInstance_48);
    std::cell::LazyCell::force(&*&raw const CC_GREEN_30);
    std::cell::LazyCell::force(&*&raw const CellTriggers_21);
    std::cell::LazyCell::force(&*&raw const SeenBuff_27);
    std::cell::LazyCell::force(&*&raw const LogicPage_28);
    std::cell::LazyCell::force(&*&raw const _Kbd_29);
    std::cell::LazyCell::force(&*&raw const Map_36);
    std::cell::LazyCell::force(&*&raw const ActiveEditor_37);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_32);
    std::cell::LazyCell::force(&*&raw const WindowList_33);
    std::cell::LazyCell::force(&*&raw const WinW_34);
    std::cell::LazyCell::force(&*&raw const WinH_35);
}
