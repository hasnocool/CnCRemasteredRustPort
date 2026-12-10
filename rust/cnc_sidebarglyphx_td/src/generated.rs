use std::ffi::{c_char, c_void};
pub type RTTIType = u32;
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
pub const RTTIType_RTTI_COUNT: RTTIType = 25;
pub type SpecialWeaponType = u32;
pub const SpecialWeaponType_SPC_NONE: SpecialWeaponType = 0;
pub const SpecialWeaponType_SPC_ION_CANNON: SpecialWeaponType = 1;
pub const SpecialWeaponType_SPC_NUCLEAR_BOMB: SpecialWeaponType = 2;
pub const SpecialWeaponType_SPC_AIR_STRIKE: SpecialWeaponType = 3;
pub const SpecialWeaponType_SPC_COUNT: SpecialWeaponType = 4;
pub const SpecialWeaponType_SPC_FIRST: SpecialWeaponType = 0;
pub const SpecialWeaponType_SPC_ANY: SpecialWeaponType = 1;
pub type HousesType = i32;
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
pub type TheaterType = i32;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_TAB: KeyNumType = 9;
pub const KeyNumType_KN_UP: KeyNumType = 256;
pub const KeyNumType_KN_DOWN: KeyNumType = 257;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
pub type VoxType = i32;
pub const VoxType_VOX_NONE: VoxType = -1;
pub const VoxType_VOX_ACCOMPLISHED: VoxType = 0;
pub const VoxType_VOX_FAIL: VoxType = 1;
pub const VoxType_VOX_NO_FACTORY: VoxType = 2;
pub const VoxType_VOX_CONSTRUCTION: VoxType = 3;
pub const VoxType_VOX_UNIT_READY: VoxType = 4;
pub const VoxType_VOX_NEW_CONSTRUCT: VoxType = 5;
pub const VoxType_VOX_DEPLOY: VoxType = 6;
pub const VoxType_VOX_STRUCTURE_DESTROYED: VoxType = 7;
pub const VoxType_VOX_INSUFFICIENT_POWER: VoxType = 8;
pub const VoxType_VOX_NO_CASH: VoxType = 9;
pub const VoxType_VOX_CONTROL_EXIT: VoxType = 10;
pub const VoxType_VOX_REINFORCEMENTS: VoxType = 11;
pub const VoxType_VOX_CANCELED: VoxType = 12;
pub const VoxType_VOX_BUILDING: VoxType = 13;
pub const VoxType_VOX_LOW_POWER: VoxType = 14;
pub const VoxType_VOX_NEED_MO_MONEY: VoxType = 15;
pub const VoxType_VOX_BASE_UNDER_ATTACK: VoxType = 16;
pub const VoxType_VOX_UNABLE_TO_BUILD: VoxType = 17;
pub const VoxType_VOX_PRIMARY_SELECTED: VoxType = 18;
pub const VoxType_VOX_MADTANK_DEPLOYED: VoxType = 19;
pub const VoxType_VOX_none3: VoxType = 20;
pub const VoxType_VOX_none4: VoxType = 21;
pub const VoxType_VOX_UNIT_LOST: VoxType = 22;
pub const VoxType_VOX_SELECT_TARGET: VoxType = 23;
pub const VoxType_VOX_PREPARE: VoxType = 24;
pub const VoxType_VOX_NEED_MO_CAPACITY: VoxType = 25;
pub const VoxType_VOX_SUSPENDED: VoxType = 26;
pub const VoxType_VOX_REPAIRING: VoxType = 27;
pub const VoxType_VOX_none5: VoxType = 28;
pub const VoxType_VOX_none6: VoxType = 29;
pub const VoxType_VOX_AIRCRAFT_LOST: VoxType = 30;
pub const VoxType_VOX_none7: VoxType = 31;
pub const VoxType_VOX_ALLIED_FORCES_APPROACHING: VoxType = 32;
pub const VoxType_VOX_ALLIED_APPROACHING: VoxType = 33;
pub const VoxType_VOX_none8: VoxType = 34;
pub const VoxType_VOX_none9: VoxType = 35;
pub const VoxType_VOX_BUILDING_INFILTRATED: VoxType = 36;
pub const VoxType_VOX_CHRONO_CHARGING: VoxType = 37;
pub const VoxType_VOX_none10: VoxType = 38;
pub const VoxType_VOX_none11: VoxType = 39;
pub const VoxType_VOX_none12: VoxType = 40;
pub const VoxType_VOX_none13: VoxType = 41;
pub const VoxType_VOX_none14: VoxType = 42;
pub const VoxType_VOX_none15: VoxType = 43;
pub const VoxType_VOX_none16: VoxType = 44;
pub const VoxType_VOX_none17: VoxType = 45;
pub const VoxType_VOX_none18: VoxType = 46;
pub const VoxType_VOX_none19: VoxType = 47;
pub const VoxType_VOX_none20: VoxType = 48;
pub const VoxType_VOX_TRAINING: VoxType = 52;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct StageClass {
    pub Stage: i32,
    pub Timer: i32,
    pub Rate: i32,
}
impl StageClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Stage).write(0_i32);
        (&raw mut (*this).Timer).write(0);
        (&raw mut (*this).Rate).write(0);
    }
    pub unsafe fn Fetch_Stage(this: *const Self) -> i32 {
        return ((*this).Stage);
    }
    pub unsafe fn Fetch_Rate(this: *const Self) -> i32 {
        return ((*this).Rate);
    }
    pub unsafe fn Set_Stage(this: *mut Self, mut stage: i32) {
        (*this).Stage = stage;
    }
    pub unsafe fn Set_Rate(this: *mut Self, mut rate: i32) {
        (*this).Timer = rate;
        (*this).Rate = rate;
    }
    pub unsafe fn About_To_Change(this: *const Self) -> bool {
        return ((((*this).Timer) == (0)) && (((*this).Rate) != (0)));
    }
    pub unsafe fn Graphic_Logic(this: *mut Self) -> bool {
        if (unsafe { StageClass::About_To_Change((this).cast_const()) }) {
            (*this).Stage.postfix_inc();
            (*this).Timer = (*this).Rate;
            return (true);
        }
        return (false);
    }
}
impl Default for StageClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: StageClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RemapControlType {
    pub Color: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ControlClass {
    pub ID: u32,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
}
impl ControlClass {
pub unsafe fn construct_2(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).Width).write(w);
        (&raw mut (*this).Height).write(h);
        (&raw mut (*this).Flags).write(flags);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write((if (sticky != 0) { 1 } else { 0 } as u32));
        (&raw mut (*this).IsDisabled).write(0_u32);
    }
pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).X).write(0);
        (&raw mut (*this).Y).write(0);
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).Height).write(0);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
    }
pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (&raw mut (*StubScheme_18_get_mut())
            as *mut RemapControlType);
    }
}
impl Default for ControlClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ControlClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FileClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Straw {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Pipe {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoClass {
    pub Type: RTTIType,
}
impl TechnoClass {
pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).Type);
    }
pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return (true);
    }
