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
pub unsafe fn operator_post_inc_0(value: *mut HousesType, mut _a1: i32) -> *mut HousesType {
    (*value) = ((((*value) as i32) + (1)) as HousesType);
    return &mut (*value);
}
pub type KindType = u8;
pub const KindType_KIND_NONE: KindType = 0;
pub const KindType_KIND_CELL: KindType = 1;
pub const KindType_KIND_UNIT: KindType = 2;
pub const KindType_KIND_INFANTRY: KindType = 3;
pub const KindType_KIND_BUILDING: KindType = 4;
pub const KindType_KIND_TERRAIN: KindType = 5;
pub const KindType_KIND_AIRCRAFT: KindType = 6;
pub const KindType_KIND_TEMPLATE: KindType = 7;
pub const KindType_KIND_BULLET: KindType = 8;
pub const KindType_KIND_ANIMATION: KindType = 9;
pub const KindType_KIND_TRIGGER: KindType = 10;
pub const KindType_KIND_TEAM: KindType = 11;
pub const KindType_KIND_TEAMTYPE: KindType = 12;
pub unsafe fn Target_Kind_1(mut a: u16) -> KindType {
    return (((a as u32) >> (12)) as KindType);
}
pub unsafe fn Build_Target_2(mut kind: KindType, mut value: i32) -> u16 {
    return ((((kind as u32) << (12)) | (value as u32)) as u16);
}
pub unsafe fn Is_Target_Trigger_3(mut a: u16) -> bool {
    return (((unsafe { Target_Kind_1(a) }) as i32) == (KindType_KIND_TRIGGER as i32));
}
pub type MissionType = libc::c_char;
pub const MissionType_MISSION_NONE: MissionType = -1;
pub const MissionType_MISSION_HUNT: MissionType = 0;
pub type AnimType = i32;
pub const AnimType_ANIM_NONE: AnimType = 0;
pub const AnimType_ANIM_LZ_SMOKE: AnimType = 1;
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_SPECIAL: RTTIType = 1;
pub type SpecialWeaponType = i32;
pub const SpecialWeaponType_SPC_AIR_STRIKE: SpecialWeaponType = 0;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SuperClass {
    pub Enabled: i32,
    pub Charged: i32,
}
impl SuperClass {
    pub unsafe fn Enable(
        this: *mut Self,
        mut onetime: bool,
        mut player: bool,
        mut quiet: bool,
    ) -> bool {
        (*this).Enabled = 1;
        return (true);
    }
    pub unsafe fn Forced_Charge(this: *mut Self, mut player: bool) {
        (*this).Charged = 1;
    }
}
impl DefaultConstructibleUnsafe for SuperClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Enabled).write(0);
        (&raw mut (*this).Charged).write(0);
    }
}
impl Default for SuperClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SuperClass = <SuperClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseTypeClass {
    pub House: HousesType,
    pub IniName: *const libc::c_char,
}
impl HouseTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> HousesType {
        return (HousesType_HOUSE_NONE);
    }
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).IniName).write(c"".as_ptr());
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
pub struct TeamTypeClass {
    pub IniName: *const libc::c_char,
}
impl DefaultConstructibleUnsafe for TeamTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write(c"".as_ptr());
    }
}
impl Default for TeamTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeClass = <TeamTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamClass {
    pub Removed: i32,
}
impl DefaultConstructibleUnsafe for TeamClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Removed).write(0);
    }
}
impl Default for TeamClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamClass = <TeamClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {
    pub IsAlerted: u32,
    pub IsHuman: u32,
    pub IsToWin: u32,
    pub IsToLose: u32,
    pub IsAirstrikePending: u32,
    pub Blockage: i32,
    pub BorrowedTime: u32,
    pub Class: *mut HouseTypeClass,
    pub IonCannon: SuperClass,
    pub AirStrike: SuperClass,
    pub NukeStrike: SuperClass,
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsAlerted).write(0_u32);
        (&raw mut (*this).IsHuman).write(0_u32);
        (&raw mut (*this).IsToWin).write(0_u32);
        (&raw mut (*this).IsToLose).write(0_u32);
        (&raw mut (*this).IsAirstrikePending).write(0_u32);
        (&raw mut (*this).Blockage).write(0);
        (&raw mut (*this).BorrowedTime).write(0_u32);
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).IonCannon);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).AirStrike);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).NukeStrike);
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
pub struct ObjectClass {
    pub Trigger: *mut TriggerClass,
}
impl ObjectClass {
    pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return (false);
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Trigger).write(std::ptr::null_mut());
    }
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = <ObjectClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TechnoClass {
    pub House: *mut HouseClass,
}
impl TechnoClass {
    pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return (true);
    }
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct UnitClass {
    pub IsDown: u32,
    pub IsInLimbo: u32,
    pub Team: *mut TeamClass,
    pub House: *mut HouseClass,
    pub Trigger: *mut TriggerClass,
}
impl UnitClass {
    pub unsafe fn Assign_Mission(this: *mut Self, mut mission: MissionType) {}
}
impl DefaultConstructibleUnsafe for UnitClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsDown).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).Team).write(std::ptr::null_mut());
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).Trigger).write(std::ptr::null_mut());
    }
}
impl Default for UnitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitClass = <UnitClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct InfantryClass {
    pub IsDown: u32,
    pub IsInLimbo: u32,
    pub Team: *mut TeamClass,
    pub House: *mut HouseClass,
    pub Trigger: *mut TriggerClass,
}
impl InfantryClass {
    pub unsafe fn Assign_Mission(this: *mut Self, mut mission: MissionType) {}
}
impl DefaultConstructibleUnsafe for InfantryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsDown).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).Team).write(std::ptr::null_mut());
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).Trigger).write(std::ptr::null_mut());
    }
}
impl Default for InfantryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryClass = <InfantryClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BuildingClass {
    pub Trigger: *mut TriggerClass,
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Trigger).write(std::ptr::null_mut());
    }
}
impl Default for BuildingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingClass = <BuildingClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TerrainClass {
    pub Trigger: *mut TriggerClass,
}
impl DefaultConstructibleUnsafe for TerrainClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Trigger).write(std::ptr::null_mut());
    }
}
impl Default for TerrainClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainClass = <TerrainClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectCollection_UnitClass__64_ {
    pub Items: [UnitClass; 64],
    pub ActiveCount: i32,
}
impl ObjectCollection_UnitClass__64_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut UnitClass {
        if ((index) < (0)) || ((index) >= (64)) {
            return std::ptr::null_mut();
        }
        return (&mut (*this).Items[(index) as usize] as *mut UnitClass);
    }
}
impl Default for ObjectCollection_UnitClass__64_ {
    fn default() -> Self {
        unsafe {
            ObjectCollection_UnitClass__64_ {
                Items: [<UnitClass>::default(); 64],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectCollection_InfantryClass__64_ {
    pub Items: [InfantryClass; 64],
    pub ActiveCount: i32,
}
impl ObjectCollection_InfantryClass__64_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut InfantryClass {
        if ((index) < (0)) || ((index) >= (64)) {
            return std::ptr::null_mut();
        }
        return (&mut (*this).Items[(index) as usize] as *mut InfantryClass);
    }
}
impl Default for ObjectCollection_InfantryClass__64_ {
    fn default() -> Self {
        unsafe {
            ObjectCollection_InfantryClass__64_ {
                Items: [<InfantryClass>::default(); 64],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectCollection_BuildingClass__64_ {
    pub Items: [BuildingClass; 64],
    pub ActiveCount: i32,
}
impl ObjectCollection_BuildingClass__64_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut BuildingClass {
        if ((index) < (0)) || ((index) >= (64)) {
            return std::ptr::null_mut();
        }
        return (&mut (*this).Items[(index) as usize] as *mut BuildingClass);
    }
}
impl Default for ObjectCollection_BuildingClass__64_ {
    fn default() -> Self {
        unsafe {
            ObjectCollection_BuildingClass__64_ {
                Items: [<BuildingClass>::default(); 64],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectCollection_TerrainClass__64_ {
    pub Items: [TerrainClass; 64],
    pub ActiveCount: i32,
}
impl ObjectCollection_TerrainClass__64_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut TerrainClass {
        if ((index) < (0)) || ((index) >= (64)) {
            return std::ptr::null_mut();
        }
        return (&mut (*this).Items[(index) as usize] as *mut TerrainClass);
    }
}
impl Default for ObjectCollection_TerrainClass__64_ {
    fn default() -> Self {
        unsafe {
            ObjectCollection_TerrainClass__64_ {
                Items: [<TerrainClass>::default(); 64],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseHeap {
    pub Slots: [HouseClass; 10],
    pub ActiveCount: i32,
}
impl HouseHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn ID(this: *const Self, mut pointer: *const HouseClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if ((&(*this).Slots[(i) as usize] as *const HouseClass) == (pointer)) {
                        return (i);
                    }
                }
                i.postfix_inc();
            }
        }
        return (-1_i32);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut HouseClass {
        if ((index) < (0)) || ((index) >= (HousesType_HOUSE_COUNT as i32)) {
            index = 0;
        }
        return (&mut (*this).Slots[(index) as usize] as *mut HouseClass);
    }
}
impl DefaultConstructibleUnsafe for HouseHeap {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Slots).write(std::array::from_fn::<_, 10, _>(|_| {
            let mut __v: HouseClass = <HouseClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for HouseHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseHeap = <HouseHeap>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub static mut CAPACITY_8: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 64 });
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
struct TriggerHeap_Slot {
    pub Align: u64,
    pub Storage: [u8; 256],
}
impl Default for TriggerHeap_Slot {
    fn default() -> Self {
        unsafe {
            TriggerHeap_Slot {
                Align: 0_u64,
                Storage: [0_u8; 256],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerHeap {
    Slots: [TriggerHeap_Slot; 64],
    Pointers: [*mut TriggerClass; 64],
    ActiveCount: i32,
}
impl TriggerHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn ID(this: *const Self, mut pointer: *const TriggerClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if ((((*this).Pointers[(i) as usize]).cast_const()) == (pointer)) {
                        return (i);
                    }
                }
                i.postfix_inc();
            }
        }
        return (-1_i32);
    }
    pub unsafe fn Allocate(this: *mut Self) -> *mut ::libc::c_void {
        if (((*this).ActiveCount) >= (*std::cell::LazyCell::force_mut(&mut *&raw mut CAPACITY_8))) {
            return std::ptr::null_mut();
        }
        let mut slot: i32 = (*this).ActiveCount;
        (*this).Pointers[((*this).ActiveCount.postfix_inc()) as usize] =
            ((&mut (*this).Slots[(slot) as usize].Storage as *mut [u8; 256]) as *mut TriggerClass);
        return ((&mut (*this).Slots[(slot) as usize].Storage as *mut [u8; 256])
            as *mut ::libc::c_void);
    }
    pub unsafe fn Free(this: *mut Self, mut pointer: *mut ::libc::c_void) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if (((*this).Pointers[(i) as usize] as *mut ::libc::c_void) == (pointer)) {
                        {
                            let mut j: i32 = i;
                            'loop_: while ((j) < (((*this).ActiveCount) - (1))) {
                                'for_body: {
                                    (*this).Pointers[(j) as usize] =
                                        (*this).Pointers[((j) + (1)) as usize];
                                }
                                j.postfix_inc();
                            }
                        }
                        (*this).ActiveCount.postfix_dec();
                        (*this).Pointers[((*this).ActiveCount) as usize] = std::ptr::null_mut();
                        return (0);
                    }
                }
                i.postfix_inc();
            }
        }
        return (-1_i32);
    }
    pub unsafe fn Free_All(this: *mut Self) -> i32 {
        let mut count: i32 = (*this).ActiveCount;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    (*this).Pointers[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
        (*this).ActiveCount = 0;
        return (count);
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut TriggerClass {
        if ((index) < (0)) || ((index) >= ((*this).ActiveCount)) {
            return std::ptr::null_mut();
        }
        return ((*this).Pointers[(index) as usize]);
    }
}
impl DefaultConstructibleUnsafe for TriggerHeap {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Slots).write([<TriggerHeap_Slot>::default(); 64]);
        (&raw mut (*this).Pointers).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut CAPACITY_8))) {
                'for_body: {
                    (*this).Pointers[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for TriggerHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerHeap = <TriggerHeap>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub IsTrigger: u32,
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsTrigger).write(0_u32);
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
pub struct MapColumnClass {
    pub Redraw: i32,
}
impl MapColumnClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).Redraw = 1;
    }
}
impl DefaultConstructibleUnsafe for MapColumnClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Redraw).write(0);
    }
}
impl Default for MapColumnClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapColumnClass = <MapColumnClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapClass {
    pub Cells: [CellClass; 4096],
    pub Column: [MapColumnClass; 8],
    pub Added: i32,
}
impl MapClass {
    pub unsafe fn operator_index(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*this).Cells[(((cell as u16) as i32) & ((4096) - (1))) as usize]);
    }
    pub unsafe fn Add(this: *mut Self, mut type_: RTTIType, mut weapon: SpecialWeaponType) {
        (*this).Added.postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Cells).write(std::array::from_fn::<_, 4096, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).Column).write(std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: MapColumnClass = <MapColumnClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).Added).write(0);
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = <MapClass>::zero_init();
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
pub struct AnimClass {}
impl AnimClass {
    pub unsafe fn construct(this: *mut Self, mut type_: AnimType, mut coord: u32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Created_10)).postfix_inc();
    }
}
pub static mut CAPACITY_14: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 64 });
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerList {
    Items: [*mut TriggerClass; 64],
    ActiveCount: i32,
}
impl TriggerList {
    pub unsafe fn Add(this: *mut Self, mut trigger: *mut TriggerClass) {
        if (((*this).ActiveCount) < (*std::cell::LazyCell::force_mut(&mut *&raw mut CAPACITY_14))) {
            (*this).Items[((*this).ActiveCount.postfix_inc()) as usize] = trigger;
        }
    }
    pub unsafe fn Delete(this: *mut Self, mut trigger: *mut TriggerClass) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (trigger)) {
                        {
                            let mut j: i32 = i;
                            'loop_: while ((j) < (((*this).ActiveCount) - (1))) {
                                'for_body: {
                                    (*this).Items[(j) as usize] =
                                        (*this).Items[((j) + (1)) as usize];
                                }
                                j.postfix_inc();
                            }
                        }
                        (*this).ActiveCount.postfix_dec();
                        (*this).Items[((*this).ActiveCount) as usize] = std::ptr::null_mut();
                        return;
                    }
                }
                i.postfix_inc();
            }
        }
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut TriggerClass {
        if ((index) < (0)) || ((index) >= ((*this).ActiveCount)) {
            return std::ptr::null_mut();
        }
        return ((*this).Items[(index) as usize]);
    }
}
impl DefaultConstructibleUnsafe for TriggerList {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TriggerList {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerList = <TriggerList>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn stricmp_22(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: libc::c_char = if ((((*a) as i32) >= (('A' as libc::c_char) as i32))
            && (((*a) as i32) <= (('Z' as libc::c_char) as i32)))
        {
            ((((*a) as i32) + (32)) as libc::c_char)
        } else {
            (*a)
        };
        let mut cb: libc::c_char = if ((((*b) as i32) >= (('A' as libc::c_char) as i32))
            && (((*b) as i32) <= (('Z' as libc::c_char) as i32)))
        {
            ((((*b) as i32) + (32)) as libc::c_char)
        } else {
            (*b)
        };
        if ((ca as i32) != (cb as i32)) {
            return ((ca as i32) - (cb as i32));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((((*a) as u8) as i32) - (((*b) as u8) as i32));
}
pub type EventType = libc::c_char;
pub const EventType_EVENT_NONE: EventType = -1;
pub const EventType_EVENT_PLAYER_ENTERED: EventType = 0;
pub const EventType_EVENT_CELLFIRST: EventType = 0;
pub const EventType_EVENT_DISCOVERED: EventType = 1;
pub const EventType_EVENT_OBJECTFIRST: EventType = 1;
pub const EventType_EVENT_ATTACKED: EventType = 2;
pub const EventType_EVENT_DESTROYED: EventType = 3;
pub const EventType_EVENT_ANY: EventType = 4;
pub const EventType_EVENT_HOUSE_DISCOVERED: EventType = 5;
pub const EventType_EVENT_HOUSEFIRST: EventType = 5;
pub const EventType_EVENT_UNITS_DESTROYED: EventType = 6;
pub const EventType_EVENT_BUILDINGS_DESTROYED: EventType = 7;
pub const EventType_EVENT_ALL_DESTROYED: EventType = 8;
pub const EventType_EVENT_CREDITS: EventType = 9;
pub const EventType_EVENT_TIME: EventType = 10;
pub const EventType_EVENT_NBUILDINGS_DESTROYED: EventType = 11;
pub const EventType_EVENT_NUNITS_DESTROYED: EventType = 12;
pub const EventType_EVENT_NOFACTORIES: EventType = 13;
pub const EventType_EVENT_EVAC_CIVILIAN: EventType = 14;
pub const EventType_EVENT_BUILD: EventType = 15;
pub const EventType_EVENT_COUNT: EventType = 16;
pub const EventType_EVENT_FIRST: EventType = 0;
pub type TriggerClass_ActionType = i32;
pub const TriggerClass_ActionType_ACTION_NONE: TriggerClass_ActionType = -1;
pub const TriggerClass_ActionType_ACTION_WIN: TriggerClass_ActionType = 0;
pub const TriggerClass_ActionType_ACTION_LOSE: TriggerClass_ActionType = 1;
pub const TriggerClass_ActionType_ACTION_BEGIN_PRODUCTION: TriggerClass_ActionType = 2;
pub const TriggerClass_ActionType_ACTION_CREATE_TEAM: TriggerClass_ActionType = 3;
pub const TriggerClass_ActionType_ACTION_DESTROY_TEAM: TriggerClass_ActionType = 4;
pub const TriggerClass_ActionType_ACTION_ALL_HUNT: TriggerClass_ActionType = 5;
pub const TriggerClass_ActionType_ACTION_REINFORCEMENTS: TriggerClass_ActionType = 6;
pub const TriggerClass_ActionType_ACTION_DZ: TriggerClass_ActionType = 7;
pub const TriggerClass_ActionType_ACTION_AIRSTRIKE: TriggerClass_ActionType = 8;
pub const TriggerClass_ActionType_ACTION_NUKE: TriggerClass_ActionType = 9;
pub const TriggerClass_ActionType_ACTION_ION: TriggerClass_ActionType = 10;
pub const TriggerClass_ActionType_ACTION_DESTROY_XXXX: TriggerClass_ActionType = 11;
pub const TriggerClass_ActionType_ACTION_DESTROY_YYYY: TriggerClass_ActionType = 12;
pub const TriggerClass_ActionType_ACTION_DESTROY_ZZZZ: TriggerClass_ActionType = 13;
pub const TriggerClass_ActionType_ACTION_AUTOCREATE: TriggerClass_ActionType = 14;
pub const TriggerClass_ActionType_ACTION_WINLOSE: TriggerClass_ActionType = 15;
pub const TriggerClass_ActionType_ACTION_ALLOWWIN: TriggerClass_ActionType = 16;
pub const TriggerClass_ActionType_ACTION_COUNT: TriggerClass_ActionType = 17;
pub const TriggerClass_ActionType_ACTION_FIRST: TriggerClass_ActionType = 0;
pub type TriggerClass_PersistantType = u32;
pub const TriggerClass_PersistantType_VOLATILE: TriggerClass_PersistantType = 0;
pub const TriggerClass_PersistantType_SEMIPERSISTANT: TriggerClass_PersistantType = 1;
pub const TriggerClass_PersistantType_PERSISTANT: TriggerClass_PersistantType = 2;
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
pub struct TriggerClass {
    pub Team: *mut TeamTypeClass,
    pub IsActive: u32,
    pub IsPersistant: TriggerClass_PersistantType,
    pub AttachCount: i32,
    pub Event: EventType,
    pub Action: TriggerClass_ActionType,
    pub House: HousesType,
    pub Data: i32,
    pub DataCopy: i32,
    Name: [libc::c_char; 5],
    SaveLoadPadding: [u8; 32],
}
impl TriggerClass {
    pub unsafe fn INI_Name() -> *mut libc::c_char {
        return (c"Triggers".as_ptr()).cast_mut();
    }
    pub unsafe fn Get_Name(this: *const Self) -> *const libc::c_char {
        return ((*this).Name).as_ptr();
    }
    pub unsafe fn Set_Name(this: *mut Self, mut buf: *const libc::c_char) {
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).Name.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[libc::c_char; 5]>();
            strncpy_23(___dest, buf, ___n)
        });
        (*this).Name
            [((::std::mem::size_of::<[libc::c_char; 5]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as libc::c_char);
    }
}
impl DefaultConstructibleUnsafe for TriggerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Team).write(std::ptr::null_mut());
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsPersistant).write(0_u32);
        (&raw mut (*this).AttachCount).write(0_i32);
        (&raw mut (*this).Event).write((0 as libc::c_char));
        (&raw mut (*this).Action).write(0_i32);
        (&raw mut (*this).House).write((0 as libc::c_char));
        (&raw mut (*this).Data).write(0_i32);
        (&raw mut (*this).DataCopy).write(0_i32);
        (&raw mut (*this).Name).write([(0 as libc::c_char); 5]);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        (*this).IsPersistant = TriggerClass_PersistantType_VOLATILE;
        (*this).AttachCount = 0;
        (*this).Event = EventType_EVENT_NONE;
        (*this).Action = TriggerClass_ActionType_ACTION_NONE;
        (*this).House = HousesType_HOUSE_NONE;
        (*this).DataCopy = {
            (*this).Data = 0_i32;
            (*this).Data
        };
        (*this).Name[(0) as usize] = ('\0' as libc::c_char);
        (*this).Team = std::ptr::null_mut();
    }
}
pub static mut EventText_24: std::cell::LazyCell<[*const libc::c_char; 17]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"None".as_ptr(),
            c"Player Enters".as_ptr(),
            c"Discovered".as_ptr(),
            c"Attacked".as_ptr(),
            c"Destroyed".as_ptr(),
            c"Any".as_ptr(),
            c"House Discov.".as_ptr(),
            c"Units Destr.".as_ptr(),
            c"Bldgs Destr.".as_ptr(),
            c"All Destr.".as_ptr(),
            c"Credits".as_ptr(),
            c"Time".as_ptr(),
            c"# Bldgs Dstr.".as_ptr(),
            c"# Units Dstr.".as_ptr(),
            c"No Factories".as_ptr(),
            c"Civ. Evac.".as_ptr(),
            c"Built It".as_ptr(),
        ]
    });
