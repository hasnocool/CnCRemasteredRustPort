extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FileClass {
    pub Data: *mut u8,
    pub Cap: i32,
    pub Len: i32,
    pub Pos: i32,
}
impl FileClass {
    pub unsafe fn construct_1(this: *mut Self, mut data: *mut u8, mut cap: i32) {
        (&raw mut (*this).Data).write(data);
        (&raw mut (*this).Cap).write(cap);
        (&raw mut (*this).Len).write(0);
        (&raw mut (*this).Pos).write(0);
    }
}
impl DefaultConstructibleUnsafe for FileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write(std::ptr::null_mut());
        (&raw mut (*this).Cap).write(0);
        (&raw mut (*this).Len).write(0);
        (&raw mut (*this).Pos).write(0);
    }
}
impl Default for FileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FileClass = <FileClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct StageClass {}
impl DefaultConstructibleUnsafe for StageClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for StageClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: StageClass = <StageClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FlasherClass {}
impl DefaultConstructibleUnsafe for FlasherClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for FlasherClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FlasherClass = <FlasherClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DoorClass {}
impl DefaultConstructibleUnsafe for DoorClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for DoorClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DoorClass = <DoorClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FlyClass {}
impl DefaultConstructibleUnsafe for FlyClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for FlyClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FlyClass = <FlyClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FuseClass {}
impl DefaultConstructibleUnsafe for FuseClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for FuseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FuseClass = <FuseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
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
pub struct MissionClass {}
impl DefaultConstructibleUnsafe for MissionClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for MissionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MissionClass = <MissionClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RadioClass {
    pub Radio: *mut RadioClass,
}
impl DefaultConstructibleUnsafe for RadioClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Radio).write(std::ptr::null_mut());
    }
}
impl Default for RadioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RadioClass = <RadioClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CargoClass {
    pub CargoHold: *mut FootClass,
}
impl DefaultConstructibleUnsafe for CargoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).CargoHold).write(std::ptr::null_mut());
    }
}
impl Default for CargoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CargoClass = <CargoClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseTypeClass {
    pub House: i32,
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(0);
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
pub struct HouseClass {
    pub Class: *mut HouseTypeClass,
    pub ActLike: i32,
    pub RemapColor: i32,
    pub Credits: i32,
    pub InitCalls: i32,
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).ActLike).write(0);
        (&raw mut (*this).RemapColor).write(0);
        (&raw mut (*this).Credits).write(0);
        (&raw mut (*this).InitCalls).write(0);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FootClass {
    pub Team: *mut TeamClass,
    pub Member: *mut FootClass,
    pub IsActive: bool,
}
impl DefaultConstructibleUnsafe for FootClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Team).write(std::ptr::null_mut());
        (&raw mut (*this).Member).write(std::ptr::null_mut());
        (&raw mut (*this).IsActive).write(false);
    }
}
impl Default for FootClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FootClass = <FootClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DriveClass {
    pub Class: *mut UnitTypeClass,
}
impl DefaultConstructibleUnsafe for DriveClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
}
impl Default for DriveClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DriveClass = <DriveClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TurretClass {}
impl DefaultConstructibleUnsafe for TurretClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for TurretClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TurretClass = <TurretClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TarComClass {}
impl DefaultConstructibleUnsafe for TarComClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for TarComClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TarComClass = <TarComClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct UnitClass {
    pub TiberiumUnloadRefinery: *mut BuildingClass,
}
impl DefaultConstructibleUnsafe for UnitClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TiberiumUnloadRefinery).write(std::ptr::null_mut());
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
    pub Class: *mut InfantryTypeClass,
}
impl DefaultConstructibleUnsafe for InfantryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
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
pub struct AircraftClass {
    pub Class: *mut AircraftTypeClass,
}
impl DefaultConstructibleUnsafe for AircraftClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
}
impl Default for AircraftClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftClass = <AircraftClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BuildingClass {
    pub Class: *mut BuildingTypeClass,
    pub Factory: *mut FactoryClass,
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).Factory).write(std::ptr::null_mut());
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
pub struct BulletClass {
    pub Class: *mut BulletTypeClass,
    pub Payback: *mut TechnoClass,
}
impl DefaultConstructibleUnsafe for BulletClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).Payback).write(std::ptr::null_mut());
    }
}
impl Default for BulletClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletClass = <BulletClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AnimClass {
    pub Class: *mut AnimTypeClass,
    pub Object: *mut ObjectClass,
    pub VirtualAnim: *mut AnimClass,
}
impl DefaultConstructibleUnsafe for AnimClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).Object).write(std::ptr::null_mut());
        (&raw mut (*this).VirtualAnim).write(std::ptr::null_mut());
    }
}
impl Default for AnimClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimClass = <AnimClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct OverlayClass {
    pub Class: *mut OverlayTypeClass,
}
impl DefaultConstructibleUnsafe for OverlayClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
}
impl Default for OverlayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayClass = <OverlayClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SmudgeClass {
    pub Class: *mut SmudgeTypeClass,
}
impl DefaultConstructibleUnsafe for SmudgeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
}
impl Default for SmudgeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeClass = <SmudgeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TemplateClass {
    pub Class: *mut TemplateTypeClass,
}
impl DefaultConstructibleUnsafe for TemplateClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
    }
}
impl Default for TemplateClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateClass = <TemplateClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TerrainClass {
    pub Class: *mut TerrainTypeClass,
}
impl DefaultConstructibleUnsafe for TerrainClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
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
pub struct FactoryClass {
    pub Object: *mut TechnoClass,
    pub House: *mut HouseClass,
}
impl DefaultConstructibleUnsafe for FactoryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Object).write(std::ptr::null_mut());
        (&raw mut (*this).House).write(std::ptr::null_mut());
    }
}
impl Default for FactoryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FactoryClass = <FactoryClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FactoryListClass {
    pub Pool: [*mut FactoryClass; 64],
}
impl DefaultConstructibleUnsafe for FactoryListClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pool).write([std::ptr::null_mut(); 64]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).Pool[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for FactoryListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FactoryListClass = <FactoryListClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamClass {
    pub Id: i32,
    pub Class: *mut TeamTypeClass,
    pub House: *mut HouseClass,
    pub Member: *mut FootClass,
}
impl DefaultConstructibleUnsafe for TeamClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).Member).write(std::ptr::null_mut());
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
pub struct TechnoTypeClass {
    pub Id: i32,
    pub Type: i32,
}
impl DefaultConstructibleUnsafe for TechnoTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).Type).write(0);
    }
}
impl Default for TechnoTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoTypeClass = <TechnoTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamTypeClass {
    pub Id: i32,
    pub ClassCount: i32,
    pub Class: [*mut TechnoTypeClass; 5],
}
impl DefaultConstructibleUnsafe for TeamTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).ClassCount).write(0);
        (&raw mut (*this).Class).write([std::ptr::null_mut(); 5]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (5)) {
                'for_body: {
                    (*this).Class[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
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
pub struct TriggerClass {
    pub Id: i32,
    pub Team: *mut TeamTypeClass,
    pub House: i32,
}
impl DefaultConstructibleUnsafe for TriggerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).Team).write(std::ptr::null_mut());
        (&raw mut (*this).House).write((-1_i32));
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerListStub {
    pub Items: [*mut TriggerClass; 64],
    pub Count: i32,
}
impl DefaultConstructibleUnsafe for TriggerListStub {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).Count).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).Items[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for TriggerListStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerListStub = <TriggerListStub>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AircraftTypeClass {
    pub Id: i32,
    pub Type: i32,
}
impl DefaultConstructibleUnsafe for AircraftTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).Type).write(0);
    }
}
impl Default for AircraftTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftTypeClass = <AircraftTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AnimTypeClass {
    pub Id: i32,
    pub Type: i32,
}
impl DefaultConstructibleUnsafe for AnimTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).Type).write(0);
    }
}
impl Default for AnimTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BuildingTypeClass {
    pub Id: i32,
    pub Type: i32,
}
impl DefaultConstructibleUnsafe for BuildingTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).Type).write(0);
    }
}
impl Default for BuildingTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BulletTypeClass {
    pub Id: i32,
    pub Type: i32,
}
impl DefaultConstructibleUnsafe for BulletTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).Type).write(0);
    }
}
impl Default for BulletTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct InfantryTypeClass {
    pub Id: i32,
    pub Type: i32,
}
impl DefaultConstructibleUnsafe for InfantryTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).Type).write(0);
    }
}
impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct OverlayTypeClass {
    pub Id: i32,
    pub Type: i32,
}
impl DefaultConstructibleUnsafe for OverlayTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).Type).write(0);
    }
}
impl Default for OverlayTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SmudgeTypeClass {
    pub Id: i32,
    pub Type: i32,
}
impl DefaultConstructibleUnsafe for SmudgeTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).Type).write(0);
    }
}
impl Default for SmudgeTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TemplateTypeClass {
    pub Id: i32,
    pub Type: i32,
}
impl DefaultConstructibleUnsafe for TemplateTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).Type).write(0);
    }
}
impl Default for TemplateTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TerrainTypeClass {
    pub Id: i32,
    pub Type: i32,
}
impl DefaultConstructibleUnsafe for TerrainTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).Type).write(0);
    }
}
impl Default for TerrainTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct UnitTypeClass {
    pub Id: i32,
    pub Type: i32,
}
impl DefaultConstructibleUnsafe for UnitTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).Type).write(0);
    }
}
impl Default for UnitTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TimerStub {
    pub StopCalls: i32,
    pub StartCalls: i32,
}
impl DefaultConstructibleUnsafe for TimerStub {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).StopCalls).write(0);
        (&raw mut (*this).StartCalls).write(0);
    }
}
impl Default for TimerStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TimerStub = <TimerStub>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ScoreClass {
    pub RealTime: TimerStub,
}
impl DefaultConstructibleUnsafe for ScoreClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).RealTime);
    }
}
impl Default for ScoreClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScoreClass = <ScoreClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct LayerClass {
    pub Items: [*mut ObjectClass; 64],
    pub ItemCount: i32,
}
impl DefaultConstructibleUnsafe for LayerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ItemCount).write(0);
        (unsafe { LayerClass::Clear(this) });
    }
}
impl Default for LayerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LayerClass = <LayerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub static mut RegObjects_2: std::cell::LazyCell<[*mut ObjectClass; 128]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 128] });
pub static mut RegTechnos_3: std::cell::LazyCell<[*mut TechnoClass; 128]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 128] });
pub static mut RegInfantry_4: std::cell::LazyCell<[*mut FootClass; 128]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 128] });
pub static mut RegUnits_5: std::cell::LazyCell<[*mut FootClass; 128]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 128] });
pub static mut RegAircraft_6: std::cell::LazyCell<[*mut FootClass; 128]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 128] });
pub static mut RegBuildings_7: std::cell::LazyCell<[*mut BuildingClass; 128]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 128] });
pub static mut RegAnims_8: std::cell::LazyCell<[*mut AnimClass; 128]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 128] });
pub static mut RegTeams_9: std::cell::LazyCell<[*mut TeamClass; 128]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 128] });
pub static mut RegTeamTypes_10: std::cell::LazyCell<[*mut TeamTypeClass; 128]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 128] });
pub static mut RegTriggers_11: std::cell::LazyCell<[*mut TriggerClass; 128]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 128] });
pub static mut RegTypes_12: std::cell::LazyCell<[*mut TechnoTypeClass; 128]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 128] });
pub static mut RegHouses_13: std::cell::LazyCell<[*mut HouseClass; 16]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 16] });
pub static mut RegKinds_14: std::cell::LazyCell<[i32; 128]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 128] });
pub static mut CheckPtrCalls_15: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Factories_0: std::cell::LazyCell<FactoryListClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: FactoryListClass = <FactoryListClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HouseTriggers_1: std::cell::LazyCell<[TriggerListStub; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TriggerListStub = <TriggerListStub>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
impl FileClass {}
impl FileClass {
    pub unsafe fn Read(this: *mut Self, mut buf: *mut ::libc::c_void, mut len: i32) -> i32 {
        if (!(!((*this).Data).is_null())) || ((len) <= (0)) {
            return (0);
        }
        let mut avail: i32 = (((*this).Cap) - ((*this).Pos));
        let mut n: i32 = if ((len) < (avail)) { len } else { avail };
        if ((n) > (0)) && (!(buf).is_null()) {
            {
                let mut __tmp_0 =
                    { ((*this).Data.offset(((*this).Pos) as isize) as *const ::libc::c_void) };
                let mut __tmp_1 = { (n as usize) };
                if __tmp_1 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_0, buf, __tmp_1)
                }
                buf
            };
        }
        (*this).Pos += n;
        if (((*this).Pos) > ((*this).Len)) {
            (*this).Len = (*this).Pos;
        }
        return (n);
    }
}
impl FileClass {
    pub unsafe fn Write(this: *mut Self, mut buf: *const ::libc::c_void, mut len: i32) -> i32 {
        if (!(!((*this).Data).is_null())) || ((len) <= (0)) {
            return (0);
        }
        let mut avail: i32 = (((*this).Cap) - ((*this).Pos));
        let mut n: i32 = if ((len) < (avail)) { len } else { avail };
        if ((n) > (0)) && (!(buf).is_null()) {
            {
                let mut __tmp_2 =
                    { ((*this).Data.offset(((*this).Pos) as isize) as *mut ::libc::c_void) };
                let mut __tmp_3 = { (n as usize) };
                if __tmp_3 != 0 {
                    ::std::ptr::copy_nonoverlapping(buf, __tmp_2, __tmp_3)
                }
                __tmp_2
            };
        }
        (*this).Pos += n;
        if (((*this).Pos) > ((*this).Len)) {
            (*this).Len = (*this).Pos;
        }
        return (n);
    }
}
pub unsafe fn Read_Object_16(
    mut ptr: *mut ::libc::c_void,
    mut class_size: i32,
    file: *mut FileClass,
    mut has_vtable: bool,
) -> bool {
    return ((unsafe { FileClass::Read(&raw mut (*file), ptr, class_size) }) == (class_size));
}
pub unsafe fn Write_Object_17(
    mut ptr: *mut ::libc::c_void,
    mut class_size: i32,
    file: *mut FileClass,
) -> bool {
    return ((unsafe { FileClass::Write(&raw mut (*file), (ptr).cast_const(), class_size) })
        == (class_size));
}
pub unsafe fn Check_Ptr_18(
    mut ptr: *mut ::libc::c_void,
    mut file: *const libc::c_char,
    mut line: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CheckPtrCalls_15)).postfix_inc();
}
pub unsafe fn CNC_IOObj_CheckPtrCount_19() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CheckPtrCalls_15));
}
impl StageClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {}
}
impl StageClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {}
}
impl ObjectClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).Id as i32);
    }
}
impl HouseClass {
    pub unsafe fn Init_Data(this: *mut Self, mut color: i32, mut house: i32, mut credits: i32) {
        (*this).InitCalls.postfix_inc();
    }
}
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: i32) -> *mut HouseClass {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut RegHouses_13))
            [((house) & (15)) as usize];
    }
}
pub static mut HouseTypePool_20: std::cell::LazyCell<[HouseTypeClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: i32) -> *mut HouseTypeClass {
        let mut idx: i32 = ((house as i32) & (15));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypePool_20))[(idx) as usize].House =
            house;
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypePool_20))
            [(idx) as usize]);
    }
}
impl FactoryListClass {
    pub unsafe fn ID(this: *mut Self, mut ptr: *mut FactoryClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    if (((*this).Pool[(i) as usize]) == (ptr)) {
                        return (i);
                    }
                }
                i.postfix_inc();
            }
        }
        return (-1_i32);
    }
}
impl FactoryListClass {
    pub unsafe fn Raw_Ptr(this: *mut Self, mut id: i32) -> *mut FactoryClass {
        if ((id) < (0)) || ((id) >= (64)) {
            return std::ptr::null_mut();
        }
        return ((*this).Pool[(id) as usize]);
    }
}
impl TeamClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).Id as i32);
    }
}
impl TechnoTypeClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).Id as i32);
    }
}
impl TeamTypeClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).Id as i32);
    }
}
impl TriggerClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).Id as i32);
    }
}
impl TriggerListStub {
    pub unsafe fn Add(this: *mut Self, mut ptr: *mut TriggerClass) {
        if (((*this).Count) < (64)) {
            (*this).Items[((*this).Count.postfix_inc()) as usize] = ptr;
        }
    }
}
pub static mut AircraftTypeClassPool_21: std::cell::LazyCell<[AircraftTypeClass; 128]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 128, _>(|_| {
            let mut __v: AircraftTypeClass = <AircraftTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut AircraftTypeClass {
        let mut idx: i32 = ((type_ as i32) & (127));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypeClassPool_21))
            [(idx) as usize]
            .Id = (type_ as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypeClassPool_21))
            [(idx) as usize]
            .Type = (type_ as i32);
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypeClassPool_21))
            [(idx) as usize]);
    }
}
pub static mut AnimTypeClassPool_22: std::cell::LazyCell<[AnimTypeClass; 128]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 128, _>(|_| {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
impl AnimTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut AnimTypeClass {
        let mut idx: i32 = ((type_ as i32) & (127));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimTypeClassPool_22))[(idx) as usize].Id =
            (type_ as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimTypeClassPool_22))[(idx) as usize]
            .Type = (type_ as i32);
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut AnimTypeClassPool_22))
            [(idx) as usize]);
    }
}
pub static mut BuildingTypeClassPool_23: std::cell::LazyCell<[BuildingTypeClass; 128]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 128, _>(|_| {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut BuildingTypeClass {
        let mut idx: i32 = ((type_ as i32) & (127));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypeClassPool_23))
            [(idx) as usize]
            .Id = (type_ as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypeClassPool_23))
            [(idx) as usize]
            .Type = (type_ as i32);
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypeClassPool_23))
            [(idx) as usize]);
    }
}
pub static mut BulletTypeClassPool_24: std::cell::LazyCell<[BulletTypeClass; 128]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 128, _>(|_| {
            let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
impl BulletTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut BulletTypeClass {
        let mut idx: i32 = ((type_ as i32) & (127));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BulletTypeClassPool_24))[(idx) as usize]
            .Id = (type_ as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BulletTypeClassPool_24))[(idx) as usize]
            .Type = (type_ as i32);
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut BulletTypeClassPool_24))
            [(idx) as usize]);
    }
}
pub static mut InfantryTypeClassPool_25: std::cell::LazyCell<[InfantryTypeClass; 128]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 128, _>(|_| {
            let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut InfantryTypeClass {
        let mut idx: i32 = ((type_ as i32) & (127));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypeClassPool_25))
            [(idx) as usize]
            .Id = (type_ as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypeClassPool_25))
            [(idx) as usize]
            .Type = (type_ as i32);
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypeClassPool_25))
            [(idx) as usize]);
    }
}
pub static mut OverlayTypeClassPool_26: std::cell::LazyCell<[OverlayTypeClass; 128]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 128, _>(|_| {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut OverlayTypeClass {
        let mut idx: i32 = ((type_ as i32) & (127));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeClassPool_26))[(idx) as usize]
            .Id = (type_ as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeClassPool_26))[(idx) as usize]
            .Type = (type_ as i32);
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypeClassPool_26))
            [(idx) as usize]);
    }
}
pub static mut SmudgeTypeClassPool_27: std::cell::LazyCell<[SmudgeTypeClass; 128]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 128, _>(|_| {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
impl SmudgeTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut SmudgeTypeClass {
        let mut idx: i32 = ((type_ as i32) & (127));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeTypeClassPool_27))[(idx) as usize]
            .Id = (type_ as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeTypeClassPool_27))[(idx) as usize]
            .Type = (type_ as i32);
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeTypeClassPool_27))
            [(idx) as usize]);
    }
}
pub static mut TemplateTypeClassPool_28: std::cell::LazyCell<[TemplateTypeClass; 128]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 128, _>(|_| {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
impl TemplateTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut TemplateTypeClass {
        let mut idx: i32 = ((type_ as i32) & (127));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTypeClassPool_28))
            [(idx) as usize]
            .Id = (type_ as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTypeClassPool_28))
            [(idx) as usize]
            .Type = (type_ as i32);
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTypeClassPool_28))
            [(idx) as usize]);
    }
}
pub static mut TerrainTypeClassPool_29: std::cell::LazyCell<[TerrainTypeClass; 128]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 128, _>(|_| {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
impl TerrainTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut TerrainTypeClass {
        let mut idx: i32 = ((type_ as i32) & (127));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTypeClassPool_29))[(idx) as usize]
            .Id = (type_ as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTypeClassPool_29))[(idx) as usize]
            .Type = (type_ as i32);
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTypeClassPool_29))
            [(idx) as usize]);
    }
}
pub static mut UnitTypeClassPool_30: std::cell::LazyCell<[UnitTypeClass; 128]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 128, _>(|_| {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut UnitTypeClass {
        let mut idx: i32 = ((type_ as i32) & (127));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypeClassPool_30))[(idx) as usize].Id =
            (type_ as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypeClassPool_30))[(idx) as usize]
            .Type = (type_ as i32);
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypeClassPool_30))
            [(idx) as usize]);
    }
}
impl TimerStub {
    pub unsafe fn Stop(this: *mut Self) {
        (*this).StopCalls.postfix_inc();
    }
}
impl TimerStub {
    pub unsafe fn Start(this: *mut Self) {
        (*this).StartCalls.postfix_inc();
    }
}
impl LayerClass {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ItemCount;
    }
}
impl LayerClass {
    pub unsafe fn operator_index_3(this: *mut Self, mut index: i32) -> *mut *mut ObjectClass {
        return &mut (*this).Items[(index) as usize];
    }
}
impl LayerClass {
    pub unsafe fn operator_index_4(this: *const Self, mut index: i32) -> *mut ObjectClass {
        return (*this).Items[(index) as usize];
    }
}
impl LayerClass {
    pub unsafe fn Add(this: *mut Self, mut ptr: *mut ObjectClass) {
        if (((*this).ItemCount) < (64)) {
            (*this).Items[((*this).ItemCount.postfix_inc()) as usize] = ptr;
        }
    }
}
impl LayerClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ItemCount = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).Items[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
pub unsafe fn As_Techno_31(mut target: i32, mut _a1: bool) -> *mut TechnoClass {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RegTechnos_3))
        [((target) & (127)) as usize];
}
pub unsafe fn As_Object_32(mut target: i32, mut _a1: bool) -> *mut ObjectClass {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RegObjects_2))
        [((target) & (127)) as usize];
}
pub unsafe fn As_TechnoType_33(mut target: i32) -> *mut TechnoTypeClass {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RegTypes_12))
        [((target) & (127)) as usize];
}
pub unsafe fn TechnoType_To_Target_34(mut ptr: *mut TechnoTypeClass) -> i32 {
    return if !(ptr).is_null() {
        (unsafe { TechnoTypeClass::As_Target(&raw const (*(ptr).cast_const())) })
    } else {
        0
    };
}
pub unsafe fn Target_To_TechnoType_35(mut target: i32) -> *mut TechnoTypeClass {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RegTypes_12))
        [((target) & (127)) as usize];
}
pub unsafe fn As_TeamType_36(mut target: i32) -> *mut TeamTypeClass {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RegTeamTypes_10))
        [((target) & (127)) as usize];
}
pub unsafe fn As_Team_37(mut target: i32, mut _a1: bool) -> *mut TeamClass {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RegTeams_9))
        [((target) & (127)) as usize];
}
pub unsafe fn As_Infantry_38(mut target: i32, mut _a1: bool) -> *mut FootClass {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RegInfantry_4))
        [((target) & (127)) as usize];
}
pub unsafe fn As_Unit_39(mut target: i32, mut _a1: bool) -> *mut FootClass {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RegUnits_5))
        [((target) & (127)) as usize];
}
pub unsafe fn As_Aircraft_40(mut target: i32, mut _a1: bool) -> *mut FootClass {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RegAircraft_6))
        [((target) & (127)) as usize];
}
pub unsafe fn As_Animation_41(mut target: i32, mut _a1: bool) -> *mut AnimClass {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RegAnims_8))
        [((target) & (127)) as usize];
}
pub unsafe fn As_Building_42(mut target: i32, mut _a1: bool) -> *mut BuildingClass {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RegBuildings_7))
        [((target) & (127)) as usize];
}
pub unsafe fn As_Trigger_43(mut target: i32, mut _a1: bool) -> *mut TriggerClass {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RegTriggers_11))
        [((target) & (127)) as usize];
}
pub unsafe fn Target_Kind_44(mut target: i32) -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RegKinds_14))
        [((target) & (127)) as usize];
}
pub unsafe fn CNC_IOObj_RegisterObject_45(mut ptr: *mut ObjectClass) {
    if !(ptr).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RegObjects_2))
            [(((*ptr).Id) & (127)) as usize] = ptr;
    }
}
pub unsafe fn CNC_IOObj_RegisterTechno_46(mut ptr: *mut TechnoClass) {
    if !(ptr).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RegTechnos_3))
            [(((*(ptr)).Id) & (127)) as usize] = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RegObjects_2))
            [(((*(ptr)).Id) & (127)) as usize] = ptr;
    }
}
pub unsafe fn CNC_IOObj_RegisterFoot_47(mut ptr: *mut FootClass) {
    if !(ptr).is_null() {
        (unsafe { CNC_IOObj_RegisterTechno_46(ptr) });
    }
}
pub unsafe fn CNC_IOObj_RegisterInfantry_48(mut ptr: *mut FootClass) {
    if !(ptr).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RegInfantry_4))
            [(((*ptr).Id) & (127)) as usize] = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RegKinds_14))
            [(((*ptr).Id) & (127)) as usize] = 1;
        (unsafe { CNC_IOObj_RegisterFoot_47(ptr) });
    }
}
pub unsafe fn CNC_IOObj_RegisterUnit_49(mut ptr: *mut FootClass) {
    if !(ptr).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RegUnits_5))
            [(((*ptr).Id) & (127)) as usize] = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RegKinds_14))
            [(((*ptr).Id) & (127)) as usize] = 2;
        (unsafe { CNC_IOObj_RegisterFoot_47(ptr) });
    }
}
pub unsafe fn CNC_IOObj_RegisterAircraft_50(mut ptr: *mut FootClass) {
    if !(ptr).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RegAircraft_6))
            [(((*ptr).Id) & (127)) as usize] = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RegKinds_14))
            [(((*ptr).Id) & (127)) as usize] = 3;
        (unsafe { CNC_IOObj_RegisterFoot_47(ptr) });
    }
}
pub unsafe fn CNC_IOObj_RegisterBuilding_51(mut ptr: *mut BuildingClass) {
    if !(ptr).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RegBuildings_7))
            [(((*ptr).Id) & (127)) as usize] = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RegKinds_14))
            [(((*ptr).Id) & (127)) as usize] = 4;
        (unsafe { CNC_IOObj_RegisterTechno_46(ptr) });
    }
}
pub unsafe fn CNC_IOObj_RegisterAnim_52(mut ptr: *mut AnimClass) {
    if !(ptr).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RegAnims_8))
            [(((*ptr).Id) & (127)) as usize] = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RegKinds_14))
            [(((*ptr).Id) & (127)) as usize] = 5;
        (unsafe { CNC_IOObj_RegisterObject_45(ptr) });
    }
}
pub unsafe fn CNC_IOObj_RegisterTeam_53(mut ptr: *mut TeamClass) {
    if !(ptr).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RegTeams_9))
            [(((*ptr).Id) & (127)) as usize] = ptr;
    }
}
pub unsafe fn CNC_IOObj_RegisterTeamType_54(mut ptr: *mut TeamTypeClass) {
    if !(ptr).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RegTeamTypes_10))
            [(((*ptr).Id) & (127)) as usize] = ptr;
    }
}
pub unsafe fn CNC_IOObj_RegisterTrigger_55(mut ptr: *mut TriggerClass) {
    if !(ptr).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RegTriggers_11))
            [(((*ptr).Id) & (127)) as usize] = ptr;
    }
}
pub unsafe fn CNC_IOObj_RegisterTechnoType_56(mut ptr: *mut TechnoTypeClass) {
    if !(ptr).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RegTypes_12))
            [(((*ptr).Id) & (127)) as usize] = ptr;
    }
}
pub unsafe fn CNC_IOObj_RegisterHouse_57(mut index: i32, mut ptr: *mut HouseClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RegHouses_13))[((index) & (15)) as usize] = ptr;
}
pub unsafe fn CNC_IOObj_HouseIndex_58(mut ptr: *mut HouseClass) -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RegHouses_13))[(i) as usize])
                    == (ptr))
                {
                    return (i);
                }
            }
            i.postfix_inc();
        }
    }
    return (-1_i32);
}
pub unsafe fn CNC_IOObj_ResetRegistry_59() {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (128)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RegObjects_2))[(i) as usize] =
                    std::ptr::null_mut();
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RegTechnos_3))[(i) as usize] =
                    std::ptr::null_mut();
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RegInfantry_4))[(i) as usize] =
                    std::ptr::null_mut();
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RegUnits_5))[(i) as usize] =
                    std::ptr::null_mut();
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RegAircraft_6))[(i) as usize] =
                    std::ptr::null_mut();
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RegBuildings_7))[(i) as usize] =
                    std::ptr::null_mut();
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RegAnims_8))[(i) as usize] =
                    std::ptr::null_mut();
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RegTeams_9))[(i) as usize] =
                    std::ptr::null_mut();
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RegTeamTypes_10))[(i) as usize] =
                    std::ptr::null_mut();
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RegTriggers_11))[(i) as usize] =
                    std::ptr::null_mut();
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RegTypes_12))[(i) as usize] =
                    std::ptr::null_mut();
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RegKinds_14))[(i) as usize] = 0;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RegHouses_13))[(i) as usize] =
                    std::ptr::null_mut();
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTriggers_1))[(i) as usize]
                    .Count = 0;
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j) < (64)) {
                        'for_body: {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTriggers_1))
                                [(i) as usize]
                                .Items[(j) as usize] = std::ptr::null_mut();
                        }
                        j.postfix_inc();
                    }
                }
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_0)).Pool[(i) as usize] =
                    std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CheckPtrCalls_15)) = 0;
}
pub unsafe fn CNC_IOObj_TriggerCount_60(mut house: i32) -> i32 {
    if ((house) < (0)) || ((house) >= (16)) {
        return (0);
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTriggers_1))[(house) as usize]
        .Count);
}
pub unsafe fn CNC_IOObj_TriggerAt_61(mut house: i32, mut index: i32) -> *mut TriggerClass {
    if ((((house) < (0)) || ((house) >= (16))) || ((index) < (0)))
        || ((index)
            >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTriggers_1))
                [(house) as usize]
                .Count))
    {
        return std::ptr::null_mut();
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTriggers_1))[(house) as usize]
        .Items[(index) as usize]);
}
impl DoorClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {}
}
impl DoorClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {}
}
impl TeamTypeClass {
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut TeamTypeClass = Box::leak(Box::new(<TeamTypeClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<TeamTypeClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
}
impl TeamTypeClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<TeamTypeClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
}
impl TeamTypeClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ClassCount)) {
                'for_body: {
                    (*this).Class[(i) as usize] =
                        ((unsafe { TechnoType_To_Target_34((*this).Class[(i) as usize]) })
                            as *mut TechnoTypeClass);
                }
                i.postfix_inc();
            }
        }
    }
}
impl TeamTypeClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ClassCount)) {
                'for_body: {
                    (*this).Class[(i) as usize] =
                        (unsafe { Target_To_TechnoType_35(((*this).Class[(i) as usize] as i32)) });
                    (unsafe {
                        Check_Ptr_18(
                            ((*this).Class[(i) as usize] as *mut ::libc::c_void),
                            c"ioobj_td.cpp".as_ptr(),
                            233,
                        )
                    });
                }
                i.postfix_inc();
            }
        }
    }
}
impl TeamClass {
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut TeamClass = Box::leak(Box::new(<TeamClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<TeamClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
}
impl TeamClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<TeamClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
}
impl TeamClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        let mut cls: *const TeamTypeClass = std::ptr::null();
        cls = ((*this).Class).cast_const();
        ((*this).Class) =
            ((unsafe { TeamTypeClass::As_Target(&raw const (*cls)) }) as *mut TeamTypeClass);
        ((*this).House) = ((*(*(*this).House).Class).House as *mut HouseClass);
        if !((*this).Member).is_null() {
            (*this).Member = ((unsafe { ObjectClass::As_Target(&raw const (*(*this).Member)) })
                as *mut FootClass);
        }
    }
}
impl TeamClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe { As_TeamType_36(((*this).Class as i32)) });
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut ::libc::c_void),
                c"ioobj_td.cpp".as_ptr(),
                341,
            )
        });
        ((*this).House) = (unsafe {
            HouseClass::As_Pointer((*((&mut (*this).House as *mut *mut HouseClass) as *mut i32)))
        });
        (unsafe {
            Check_Ptr_18(
                ((*this).House as *mut ::libc::c_void),
                c"ioobj_td.cpp".as_ptr(),
                343,
            )
        });
        if !((*this).Member).is_null() {
            'switch: {
                match { (unsafe { Target_Kind_44(((*this).Member as i32)) }) } {
                    __v if __v == 1 => {
                        (*this).Member =
                            (unsafe { As_Infantry_38(((*this).Member as i32), false) });
                        break 'switch;
                    }
                    __v if __v == 2 => {
                        (*this).Member = (unsafe { As_Unit_39(((*this).Member as i32), false) });
                        break 'switch;
                    }
                    __v if __v == 3 => {
                        (*this).Member =
                            (unsafe { As_Aircraft_40(((*this).Member as i32), false) });
                        break 'switch;
                    }
                    _ => {
                        (*this).Member = std::ptr::null_mut();
                        break 'switch;
                    }
                }
            };
            (unsafe {
                Check_Ptr_18(
                    ((*this).Member as *mut ::libc::c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    367,
                )
            });
        }
    }
}
impl TriggerClass {
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut TriggerClass = Box::leak(Box::new(<TriggerClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        let mut rc: i32 = ((unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<TriggerClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, false)
        }) as i32);
        if (rc != 0) {
            if (((*this).House) != (-1_i32)) {
                (unsafe {
                    let _ptr: *mut TriggerClass = this;
                    TriggerListStub::Add(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTriggers_1))
                            [((*this).House) as usize],
                        _ptr,
                    )
                });
            }
        }
        return ((rc) != 0);
    }
}
impl TriggerClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<TriggerClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
}
impl TriggerClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).Team).is_null() {
            (*this).Team =
                ((unsafe { TeamTypeClass::As_Target(&raw const (*((*this).Team).cast_const())) })
                    as *mut TeamTypeClass);
        }
    }
}
impl TriggerClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).Team).is_null() {
            (*this).Team = (unsafe { As_TeamType_36(((*this).Team as i32)) });
            (unsafe {
                Check_Ptr_18(
                    ((*this).Team as *mut ::libc::c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    472,
                )
            });
        }
    }
}
impl AircraftClass {
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut AircraftClass = Box::leak(Box::new(<AircraftClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<AircraftClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
}
impl AircraftClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<AircraftClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
}
impl AircraftClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).Class) = ((*(*this).Class).Type as *mut AircraftTypeClass);
        (unsafe { FootClass::Code_Pointers(this) });
        (unsafe { FlyClass::Code_Pointers(this) });
    }
}
impl AircraftClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe {
            AircraftTypeClass::As_Reference(
                (*((&mut (*this).Class as *mut *mut AircraftTypeClass) as *mut i32)),
            )
        })
        .cast_const();
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut ::libc::c_void),
                c"ioobj_td.cpp".as_ptr(),
                575,
            )
        });
        (unsafe { FootClass::Decode_Pointers(this) });
        (unsafe { FlyClass::Decode_Pointers(this) });
    }
}
impl AnimClass {
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<AnimClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
}
impl AnimClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<AnimClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
}
impl AnimClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).Class) = ((*(*this).Class).Type as *mut AnimTypeClass);
        if !((*this).Object).is_null() {
            (*this).Object =
                ((unsafe { ObjectClass::As_Target(&raw const (*((*this).Object).cast_const())) })
                    as *mut ObjectClass);
        }
        if !((*this).VirtualAnim).is_null() {
            (*this).VirtualAnim =
                ((unsafe { ObjectClass::As_Target(&raw const (*(*this).VirtualAnim)) })
                    as *mut AnimClass);
        }
        (unsafe { ObjectClass::Code_Pointers(this) });
        (unsafe { StageClass::Code_Pointers(this) });
    }
}
impl AnimClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe {
            AnimTypeClass::As_Reference(
                (*((&mut (*this).Class as *mut *mut AnimTypeClass) as *mut i32)),
            )
        })
        .cast_const();
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut ::libc::c_void),
                c"ioobj_td.cpp".as_ptr(),
                697,
            )
        });
        if !((*this).Object).is_null() {
            (*this).Object = (unsafe { As_Object_32(((*this).Object as i32), false) });
            (unsafe {
                Check_Ptr_18(
                    ((*this).Object as *mut ::libc::c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    704,
                )
            });
        }
        if !((*this).VirtualAnim).is_null() {
            (*this).VirtualAnim = (unsafe { As_Animation_41(((*this).VirtualAnim as i32), false) });
            (unsafe {
                Check_Ptr_18(
                    ((*this).VirtualAnim as *mut ::libc::c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    712,
                )
            });
        }
        (unsafe { ObjectClass::Decode_Pointers(this) });
        (unsafe { StageClass::Decode_Pointers(this) });
    }
}
impl BuildingClass {
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut BuildingClass = Box::leak(Box::new(<BuildingClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<BuildingClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
}
impl BuildingClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<BuildingClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
}
impl BuildingClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).Class) = ((*(*this).Class).Type as *mut BuildingTypeClass).cast_const();
        if !((*this).Factory).is_null() {
            (*this).Factory = (((unsafe {
                FactoryListClass::ID(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_0)),
                    (*this).Factory,
                )
            }) + (1)) as *mut FactoryClass);
        }
        (unsafe { TechnoClass::Code_Pointers(this) });
    }
}
impl BuildingClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe {
            BuildingTypeClass::As_Reference(
                (*((&mut (*this).Class as *mut *mut BuildingTypeClass) as *mut i32)),
            )
        })
        .cast_const();
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut ::libc::c_void),
                c"ioobj_td.cpp".as_ptr(),
                829,
            )
        });
        if !((*this).Factory).is_null() {
            (*this).Factory = (unsafe {
                FactoryListClass::Raw_Ptr(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_0)),
                    (((*this).Factory as i32) - (1)),
                )
            });
            (unsafe {
                Check_Ptr_18(
                    ((*this).Factory as *mut ::libc::c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    836,
                )
            });
        }
        (unsafe { TechnoClass::Decode_Pointers(this) });
    }
}
impl BulletClass {
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut BulletClass = Box::leak(Box::new(<BulletClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<BulletClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
}
impl BulletClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<BulletClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
}
impl BulletClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).Class) = ((*(*this).Class).Type as *mut BulletTypeClass);
        if !((*this).Payback).is_null() {
            (*this).Payback = ((unsafe { ObjectClass::As_Target(&raw const (*(*this).Payback)) })
                as *mut TechnoClass);
        }
        (unsafe { ObjectClass::Code_Pointers(this) });
        (unsafe { FlyClass::Code_Pointers(this) });
        (unsafe { FuseClass::Code_Pointers(this) });
    }
}
impl BulletClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe {
            BulletTypeClass::As_Reference(
                (*((&mut (*this).Class as *mut *mut BulletTypeClass) as *mut i32)),
            )
        })
        .cast_const();
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut ::libc::c_void),
                c"ioobj_td.cpp".as_ptr(),
                951,
            )
        });
        if !((*this).Payback).is_null() {
            (*this).Payback = (unsafe { As_Techno_31(((*this).Payback as i32), false) });
            (unsafe {
                Check_Ptr_18(
                    ((*this).Payback as *mut ::libc::c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    958,
                )
            });
        }
        (unsafe { ObjectClass::Decode_Pointers(this) });
        (unsafe { FlyClass::Decode_Pointers(this) });
        (unsafe { FuseClass::Decode_Pointers(this) });
    }
}
impl InfantryClass {
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut InfantryClass = Box::leak(Box::new(<InfantryClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<InfantryClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
}
impl InfantryClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<InfantryClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
}
impl InfantryClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).Class) = ((*(*this).Class).Type as *mut InfantryTypeClass);
        (unsafe { FootClass::Code_Pointers(this) });
    }
}
impl InfantryClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe {
            InfantryTypeClass::As_Reference(
                (*((&mut (*this).Class as *mut *mut InfantryTypeClass) as *mut i32)),
            )
        })
        .cast_const();
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut ::libc::c_void),
                c"ioobj_td.cpp".as_ptr(),
                1067,
            )
        });
        (unsafe { FootClass::Decode_Pointers(this) });
    }
}
impl OverlayClass {
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut OverlayClass = Box::leak(Box::new(<OverlayClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<OverlayClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
}
impl OverlayClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<OverlayClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
}
impl OverlayClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).Class) = ((*(*this).Class).Type as *mut OverlayTypeClass);
        (unsafe { ObjectClass::Code_Pointers(this) });
    }
}
impl OverlayClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe {
            OverlayTypeClass::As_Reference(
                (*((&mut (*this).Class as *mut *mut OverlayTypeClass) as *mut i32)),
            )
        })
        .cast_const();
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut ::libc::c_void),
                c"ioobj_td.cpp".as_ptr(),
                1173,
            )
        });
        (unsafe { ObjectClass::Decode_Pointers(this) });
    }
}
impl SmudgeClass {
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut SmudgeClass = Box::leak(Box::new(<SmudgeClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<SmudgeClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
}
impl SmudgeClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<SmudgeClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
}
impl SmudgeClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).Class) = ((*(*this).Class).Type as *mut SmudgeTypeClass).cast_const();
        (unsafe { ObjectClass::Code_Pointers(this) });
    }
}
impl SmudgeClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe {
            SmudgeTypeClass::As_Reference(
                (*((&mut (*this).Class as *mut *mut SmudgeTypeClass) as *mut i32)),
            )
        })
        .cast_const();
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut ::libc::c_void),
                c"ioobj_td.cpp".as_ptr(),
                1279,
            )
        });
        (unsafe { ObjectClass::Decode_Pointers(this) });
    }
}
impl TemplateClass {
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut TemplateClass = Box::leak(Box::new(<TemplateClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<TemplateClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
}
impl TemplateClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<TemplateClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
}
impl TemplateClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).Class) = ((*(*this).Class).Type as *mut TemplateTypeClass);
        (unsafe { ObjectClass::Code_Pointers(this) });
    }
}
impl TemplateClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe {
            TemplateTypeClass::As_Reference(
                (*((&mut (*this).Class as *mut *mut TemplateTypeClass) as *mut i32)),
            )
        })
        .cast_const();
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut ::libc::c_void),
                c"ioobj_td.cpp".as_ptr(),
                1385,
            )
        });
        (unsafe { ObjectClass::Decode_Pointers(this) });
    }
}
impl TerrainClass {
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut TerrainClass = Box::leak(Box::new(<TerrainClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<TerrainClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
}
impl TerrainClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<TerrainClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
}
impl TerrainClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).Class) = ((*(*this).Class).Type as *mut TerrainTypeClass);
        (unsafe { ObjectClass::Code_Pointers(this) });
        (unsafe { StageClass::Code_Pointers(this) });
    }
}
impl TerrainClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe {
            TerrainTypeClass::As_Reference(
                (*((&mut (*this).Class as *mut *mut TerrainTypeClass) as *mut i32)),
            )
        })
        .cast_const();
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut ::libc::c_void),
                c"ioobj_td.cpp".as_ptr(),
                1492,
            )
        });
        (unsafe { ObjectClass::Decode_Pointers(this) });
        (unsafe { StageClass::Decode_Pointers(this) });
    }
}
impl UnitClass {
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut UnitClass = Box::leak(Box::new(<UnitClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<UnitClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, true)
        });
    }
}
impl UnitClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<UnitClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
}
impl UnitClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).TiberiumUnloadRefinery).is_null() {
            (*this).TiberiumUnloadRefinery =
                ((unsafe { ObjectClass::As_Target(&raw const (*(*this).TiberiumUnloadRefinery)) })
                    as *mut BuildingClass);
        }
        (unsafe { TarComClass::Code_Pointers(this) });
    }
}
impl UnitClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).TiberiumUnloadRefinery).is_null() {
            (*this).TiberiumUnloadRefinery =
                (unsafe { As_Building_42(((*this).TiberiumUnloadRefinery as i32), false) });
            (unsafe {
                Check_Ptr_18(
                    ((*this).TiberiumUnloadRefinery as *mut ::libc::c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    1593,
                )
            });
        }
        (unsafe { TarComClass::Decode_Pointers(this) });
    }
}
impl FactoryClass {
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut FactoryClass = Box::leak(Box::new(<FactoryClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<FactoryClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, false)
        });
    }
}
impl FactoryClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<FactoryClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
}
impl FactoryClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).Object).is_null() {
            (*this).Object = ((unsafe { ObjectClass::As_Target(&raw const (*(*this).Object)) })
                as *mut TechnoClass);
        }
        ((*this).House) = ((*(*(*this).House).Class).House as *mut HouseClass);
        (unsafe { StageClass::Code_Pointers(this) });
    }
}
impl FactoryClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).Object).is_null() {
            (*this).Object = (unsafe { As_Techno_31(((*this).Object as i32), false) });
            (unsafe {
                Check_Ptr_18(
                    ((*this).Object as *mut ::libc::c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    1693,
                )
            });
        }
        ((*this).House) = (unsafe {
            HouseClass::As_Pointer((*((&mut (*this).House as *mut *mut HouseClass) as *mut i32)))
        });
        (unsafe {
            Check_Ptr_18(
                ((*this).House as *mut ::libc::c_void),
                c"ioobj_td.cpp".as_ptr(),
                1697,
            )
        });
        (unsafe { StageClass::Decode_Pointers(this) });
    }
}
impl LayerClass {
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        let mut count: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut ptr: *mut ObjectClass = std::ptr::null_mut();
        if (((unsafe {
            let _buf: *mut ::libc::c_void = ((&mut count as *mut i32) as *mut ::libc::c_void);
            let _len: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Read(&raw mut (*file), _buf, _len)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return (false);
        }
        (unsafe { LayerClass::Clear(this) });
        i = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                if (((unsafe {
                    FileClass::Read(
                        &raw mut (*file),
                        ((&mut ptr as *mut *mut ObjectClass) as *mut ::libc::c_void),
                        (::std::mem::size_of::<*mut ObjectClass>() as i32),
                    )
                }) as usize)
                    != (::std::mem::size_of::<*mut ObjectClass>()))
                {
                    return (false);
                }
                (unsafe { LayerClass::Add(this, ptr) });
            }
            i.postfix_inc();
        }
        return (true);
    }
}
impl LayerClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        let mut count: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut ptr: *mut ObjectClass = std::ptr::null_mut();
        count = (unsafe { LayerClass::Count((this).cast_const()) });
        if (((unsafe {
            let _buf: *const ::libc::c_void = ((&mut count as *mut i32) as *const ::libc::c_void);
            let _len: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Write(&raw mut (*file), _buf, _len)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return (false);
        }
        i = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                ptr = (*(unsafe { LayerClass::operator_index_3(&raw mut (*this), i) }));
                if (((unsafe {
                    FileClass::Write(
                        &raw mut (*file),
                        ((&mut ptr as *mut *mut ObjectClass) as *const ::libc::c_void),
                        (::std::mem::size_of::<*mut ObjectClass>() as i32),
                    )
                }) as usize)
                    != (::std::mem::size_of::<*mut ObjectClass>()))
                {
                    return (false);
                }
            }
            i.postfix_inc();
        }
        return (true);
    }
}
impl LayerClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        let mut obj: *mut ObjectClass = std::ptr::null_mut();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (unsafe { LayerClass::Count((this).cast_const()) })) {
                'for_body: {
                    obj = (*(unsafe { LayerClass::operator_index_3(&raw mut (*this), i) }));
                    (*(unsafe { LayerClass::operator_index_3(&raw mut (*this), i) })) =
                        ((unsafe { ObjectClass::As_Target(&raw const (*(obj).cast_const())) })
                            as *mut ObjectClass);
                }
                i.postfix_inc();
            }
        }
    }
}
impl LayerClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        let mut target: i32 = 0_i32;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (unsafe { LayerClass::Count((this).cast_const()) })) {
                'for_body: {
                    target = ((*(unsafe { LayerClass::operator_index_3(&raw mut (*this), i) }))
                        as i32)
                        .clone();
                    (*(unsafe { LayerClass::operator_index_3(&raw mut (*this), i) })) =
                        (unsafe { As_Object_32(target, false) });
                    (unsafe {
                        Check_Ptr_18(
                            ((*(unsafe { LayerClass::operator_index_3(&raw mut (*this), i) }))
                                as *mut ::libc::c_void),
                            c"ioobj_td.cpp".as_ptr(),
                            1841,
                        )
                    });
                }
                i.postfix_inc();
            }
        }
    }
}
impl HouseClass {
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut HouseClass = Box::leak(Box::new(<HouseClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<HouseClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, false)
        });
    }
}
impl HouseClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<HouseClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
}
impl HouseClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).Class) = ((*(*this).Class).House as *const HouseTypeClass);
    }
}
impl HouseClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe {
            HouseTypeClass::As_Reference(
                (*((&mut (*this).Class as *mut *mut HouseTypeClass) as *mut i32)),
            )
        })
        .cast_const();
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut ::libc::c_void),
                c"ioobj_td.cpp".as_ptr(),
                1938,
            )
        });
    }
}
impl ScoreClass {
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut ScoreClass = Box::leak(Box::new(<ScoreClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<ScoreClass>() as i32);
            Read_Object_16(_ptr, _class_size, file, false)
        });
    }
}
impl ScoreClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<ScoreClass>() as i32);
            Write_Object_17(_ptr, _class_size, file)
        });
    }
}
impl ScoreClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {}
}
impl ScoreClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {}
}
impl FlyClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {}
}
impl FlyClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {}
}
impl FuseClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {}
}
impl FuseClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {}
}
impl TarComClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        (unsafe { TurretClass::Code_Pointers(this) });
    }
}
impl TarComClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        (unsafe { TurretClass::Decode_Pointers(this) });
    }
}
impl TurretClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        (unsafe { DriveClass::Code_Pointers(this) });
    }
}
impl TurretClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        (unsafe { DriveClass::Decode_Pointers(this) });
    }
}
impl DriveClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).Class) = ((*(*this).Class).Type as *mut UnitTypeClass);
        (unsafe { FootClass::Code_Pointers(this) });
    }
}
impl DriveClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).Class) = (unsafe {
            UnitTypeClass::As_Reference(
                (*((&mut (*this).Class as *mut *mut UnitTypeClass) as *mut i32)),
            )
        })
        .cast_const();
        (unsafe {
            Check_Ptr_18(
                ((*this).Class as *mut ::libc::c_void),
                c"ioobj_td.cpp".as_ptr(),
                2275,
            )
        });
        (unsafe { FootClass::Decode_Pointers(this) });
    }
}
impl FootClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).Team).is_null() {
            (*this).Team =
                ((unsafe { TeamClass::As_Target(&raw const (*((*this).Team).cast_const())) })
                    as *mut TeamClass);
        }
        if !((*this).Member).is_null() {
            (*this).Member = ((unsafe { ObjectClass::As_Target(&raw const (*(*this).Member)) })
                as *mut FootClass);
        }
        (unsafe { TechnoClass::Code_Pointers(this) });
    }
}
impl FootClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).Team).is_null() {
            (*this).Team = (unsafe { As_Team_37(((*this).Team as i32), false) });
            (unsafe {
                Check_Ptr_18(
                    ((*this).Team as *mut ::libc::c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    2339,
                )
            });
        }
        if !((*this).Member).is_null() {
            (*this).Member =
                ((unsafe { As_Techno_31(((*this).Member as i32), false) }) as *mut FootClass);
            (unsafe {
                Check_Ptr_18(
                    ((*this).Member as *mut ::libc::c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    2344,
                )
            });
        }
        (unsafe { TechnoClass::Decode_Pointers(this) });
    }
}
impl RadioClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).Radio).is_null() {
            (*this).Radio = ((unsafe { ObjectClass::As_Target(&raw const (*(*this).Radio)) })
                as *mut RadioClass);
        }
        (unsafe { MissionClass::Code_Pointers(this) });
    }
}
impl RadioClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).Radio).is_null() {
            (*this).Radio = (unsafe { As_Techno_31(((*this).Radio as i32), false) });
            (unsafe {
                Check_Ptr_18(
                    ((*this).Radio as *mut ::libc::c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    2409,
                )
            });
        }
        (unsafe { MissionClass::Decode_Pointers(this) });
    }
}
impl TechnoClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        ((*this).House) = (((*(*(*this).House).Class).House) as *mut HouseClass);
        (unsafe { FlasherClass::Code_Pointers(this) });
        (unsafe { StageClass::Code_Pointers(this) });
        (unsafe { CargoClass::Code_Pointers(this) });
        (unsafe { DoorClass::Code_Pointers(this) });
        (unsafe { RadioClass::Code_Pointers(this) });
    }
}
impl TechnoClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        ((*this).House) = (unsafe {
            HouseClass::As_Pointer((*((&mut (*this).House as *mut *mut HouseClass) as *mut i32)))
        });
        (unsafe {
            Check_Ptr_18(
                ((*this).House as *mut ::libc::c_void),
                c"ioobj_td.cpp".as_ptr(),
                2476,
            )
        });
        (unsafe { FlasherClass::Decode_Pointers(this) });
        (unsafe { StageClass::Decode_Pointers(this) });
        (unsafe { CargoClass::Decode_Pointers(this) });
        (unsafe { DoorClass::Decode_Pointers(this) });
        (unsafe { RadioClass::Decode_Pointers(this) });
    }
}
impl FlasherClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {}
}
impl FlasherClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {}
}
impl CargoClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).CargoHold).is_null() {
            (*this).CargoHold =
                ((unsafe { ObjectClass::As_Target(&raw const (*(*this).CargoHold)) })
                    as *mut FootClass);
        }
    }
}
impl CargoClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).CargoHold).is_null() {
            (*this).CargoHold =
                ((unsafe { As_Techno_31(((*this).CargoHold as i32), false) }) as *mut FootClass);
            (unsafe {
                Check_Ptr_18(
                    ((*this).CargoHold as *mut ::libc::c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    2591,
                )
            });
        }
    }
}
impl MissionClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        (unsafe { ObjectClass::Code_Pointers(this) });
    }
}
impl MissionClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        (unsafe { ObjectClass::Decode_Pointers(this) });
    }
}
impl ObjectClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).Next).is_null() {
            (*this).Next =
                ((unsafe { ObjectClass::As_Target(&raw const (*((*this).Next).cast_const())) })
                    as *mut ObjectClass);
        }
        if !((*this).Trigger).is_null() {
            (*this).Trigger =
                ((unsafe { TriggerClass::As_Target(&raw const (*((*this).Trigger).cast_const())) })
                    as *mut TriggerClass);
        }
    }
}
impl ObjectClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).Next).is_null() {
            (*this).Next = (unsafe { As_Object_32(((*this).Next as i32), false) });
            (unsafe {
                Check_Ptr_18(
                    ((*this).Next as *mut ::libc::c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    2700,
                )
            });
        }
        if !((*this).Trigger).is_null() {
            (*this).Trigger = (unsafe { As_Trigger_43(((*this).Trigger as i32), false) });
            (unsafe {
                Check_Ptr_18(
                    ((*this).Trigger as *mut ::libc::c_void),
                    c"ioobj_td.cpp".as_ptr(),
                    2705,
                )
            });
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const RegObjects_2);
    std::cell::LazyCell::force(&*&raw const RegTechnos_3);
    std::cell::LazyCell::force(&*&raw const RegInfantry_4);
    std::cell::LazyCell::force(&*&raw const RegUnits_5);
    std::cell::LazyCell::force(&*&raw const RegAircraft_6);
    std::cell::LazyCell::force(&*&raw const RegBuildings_7);
    std::cell::LazyCell::force(&*&raw const RegAnims_8);
    std::cell::LazyCell::force(&*&raw const RegTeams_9);
    std::cell::LazyCell::force(&*&raw const RegTeamTypes_10);
    std::cell::LazyCell::force(&*&raw const RegTriggers_11);
    std::cell::LazyCell::force(&*&raw const RegTypes_12);
    std::cell::LazyCell::force(&*&raw const RegHouses_13);
    std::cell::LazyCell::force(&*&raw const RegKinds_14);
    std::cell::LazyCell::force(&*&raw const CheckPtrCalls_15);
    std::cell::LazyCell::force(&*&raw const Factories_0);
    std::cell::LazyCell::force(&*&raw const HouseTriggers_1);
    std::cell::LazyCell::force(&*&raw const HouseTypePool_20);
    std::cell::LazyCell::force(&*&raw const AircraftTypeClassPool_21);
    std::cell::LazyCell::force(&*&raw const AnimTypeClassPool_22);
    std::cell::LazyCell::force(&*&raw const BuildingTypeClassPool_23);
    std::cell::LazyCell::force(&*&raw const BulletTypeClassPool_24);
    std::cell::LazyCell::force(&*&raw const InfantryTypeClassPool_25);
    std::cell::LazyCell::force(&*&raw const OverlayTypeClassPool_26);
    std::cell::LazyCell::force(&*&raw const SmudgeTypeClassPool_27);
    std::cell::LazyCell::force(&*&raw const TemplateTypeClassPool_28);
    std::cell::LazyCell::force(&*&raw const TerrainTypeClassPool_29);
    std::cell::LazyCell::force(&*&raw const UnitTypeClassPool_30);
}