pub unsafe fn Who_Can_Build_Me(
        this: *mut Self,
        mut a: bool,
        mut b: bool,
    ) -> *mut BuildingClass {
        if ((*StubBuilderPresent_15_get_mut()) != 0) {
            return (&raw mut (*StubBuilder_14_get_mut())
                as *mut BuildingClass);
        }
        return std::ptr::null_mut();
    }
}
impl Default for TechnoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FactoryClass {
    pub Changed: bool,
    pub Blocked: bool,
    pub Completed: bool,
    pub Building: bool,
    pub ObjectRTTI: i32,
    pub SpecialItem: bool,
    pub AbandonCount: i32,
    pub Stage: i32,
    pub Obj: TechnoClass,
}
impl FactoryClass {
pub unsafe fn Has_Changed(this: *const Self) -> bool {
        return ((*this).Changed);
    }
pub unsafe fn Is_Blocked(this: *const Self) -> bool {
        return ((*this).Blocked);
    }
pub unsafe fn Has_Completed(this: *const Self) -> bool {
        return ((*this).Completed);
    }
pub unsafe fn Is_Building(this: *const Self) -> bool {
        return ((*this).Building);
    }
pub unsafe fn Completion(this: *const Self) -> i32 {
        return ((*this).Stage);
    }
pub unsafe fn Get_Special_Item(this: *const Self) -> bool {
        return ((*this).SpecialItem);
    }
pub unsafe fn Get_Object(this: *mut Self) -> *mut TechnoClass {
        if (((*this).ObjectRTTI) < (0)) {
            return std::ptr::null_mut();
        }
        (*this).Obj.Type = (((*this).ObjectRTTI) as RTTIType);
        return (&mut (*this).Obj as *mut TechnoClass);
    }
pub unsafe fn Abandon(this: *mut Self) {
        (*this).AbandonCount.postfix_inc();
    }
}
impl Default for FactoryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FactoryClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FactoryListClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectTypeClass {
    pub CameoData: *const c_void,
    pub Cost: i32,
}
impl ObjectTypeClass {
    pub unsafe fn Get_Cameo_Data(this: *const Self) -> *const c_void {
        return ((*this).CameoData);
    }
    pub unsafe fn Full_Name(this: *const Self) -> *const c_char {
        return (c"StubType").as_ptr();
    }
    pub unsafe fn Cost_Of(this: *const Self) -> i32 {
        return ((*this).Cost);
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoTypeClass {
    pub CameoData: *const std::ffi::c_void,
    pub Cost: i32,
    pub Remap: i32,
}
impl Default for TechnoTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SuperWeaponStubClass {
    pub Present: bool,
    pub Ready: bool,
    pub Stage: i32,
    pub ImpatientCount: i32,
}
impl SuperWeaponStubClass {
    pub unsafe fn Is_Present(this: *const Self) -> bool {
        return ((*this).Present);
    }
    pub unsafe fn Is_Ready(this: *const Self) -> bool {
        return ((*this).Ready);
    }
    pub unsafe fn Anim_Stage(this: *const Self) -> i32 {
        return ((*this).Stage);
    }
    pub unsafe fn Impatient_Click(this: *mut Self) {
        (*this).ImpatientCount.postfix_inc();
    }
}
impl Default for SuperWeaponStubClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SuperWeaponStubClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseTypeStub {
    pub House: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub Class: *mut HouseTypeStub,
    pub SuperWeapon: [SuperWeaponStubClass; 4],
    pub IonCannon: SuperWeaponStubClass,
    pub NukeStrike: SuperWeaponStubClass,
    pub AirStrike: SuperWeaponStubClass,
    pub ActLike: i32,
    pub BScan: bool,
    pub CostBias: i32,
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type EventClass_EventEnum = u32;
pub const EventClass_EventEnum_PLACE: EventClass_EventEnum = 10;
pub const EventClass_EventEnum_PRODUCE: EventClass_EventEnum = 11;
pub const EventClass_EventEnum_SUSPEND: EventClass_EventEnum = 12;
pub const EventClass_EventEnum_ABANDON: EventClass_EventEnum = 13;
pub const EventClass_EventEnum_SPECIAL_PLACE: EventClass_EventEnum = 14;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EventClass {
    pub Type: i32,
    pub ID: i32,
    pub Param: i32,
}
impl EventClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: i32, mut id: i32, mut param: i32) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Param).write(param);
    }
}
impl Default for EventClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EventListClass {
    pub Count: i32,
    pub Last: EventClass,
}
impl Default for EventListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventListClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type SidebarGlyphxClass_SideBarClassEnums = u32;
pub const SidebarGlyphxClass_SideBarClassEnums_COLUMNS: SidebarGlyphxClass_SideBarClassEnums = 2;
pub type SidebarGlyphxClass_StripClass_SideBarGeneralEnums = u32;
pub const SidebarGlyphxClass_StripClass_SideBarGeneralEnums_MAX_BUILDABLES:
    SidebarGlyphxClass_StripClass_SideBarGeneralEnums = 30;
#[repr(C)]
#[derive(Copy, Clone, Default)]
struct SidebarGlyphxClass_StripClass_SelectClass {
    pub Strip: *mut SidebarGlyphxClass_StripClass,
    pub Index: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SidebarGlyphxClass_StripClass_BuildType {
    pub BuildableID: i32,
    pub BuildableType: RTTIType,
    pub Factory: i32,
    pub BuildableViaCapture: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SidebarGlyphxClass_StripClass {
    pub Stage: i32,
    pub Timer: i32,
    pub Rate: i32,
    pub ParentSidebar: *mut SidebarGlyphxClass,
    pub ID: i32,
    pub IsBuilding: u32,
    pub BuildableCount: i32,
    pub Buildables: [SidebarGlyphxClass_StripClass_BuildType; 30],
}
impl SidebarGlyphxClass_StripClass {
pub unsafe fn Set_Parent_Sidebar(this: *mut Self, mut parent: *mut SidebarGlyphxClass) {
        (*this).ParentSidebar = parent;
    }
pub unsafe fn Init_Clear(this: *mut Self) {
        (*this).IsBuilding = (false as u32);
        (*this).BuildableCount = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (SidebarGlyphxClass_StripClass_SideBarGeneralEnums_MAX_BUILDABLES as i32))
            {
                'for_body: {
                    (*this).Buildables[(index) as usize].BuildableID = 0;
                    (*this).Buildables[(index) as usize].BuildableType = RTTIType_RTTI_NONE;
                    (*this).Buildables[(index) as usize].Factory = -1_i32;
                    (*this).Buildables[(index) as usize].BuildableViaCapture = false;
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Add(
        this: *mut Self,
        mut type_: RTTIType,
        mut id: i32,
        mut via_capture: bool,
    ) -> bool {
        if (((*this).BuildableCount)
            <= (SidebarGlyphxClass_StripClass_SideBarGeneralEnums_MAX_BUILDABLES as i32))
        {
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < ((*this).BuildableCount)) {
                    'for_body: {
                        if (((*this).Buildables[(index) as usize].BuildableType as i32)
                            == (type_ as i32))
                            && (((*this).Buildables[(index) as usize].BuildableID) == (id))
                        {
                            return (false);
                        }
                    }
                    index.postfix_inc();
                }
            }
            if (!(*ScenarioInit_1_get_mut()))
                && ((type_ as i32) != (RTTIType_RTTI_SPECIAL as i32))
            {
                (unsafe { Speak_25(VoxType_VOX_NEW_CONSTRUCT) });
            }
            (*this).Buildables[((*this).BuildableCount) as usize].BuildableType = type_;
            (*this).Buildables[((*this).BuildableCount) as usize].BuildableID = id;
            (*this).Buildables[((*this).BuildableCount) as usize].Factory = -1_i32;
            (*this).Buildables[((*this).BuildableCount) as usize].BuildableViaCapture = via_capture;
            (*this).BuildableCount.postfix_inc();
            return (true);
        }
        return (false);
    }
pub unsafe fn AI(this: *mut Self, input: *mut KeyNumType, mut _a1: i32, mut _a2: i32) -> bool {
        if ((*this).IsBuilding != 0) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < ((*this).BuildableCount)) {
                    'for_body: {
                        let mut factoryid: i32 = (*this).Buildables[(index) as usize].Factory;
                        if ((factoryid) != (-1_i32)) {
                            let mut factory: *mut FactoryClass = (unsafe {
                                FactoryListClass::Raw_Ptr(
                                    &raw mut (*Factories_2_get_mut()),
                                    factoryid,
                                )
                            });
                            if (!(factory).is_null())
                                && ((unsafe {
                                    FactoryClass::Has_Changed(&raw const (*(factory).cast_const()))
                                }) || (unsafe {
                                    FactoryClass::Is_Blocked(&raw const (*(factory).cast_const()))
                                }))
                            {
                                if (unsafe {
                                    FactoryClass::Has_Completed(
                                        &raw const (*(factory).cast_const()),
                                    )
                                }) {
                                    let mut pending: *mut TechnoClass =
                                        (unsafe { FactoryClass::Get_Object(&raw mut (*factory)) });
                                    if !(pending).is_null() {
                                        'switch: {
                                            match {
                                                ((unsafe {
                                                    TechnoClass::What_Am_I(
                                                        &raw const (*(pending).cast_const()),
                                                    )
                                                })
                                                    as i32)
                                            } {
                                                __v if __v == (RTTIType_RTTI_UNIT as i32)
                                                    || __v == (RTTIType_RTTI_AIRCRAFT as i32) =>
                                                {
                                                    (unsafe {
                                                        let mut _ev: EventClass =
                                                            std::mem::zeroed();
                                                        EventClass::construct_1(
                                                            &raw mut _ev,
                                                            (EventClass_EventEnum_PLACE as i32),
                                                            ((unsafe {
                                                                TechnoClass::What_Am_I(
                                                                    &raw const (*(pending)
                                                                        .cast_const()),
                                                                )
                                                            })
                                                                as i32),
                                                            -1_i32,
                                                        );
                                                        EventListClass :: Add ( &raw mut (*OutList_4_get_mut()) , & mut _ev , )
                                                    });
                                                    if !(unsafe {
                                                        FactoryClass::Is_Blocked(
                                                            &raw const (*(factory).cast_const()),
                                                        )
                                                    }) {
                                                        (unsafe {
                                                            Speak_25(VoxType_VOX_UNIT_READY)
                                                        });
                                                    }
                                                    break 'switch;
                                                }
                                                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                                                    if !(unsafe {
                                                        FactoryClass::Is_Blocked(
                                                            &raw const (*(factory).cast_const()),
                                                        )
                                                    }) {
                                                        (unsafe {
                                                            Speak_25(VoxType_VOX_CONSTRUCTION)
                                                        });
                                                    }
                                                    break 'switch;
                                                }
                                                __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                                                    (unsafe {
                                                        let mut _ev: EventClass =
                                                            std::mem::zeroed();
                                                        EventClass::construct_1(
                                                            &raw mut _ev,
                                                            (EventClass_EventEnum_PLACE as i32),
                                                            ((unsafe {
                                                                TechnoClass::What_Am_I(
                                                                    &raw const (*(pending)
                                                                        .cast_const()),
                                                                )
                                                            })
                                                                as i32),
                                                            -1_i32,
                                                        );
                                                        EventListClass :: Add ( &raw mut (*OutList_4_get_mut()) , & mut _ev , )
                                                    });
                                                    if !(unsafe {
                                                        FactoryClass::Is_Blocked(
                                                            &raw const (*(factory).cast_const()),
                                                        )
                                                    }) {
                                                        (unsafe {
                                                            Speak_25(VoxType_VOX_UNIT_READY)
                                                        });
                                                    }
                                                    break 'switch;
                                                }
                                                _ => {}
                                            }
                                        };
                                    }
                                }
                            }
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        return (false);
    }