pub static mut ActionText_25: std::cell::LazyCell<[*const libc::c_char; 18]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"None".as_ptr(),
            c"Win".as_ptr(),
            c"Lose".as_ptr(),
            c"Production".as_ptr(),
            c"Create Team".as_ptr(),
            c"Dstry Teams".as_ptr(),
            c"All to Hunt".as_ptr(),
            c"Reinforce.".as_ptr(),
            c"DZ at \'Z\'".as_ptr(),
            c"Airstrike".as_ptr(),
            c"Nuclear Missile".as_ptr(),
            c"Ion Cannon".as_ptr(),
            c"Dstry Trig \'XXXX\'".as_ptr(),
            c"Dstry Trig \'YYYY\'".as_ptr(),
            c"Dstry Trig \'ZZZZ\'".as_ptr(),
            c"Autocreate".as_ptr(),
            c"Cap=Win/Des=Lose".as_ptr(),
            c"Allow Win".as_ptr(),
        ]
    });
impl TriggerClass {
    pub unsafe fn Event_Need_Object(mut event: EventType) -> bool {
        'switch: {
            match { (event as i32) } {
                __v if __v == (EventType_EVENT_PLAYER_ENTERED as i32)
                    || __v == (EventType_EVENT_DISCOVERED as i32)
                    || __v == (EventType_EVENT_ATTACKED as i32)
                    || __v == (EventType_EVENT_DESTROYED as i32)
                    || __v == (EventType_EVENT_ANY as i32) =>
                {
                    return (true);
                }
                _ => {}
            }
        };
        return (false);
    }
}
impl TriggerClass {
    pub unsafe fn Event_Need_House(mut event: EventType) -> bool {
        'switch: {
            match { (event as i32) } {
                __v if __v == (EventType_EVENT_PLAYER_ENTERED as i32)
                    || __v == (EventType_EVENT_HOUSE_DISCOVERED as i32)
                    || __v == (EventType_EVENT_UNITS_DESTROYED as i32)
                    || __v == (EventType_EVENT_BUILDINGS_DESTROYED as i32)
                    || __v == (EventType_EVENT_ALL_DESTROYED as i32)
                    || __v == (EventType_EVENT_CREDITS as i32)
                    || __v == (EventType_EVENT_TIME as i32)
                    || __v == (EventType_EVENT_NBUILDINGS_DESTROYED as i32)
                    || __v == (EventType_EVENT_NUNITS_DESTROYED as i32)
                    || __v == (EventType_EVENT_NOFACTORIES as i32)
                    || __v == (EventType_EVENT_EVAC_CIVILIAN as i32)
                    || __v == (EventType_EVENT_BUILD as i32) =>
                {
                    return (true);
                }
                _ => {}
            }
        };
        return (false);
    }
}
impl TriggerClass {
    pub unsafe fn Event_Need_Data(mut event: EventType) -> bool {
        'switch: {
            match { (event as i32) } {
                __v if __v == (EventType_EVENT_CREDITS as i32)
                    || __v == (EventType_EVENT_TIME as i32)
                    || __v == (EventType_EVENT_NBUILDINGS_DESTROYED as i32)
                    || __v == (EventType_EVENT_NUNITS_DESTROYED as i32)
                    || __v == (EventType_EVENT_BUILD as i32) =>
                {
                    return (true);
                }
                _ => {}
            }
        };
        return (false);
    }
}
impl TriggerClass {
    pub unsafe fn Action_Need_Team(mut action: TriggerClass_ActionType) -> bool {
        'switch: {
            match { (action as i32) } {
                __v if __v == (TriggerClass_ActionType_ACTION_CREATE_TEAM as i32)
                    || __v == (TriggerClass_ActionType_ACTION_DESTROY_TEAM as i32)
                    || __v == (TriggerClass_ActionType_ACTION_REINFORCEMENTS as i32) =>
                {
                    return (true);
                }
                _ => {}
            }
        };
        return (false);
    }
}
impl DestructibleUnsafe for TriggerClass {
    unsafe fn destroy(this: *mut Self) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_7))
            && (((*this).House as i32) != (HousesType_HOUSE_NONE as i32)))
            && (((*this).Action as i32) == (TriggerClass_ActionType_ACTION_ALLOWWIN as i32))
        {
            if ((*(unsafe {
                HouseHeap::Ptr(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
                    ((*this).House as i32),
                )
            }))
            .Blockage
                != 0)
            {
                (*(unsafe {
                    HouseHeap::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
                        ((*this).House as i32),
                    )
                }))
                .Blockage
                .postfix_dec();
            }
            (*(unsafe {
                HouseHeap::Ptr(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
                    ((*this).House as i32),
                )
            }))
            .BorrowedTime = (((15) * (4)) as u32);
        }
    }
}
impl TriggerClass {
    pub unsafe fn Init() {
        (unsafe {
            TriggerHeap::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_12)),
            )
        });
    }
}
impl TriggerClass {
    pub unsafe fn Spring_4(
        this: *mut Self,
        mut event: EventType,
        mut obj: *mut ObjectClass,
    ) -> bool {
        if ((event as i32) != ((*this).Event as i32))
            && (((*this).Event as i32) != (EventType_EVENT_ANY as i32))
        {
            return (false);
        }
        if (((*this).Event as i32) == (EventType_EVENT_TIME as i32)) {
            (*this).Data.postfix_dec();
            if (((*this).Data) > (0)) {
                return (false);
            }
            (*this).Data = (*this).DataCopy;
        }
        if (((*this).IsPersistant as i32) == (TriggerClass_PersistantType_SEMIPERSISTANT as i32)) {
            (*obj).Trigger = std::ptr::null_mut();
            (*this).AttachCount.postfix_dec();
            if (((*this).AttachCount) > (0)) {
                return (false);
            } else {
                (*this).IsPersistant = TriggerClass_PersistantType_VOLATILE;
            }
        }
        let mut success: bool = true;
        let mut trig: *mut TriggerClass = std::ptr::null_mut();
        'switch: {
            match { ((*this).Action as i32) } {
                __v if __v == (TriggerClass_ActionType_ACTION_NUKE as i32) => {
                    (unsafe {
                        SuperClass::Enable(
                            &raw mut (*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_BAD) }))
                                .NukeStrike,
                            true,
                            false,
                            false,
                        )
                    });
                    (unsafe {
                        SuperClass::Forced_Charge(
                            &raw mut (*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_BAD) }))
                                .NukeStrike,
                            (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6)))
                                .Class)
                                .House as i32)
                                == (HousesType_HOUSE_BAD as i32)),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_ION as i32) => {
                    (unsafe {
                        SuperClass::Enable(
                            &raw mut (*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_GOOD) }))
                                .IonCannon,
                            true,
                            false,
                            false,
                        )
                    });
                    (unsafe {
                        SuperClass::Forced_Charge(
                            &raw mut (*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_GOOD) }))
                                .IonCannon,
                            (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6)))
                                .Class)
                                .House as i32)
                                == (HousesType_HOUSE_GOOD as i32)),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_WINLOSE as i32) => {
                    'switch: {
                        match { (event as i32) } {
                            __v if __v == (EventType_EVENT_DESTROYED as i32) => {
                                if (!((*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_6,
                                )))
                                .IsToWin
                                    != 0))
                                    || (((*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlayerPtr_6,
                                    )))
                                    .Blockage)
                                        > (0))
                                {
                                    (unsafe {
                                        HouseClass::Flag_To_Lose(
                                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut PlayerPtr_6,
                                            ))),
                                        )
                                    });
                                }
                                success = true;
                                break 'switch;
                            }
                            __v if __v == (EventType_EVENT_PLAYER_ENTERED as i32) => {
                                if !((*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_6,
                                )))
                                .IsToLose
                                    != 0)
                                {
                                    (unsafe {
                                        HouseClass::Flag_To_Win(
                                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut PlayerPtr_6,
                                            ))),
                                        )
                                    });
                                }
                                success = true;
                                break 'switch;
                            }
                            _ => {
                                success = false;
                                break 'switch;
                            }
                        }
                    };
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_DESTROY_XXXX as i32) => {
                    trig = (unsafe { TriggerClass::As_Pointer(c"XXXX".as_ptr()) });
                    if !(trig).is_null() {
                        (unsafe { TriggerClass::Remove(&raw mut (*trig)) });
                    }
                    {
                        let __p = trig;
                        if !__p.is_null() {
                            DestructibleUnsafe::destroy(__p);
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_DESTROY_YYYY as i32) => {
                    trig = (unsafe { TriggerClass::As_Pointer(c"YYYY".as_ptr()) });
                    if !(trig).is_null() {
                        (unsafe { TriggerClass::Remove(&raw mut (*trig)) });
                    }
                    {
                        let __p = trig;
                        if !__p.is_null() {
                            DestructibleUnsafe::destroy(__p);
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_DESTROY_ZZZZ as i32) => {
                    trig = (unsafe { TriggerClass::As_Pointer(c"ZZZZ".as_ptr()) });
                    if !(trig).is_null() {
                        (unsafe { TriggerClass::Remove(&raw mut (*trig)) });
                    }
                    {
                        let __p = trig;
                        if !__p.is_null() {
                            DestructibleUnsafe::destroy(__p);
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_AIRSTRIKE as i32) => {
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6)))
                        .IsAirstrikePending = (true as u32);
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_DZ as i32) => {
                    {
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                        AnimClass::construct(
                            __p,
                            AnimType_ANIM_LZ_SMOKE,
                            (unsafe {
                                Cell_Coord_26(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Waypoint_9))
                                        [(25) as usize],
                                )
                            }),
                        );
                        __p
                    };
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_NONE as i32) => {
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_WIN as i32) => {
                    (unsafe {
                        HouseClass::Flag_To_Win(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_6,
                            ))),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_LOSE as i32) => {
                    (unsafe {
                        HouseClass::Flag_To_Lose(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_6,
                            ))),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_BEGIN_PRODUCTION as i32) => {
                    (unsafe {
                        HouseClass::Begin_Production(
                            &raw mut (*(unsafe { HouseClass::As_Pointer((*this).House) })),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_AUTOCREATE as i32) => {
                    if (!(obj).is_null())
                        && (unsafe { ObjectClass::Is_Techno(&raw const (*(obj).cast_const())) })
                    {
                        (*(*(obj as *mut TechnoClass)).House).IsAlerted = (true as u32);
                    }
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_CREATE_TEAM as i32) => {
                    if !((*this).Team).is_null() {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_5))
                            .postfix_inc();
                        (unsafe {
                            TeamTypeClass::Create_One_Of(&raw const (*((*this).Team).cast_const()))
                        });
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_5))
                            .postfix_dec();
                    }
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_DESTROY_TEAM as i32) => {
                    if !((*this).Team).is_null() {
                        (unsafe {
                            TeamTypeClass::Destroy_All_Of(&raw const (*((*this).Team).cast_const()))
                        });
                    }
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_REINFORCEMENTS as i32) => {
                    if !((*this).Team).is_null() {
                        success = (unsafe { Do_Reinforcements_27((*this).Team) });
                    }
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_ALL_HUNT as i32) => {
                    (unsafe { Do_All_To_Hunt_28() });
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        if (!(success)) && (((*this).Event as i32) == (EventType_EVENT_TIME as i32)) {
            (*this).Data = 1;
        }
        if (success)
            && (((*this).IsPersistant as i32) == (TriggerClass_PersistantType_VOLATILE as i32))
        {
            (unsafe { TriggerClass::Remove(this) });
        }
        return (true);
    }
}
impl TriggerClass {
    pub unsafe fn Spring_5(this: *mut Self, mut event: EventType, mut cell: i16) -> bool {
        if ((event as i32) != ((*this).Event as i32)) {
            return (false);
        }
        if (((*this).Event as i32) == (EventType_EVENT_TIME as i32)) {
            (*this).Data.postfix_dec();
            if (((*this).Data) > (0)) {
                return (false);
            }
            (*this).Data = (*this).DataCopy;
        }
        if (((*this).IsPersistant as i32) == (TriggerClass_PersistantType_SEMIPERSISTANT as i32)) {
            (*(unsafe {
                MapClass::operator_index(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_17)),
                    cell,
                )
            }))
            .IsTrigger = 0_u32;
            (*this).AttachCount.postfix_dec();
            if (((*this).AttachCount) > (0)) {
                return (false);
            } else {
                (*this).IsPersistant = TriggerClass_PersistantType_VOLATILE;
            }
        }
        let mut success: bool = true;
        let mut trig: *mut TriggerClass = std::ptr::null_mut();
        let mut index: i32 = 0_i32;
        'switch: {
            match { ((*this).Action as i32) } {
                __v if __v == (TriggerClass_ActionType_ACTION_NUKE as i32) => {
                    (unsafe {
                        SuperClass::Enable(
                            &raw mut (*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_BAD) }))
                                .NukeStrike,
                            true,
                            false,
                            false,
                        )
                    });
                    (unsafe {
                        SuperClass::Forced_Charge(
                            &raw mut (*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_BAD) }))
                                .NukeStrike,
                            (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6)))
                                .Class)
                                .House as i32)
                                == (HousesType_HOUSE_BAD as i32)),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_ION as i32) => {
                    (unsafe {
                        SuperClass::Enable(
                            &raw mut (*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_GOOD) }))
                                .IonCannon,
                            true,
                            false,
                            false,
                        )
                    });
                    (unsafe {
                        SuperClass::Forced_Charge(
                            &raw mut (*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_GOOD) }))
                                .IonCannon,
                            (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6)))
                                .Class)
                                .House as i32)
                                == (HousesType_HOUSE_GOOD as i32)),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_AUTOCREATE as i32) => {
                    index = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            HouseHeap::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Houses_16,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            (*(unsafe {
                                HouseHeap::Ptr(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Houses_16,
                                    )),
                                    index,
                                )
                            }))
                            .IsAlerted = (true as u32);
                        }
                        index.postfix_inc();
                    }
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_DESTROY_XXXX as i32) => {
                    trig = (unsafe { TriggerClass::As_Pointer(c"XXXX".as_ptr()) });
                    if !(trig).is_null() {
                        (unsafe { TriggerClass::Remove(&raw mut (*trig)) });
                    }
                    {
                        let __p = trig;
                        if !__p.is_null() {
                            DestructibleUnsafe::destroy(__p);
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_DESTROY_YYYY as i32) => {
                    trig = (unsafe { TriggerClass::As_Pointer(c"YYYY".as_ptr()) });
                    if !(trig).is_null() {
                        (unsafe { TriggerClass::Remove(&raw mut (*trig)) });
                    }
                    {
                        let __p = trig;
                        if !__p.is_null() {
                            DestructibleUnsafe::destroy(__p);
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_DESTROY_ZZZZ as i32) => {
                    trig = (unsafe { TriggerClass::As_Pointer(c"ZZZZ".as_ptr()) });
                    if !(trig).is_null() {
                        (unsafe { TriggerClass::Remove(&raw mut (*trig)) });
                    }
                    {
                        let __p = trig;
                        if !__p.is_null() {
                            DestructibleUnsafe::destroy(__p);
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_AIRSTRIKE as i32) => {
                    (unsafe {
                        SuperClass::Enable(
                            &raw mut (*(unsafe { HouseClass::As_Pointer((*this).House) }))
                                .AirStrike,
                            false,
                            true,
                            false,
                        )
                    });
                    if (((*this).House as i32)
                        == ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6)))
                            .Class)
                            .House as i32))
                    {
                        (unsafe {
                            SuperClass::Forced_Charge(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_6,
                                )))
                                .AirStrike,
                                true,
                            )
                        });
                        (unsafe {
                            MapClass::Add(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_17)),
                                RTTIType_RTTI_SPECIAL,
                                SpecialWeaponType_SPC_AIR_STRIKE,
                            )
                        });
                        (unsafe {
                            MapColumnClass::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_17))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_DZ as i32) => {
                    {
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                        AnimClass::construct(
                            __p,
                            AnimType_ANIM_LZ_SMOKE,
                            (unsafe {
                                Cell_Coord_26(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Waypoint_9))
                                        [(25) as usize],
                                )
                            }),
                        );
                        __p
                    };
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_NONE as i32) => {
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_WIN as i32) => {
                    (unsafe {
                        HouseClass::Flag_To_Win(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_6,
                            ))),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_LOSE as i32) => {
                    (unsafe {
                        HouseClass::Flag_To_Lose(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_6,
                            ))),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_BEGIN_PRODUCTION as i32) => {
                    if (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6))).Class)
                        .House as i32)
                        == (HousesType_HOUSE_GOOD as i32))
                    {
                        (unsafe {
                            HouseClass::Begin_Production(
                                &raw mut (*(unsafe {
                                    HouseClass::As_Pointer(HousesType_HOUSE_BAD)
                                })),
                            )
                        });
                    } else {
                        (unsafe {
                            HouseClass::Begin_Production(
                                &raw mut (*(unsafe {
                                    HouseClass::As_Pointer(HousesType_HOUSE_GOOD)
                                })),
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_CREATE_TEAM as i32) => {
                    if !((*this).Team).is_null() {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_5))
                            .postfix_inc();
                        (unsafe {
                            TeamTypeClass::Create_One_Of(&raw const (*((*this).Team).cast_const()))
                        });
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_5))
                            .postfix_dec();
                    }
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_DESTROY_TEAM as i32) => {
                    if !((*this).Team).is_null() {
                        (unsafe {
                            TeamTypeClass::Destroy_All_Of(&raw const (*((*this).Team).cast_const()))
                        });
                    }
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_REINFORCEMENTS as i32) => {
                    if !((*this).Team).is_null() {
                        success = (unsafe { Do_Reinforcements_27((*this).Team) });
                    }
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_ALL_HUNT as i32) => {
                    (unsafe { Do_All_To_Hunt_28() });
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        if (!(success)) && (((*this).Event as i32) == (EventType_EVENT_TIME as i32)) {
            (*this).Data = 1;
        }
        if (success)
            && (((*this).IsPersistant as i32) == (TriggerClass_PersistantType_VOLATILE as i32))
        {
            (unsafe { TriggerClass::Remove(this) });
        }
        return (true);
    }
}
impl TriggerClass {
    pub unsafe fn Spring_6(
        this: *mut Self,
        mut event: EventType,
        mut house: HousesType,
        mut data: i32,
    ) -> bool {
        if ((event as i32) != ((*this).Event as i32)) || ((house as i32) != ((*this).House as i32))
        {
            return (false);
        }
        if (((*this).Event as i32) == (EventType_EVENT_CREDITS as i32)) && ((data) < ((*this).Data))
        {
            return (false);
        }
        if (((*this).Event as i32) == (EventType_EVENT_BUILD as i32)) && ((data) != ((*this).Data))
        {
            return (false);
        }
        if (((*this).Event as i32) == (EventType_EVENT_NBUILDINGS_DESTROYED as i32))
            || (((*this).Event as i32) == (EventType_EVENT_NUNITS_DESTROYED as i32))
        {
            if ((data) < ((*this).Data)) {
                return (false);
            }
        }
        if (((*this).Event as i32) == (EventType_EVENT_TIME as i32)) {
            (*this).Data.postfix_dec();
            if (((*this).Data) > (0)) {
                return (false);
            }
            (*this).Data = (*this).DataCopy;
        }
        let mut success: bool = true;
        let mut trig: *mut TriggerClass = std::ptr::null_mut();
        'switch: {
            match { ((*this).Action as i32) } {
                __v if __v == (TriggerClass_ActionType_ACTION_NUKE as i32) => {
                    (unsafe {
                        SuperClass::Enable(
                            &raw mut (*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_BAD) }))
                                .NukeStrike,
                            true,
                            false,
                            false,
                        )
                    });
                    (unsafe {
                        SuperClass::Forced_Charge(
                            &raw mut (*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_BAD) }))
                                .NukeStrike,
                            (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6)))
                                .Class)
                                .House as i32)
                                == (HousesType_HOUSE_BAD as i32)),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_ION as i32) => {
                    (unsafe {
                        SuperClass::Enable(
                            &raw mut (*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_GOOD) }))
                                .IonCannon,
                            true,
                            false,
                            false,
                        )
                    });
                    (unsafe {
                        SuperClass::Forced_Charge(
                            &raw mut (*(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_GOOD) }))
                                .IonCannon,
                            (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6)))
                                .Class)
                                .House as i32)
                                == (HousesType_HOUSE_GOOD as i32)),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_ALLOWWIN as i32) => {
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_AUTOCREATE as i32) => {
                    (*(unsafe { HouseClass::As_Pointer((*this).House) })).IsAlerted = (true as u32);
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_DESTROY_XXXX as i32) => {
                    trig = (unsafe { TriggerClass::As_Pointer(c"XXXX".as_ptr()) });
                    if !(trig).is_null() {
                        (unsafe { TriggerClass::Remove(&raw mut (*trig)) });
                    }
                    {
                        let __p = trig;
                        if !__p.is_null() {
                            DestructibleUnsafe::destroy(__p);
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_DESTROY_YYYY as i32) => {
                    trig = (unsafe { TriggerClass::As_Pointer(c"YYYY".as_ptr()) });
                    if !(trig).is_null() {
                        (unsafe { TriggerClass::Remove(&raw mut (*trig)) });
                    }
                    {
                        let __p = trig;
                        if !__p.is_null() {
                            DestructibleUnsafe::destroy(__p);
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_DESTROY_ZZZZ as i32) => {
                    trig = (unsafe { TriggerClass::As_Pointer(c"ZZZZ".as_ptr()) });
                    if !(trig).is_null() {
                        (unsafe { TriggerClass::Remove(&raw mut (*trig)) });
                    }
                    {
                        let __p = trig;
                        if !__p.is_null() {
                            DestructibleUnsafe::destroy(__p);
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_AIRSTRIKE as i32) => {
                    (unsafe {
                        SuperClass::Enable(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_6,
                            )))
                            .AirStrike,
                            false,
                            true,
                            false,
                        )
                    });
                    if (((*this).House as i32)
                        == ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6)))
                            .Class)
                            .House as i32))
                    {
                        (unsafe {
                            SuperClass::Forced_Charge(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_6,
                                )))
                                .AirStrike,
                                true,
                            )
                        });
                        (unsafe {
                            MapClass::Add(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_17)),
                                RTTIType_RTTI_SPECIAL,
                                SpecialWeaponType_SPC_AIR_STRIKE,
                            )
                        });
                        (unsafe {
                            MapColumnClass::Flag_To_Redraw(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_17))
                                    .Column[(1) as usize],
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_NONE as i32) => {
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_DZ as i32) => {
                    {
                        let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                        AnimClass::construct(
                            __p,
                            AnimType_ANIM_LZ_SMOKE,
                            (unsafe {
                                Cell_Coord_26(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Waypoint_9))
                                        [(25) as usize],
                                )
                            }),
                        );
                        __p
                    };
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_WIN as i32) => {
                    (unsafe {
                        HouseClass::Flag_To_Win(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_6,
                            ))),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_LOSE as i32) => {
                    (unsafe {
                        HouseClass::Flag_To_Lose(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_6,
                            ))),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_BEGIN_PRODUCTION as i32) => {
                    (unsafe {
                        HouseClass::Begin_Production(
                            &raw mut (*(unsafe { HouseClass::As_Pointer((*this).House) })),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_CREATE_TEAM as i32) => {
                    if !((*this).Team).is_null() {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_5))
                            .postfix_inc();
                        (unsafe {
                            TeamTypeClass::Create_One_Of(&raw const (*((*this).Team).cast_const()))
                        });
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_5))
                            .postfix_dec();
                    }
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_DESTROY_TEAM as i32) => {
                    if !((*this).Team).is_null() {
                        (unsafe {
                            TeamTypeClass::Destroy_All_Of(&raw const (*((*this).Team).cast_const()))
                        });
                    }
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_REINFORCEMENTS as i32) => {
                    if !((*this).Team).is_null() {
                        success = (unsafe { Do_Reinforcements_27((*this).Team) });
                    }
                    break 'switch;
                }
                __v if __v == (TriggerClass_ActionType_ACTION_ALL_HUNT as i32) => {
                    (unsafe { Do_All_To_Hunt_28() });
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        if (!(success)) && (((*this).Event as i32) == (EventType_EVENT_TIME as i32)) {
            (*this).Data = 1;
        }
        if (success)
            && (((*this).IsPersistant as i32) == (TriggerClass_PersistantType_VOLATILE as i32))
        {
            (unsafe { TriggerClass::Remove(this) });
        }
        return (true);
    }
}
impl TriggerClass {
    pub unsafe fn Remove(this: *mut Self) -> bool {
        let mut cell: i16 = 0_i16;
        let mut h: HousesType = (0 as libc::c_char);
        let mut index: i32 = 0_i32;
        cell = 0_i16;
        'loop_: while ((cell as i32) < (4096)) {
            'for_body: {
                if ((*(unsafe {
                    MapClass::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_17)),
                        cell,
                    )
                }))
                .IsTrigger
                    != 0)
                {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_13))
                        [(cell) as usize])
                        == (this))
                    {
                        (*(unsafe {
                            MapClass::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_17)),
                                cell,
                            )
                        }))
                        .IsTrigger = 0_u32;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_13))
                            [(cell) as usize] = std::ptr::null_mut();
                    }
                }
            }
            cell.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                ObjectCollection_InfantryClass__64_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_19)),
                )
            }))
        {
            'for_body: {
                if (((*(unsafe {
                    ObjectCollection_InfantryClass__64_::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_19)),
                        index,
                    )
                }))
                .Trigger)
                    == (this))
                {
                    (*(unsafe {
                        ObjectCollection_InfantryClass__64_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_19)),
                            index,
                        )
                    }))
                    .Trigger = std::ptr::null_mut();
                }
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                ObjectCollection_BuildingClass__64_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_20)),
                )
            }))
        {
            'for_body: {
                if (((*(unsafe {
                    ObjectCollection_BuildingClass__64_::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_20)),
                        index,
                    )
                }))
                .Trigger)
                    == (this))
                {
                    (*(unsafe {
                        ObjectCollection_BuildingClass__64_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_20)),
                            index,
                        )
                    }))
                    .Trigger = std::ptr::null_mut();
                }
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                ObjectCollection_UnitClass__64_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_18)),
                )
            }))
        {
            'for_body: {
                if (((*(unsafe {
                    ObjectCollection_UnitClass__64_::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_18)),
                        index,
                    )
                }))
                .Trigger)
                    == (this))
                {
                    (*(unsafe {
                        ObjectCollection_UnitClass__64_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_18)),
                            index,
                        )
                    }))
                    .Trigger = std::ptr::null_mut();
                }
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                ObjectCollection_TerrainClass__64_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_21)),
                )
            }))
        {
            'for_body: {
                if (((*(unsafe {
                    ObjectCollection_TerrainClass__64_::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_21)),
                        index,
                    )
                }))
                .Trigger)
                    == (this))
                {
                    (*(unsafe {
                        ObjectCollection_TerrainClass__64_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_21)),
                            index,
                        )
                    }))
                    .Trigger = std::ptr::null_mut();
                }
            }
            index.postfix_inc();
        }
        h = HousesType_HOUSE_FIRST;
        'loop_: while ((h as i32) < (HousesType_HOUSE_COUNT as i32)) {
            'for_body: {
                (unsafe {
                    TriggerList::Delete(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTriggers_15))
                            [(h) as usize],
                        this,
                    )
                });
            }
            (unsafe {
                let _value: *mut HousesType = &mut h;
                operator_post_inc_0(_value, 0)
            });
        }
        {
            let __p = this;
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        return (true);
    }
}
impl TriggerClass {
    pub unsafe fn Read_INI(mut buffer: *mut libc::c_char) {
        let mut trigger: *mut TriggerClass = std::ptr::null_mut();
        let mut tbuffer: *mut libc::c_char = std::ptr::null_mut();
        let mut len: i32 = 0_i32;
        let mut buf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        len = (((libc::strlen((buffer).cast_const())).wrapping_add(2_usize)) as i32);
        tbuffer = buffer.offset((len) as isize);
        (unsafe {
            WWGetPrivateProfileString_29(
                (unsafe { TriggerClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ShapeBufferSize_11)) - (len)),
                buffer,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as libc::c_char) as i32)) {
            trigger = {
                let __p: *mut TriggerClass = Box::leak(Box::new(<TriggerClass>::zero_init()));
                DefaultConstructibleUnsafe::default_constructor(__p);
                __p
            };
            (unsafe { TriggerClass::Set_Name(&raw mut (*trigger), (tbuffer).cast_const()) });
            (unsafe {
                let _buffer: *mut libc::c_char = buf.as_mut_ptr();
                let _size: i32 = (((::std::mem::size_of::<[libc::c_char; 128]>() as usize)
                    .wrapping_sub(1_usize)) as i32);
                WWGetPrivateProfileString_29(
                    (unsafe { TriggerClass::INI_Name() }).cast_const(),
                    (tbuffer).cast_const(),
                    std::ptr::null(),
                    _buffer,
                    _size,
                    buffer,
                )
            });
            (unsafe { TriggerClass::Fill_In(&raw mut (*trigger), tbuffer, buf.as_mut_ptr()) });
            if (((*trigger).House as i32) != (HousesType_HOUSE_NONE as i32)) {
                if (((*trigger).Action as i32) == (TriggerClass_ActionType_ACTION_ALLOWWIN as i32))
                {
                    (*(unsafe { HouseClass::As_Pointer((*trigger).House) }))
                        .Blockage
                        .postfix_inc();
                }
                (unsafe {
                    let _trigger: *mut TriggerClass = trigger;
                    TriggerList::Add(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTriggers_15))
                            [((*trigger).House) as usize],
                        _trigger,
                    )
                });
                (*trigger).AttachCount.postfix_inc();
            }
            tbuffer =
                (tbuffer).wrapping_add(
                    (libc::strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
    }
}
impl TriggerClass {
    pub unsafe fn Fill_In(
        this: *mut Self,
        mut name: *mut libc::c_char,
        mut entry: *mut libc::c_char,
    ) {
        let mut p: *mut libc::c_char = std::ptr::null_mut();
        (unsafe { TriggerClass::Set_Name(this, (name).cast_const()) });
        (*this).Event = (unsafe {
            TriggerClass::Event_From_Name((unsafe { strtok_30(entry, c",".as_ptr()) }).cast_const())
        });
        (*this).Action = (unsafe {
            TriggerClass::Action_From_Name(
                (unsafe { strtok_30(std::ptr::null_mut(), c",".as_ptr()) }).cast_const(),
            )
        });
        (*this).DataCopy = {
            (*this).Data = ((unsafe {
                atol_31((unsafe { strtok_30(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
            }) as i32);
            (*this).Data
        };
        (*this).House = (unsafe {
            HouseTypeClass::From_Name(
                (unsafe { strtok_30(std::ptr::null_mut(), c",".as_ptr()) }).cast_const(),
            )
        });
        if (((*this).House as i32) == (HousesType_HOUSE_NONE as i32))
            && (((*this).Event as i32) == (EventType_EVENT_PLAYER_ENTERED as i32))
        {
            (*this).House =
                (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6))).Class).House;
        }
        (*this).Team = (unsafe {
            TeamTypeClass::As_Pointer(
                (unsafe { strtok_30(std::ptr::null_mut(), c",".as_ptr()) }).cast_const(),
            )
        });
        p = (unsafe { strtok_30(std::ptr::null_mut(), c",".as_ptr()) });
        if !(p).is_null() {
            (*this).IsPersistant =
                ((unsafe { atoi_32((p).cast_const()) }) as TriggerClass_PersistantType);
        } else {
            (*this).IsPersistant = TriggerClass_PersistantType_VOLATILE;
        }
    }
}
impl TriggerClass {
    pub unsafe fn Write_INI(mut buffer: *mut libc::c_char, mut refresh: bool) {
        let mut index: i32 = 0_i32;
        let mut buf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        let mut trigger: *mut TriggerClass = std::ptr::null_mut();
        let mut hname: *const libc::c_char = std::ptr::null();
        let mut tname: *const libc::c_char = std::ptr::null();
        if refresh {
            (unsafe {
                WWWritePrivateProfileString_33(
                    (unsafe { TriggerClass::INI_Name() }).cast_const(),
                    std::ptr::null(),
                    std::ptr::null(),
                    buffer,
                )
            });
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TriggerHeap::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_12)),
                )
            }))
        {
            'for_body: {
                trigger = (unsafe {
                    TriggerHeap::Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_12)),
                        index,
                    )
                });
                if (((*trigger).House as i32) == (HousesType_HOUSE_NONE as i32)) {
                    hname = c"None".as_ptr();
                } else {
                    hname =
                        (*(*(unsafe { HouseClass::As_Pointer((*trigger).House) })).Class).IniName;
                }
                if ((*trigger).Team).is_null() {
                    tname = c"None".as_ptr();
                } else {
                    tname = (*(*trigger).Team).IniName;
                }
                (unsafe {
                    sprintf_34(
                        buf.as_mut_ptr(),
                        c"%s,%s,%ld,%s,%s,%d".as_ptr(),
                        Box::new([
                            (unsafe { TriggerClass::Name_From_Event((*trigger).Event) }).into(),
                            (unsafe { TriggerClass::Name_From_Action((*trigger).Action) }).into(),
                            ((*trigger).Data).into(),
                            (hname).into(),
                            (tname).into(),
                            ((*trigger).IsPersistant as i32).into(),
                        ]),
                    )
                });
                (unsafe {
                    WWWritePrivateProfileString_33(
                        (unsafe { TriggerClass::INI_Name() }).cast_const(),
                        (unsafe { TriggerClass::Get_Name(&raw const (*(trigger).cast_const())) }),
                        (buf.as_mut_ptr()).cast_const(),
                        buffer,
                    )
                });
            }
            index.postfix_inc();
        }
    }
}
impl TriggerClass {
    pub unsafe fn As_Pointer(mut name: *const libc::c_char) -> *mut TriggerClass {
        if (name).is_null() {
            return std::ptr::null_mut();
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    TriggerHeap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_12)),
                    )
                }))
            {
                'for_body: {
                    let mut trigger: *mut TriggerClass = (unsafe {
                        TriggerHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Triggers_12,
                            )),
                            i,
                        )
                    });
                    if !((unsafe { stricmp_22(name, ((*trigger).Name.as_mut_ptr()).cast_const()) })
                        != 0)
                    {
                        return (trigger);
                    }
                }
                i.postfix_inc();
            }
        }
        return std::ptr::null_mut();
    }
}
impl TriggerClass {
    pub unsafe fn operator_new(mut _a0: usize) -> *mut ::libc::c_void {
        let mut ptr: *mut ::libc::c_void = (unsafe {
            TriggerHeap::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_12)),
            )
        });
        if !(ptr).is_null() {
            (*(ptr as *mut TriggerClass)).IsActive = (true as u32);
        }
        return (ptr);
    }
}
impl TriggerClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut TriggerClass)).IsActive = (false as u32);
        }
        (unsafe {
            TriggerHeap::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_12)),
                ((ptr as *mut TriggerClass) as *mut ::libc::c_void),
            )
        });
    }
}
impl TriggerClass {
    pub unsafe fn Event_From_Name(mut name: *const libc::c_char) -> EventType {
        let mut i: i32 = 0_i32;
        if (name).is_null() {
            return (EventType_EVENT_NONE);
        }
        i = (EventType_EVENT_NONE as i32);
        'loop_: while ((i) < (EventType_EVENT_COUNT as i32)) {
            'for_body: {
                if !((unsafe {
                    stricmp_22(
                        name,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut EventText_24))
                            [((i) + (1)) as usize],
                    )
                }) != 0)
                {
                    return ((i) as EventType);
                }
            }
            i.postfix_inc();
        }
        return (EventType_EVENT_NONE);
    }
}
impl TriggerClass {
    pub unsafe fn Name_From_Event(mut event: EventType) -> *const libc::c_char {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut EventText_24))
            [((event as i32) + (1)) as usize]);
    }
}
impl TriggerClass {
    pub unsafe fn Action_From_Name(mut name: *const libc::c_char) -> TriggerClass_ActionType {
        let mut i: i32 = 0_i32;
        if (name).is_null() {
            return (TriggerClass_ActionType_ACTION_NONE);
        }
        i = (TriggerClass_ActionType_ACTION_NONE as i32);
        'loop_: while ((i) < (TriggerClass_ActionType_ACTION_COUNT as i32)) {
            'for_body: {
                if !((unsafe {
                    stricmp_22(
                        name,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ActionText_25))
                            [((i) + (1)) as usize],
                    )
                }) != 0)
                {
                    return ((i) as TriggerClass_ActionType);
                }
            }
            i.postfix_inc();
        }
        return (TriggerClass_ActionType_ACTION_NONE);
    }
}
impl TriggerClass {
    pub unsafe fn Name_From_Action(mut action: TriggerClass_ActionType) -> *const libc::c_char {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut ActionText_25))
            [((action as i32) + (1)) as usize]);
    }
}
impl TriggerClass {
    pub unsafe fn As_Target(this: *const Self) -> u16 {
        return (unsafe {
            Build_Target_2(
                KindType_KIND_TRIGGER,
                (unsafe {
                    TriggerHeap::ID(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_12)),
                        this,
                    )
                }),
            )
        });
    }
}
pub unsafe fn Do_All_To_Hunt_28() {
    let mut index: i32 = 0_i32;
    index = 0;
    'loop_: while ((index)
        < (unsafe {
            ObjectCollection_UnitClass__64_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_18)),
            )
        }))
    {
        'for_body: {
            let mut unit: *mut UnitClass = (unsafe {
                ObjectCollection_UnitClass__64_::Ptr(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_18)),
                    index,
                )
            });
            if ((!((*(*unit).House).IsHuman != 0)) && ((*unit).IsDown != 0))
                && (!((*unit).IsInLimbo != 0))
            {
                if !((*unit).Team).is_null() {
                    (unsafe {
                        let _unit: *mut UnitClass = unit;
                        TeamClass::Remove_2(&raw mut (*(*unit).Team), _unit)
                    });
                }
                (unsafe { UnitClass::Assign_Mission(&raw mut (*unit), MissionType_MISSION_HUNT) });
            }
        }
        index.postfix_inc();
    }
    index = 0;
    'loop_: while ((index)
        < (unsafe {
            ObjectCollection_InfantryClass__64_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_19)),
            )
        }))
    {
        'for_body: {
            let mut infantry: *mut InfantryClass = (unsafe {
                ObjectCollection_InfantryClass__64_::Ptr(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_19)),
                    index,
                )
            });
            if ((!((*(*infantry).House).IsHuman != 0)) && ((*infantry).IsDown != 0))
                && (!((*infantry).IsInLimbo != 0))
            {
                if !((*infantry).Team).is_null() {
                    (unsafe {
                        let _infantry: *mut InfantryClass = infantry;
                        TeamClass::Remove_3(&raw mut (*(*infantry).Team), _infantry)
                    });
                }
                (unsafe {
                    InfantryClass::Assign_Mission(&raw mut (*infantry), MissionType_MISSION_HUNT)
                });
            }
        }
        index.postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for ObjectCollection_BuildingClass__64_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("ObjectCollection_BuildingClass__64_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for ObjectCollection_InfantryClass__64_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("ObjectCollection_InfantryClass__64_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for ObjectCollection_TerrainClass__64_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("ObjectCollection_TerrainClass__64_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for ObjectCollection_UnitClass__64_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("ObjectCollection_UnitClass__64_::default_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const CAPACITY_8);
    std::cell::LazyCell::force(&*&raw const CAPACITY_14);
    std::cell::LazyCell::force(&*&raw const EventText_24);
    std::cell::LazyCell::force(&*&raw const ActionText_25);
}