pub unsafe fn Recalc(this: *mut Self) -> bool {
        let mut ok: i32 = 0_i32;
        if (*Debug_Map_0_get_mut())
            || (!((*this).BuildableCount != 0))
        {
            return (false);
        }
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).BuildableCount)) {
                'for_body: {
                    let mut tech: *const TechnoTypeClass = (unsafe {
                        let _type_: RTTIType = (*this).Buildables[(index) as usize].BuildableType;
                        let _id: i32 = (*this).Buildables[(index) as usize].BuildableID;
                        Fetch_Techno_Type_28(_type_, _id)
                    });
                    if !(tech).is_null() {
                        ok = ((!((unsafe {
                            TechnoTypeClass::Who_Can_Build_Me(
                                &raw const (*tech),
                                true,
                                false,
                                (*(*(*(*this).ParentSidebar).SidebarPlayerPtr).Class).House,
                            )
                        })
                        .is_null())) as i32);
                    } else {
                        'switch: {
                            match { (*this).Buildables[(index) as usize].BuildableID } {
                                __v if __v == (SpecialWeaponType_SPC_ION_CANNON as i32) => {
                                    ok = ((unsafe {
                                        SuperWeaponStubClass::Is_Present(
                                            &raw const (*(*(*this).ParentSidebar).SidebarPlayerPtr)
                                                .IonCannon,
                                        )
                                    }) as i32);
                                    break 'switch;
                                }
                                __v if __v == (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32) => {
                                    ok = ((unsafe {
                                        SuperWeaponStubClass::Is_Present(
                                            &raw const (*(*(*this).ParentSidebar).SidebarPlayerPtr)
                                                .NukeStrike,
                                        )
                                    }) as i32);
                                    break 'switch;
                                }
                                __v if __v == (SpecialWeaponType_SPC_AIR_STRIKE as i32) => {
                                    ok = ((unsafe {
                                        SuperWeaponStubClass::Is_Present(
                                            &raw const (*(*(*this).ParentSidebar).SidebarPlayerPtr)
                                                .AirStrike,
                                        )
                                    }) as i32);
                                    break 'switch;
                                }
                                _ => {
                                    ok = (false as i32);
                                    break 'switch;
                                }
                            }
                        };
                    }
                    if !(ok != 0) {
                        if (((*this).BuildableCount) > (1))
                            && ((index) < (((*this).BuildableCount) - (1)))
                        {
                            {
                                let mut __tmp_0 = {
                                    ((&mut (*this).Buildables[(index) as usize]
                                        as *mut SidebarGlyphxClass_StripClass_BuildType)
                                        as *mut c_void)
                                };
                                let mut __tmp_1 = {
                                    ((&mut (*this).Buildables[((index) + (1)) as usize]
                                        as *mut SidebarGlyphxClass_StripClass_BuildType)
                                        as *const c_void)
                                };
                                let mut __tmp_2 = {
                                    (::std::mem::size_of::<SidebarGlyphxClass_StripClass_BuildType>(
                                    ) as usize)
                                        .wrapping_mul(
                                            (((((*this).BuildableCount) - (index)) - (1)) as usize),
                                        )
                                };
                                if __tmp_2 != 0 {
                                    ::std::ptr::copy(__tmp_1, __tmp_0, __tmp_2)
                                }
                                __tmp_0
                            };
                        }
                        (*this).BuildableCount.postfix_dec();
                        index.postfix_dec();
                        (*this).Buildables[((*this).BuildableCount) as usize].BuildableID = 0;
                        (*this).Buildables[((*this).BuildableCount) as usize].BuildableType =
                            RTTIType_RTTI_NONE;
                        (*this).Buildables[((*this).BuildableCount) as usize].Factory = -1_i32;
                        (*this).Buildables[((*this).BuildableCount) as usize].BuildableViaCapture =
                            false;
                    }
                }
                index.postfix_inc();
            }
        }
        return (false);
    }
pub unsafe fn Factory_Link(
        this: *mut Self,
        mut factory: i32,
        mut type_: RTTIType,
        mut id: i32,
    ) -> bool {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).BuildableCount)) {
                'for_body: {
                    if (((*this).Buildables[(index) as usize].BuildableType as i32)
                        == (type_ as i32))
                        && (((*this).Buildables[(index) as usize].BuildableID) == (id))
                    {
                        (*this).Buildables[(index) as usize].Factory = factory;
                        (*this).IsBuilding = (true as u32);
                        return (true);
                    }
                }
                index.postfix_inc();
            }
        }
        return (false);
    }
pub unsafe fn Abandon_Production(this: *mut Self, mut factory: i32) -> bool {
        let mut noprod: bool = true;
        let mut abandon: bool = false;
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).BuildableCount)) {
                'for_body: {
                    if (((*this).Buildables[(index) as usize].Factory) == (factory)) {
                        (unsafe {
                            FactoryClass::Abandon(
                                &raw mut (*(unsafe {
                                    FactoryListClass::Raw_Ptr(
                                        &raw mut (*Factories_2_get_mut()),
                                        factory,
                                    )
                                })),
                            )
                        });
                        (*this).Buildables[(index) as usize].Factory = -1_i32;
                        abandon = true;
                    } else {
                        if (((*this).Buildables[(index) as usize].Factory) != (-1_i32)) {
                            noprod = false;
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        if noprod {
            (*this).IsBuilding = (false as u32);
        }
        return (abandon);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SidebarGlyphxClass {
    pub Column: [SidebarGlyphxClass_StripClass; 2],
    pub SidebarPlayerPtr: *mut HouseClass,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Map_0_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Map_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Map_0_SyncCell<T> {}
unsafe impl<T> Send for Debug_Map_0_SyncCell<T> {}

unsafe fn __static_init_Debug_Map_0() -> Debug_Map_0_SyncCell<bool> {
    Debug_Map_0_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Map_0: std::sync::OnceLock<Debug_Map_0_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_0_get() -> &'static bool {
    &Debug_Map_0.get_or_init(|| unsafe { __static_init_Debug_Map_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_0_get_mut() -> &'static mut bool {
    let cell = Debug_Map_0.get_or_init(|| unsafe { __static_init_Debug_Map_0() });
    &mut (*(cell as *const Debug_Map_0_SyncCell<bool> as *mut Debug_Map_0_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_1_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_1_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_1_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_1() -> ScenarioInit_1_SyncCell<bool> {
    ScenarioInit_1_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_1: std::sync::OnceLock<ScenarioInit_1_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_1_get() -> &'static bool {
    &ScenarioInit_1.get_or_init(|| unsafe { __static_init_ScenarioInit_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_1_get_mut() -> &'static mut bool {
    let cell = ScenarioInit_1.get_or_init(|| unsafe { __static_init_ScenarioInit_1() });
    &mut (*(cell as *const ScenarioInit_1_SyncCell<bool> as *mut ScenarioInit_1_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpeakCount_5_SyncCell<T>(T);
impl<T> std::ops::Deref for SpeakCount_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpeakCount_5_SyncCell<T> {}
unsafe impl<T> Send for SpeakCount_5_SyncCell<T> {}

unsafe fn __static_init_SpeakCount_5() -> SpeakCount_5_SyncCell<i32> {
    SpeakCount_5_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static SpeakCount_5: std::sync::OnceLock<SpeakCount_5_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpeakCount_5_get() -> &'static i32 {
    &SpeakCount_5.get_or_init(|| unsafe { __static_init_SpeakCount_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpeakCount_5_get_mut() -> &'static mut i32 {
    let cell = SpeakCount_5.get_or_init(|| unsafe { __static_init_SpeakCount_5() });
    &mut (*(cell as *const SpeakCount_5_SyncCell<i32> as *mut SpeakCount_5_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpeakLast_6_SyncCell<T>(T);
impl<T> std::ops::Deref for SpeakLast_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpeakLast_6_SyncCell<T> {}
unsafe impl<T> Send for SpeakLast_6_SyncCell<T> {}

unsafe fn __static_init_SpeakLast_6() -> SpeakLast_6_SyncCell<i32> {
    SpeakLast_6_SyncCell(unsafe {  -1_i32 
    })
}

/// The static, initialised exactly once.
pub static SpeakLast_6: std::sync::OnceLock<SpeakLast_6_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpeakLast_6_get() -> &'static i32 {
    &SpeakLast_6.get_or_init(|| unsafe { __static_init_SpeakLast_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpeakLast_6_get_mut() -> &'static mut i32 {
    let cell = SpeakLast_6.get_or_init(|| unsafe { __static_init_SpeakLast_6() });
    &mut (*(cell as *const SpeakLast_6_SyncCell<i32> as *mut SpeakLast_6_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ManualPlaceCount_7_SyncCell<T>(T);
impl<T> std::ops::Deref for ManualPlaceCount_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ManualPlaceCount_7_SyncCell<T> {}
unsafe impl<T> Send for ManualPlaceCount_7_SyncCell<T> {}

unsafe fn __static_init_ManualPlaceCount_7() -> ManualPlaceCount_7_SyncCell<i32> {
    ManualPlaceCount_7_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ManualPlaceCount_7: std::sync::OnceLock<ManualPlaceCount_7_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ManualPlaceCount_7_get() -> &'static i32 {
    &ManualPlaceCount_7.get_or_init(|| unsafe { __static_init_ManualPlaceCount_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ManualPlaceCount_7_get_mut() -> &'static mut i32 {
    let cell = ManualPlaceCount_7.get_or_init(|| unsafe { __static_init_ManualPlaceCount_7() });
    &mut (*(cell as *const ManualPlaceCount_7_SyncCell<i32> as *mut ManualPlaceCount_7_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubTech_8_SyncCell<T>(T);
impl<T> std::ops::Deref for StubTech_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubTech_8_SyncCell<T> {}
unsafe impl<T> Send for StubTech_8_SyncCell<T> {}

unsafe fn __static_init_StubTech_8() -> StubTech_8_SyncCell<TechnoTypeClass> {
    StubTech_8_SyncCell(unsafe { 
        {
            let mut __v: TechnoTypeClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static StubTech_8: std::sync::OnceLock<StubTech_8_SyncCell<TechnoTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubTech_8_get() -> &'static TechnoTypeClass {
    &StubTech_8.get_or_init(|| unsafe { __static_init_StubTech_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubTech_8_get_mut() -> &'static mut TechnoTypeClass {
    let cell = StubTech_8.get_or_init(|| unsafe { __static_init_StubTech_8() });
    &mut (*(cell as *const StubTech_8_SyncCell<TechnoTypeClass> as *mut StubTech_8_SyncCell<TechnoTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubTechPresent_9_SyncCell<T>(T);
impl<T> std::ops::Deref for StubTechPresent_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubTechPresent_9_SyncCell<T> {}
unsafe impl<T> Send for StubTechPresent_9_SyncCell<T> {}

unsafe fn __static_init_StubTechPresent_9() -> StubTechPresent_9_SyncCell<i32> {
    StubTechPresent_9_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static StubTechPresent_9: std::sync::OnceLock<StubTechPresent_9_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubTechPresent_9_get() -> &'static i32 {
    &StubTechPresent_9.get_or_init(|| unsafe { __static_init_StubTechPresent_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubTechPresent_9_get_mut() -> &'static mut i32 {
    let cell = StubTechPresent_9.get_or_init(|| unsafe { __static_init_StubTechPresent_9() });
    &mut (*(cell as *const StubTechPresent_9_SyncCell<i32> as *mut StubTechPresent_9_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubTechCanBuild_10_SyncCell<T>(T);
impl<T> std::ops::Deref for StubTechCanBuild_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubTechCanBuild_10_SyncCell<T> {}
unsafe impl<T> Send for StubTechCanBuild_10_SyncCell<T> {}

unsafe fn __static_init_StubTechCanBuild_10() -> StubTechCanBuild_10_SyncCell<i32> {
    StubTechCanBuild_10_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static StubTechCanBuild_10: std::sync::OnceLock<StubTechCanBuild_10_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubTechCanBuild_10_get() -> &'static i32 {
    &StubTechCanBuild_10.get_or_init(|| unsafe { __static_init_StubTechCanBuild_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubTechCanBuild_10_get_mut() -> &'static mut i32 {
    let cell = StubTechCanBuild_10.get_or_init(|| unsafe { __static_init_StubTechCanBuild_10() });
    &mut (*(cell as *const StubTechCanBuild_10_SyncCell<i32> as *mut StubTechCanBuild_10_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubFactory_11_SyncCell<T>(T);
impl<T> std::ops::Deref for StubFactory_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubFactory_11_SyncCell<T> {}
unsafe impl<T> Send for StubFactory_11_SyncCell<T> {}

unsafe fn __static_init_StubFactory_11() -> StubFactory_11_SyncCell<FactoryClass> {
    StubFactory_11_SyncCell(unsafe { 
        {
            let mut __v: FactoryClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static StubFactory_11: std::sync::OnceLock<StubFactory_11_SyncCell<FactoryClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubFactory_11_get() -> &'static FactoryClass {
    &StubFactory_11.get_or_init(|| unsafe { __static_init_StubFactory_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubFactory_11_get_mut() -> &'static mut FactoryClass {
    let cell = StubFactory_11.get_or_init(|| unsafe { __static_init_StubFactory_11() });
    &mut (*(cell as *const StubFactory_11_SyncCell<FactoryClass> as *mut StubFactory_11_SyncCell<FactoryClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubFactoryPresent_12_SyncCell<T>(T);
impl<T> std::ops::Deref for StubFactoryPresent_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubFactoryPresent_12_SyncCell<T> {}
unsafe impl<T> Send for StubFactoryPresent_12_SyncCell<T> {}

unsafe fn __static_init_StubFactoryPresent_12() -> StubFactoryPresent_12_SyncCell<i32> {
    StubFactoryPresent_12_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static StubFactoryPresent_12: std::sync::OnceLock<StubFactoryPresent_12_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubFactoryPresent_12_get() -> &'static i32 {
    &StubFactoryPresent_12.get_or_init(|| unsafe { __static_init_StubFactoryPresent_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubFactoryPresent_12_get_mut() -> &'static mut i32 {
    let cell = StubFactoryPresent_12.get_or_init(|| unsafe { __static_init_StubFactoryPresent_12() });
    &mut (*(cell as *const StubFactoryPresent_12_SyncCell<i32> as *mut StubFactoryPresent_12_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubHackPrevented_13_SyncCell<T>(T);
impl<T> std::ops::Deref for StubHackPrevented_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubHackPrevented_13_SyncCell<T> {}
unsafe impl<T> Send for StubHackPrevented_13_SyncCell<T> {}

unsafe fn __static_init_StubHackPrevented_13() -> StubHackPrevented_13_SyncCell<i32> {
    StubHackPrevented_13_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static StubHackPrevented_13: std::sync::OnceLock<StubHackPrevented_13_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubHackPrevented_13_get() -> &'static i32 {
    &StubHackPrevented_13.get_or_init(|| unsafe { __static_init_StubHackPrevented_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubHackPrevented_13_get_mut() -> &'static mut i32 {
    let cell = StubHackPrevented_13.get_or_init(|| unsafe { __static_init_StubHackPrevented_13() });
    &mut (*(cell as *const StubHackPrevented_13_SyncCell<i32> as *mut StubHackPrevented_13_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubBuilder_14_SyncCell<T>(T);
impl<T> std::ops::Deref for StubBuilder_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubBuilder_14_SyncCell<T> {}
unsafe impl<T> Send for StubBuilder_14_SyncCell<T> {}

unsafe fn __static_init_StubBuilder_14() -> StubBuilder_14_SyncCell<BuildingClass> {
    StubBuilder_14_SyncCell(unsafe {  <BuildingClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static StubBuilder_14: std::sync::OnceLock<StubBuilder_14_SyncCell<BuildingClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubBuilder_14_get() -> &'static BuildingClass {
    &StubBuilder_14.get_or_init(|| unsafe { __static_init_StubBuilder_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubBuilder_14_get_mut() -> &'static mut BuildingClass {
    let cell = StubBuilder_14.get_or_init(|| unsafe { __static_init_StubBuilder_14() });
    &mut (*(cell as *const StubBuilder_14_SyncCell<BuildingClass> as *mut StubBuilder_14_SyncCell<BuildingClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubBuilderPresent_15_SyncCell<T>(T);
impl<T> std::ops::Deref for StubBuilderPresent_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubBuilderPresent_15_SyncCell<T> {}
unsafe impl<T> Send for StubBuilderPresent_15_SyncCell<T> {}

unsafe fn __static_init_StubBuilderPresent_15() -> StubBuilderPresent_15_SyncCell<i32> {
    StubBuilderPresent_15_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static StubBuilderPresent_15: std::sync::OnceLock<StubBuilderPresent_15_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubBuilderPresent_15_get() -> &'static i32 {
    &StubBuilderPresent_15.get_or_init(|| unsafe { __static_init_StubBuilderPresent_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubBuilderPresent_15_get_mut() -> &'static mut i32 {
    let cell = StubBuilderPresent_15.get_or_init(|| unsafe { __static_init_StubBuilderPresent_15() });
    &mut (*(cell as *const StubBuilderPresent_15_SyncCell<i32> as *mut StubBuilderPresent_15_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FactoryPool_16_SyncCell<T>(T);
impl<T> std::ops::Deref for FactoryPool_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FactoryPool_16_SyncCell<T> {}
unsafe impl<T> Send for FactoryPool_16_SyncCell<T> {}

unsafe fn __static_init_FactoryPool_16() -> FactoryPool_16_SyncCell<[FactoryClass; 64]> {
    FactoryPool_16_SyncCell(unsafe { 
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: FactoryClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static FactoryPool_16: std::sync::OnceLock<FactoryPool_16_SyncCell<[FactoryClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FactoryPool_16_get() -> &'static [FactoryClass; 64] {
    &FactoryPool_16.get_or_init(|| unsafe { __static_init_FactoryPool_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FactoryPool_16_get_mut() -> &'static mut [FactoryClass; 64] {
    let cell = FactoryPool_16.get_or_init(|| unsafe { __static_init_FactoryPool_16() });
    &mut (*(cell as *const FactoryPool_16_SyncCell<[FactoryClass; 64]> as *mut FactoryPool_16_SyncCell<[FactoryClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubContext_17_SyncCell<T>(T);
impl<T> std::ops::Deref for StubContext_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubContext_17_SyncCell<T> {}
unsafe impl<T> Send for StubContext_17_SyncCell<T> {}

unsafe fn __static_init_StubContext_17() -> StubContext_17_SyncCell<*mut SidebarGlyphxClass> {
    StubContext_17_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static StubContext_17: std::sync::OnceLock<StubContext_17_SyncCell<*mut SidebarGlyphxClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubContext_17_get() -> &'static *mut SidebarGlyphxClass {
    &StubContext_17.get_or_init(|| unsafe { __static_init_StubContext_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubContext_17_get_mut() -> &'static mut *mut SidebarGlyphxClass {
    let cell = StubContext_17.get_or_init(|| unsafe { __static_init_StubContext_17() });
    &mut (*(cell as *const StubContext_17_SyncCell<*mut SidebarGlyphxClass> as *mut StubContext_17_SyncCell<*mut SidebarGlyphxClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubScheme_18_SyncCell<T>(T);
impl<T> std::ops::Deref for StubScheme_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubScheme_18_SyncCell<T> {}
unsafe impl<T> Send for StubScheme_18_SyncCell<T> {}

unsafe fn __static_init_StubScheme_18() -> StubScheme_18_SyncCell<RemapControlType> {
    StubScheme_18_SyncCell(unsafe {  RemapControlType { Color: 7 } 
    })
}

/// The static, initialised exactly once.
pub static StubScheme_18: std::sync::OnceLock<StubScheme_18_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubScheme_18_get() -> &'static RemapControlType {
    &StubScheme_18.get_or_init(|| unsafe { __static_init_StubScheme_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubScheme_18_get_mut() -> &'static mut RemapControlType {
    let cell = StubScheme_18.get_or_init(|| unsafe { __static_init_StubScheme_18() });
    &mut (*(cell as *const StubScheme_18_SyncCell<RemapControlType> as *mut StubScheme_18_SyncCell<RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubIOBuffer_19_SyncCell<T>(T);
impl<T> std::ops::Deref for StubIOBuffer_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubIOBuffer_19_SyncCell<T> {}
unsafe impl<T> Send for StubIOBuffer_19_SyncCell<T> {}

unsafe fn __static_init_StubIOBuffer_19() -> StubIOBuffer_19_SyncCell<[u8; 16384]> {
    StubIOBuffer_19_SyncCell(unsafe {  [0_u8; 16384] 
    })
}

/// The static, initialised exactly once.
pub static StubIOBuffer_19: std::sync::OnceLock<StubIOBuffer_19_SyncCell<[u8; 16384]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubIOBuffer_19_get() -> &'static [u8; 16384] {
    &StubIOBuffer_19.get_or_init(|| unsafe { __static_init_StubIOBuffer_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubIOBuffer_19_get_mut() -> &'static mut [u8; 16384] {
    let cell = StubIOBuffer_19.get_or_init(|| unsafe { __static_init_StubIOBuffer_19() });
    &mut (*(cell as *const StubIOBuffer_19_SyncCell<[u8; 16384]> as *mut StubIOBuffer_19_SyncCell<[u8; 16384]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubIOLen_20_SyncCell<T>(T);
impl<T> std::ops::Deref for StubIOLen_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubIOLen_20_SyncCell<T> {}
unsafe impl<T> Send for StubIOLen_20_SyncCell<T> {}

unsafe fn __static_init_StubIOLen_20() -> StubIOLen_20_SyncCell<i32> {
    StubIOLen_20_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static StubIOLen_20: std::sync::OnceLock<StubIOLen_20_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubIOLen_20_get() -> &'static i32 {
    &StubIOLen_20.get_or_init(|| unsafe { __static_init_StubIOLen_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubIOLen_20_get_mut() -> &'static mut i32 {
    let cell = StubIOLen_20.get_or_init(|| unsafe { __static_init_StubIOLen_20() });
    &mut (*(cell as *const StubIOLen_20_SyncCell<i32> as *mut StubIOLen_20_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubPipePutCount_21_SyncCell<T>(T);
impl<T> std::ops::Deref for StubPipePutCount_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubPipePutCount_21_SyncCell<T> {}
unsafe impl<T> Send for StubPipePutCount_21_SyncCell<T> {}

unsafe fn __static_init_StubPipePutCount_21() -> StubPipePutCount_21_SyncCell<i32> {
    StubPipePutCount_21_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static StubPipePutCount_21: std::sync::OnceLock<StubPipePutCount_21_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubPipePutCount_21_get() -> &'static i32 {
    &StubPipePutCount_21.get_or_init(|| unsafe { __static_init_StubPipePutCount_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubPipePutCount_21_get_mut() -> &'static mut i32 {
    let cell = StubPipePutCount_21.get_or_init(|| unsafe { __static_init_StubPipePutCount_21() });
    &mut (*(cell as *const StubPipePutCount_21_SyncCell<i32> as *mut StubPipePutCount_21_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubPipeLastLen_22_SyncCell<T>(T);
impl<T> std::ops::Deref for StubPipeLastLen_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubPipeLastLen_22_SyncCell<T> {}
unsafe impl<T> Send for StubPipeLastLen_22_SyncCell<T> {}

unsafe fn __static_init_StubPipeLastLen_22() -> StubPipeLastLen_22_SyncCell<i32> {
    StubPipeLastLen_22_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static StubPipeLastLen_22: std::sync::OnceLock<StubPipeLastLen_22_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubPipeLastLen_22_get() -> &'static i32 {
    &StubPipeLastLen_22.get_or_init(|| unsafe { __static_init_StubPipeLastLen_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubPipeLastLen_22_get_mut() -> &'static mut i32 {
    let cell = StubPipeLastLen_22.get_or_init(|| unsafe { __static_init_StubPipeLastLen_22() });
    &mut (*(cell as *const StubPipeLastLen_22_SyncCell<i32> as *mut StubPipeLastLen_22_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubStrawGetCount_23_SyncCell<T>(T);
impl<T> std::ops::Deref for StubStrawGetCount_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubStrawGetCount_23_SyncCell<T> {}
unsafe impl<T> Send for StubStrawGetCount_23_SyncCell<T> {}

unsafe fn __static_init_StubStrawGetCount_23() -> StubStrawGetCount_23_SyncCell<i32> {
    StubStrawGetCount_23_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static StubStrawGetCount_23: std::sync::OnceLock<StubStrawGetCount_23_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubStrawGetCount_23_get() -> &'static i32 {
    &StubStrawGetCount_23.get_or_init(|| unsafe { __static_init_StubStrawGetCount_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubStrawGetCount_23_get_mut() -> &'static mut i32 {
    let cell = StubStrawGetCount_23.get_or_init(|| unsafe { __static_init_StubStrawGetCount_23() });
    &mut (*(cell as *const StubStrawGetCount_23_SyncCell<i32> as *mut StubStrawGetCount_23_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubStrawLastLen_24_SyncCell<T>(T);
impl<T> std::ops::Deref for StubStrawLastLen_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubStrawLastLen_24_SyncCell<T> {}
unsafe impl<T> Send for StubStrawLastLen_24_SyncCell<T> {}

unsafe fn __static_init_StubStrawLastLen_24() -> StubStrawLastLen_24_SyncCell<i32> {
    StubStrawLastLen_24_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static StubStrawLastLen_24: std::sync::OnceLock<StubStrawLastLen_24_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubStrawLastLen_24_get() -> &'static i32 {
    &StubStrawLastLen_24.get_or_init(|| unsafe { __static_init_StubStrawLastLen_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubStrawLastLen_24_get_mut() -> &'static mut i32 {
    let cell = StubStrawLastLen_24.get_or_init(|| unsafe { __static_init_StubStrawLastLen_24() });
    &mut (*(cell as *const StubStrawLastLen_24_SyncCell<i32> as *mut StubStrawLastLen_24_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PipShapes_3_SyncCell<T>(T);
impl<T> std::ops::Deref for PipShapes_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PipShapes_3_SyncCell<T> {}
unsafe impl<T> Send for PipShapes_3_SyncCell<T> {}

unsafe fn __static_init_PipShapes_3() -> PipShapes_3_SyncCell<*const c_void> {
    PipShapes_3_SyncCell(unsafe {  (152109056_u64 as *const c_void) 
    })
}

/// The static, initialised exactly once.
pub static PipShapes_3: std::sync::OnceLock<PipShapes_3_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PipShapes_3_get() -> &'static *const c_void {
    &PipShapes_3.get_or_init(|| unsafe { __static_init_PipShapes_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PipShapes_3_get_mut() -> &'static mut *const c_void {
    let cell = PipShapes_3.get_or_init(|| unsafe { __static_init_PipShapes_3() });
    &mut (*(cell as *const PipShapes_3_SyncCell<*const c_void> as *mut PipShapes_3_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Factories_2_SyncCell<T>(T);
impl<T> std::ops::Deref for Factories_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Factories_2_SyncCell<T> {}
unsafe impl<T> Send for Factories_2_SyncCell<T> {}

unsafe fn __static_init_Factories_2() -> Factories_2_SyncCell<FactoryListClass> {
    Factories_2_SyncCell(unsafe {  <FactoryListClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Factories_2: std::sync::OnceLock<Factories_2_SyncCell<FactoryListClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Factories_2_get() -> &'static FactoryListClass {
    &Factories_2.get_or_init(|| unsafe { __static_init_Factories_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Factories_2_get_mut() -> &'static mut FactoryListClass {
    let cell = Factories_2.get_or_init(|| unsafe { __static_init_Factories_2() });
    &mut (*(cell as *const Factories_2_SyncCell<FactoryListClass> as *mut Factories_2_SyncCell<FactoryListClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OutList_4_SyncCell<T>(T);
impl<T> std::ops::Deref for OutList_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OutList_4_SyncCell<T> {}
unsafe impl<T> Send for OutList_4_SyncCell<T> {}

unsafe fn __static_init_OutList_4() -> OutList_4_SyncCell<EventListClass> {
    OutList_4_SyncCell(unsafe { 
        {
            let mut __v: EventListClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static OutList_4: std::sync::OnceLock<OutList_4_SyncCell<EventListClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OutList_4_get() -> &'static EventListClass {
    &OutList_4.get_or_init(|| unsafe { __static_init_OutList_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OutList_4_get_mut() -> &'static mut EventListClass {
    let cell = OutList_4.get_or_init(|| unsafe { __static_init_OutList_4() });
    &mut (*(cell as *const OutList_4_SyncCell<EventListClass> as *mut OutList_4_SyncCell<EventListClass>)).0
}
pub unsafe fn Speak_25(mut vox: VoxType) {
    (*SpeakLast_6_get_mut()) = (vox as i32);
    (*SpeakCount_5_get_mut()).postfix_inc();
}

impl Straw {
    pub unsafe fn Get(this: *mut Self, mut buf: *mut c_void, mut len: i32) -> i32 {
        let mut n: i32 = len;
        (*StubStrawGetCount_23_get_mut()).postfix_inc();
        (*StubStrawLastLen_24_get_mut()) = len;
        if ((n) > (*StubIOLen_20_get_mut())) {
            n = (*StubIOLen_20_get_mut());
        }
        if ((n) > (0)) && (!(buf).is_null()) {
            {
                let mut __tmp_0 = { (n as usize) };
                if __tmp_0 != 0 {
                    ::std::ptr::copy(
                        ((*StubIOBuffer_19_get_mut())
                            .as_mut_ptr() as *const c_void),
                        buf,
                        __tmp_0,
                    )
                }
                buf
            };
        }
        return (n);
    }
}
impl Pipe {
    pub unsafe fn Put(this: *mut Self, mut buf: *const c_void, mut len: i32) {
        let mut n: i32 = len;
        (*StubPipePutCount_21_get_mut()).postfix_inc();
        (*StubPipeLastLen_22_get_mut()) = len;
        if ((n) > (::std::mem::size_of::<[u8; 16384]>() as i32)) {
            n = (::std::mem::size_of::<[u8; 16384]>() as i32);
        }
        if ((n) > (0)) && (!(buf).is_null()) {
            {
                let mut __tmp_1 = { (n as usize) };
                if __tmp_1 != 0 {
                    ::std::ptr::copy(
                        buf,
                        ((*StubIOBuffer_19_get_mut())
                            .as_mut_ptr() as *mut c_void),
                        __tmp_1,
                    )
                }
                ((*StubIOBuffer_19_get_mut()).as_mut_ptr()
                    as *mut c_void)
            };
        }
        (*StubIOLen_20_get_mut()) = n;
    }
}
pub unsafe fn Read_Object_26(
    mut ptr: *mut c_void,
    mut class_size: i32,
    file: *mut FileClass,
    mut has_vtable: bool,
) -> bool {
    (*StubStrawGetCount_23_get_mut()).postfix_inc();
    (*StubStrawLastLen_24_get_mut()) = class_size;
    let mut n: i32 = class_size;
    if ((n) > (*StubIOLen_20_get_mut())) {
        n = (*StubIOLen_20_get_mut());
    }
    if ((n) > (0)) && (!(ptr).is_null()) {
        {
            let mut __tmp_2 = { (n as usize) };
            if __tmp_2 != 0 {
                ::std::ptr::copy(
                    ((*StubIOBuffer_19_get_mut()).as_mut_ptr()
                        as *const c_void),
                    ptr,
                    __tmp_2,
                )
            }
            ptr
        };
    }
    return ((n) == (class_size));
}
pub unsafe fn Write_Object_27(
    mut ptr: *mut c_void,
    mut class_size: i32,
    file: *mut FileClass,
) -> bool {
    (*StubPipePutCount_21_get_mut()).postfix_inc();
    (*StubPipeLastLen_22_get_mut()) = class_size;
    let mut n: i32 = class_size;
    if ((n) > (::std::mem::size_of::<[u8; 16384]>() as i32)) {
        n = (::std::mem::size_of::<[u8; 16384]>() as i32);
    }
    if ((n) > (0)) && (!(ptr).is_null()) {
        {
            let mut __tmp_3 = { (ptr).cast_const() };
            let mut __tmp_4 = { (n as usize) };
            if __tmp_4 != 0 {
                ::std::ptr::copy(
                    __tmp_3,
                    ((*StubIOBuffer_19_get_mut()).as_mut_ptr()
                        as *mut c_void),
                    __tmp_4,
                )
            }
            ((*StubIOBuffer_19_get_mut()).as_mut_ptr()
                as *mut c_void)
        };
    }
    (*StubIOLen_20_get_mut()) = n;
    return (true);
}

impl FactoryListClass {
    pub unsafe fn Raw_Ptr(this: *mut Self, mut id: i32) -> *mut FactoryClass {
        if ((id) < (0)) || ((id) >= (64)) {
            return std::ptr::null_mut();
        }
        return (&mut (*FactoryPool_16_get_mut())[(id) as usize]
            as *mut FactoryClass);
    }
}
impl TechnoTypeClass {
    pub unsafe fn Who_Can_Build_Me(
        this: *const Self,
        mut a: bool,
        mut b: bool,
        mut house: HousesType,
    ) -> *mut c_void {
        if ((*StubTechCanBuild_10_get_mut()) != 0) {
            return ((&raw mut (*StubTech_8_get_mut())
                as *mut TechnoTypeClass) as *mut c_void);
        }
        return std::ptr::null_mut();
    }
}
pub unsafe fn Fetch_Techno_Type_28(mut type_: RTTIType, mut id: i32) -> *const TechnoTypeClass {
    if ((*StubTechPresent_9_get_mut()) != 0) {
        return (&raw mut (*StubTech_8_get_mut())
            as *mut TechnoTypeClass)
            .cast_const();
    }
    return std::ptr::null();
}
impl HouseClass {
pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        let mut idx: i32 = (house as i32);
        if ((idx) < (0)) || ((idx) >= (16)) {
            return std::ptr::null_mut();
        }
        if !((*init_31_get_mut())[(idx) as usize] != 0) {
            (*types_30_get_mut())[(idx) as usize].House =
                house;
            (*houses_29_get_mut())[(idx) as usize].Class =
                (&mut (*types_30_get_mut())[(idx) as usize]
                    as *mut HouseTypeStub);
            (*init_31_get_mut())[(idx) as usize] = 1;
        }
        return (&mut (*houses_29_get_mut())[(idx) as usize]
            as *mut HouseClass);
    }
pub unsafe fn Remap_Table(this: *mut Self, mut a: bool, mut remap: i32) -> *mut c_void {
        return ((((65536) + (remap)) as u64) as *mut c_void);
    }
pub unsafe fn Fetch_Factory(this: *mut Self, mut type_: RTTIType) -> *mut FactoryClass {
        if ((*StubFactoryPresent_12_get_mut()) != 0) {
            return (&raw mut (*StubFactory_11_get_mut())
                as *mut FactoryClass);
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Is_Hack_Prevented(this: *mut Self, mut type_: RTTIType, mut id: i32) -> bool {
        return ((*StubHackPrevented_13_get_mut()) != (0));
    }
pub unsafe fn Manual_Place(
        this: *mut Self,
        mut builder: *mut BuildingClass,
        mut pending: *mut BuildingClass,
    ) {
        (*ManualPlaceCount_7_get_mut()).postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct houses_29_SyncCell<T>(T);
impl<T> std::ops::Deref for houses_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for houses_29_SyncCell<T> {}
unsafe impl<T> Send for houses_29_SyncCell<T> {}

unsafe fn __static_init_houses_29() -> houses_29_SyncCell<[HouseClass; 16]> {
    houses_29_SyncCell(unsafe { 
    std::array::from_fn::<_, 16, _>(|_| {
        let mut __v: HouseClass = std::mem::zeroed();
        
        __v
    })

    })
}

/// The static, initialised exactly once.
pub static houses_29: std::sync::OnceLock<houses_29_SyncCell<[HouseClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn houses_29_get() -> &'static [HouseClass; 16] {
    &houses_29.get_or_init(|| unsafe { __static_init_houses_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn houses_29_get_mut() -> &'static mut [HouseClass; 16] {
    let cell = houses_29.get_or_init(|| unsafe { __static_init_houses_29() });
    &mut (*(cell as *const houses_29_SyncCell<[HouseClass; 16]> as *mut houses_29_SyncCell<[HouseClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct types_30_SyncCell<T>(T);
impl<T> std::ops::Deref for types_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for types_30_SyncCell<T> {}
unsafe impl<T> Send for types_30_SyncCell<T> {}

unsafe fn __static_init_types_30() -> types_30_SyncCell<[HouseTypeStub; 16]> {
    types_30_SyncCell(unsafe {  [<HouseTypeStub>::default(); 16] 
    })
}

/// The static, initialised exactly once.
pub static types_30: std::sync::OnceLock<types_30_SyncCell<[HouseTypeStub; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn types_30_get() -> &'static [HouseTypeStub; 16] {
    &types_30.get_or_init(|| unsafe { __static_init_types_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn types_30_get_mut() -> &'static mut [HouseTypeStub; 16] {
    let cell = types_30.get_or_init(|| unsafe { __static_init_types_30() });
    &mut (*(cell as *const types_30_SyncCell<[HouseTypeStub; 16]> as *mut types_30_SyncCell<[HouseTypeStub; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct init_31_SyncCell<T>(T);
impl<T> std::ops::Deref for init_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for init_31_SyncCell<T> {}
unsafe impl<T> Send for init_31_SyncCell<T> {}

unsafe fn __static_init_init_31() -> init_31_SyncCell<[i32; 16]> {
    init_31_SyncCell(unsafe {  [0_i32; 16] 
    })
}

/// The static, initialised exactly once.
pub static init_31: std::sync::OnceLock<init_31_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn init_31_get() -> &'static [i32; 16] {
    &init_31.get_or_init(|| unsafe { __static_init_init_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn init_31_get_mut() -> &'static mut [i32; 16] {
    let cell = init_31.get_or_init(|| unsafe { __static_init_init_31() });
    &mut (*(cell as *const init_31_SyncCell<[i32; 16]> as *mut init_31_SyncCell<[i32; 16]>)).0
}

impl EventListClass {
    pub unsafe fn Add(this: *mut Self, ev: *const EventClass) {
        (*this).Last = (*ev);
        (*this).Count.postfix_inc();
    }
}
pub unsafe fn Get_Current_Context_Sidebar_32(
    mut player_ptr: *mut HouseClass,
) -> *mut SidebarGlyphxClass {
    return (*StubContext_17_get_mut());
}
pub unsafe fn Stub_Set_Tech_Present_33(mut present: i32) {
    (*StubTechPresent_9_get_mut()) = present;
}
pub unsafe fn Stub_Set_Tech_Can_Build_34(mut can: i32) {
    (*StubTechCanBuild_10_get_mut()) = can;
}
pub unsafe fn Stub_Set_Tech_Remap_35(mut remap: i32) {
    (*StubTech_8_get_mut()).Remap = remap;
}
pub unsafe fn Stub_Set_Tech_Cost_36(mut cost: i32) {
    (*StubTech_8_get_mut()).Cost = cost;
}
pub unsafe fn Stub_Set_Tech_Cameo_37(mut cameo: *const c_void) {
    (*StubTech_8_get_mut()).CameoData = cameo;
}
pub unsafe fn Stub_Set_Factory_Present_38(mut present: i32) {
    (*StubFactoryPresent_12_get_mut()) = present;
}
pub unsafe fn Stub_Set_Hack_Prevented_39(mut prevented: i32) {
    (*StubHackPrevented_13_get_mut()) = prevented;
}
pub unsafe fn Stub_Set_Builder_Present_40(mut present: i32) {
    (*StubBuilderPresent_15_get_mut()) = present;
}
pub unsafe fn Stub_Set_Context_Sidebar_41(mut sidebar: *mut SidebarGlyphxClass) {
    (*StubContext_17_get_mut()) = sidebar;
}
pub unsafe fn Stub_Reset_Recorders_42() {
    (*SpeakCount_5_get_mut()) = 0;
    (*SpeakLast_6_get_mut()) = -1_i32;
    (*ManualPlaceCount_7_get_mut()) = 0;
    (*StubFactoryPresent_12_get_mut()) = 0;
    (*StubHackPrevented_13_get_mut()) = 0;
    (*StubBuilderPresent_15_get_mut()) = 0;
    (*StubTechPresent_9_get_mut()) = 0;
    (*StubTechCanBuild_10_get_mut()) = 0;
    (*StubContext_17_get_mut()) = std::ptr::null_mut();
    (*StubIOLen_20_get_mut()) = 0;
    (*StubPipePutCount_21_get_mut()) = 0;
    (*StubPipeLastLen_22_get_mut()) = 0;
    (*StubStrawGetCount_23_get_mut()) = 0;
    (*StubStrawLastLen_24_get_mut()) = 0;
    (*OutList_4_get_mut()).Count = 0;
    (*OutList_4_get_mut()).Last = {
        let mut __v: EventClass = std::mem::zeroed();
        
        __v
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*FactoryPool_16_get_mut())[(i) as usize] = {
                    let mut __v: FactoryClass = std::mem::zeroed();
                    
                    __v
                };
            }
            i.postfix_inc();
        }
    }
    (*StubFactory_11_get_mut()) = {
        let mut __v: FactoryClass = std::mem::zeroed();
        
        __v
    };
}
pub unsafe fn Stub_Speak_Count_43() -> i32 {
    return (*SpeakCount_5_get_mut());
}
pub unsafe fn Stub_Speak_Last_44() -> i32 {
    return (*SpeakLast_6_get_mut());
}
pub unsafe fn Stub_Event_Count_45() -> i32 {
    return ((*OutList_4_get_mut()).Count);
}
pub unsafe fn Stub_Event_Last_Type_46() -> i32 {
    return ((*OutList_4_get_mut())
        .Last
        .Type);
}
pub unsafe fn Stub_Event_Last_ID_47() -> i32 {
    return ((*OutList_4_get_mut())
        .Last
        .ID);
}
pub unsafe fn Stub_Event_Last_Param_48() -> i32 {
    return ((*OutList_4_get_mut())
        .Last
        .Param);
}
pub unsafe fn Stub_Manual_Place_Count_49() -> i32 {
    return (*ManualPlaceCount_7_get_mut());
}
pub unsafe fn Stub_Pipe_Put_Count_50() -> i32 {
    return (*StubPipePutCount_21_get_mut());
}
pub unsafe fn Stub_Pipe_Last_Len_51() -> i32 {
    return (*StubPipeLastLen_22_get_mut());
}
pub unsafe fn Stub_Straw_Get_Count_52() -> i32 {
    return (*StubStrawGetCount_23_get_mut());
}
pub unsafe fn Stub_Straw_Last_Len_53() -> i32 {
    return (*StubStrawLastLen_24_get_mut());
}
impl SidebarGlyphxClass {
pub unsafe fn Init_Clear(this: *mut Self, mut player_ptr: *mut HouseClass) {
        (*this).SidebarPlayerPtr = player_ptr;
        (unsafe {
            let _parent: *mut SidebarGlyphxClass = this;
            SidebarGlyphxClass_StripClass::Set_Parent_Sidebar(
                &raw mut (*this).Column[(0) as usize],
                _parent,
            )
        });
        (unsafe {
            let _parent: *mut SidebarGlyphxClass = this;
            SidebarGlyphxClass_StripClass::Set_Parent_Sidebar(
                &raw mut (*this).Column[(1) as usize],
                _parent,
            )
        });
        (unsafe {
            SidebarGlyphxClass_StripClass::Init_Clear(&raw mut (*this).Column[(0) as usize])
        });
        (unsafe {
            SidebarGlyphxClass_StripClass::Init_Clear(&raw mut (*this).Column[(1) as usize])
        });
    }
pub unsafe fn Init_IO(this: *mut Self) {}
unsafe fn Which_Column(this: *mut Self, mut type_: RTTIType) -> i32 {
        if ((type_ as i32) == (RTTIType_RTTI_BUILDINGTYPE as i32))
            || ((type_ as i32) == (RTTIType_RTTI_BUILDING as i32))
        {
            return (0);
        }
        return (1);
    }
pub unsafe fn Factory_Link(
        this: *mut Self,
        mut factory: i32,
        mut type_: RTTIType,
        mut id: i32,
    ) -> bool {
        return (unsafe {
            let _type_: RTTIType = type_;
            SidebarGlyphxClass_StripClass::Factory_Link(
                &raw mut (*this).Column
                    [(unsafe { SidebarGlyphxClass::Which_Column(this, type_) }) as usize],
                factory,
                _type_,
                id,
            )
        });
    }
pub unsafe fn Add(
        this: *mut Self,
        mut type_: RTTIType,
        mut id: i32,
        mut via_capture: bool,
    ) -> bool {
        let mut column: i32 = 0_i32;
        if !(*Debug_Map_0_get_mut()) {
            column = (unsafe { SidebarGlyphxClass::Which_Column(this, type_) });
            if (unsafe {
                SidebarGlyphxClass_StripClass::Add(
                    &raw mut (*this).Column[(column) as usize],
                    type_,
                    id,
                    via_capture,
                )
            }) {
                return (true);
            }
            return (false);
        }
        return (false);
    }
pub unsafe fn AI(this: *mut Self, input: *mut KeyNumType, mut x: i32, mut y: i32) {
        if !(*Debug_Map_0_get_mut()) {
            (unsafe {
                SidebarGlyphxClass_StripClass::AI(
                    &raw mut (*this).Column[(0) as usize],
                    input,
                    x,
                    y,
                )
            });
            (unsafe {
                SidebarGlyphxClass_StripClass::AI(
                    &raw mut (*this).Column[(1) as usize],
                    input,
                    x,
                    y,
                )
            });
        }
    }
pub unsafe fn Recalc(this: *mut Self) {
        (unsafe { SidebarGlyphxClass_StripClass::Recalc(&raw mut (*this).Column[(0) as usize]) });
        (unsafe { SidebarGlyphxClass_StripClass::Recalc(&raw mut (*this).Column[(1) as usize]) });
    }
pub unsafe fn Abandon_Production(
        this: *mut Self,
        mut type_: RTTIType,
        mut factory: i32,
    ) -> bool {
        return (unsafe {
            SidebarGlyphxClass_StripClass::Abandon_Production(
                &raw mut (*this).Column
                    [(unsafe { SidebarGlyphxClass::Which_Column(this, type_) }) as usize],
                factory,
            )
        });
    }
pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).SidebarPlayerPtr).is_null() {
            ((*this).SidebarPlayerPtr) =
                ((*(*(*this).SidebarPlayerPtr).Class).House as *mut HouseClass);
        } else {
            ((*this).SidebarPlayerPtr) = (HousesType_HOUSE_NONE as *mut HouseClass);
        }
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        if (((*((&mut (*this).SidebarPlayerPtr as *mut *mut HouseClass) as *mut HousesType))
            as i32)
            == (HousesType_HOUSE_NONE as i32))
        {
            (*this).SidebarPlayerPtr = std::ptr::null_mut();
        } else {
            ((*this).SidebarPlayerPtr) = (unsafe {
                HouseClass::As_Pointer(
                    (*((&mut (*this).SidebarPlayerPtr as *mut *mut HouseClass) as *mut HousesType)),
                )
            });
        }
    }
pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut SidebarGlyphxClass =
                Box::leak(Box::new(std::mem::zeroed()));
            
            __p
        };
        let mut ok: bool = (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<SidebarGlyphxClass>() as i32);
            Read_Object_26(_ptr, _class_size, file, false)
        });
        (unsafe {
            let _parent: *mut SidebarGlyphxClass = this;
            SidebarGlyphxClass_StripClass::Set_Parent_Sidebar(
                &raw mut (*this).Column[(0) as usize],
                _parent,
            )
        });
        (unsafe {
            let _parent: *mut SidebarGlyphxClass = this;
            SidebarGlyphxClass_StripClass::Set_Parent_Sidebar(
                &raw mut (*this).Column[(1) as usize],
                _parent,
            )
        });
        return ok;
    }
pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut c_void = (this as *mut c_void);
            let _class_size: i32 = (::std::mem::size_of::<SidebarGlyphxClass>() as i32);
            Write_Object_27(_ptr, _class_size, file)
        });
    }
}

pub unsafe fn Sidebar_Glyphx_Init_Clear_54(mut player_ptr: *mut HouseClass) {
    let mut sidebar: *mut SidebarGlyphxClass =
        (unsafe { Get_Current_Context_Sidebar_32(player_ptr) });
    if !(sidebar).is_null() {
        (unsafe { SidebarGlyphxClass::Init_Clear(&raw mut (*sidebar), player_ptr) });
    }
}
pub unsafe fn Sidebar_Glyphx_Init_IO_55(mut player_ptr: *mut HouseClass) {
    let mut sidebar: *mut SidebarGlyphxClass =
        (unsafe { Get_Current_Context_Sidebar_32(player_ptr) });
    if !(sidebar).is_null() {
        (unsafe { SidebarGlyphxClass::Init_IO(&raw mut (*sidebar)) });
    }
}
pub unsafe fn Sidebar_Glyphx_Abandon_Production_56(
    mut type_: RTTIType,
    mut factory: i32,
    mut player_ptr: *mut HouseClass,
) -> bool {
    let mut sidebar: *mut SidebarGlyphxClass =
        (unsafe { Get_Current_Context_Sidebar_32(player_ptr) });
    if !(sidebar).is_null() {
        return (unsafe {
            SidebarGlyphxClass::Abandon_Production(&raw mut (*sidebar), type_, factory)
        });
    }
    return false;
}
pub unsafe fn Sidebar_Glyphx_Add_57(
    mut type_: RTTIType,
    mut id: i32,
    mut player_ptr: *mut HouseClass,
    mut via_capture: bool,
) -> bool {
    let mut sidebar: *mut SidebarGlyphxClass =
        (unsafe { Get_Current_Context_Sidebar_32(player_ptr) });
    if !(sidebar).is_null() {
        return (unsafe { SidebarGlyphxClass::Add(&raw mut (*sidebar), type_, id, via_capture) });
    }
    return false;
}
pub unsafe fn Sidebar_Glyphx_Recalc_58(mut player_ptr: *mut HouseClass) {
    let mut sidebar: *mut SidebarGlyphxClass =
        (unsafe { Get_Current_Context_Sidebar_32(player_ptr) });
    if !(sidebar).is_null() {
        (unsafe { SidebarGlyphxClass::Recalc(&raw mut (*sidebar)) });
    }
}
pub unsafe fn Sidebar_Glyphx_AI_59(mut player_ptr: *mut HouseClass, input: *mut KeyNumType) {
    let mut sidebar: *mut SidebarGlyphxClass =
        (unsafe { Get_Current_Context_Sidebar_32(player_ptr) });
    if !(sidebar).is_null() {
        (unsafe { SidebarGlyphxClass::AI(&raw mut (*sidebar), input, 0, 0) });
    }
}
pub unsafe fn Sidebar_Glyphx_Factory_Link_60(
    mut factory: i32,
    mut type_: RTTIType,
    mut id: i32,
    mut player_ptr: *mut HouseClass,
) -> bool {
    let mut sidebar: *mut SidebarGlyphxClass =
        (unsafe { Get_Current_Context_Sidebar_32(player_ptr) });
    if !(sidebar).is_null() {
        return (unsafe {
            SidebarGlyphxClass::Factory_Link(&raw mut (*sidebar), factory, type_, id)
        });
    }
    return false;
}
pub unsafe fn Sidebar_Glyphx_Save_61(
    file: *mut FileClass,
    mut sidebar: *mut SidebarGlyphxClass,
) -> bool {
    if !(sidebar).is_null() {
        return (unsafe { SidebarGlyphxClass::Save(&raw mut (*sidebar), file) });
    }
    return false;
}
pub unsafe fn Sidebar_Glyphx_Load_62(
    file: *mut FileClass,
    mut sidebar: *mut SidebarGlyphxClass,
) -> bool {
    if !(sidebar).is_null() {
        return (unsafe { SidebarGlyphxClass::Load(&raw mut (*sidebar), file) });
    }
    return false;
}
pub unsafe fn Sidebar_Glyphx_Code_Pointers_63(mut sidebar: *mut SidebarGlyphxClass) {
    if !(sidebar).is_null() {
        (unsafe { SidebarGlyphxClass::Code_Pointers(&raw mut (*sidebar)) });
    }
}
pub unsafe fn Sidebar_Glyphx_Decode_Pointers_64(mut sidebar: *mut SidebarGlyphxClass) {
    if !(sidebar).is_null() {
        (unsafe { SidebarGlyphxClass::Decode_Pointers(&raw mut (*sidebar)) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    *Debug_Map_0_get();
    *ScenarioInit_1_get();
    *SpeakCount_5_get();
    *SpeakLast_6_get();
    *ManualPlaceCount_7_get();
    *StubTech_8_get();
    *StubTechPresent_9_get();
    *StubTechCanBuild_10_get();
    *StubFactory_11_get();
    *StubFactoryPresent_12_get();
    *StubHackPrevented_13_get();
    *StubBuilder_14_get();
    *StubBuilderPresent_15_get();
    *FactoryPool_16_get();
    *StubContext_17_get();
    *StubScheme_18_get();
    *StubIOBuffer_19_get();
    *StubIOLen_20_get();
    *StubPipePutCount_21_get();
    *StubPipeLastLen_22_get();
    *StubStrawGetCount_23_get();
    *StubStrawLastLen_24_get();
    *PipShapes_3_get();
    *Factories_2_get();
    *OutList_4_get();
}
