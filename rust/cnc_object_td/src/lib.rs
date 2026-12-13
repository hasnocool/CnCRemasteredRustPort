//! `ObjectClass`/`ObjectTypeClass` -- `TIBERIANDAWN/OBJECT.CPP`, translated.
//!
//! The ObjectClass base: 538 own live lines. The type constructor and its
//! one-line queries, the object constructor (limbo, strength 255), the
//! coordinate defaults (`Target_Coord`/`Center_Coord`/`Render_Coord`/
//! `Docking_Coord`/`Sort_Y`/`Fire_Coord` all answer `Coord`), the mission
//! default (`MISSION_NONE`), selection (with the 2019 multiplayer masks),
//! limbo/unlimbo, detach sweeps, `Take_Damage`'s result ladder, `Mark`'s
//! threat bookkeeping, and `Render` over the map recorder.
//!
//! `OBJECT.CPP` includes `function.h`, the umbrella; measured, the live
//! lines reach the abstract bases, `TechnoClass`/`FootClass` casts,
//! `HouseClass`, `MonoClass`, and the whole foreign runtime recorders in
//! `cpp/extracted/object_td/objectstub.h` (`Map`, `Logic`, `CurrentObject`,
//! the eight object vectors, `Special`, `LogicPage`, `PlayerPtr`, the game
//! flags, `Modify_Damage`, `Target_Legal`, the shape loaders). The three
//! dispatch queries the bodies branch on (`Is_Techno`, `In_Which_Layer`,
//! `What_Am_I`) answer the `*Override` recorder fields here, standing in
//! for the derived-class overrides the shipped virtuals would dispatch to.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::{
    AbstractClass, AbstractTypeClass, ActionType, AircraftClass, AircraftVector, AnimClass,
    AnimVector, ArmorType, BuildingClass, BuildingVector, BulletClass, BulletVector, CellClass,
    Coord_Cell as generated_coord_cell, DirType, EventType, EventType_EVENT_NONE, FacingType,
    FacingType_FACING_NONE, FireDataType, FootClass, GameType, GraphicViewPortClass, HouseClass,
    HouseTypeClass, HouseVector, HousesType, HousesType_HOUSE_NONE, InfantryClass, InfantryVector,
    LayerType, LogicClass, MapClass, MarkType, MissionType, MonoClass, MoveType, ObjectClass,
    ObjectTypeClass, RTTIType, RTTIType_RTTI_INFANTRY, RadioMessageType, ResultType,
    SelectedObjectsType, SpecialClass, TeamClass, TeamVector, TechnoClass, TechnoTypeClass,
    TriggerClass, UnitClass, UnitVector, WarheadType, WindowNumberType,
};

/// `DEFINES.H:279`'s list terminator, pinned by the occupy/overlap lists.
pub const REFRESH_EOL: i16 = 32767;
/// `DEFINES.H:1652`'s no-target value.
pub const TARGET_NONE: u16 = 0;
/// `DEFINES.H:1960`'s path length.
pub const CONQUER_PATH_MAX: usize = 9;

/// Reset every recorder global to its shipped default on the Rust side.
pub fn world_reset() {
    unsafe { generated::object_td_world_reset() }
}

/// Set the player house pointer (`PlayerPtr`) the selection queries
/// dereference when no explicit player is passed.
pub fn set_player_ptr(player: *mut HouseClass) {
    unsafe { *generated::object_td_player_ptr_mut() = player }
}
/// The current player house pointer (`PlayerPtr`).
pub fn player_ptr() -> *mut HouseClass {
    unsafe { *generated::object_td_player_ptr_mut() }
}
/// Knob the `Modify_Damage` recorder return (`-1` keeps identity).
pub fn set_modify_damage_return(value: i32) {
    unsafe { generated::object_td_set_modify_damage(value) }
}
/// `Modify_Damage` recorder call count.
pub fn modify_damage_calls() -> i32 {
    unsafe { generated::object_td_modify_damage_calls() }
}

/// An object type (`ObjectTypeClass`, `TYPE.H:272`).
pub struct ObjectType {
    raw: ObjectTypeClass,
}

impl ObjectType {
    pub fn new(
        is_sentient: bool,
        is_flammable: bool,
        is_crushable: bool,
        is_stealthy: bool,
        is_selectable: bool,
        is_legal_target: bool,
        is_insignificant: bool,
        is_immune: bool,
        name: i32,
        ini: *const std::ffi::c_char,
        armor: ArmorType,
        strength: u16,
    ) -> Self {
        unsafe {
            let mut raw: ObjectTypeClass = std::mem::zeroed();
            ObjectTypeClass::construct(
                &raw mut raw,
                is_sentient,
                is_flammable,
                is_crushable,
                is_stealthy,
                is_selectable,
                is_legal_target,
                is_insignificant,
                is_immune,
                name,
                ini,
                armor,
                strength,
            );
            ObjectType { raw }
        }
    }
    pub fn max_pips(&self) -> i32 {
        unsafe { ObjectTypeClass::Max_Pips(&self.raw) }
    }
    pub fn dimensions(&self) -> (i32, i32) {
        unsafe {
            let (mut w, mut h) = (0, 0);
            ObjectTypeClass::Dimensions(&self.raw, &mut w, &mut h);
            (w, h)
        }
    }
    pub fn cost_of(&self) -> i32 {
        unsafe { ObjectTypeClass::Cost_Of(&self.raw) }
    }
    pub fn time_to_build(&self, house: HousesType) -> i32 {
        unsafe { ObjectTypeClass::Time_To_Build(&self.raw, house) }
    }
    pub fn who_can_build_me(&self) -> *mut BuildingClass {
        unsafe { ObjectTypeClass::Who_Can_Build_Me(&self.raw, false, false, HousesType_HOUSE_NONE) }
    }
    pub fn get_cameo_data(&self) -> *const std::ffi::c_void {
        unsafe { ObjectTypeClass::Get_Cameo_Data(&self.raw) }
    }
    pub fn get_image_data(&self) -> *const std::ffi::c_void {
        unsafe { ObjectTypeClass::Get_Image_Data(&self.raw) }
    }
    pub fn get_radar_data(&self) -> *const std::ffi::c_void {
        unsafe { ObjectTypeClass::Get_Radar_Data(&self.raw) }
    }
    pub fn occupy_list(&self) -> *const i16 {
        unsafe { ObjectTypeClass::Occupy_List(&self.raw, false) }
    }
    pub fn overlap_list(&self) -> *const i16 {
        unsafe { ObjectTypeClass::Overlap_List(&self.raw) }
    }
    pub fn name(&self) -> i32 {
        self.raw.Name
    }
    pub fn ini_name(&self) -> [i8; 9] {
        self.raw.IniName
    }
    pub fn armor(&self) -> ArmorType {
        self.raw.Armor
    }
    pub fn max_strength(&self) -> u16 {
        self.raw.MaxStrength
    }
    pub fn is_sentient(&self) -> u32 {
        self.raw.get_IsSentient()
    }
    pub fn is_flammable(&self) -> u32 {
        self.raw.get_IsFlammable()
    }
    pub fn is_crushable(&self) -> u32 {
        self.raw.get_IsCrushable()
    }
    pub fn is_stealthy(&self) -> u32 {
        self.raw.get_IsStealthy()
    }
    pub fn is_selectable(&self) -> u32 {
        self.raw.get_IsSelectable()
    }
    pub fn is_legal_target(&self) -> u32 {
        self.raw.get_IsLegalTarget()
    }
    pub fn is_insignificant(&self) -> u32 {
        self.raw.get_IsInsignificant()
    }
    pub fn is_immune(&self) -> u32 {
        self.raw.get_IsImmune()
    }
    pub fn set_is_selectable(&mut self, v: bool) {
        self.raw.set_IsSelectable(v as u32);
    }
    pub fn set_is_immune(&mut self, v: bool) {
        self.raw.set_IsImmune(v as u32);
    }
    pub fn set_is_sentient(&mut self, v: bool) {
        self.raw.set_IsSentient(v as u32);
    }
    pub fn set_max_strength(&mut self, v: u16) {
        self.raw.MaxStrength = v;
    }
    pub fn set_armor(&mut self, v: ArmorType) {
        self.raw.Armor = v;
    }
}

impl Default for ObjectType {
    fn default() -> Self {
        ObjectType::new(
            false,
            false,
            false,
            false,
            true,
            true,
            false,
            false,
            0,
            "".as_ptr() as *const std::ffi::c_char,
            0,
            0,
        )
    }
}

/// A techno type recorder (`TechnoTypeClass`, narrowed to `IsLeader`).
pub struct TechnoType {
    raw: TechnoTypeClass,
}

impl TechnoType {
    pub fn new(is_leader: bool) -> Self {
        unsafe {
            let mut raw: TechnoTypeClass = std::mem::zeroed();
            ObjectTypeClass::construct(
                &raw mut *(&raw mut raw as *mut ObjectTypeClass),
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                0,
                "".as_ptr() as *const std::ffi::c_char,
                0,
                0,
            );
            raw.set_IsLeader(is_leader as u32);
            TechnoType { raw }
        }
    }
    pub fn is_leader(&self) -> u32 {
        self.raw.get_IsLeader()
    }
    pub fn set_is_leader(&mut self, v: bool) {
        self.raw.set_IsLeader(v as u32);
    }
    pub fn set_is_selectable(&mut self, v: bool) {
        self.raw.set_IsSelectable(v as u32);
    }
    pub fn set_is_immune(&mut self, v: bool) {
        self.raw.set_IsImmune(v as u32);
    }
    pub fn set_is_sentient(&mut self, v: bool) {
        self.raw.set_IsSentient(v as u32);
    }
    pub fn set_max_strength(&mut self, v: u16) {
        self.raw.MaxStrength = v;
    }
    pub fn set_armor(&mut self, v: ArmorType) {
        self.raw.Armor = v;
    }
}

/// A house (`HouseClass`, narrowed to the `Class->House` walk).
pub struct GameHouse {
    raw: HouseClass,
    ty: HouseTypeClass,
}

impl GameHouse {
    pub fn new(house: HousesType) -> Self {
        GameHouse {
            raw: HouseClass {
                Class: std::ptr::null(),
                DetachCalls: 0,
                DetachTarget: 0,
                DetachAll: 0,
            },
            ty: HouseTypeClass { House: house },
        }
    }
    pub fn ptr(&mut self) -> *mut HouseClass {
        &raw mut self.raw
    }
    /// Point `Class` at the owned `HouseTypeClass` (call after the
    /// value reaches its final address).
    pub fn link_class(&mut self) {
        self.raw.Class = &raw const self.ty;
    }
    pub fn house(&self) -> HousesType {
        self.ty.House
    }
    pub fn detach_calls(&self) -> i32 {
        self.raw.DetachCalls
    }
    pub fn detach_target(&self) -> u16 {
        self.raw.DetachTarget
    }
    pub fn detach_all(&self) -> i32 {
        self.raw.DetachAll
    }
}

/// A trigger recorder.
pub struct GameTrigger {
    raw: TriggerClass,
}

impl GameTrigger {
    pub fn new() -> Self {
        GameTrigger {
            raw: TriggerClass {
                SpringCalls: 0,
                LastEvent: EventType_EVENT_NONE,
                LastObject: std::ptr::null_mut(),
            },
        }
    }
    pub fn spring_calls(&self) -> i32 {
        self.raw.SpringCalls
    }
    pub fn last_event(&self) -> EventType {
        self.raw.LastEvent
    }
}

/// A mono recorder.
pub struct GameMono {
    raw: MonoClass,
}

impl GameMono {
    pub fn new() -> Self {
        GameMono { raw: MonoClass {} }
    }
    pub fn ptr(&mut self) -> *mut MonoClass {
        &raw mut self.raw
    }
}

/// A viewport recorder (`LogicPage`).
pub struct GameViewport {
    raw: GraphicViewPortClass,
}

impl GameViewport {
    pub fn new() -> Self {
        GameViewport {
            raw: GraphicViewPortClass {
                DrawLineCalls: 0,
                LastX1: 0,
                LastY1: 0,
                LastX2: 0,
                LastY2: 0,
                LastColor: 0,
            },
        }
    }
    pub fn draw_line_calls(&self) -> i32 {
        self.raw.DrawLineCalls
    }
    pub fn last(&self) -> (i32, i32, i32, i32, i32) {
        (
            self.raw.LastX1,
            self.raw.LastY1,
            self.raw.LastX2,
            self.raw.LastY2,
            self.raw.LastColor,
        )
    }
}

/// A plain object (`ObjectClass` over the recorder closure).
pub struct GameObject {
    raw: ObjectClass,
}

impl GameObject {
    pub fn new() -> Self {
        GameObject {
            raw: ObjectClass::default(),
        }
    }
    pub fn raw(&self) -> *const ObjectClass {
        &self.raw
    }
    pub fn raw_mut(&mut self) -> *mut ObjectClass {
        &raw mut self.raw
    }

    pub fn coord(&self) -> u32 {
        self.raw.Coord
    }
    pub fn set_coord(&mut self, v: u32) {
        self.raw.Coord = v;
    }
    pub fn strength(&self) -> i16 {
        self.raw.Strength
    }
    pub fn set_strength(&mut self, v: i16) {
        self.raw.Strength = v;
    }
    pub fn is_down(&self) -> u32 {
        self.raw.get_IsDown()
    }
    pub fn set_is_down(&mut self, v: bool) {
        self.raw.set_IsDown(v as u32);
    }
    pub fn is_to_damage(&self) -> u32 {
        self.raw.get_IsToDamage()
    }
    pub fn set_is_to_damage(&mut self, v: bool) {
        self.raw.set_IsToDamage(v as u32);
    }
    pub fn is_to_display(&self) -> u32 {
        self.raw.get_IsToDisplay()
    }
    pub fn set_is_to_display(&mut self, v: bool) {
        self.raw.set_IsToDisplay(v as u32);
    }
    pub fn is_in_limbo(&self) -> u32 {
        self.raw.get_IsInLimbo()
    }
    pub fn set_is_in_limbo(&mut self, v: bool) {
        self.raw.set_IsInLimbo(v as u32);
    }
    pub fn is_selected(&self) -> u32 {
        self.raw.get_IsSelected()
    }
    pub fn set_is_selected(&mut self, v: bool) {
        self.raw.set_IsSelected(v as u32);
    }
    pub fn is_selected_mask(&self) -> u16 {
        self.raw.IsSelectedMask
    }
    pub fn set_is_selected_mask(&mut self, v: u16) {
        self.raw.IsSelectedMask = v;
    }
    pub fn is_anim_attached(&self) -> u32 {
        self.raw.get_IsAnimAttached()
    }
    pub fn set_is_anim_attached(&mut self, v: bool) {
        self.raw.set_IsAnimAttached(v as u32);
    }
    pub fn is_active(&self) -> u32 {
        self.raw.get_IsActive()
    }
    pub fn set_is_active(&mut self, v: bool) {
        self.raw.set_IsActive(v as u32);
    }
    pub fn owner_house(&self) -> HousesType {
        self.raw.OwnerHouse
    }
    pub fn set_owner_house(&mut self, v: HousesType) {
        self.raw.OwnerHouse = v;
    }
    pub fn set_can_enter(&mut self, v: MoveType) {
        self.raw.CanEnterResult = v;
    }
    pub fn set_class_of(&mut self, ty: *const ObjectTypeClass) {
        self.raw.ClassOf = ty;
    }
    pub fn set_trigger(&mut self, t: *mut TriggerClass) {
        self.raw.Trigger = t;
    }
    pub fn set_techno_override(&mut self, v: bool) {
        self.raw.TechnoOverride = v as i32;
    }
    pub fn set_layer_override(&mut self, v: i32) {
        self.raw.LayerOverride = v;
    }
    pub fn set_rtti_override(&mut self, v: i32) {
        self.raw.RTTIOverride = v;
    }

    pub fn what_am_i(&self) -> RTTIType {
        unsafe { self.raw.What_Am_I() }
    }
    pub fn what_action_object(&self) -> ActionType {
        unsafe { ObjectClass::What_Action_7(&self.raw, std::ptr::null_mut()) }
    }
    pub fn what_action_cell(&self, cell: i16) -> ActionType {
        unsafe { ObjectClass::What_Action_8(&self.raw, cell) }
    }
    pub fn in_which_layer(&self) -> LayerType {
        unsafe { self.raw.In_Which_Layer() }
    }
    pub fn is_infantry(&self) -> bool {
        unsafe { ObjectClass::Is_Infantry(&self.raw) }
    }
    pub fn is_techno(&self) -> bool {
        unsafe { self.raw.Is_Techno() }
    }
    pub fn get_ownable(&self) -> u8 {
        unsafe { ObjectClass::Get_Ownable(&self.raw) }
    }
    pub fn can_repair(&self) -> bool {
        unsafe { ObjectClass::Can_Repair(&self.raw) }
    }
    pub fn can_demolish(&self) -> bool {
        unsafe { ObjectClass::Can_Demolish(&self.raw) }
    }
    pub fn can_demolish_unit(&self) -> bool {
        unsafe { ObjectClass::Can_Demolish_Unit(&self.raw) }
    }
    pub fn can_capture(&self) -> bool {
        unsafe { ObjectClass::Can_Capture(&self.raw) }
    }
    pub fn can_player_fire(&self) -> bool {
        unsafe { ObjectClass::Can_Player_Fire(&self.raw) }
    }
    pub fn can_player_move(&self) -> bool {
        unsafe { ObjectClass::Can_Player_Move(&self.raw) }
    }
    pub fn target_coord(&self) -> u32 {
        unsafe { ObjectClass::Target_Coord(&self.raw) }
    }
    pub fn center_coord(&self) -> u32 {
        unsafe { ObjectClass::Center_Coord(&self.raw) }
    }
    pub fn render_coord(&self) -> u32 {
        unsafe { ObjectClass::Render_Coord(&self.raw) }
    }
    pub fn docking_coord(&self) -> u32 {
        unsafe { ObjectClass::Docking_Coord(&self.raw) }
    }
    pub fn sort_y(&self) -> u32 {
        unsafe { ObjectClass::Sort_Y(&self.raw) }
    }
    pub fn fire_data(&self, which: i32) -> FireDataType {
        unsafe { ObjectClass::Fire_Data(&self.raw, which) }
    }
    pub fn fire_coord(&self, which: i32) -> u32 {
        unsafe { ObjectClass::Fire_Coord(&self.raw, which) }
    }
    pub fn health_ratio(&self) -> u32 {
        unsafe { ObjectClass::Health_Ratio(&self.raw) }
    }
    pub fn full_name(&self) -> i32 {
        unsafe { ObjectClass::Full_Name(&self.raw) }
    }
    pub fn value(&self) -> i32 {
        unsafe { ObjectClass::Value(&self.raw) }
    }
    pub fn get_mission(&self) -> MissionType {
        unsafe { ObjectClass::Get_Mission(&self.raw) }
    }
    pub fn weapon_range(&self, which: i32) -> i32 {
        unsafe { ObjectClass::Weapon_Range(&self.raw, which) }
    }
    pub fn in_range(&self, coord: u32, dist: i32) -> bool {
        unsafe { ObjectClass::In_Range(&self.raw, coord, dist) }
    }
    pub fn as_target(&self) -> u16 {
        unsafe { ObjectClass::As_Target(&self.raw) }
    }
    pub fn catch_fire(&mut self) -> bool {
        unsafe { ObjectClass::Catch_Fire(&raw mut self.raw) }
    }
    pub fn exit_object(&mut self) -> i32 {
        unsafe { ObjectClass::Exit_Object(&raw mut self.raw, std::ptr::null_mut()) }
    }
    pub fn occupy_list(&self) -> *const i16 {
        unsafe { ObjectClass::Occupy_List(&self.raw, false) }
    }
    pub fn overlap_list(&self) -> *const i16 {
        unsafe { ObjectClass::Overlap_List(&self.raw) }
    }
    pub fn who_can_build_me(&self) -> *mut BuildingClass {
        unsafe { ObjectClass::Who_Can_Build_Me(&self.raw, false, false) }
    }

    pub fn limbo(&mut self) -> bool {
        unsafe { ObjectClass::Limbo(&raw mut self.raw) }
    }
    pub fn unlimbo(&mut self, coord: u32, dir: DirType) -> bool {
        unsafe { ObjectClass::Unlimbo(&raw mut self.raw, coord, dir) }
    }
    pub fn mark(&mut self, mark: MarkType) -> bool {
        unsafe { ObjectClass::Mark(&raw mut self.raw, mark) }
    }
    pub fn mark_for_redraw(&mut self) {
        unsafe { ObjectClass::Mark_For_Redraw(&raw mut self.raw) }
    }
    pub fn move_obj(&mut self, facing: FacingType) {
        unsafe { ObjectClass::Move(&raw mut self.raw, facing) }
    }
    pub fn select(&mut self, allow_mixed: bool) -> bool {
        unsafe { ObjectClass::Select(&raw mut self.raw, allow_mixed) }
    }
    pub fn unselect(&mut self) {
        unsafe { ObjectClass::Unselect(&raw mut self.raw) }
    }
    pub fn unselect_all_players(&mut self) {
        unsafe { ObjectClass::Unselect_All_Players(&raw mut self.raw) }
    }
    pub fn unselect_all_except_owner(&mut self) {
        unsafe { ObjectClass::Unselect_All_Players_Except_Owner(&raw mut self.raw) }
    }
    pub fn is_selected_by_player(&self, player: *mut HouseClass) -> bool {
        unsafe { ObjectClass::Is_Selected_By_Player(&self.raw, player) }
    }
    pub fn set_selected_by_player(&mut self, player: *mut HouseClass) {
        unsafe { ObjectClass::Set_Selected_By_Player(&raw mut self.raw, player) }
    }
    pub fn set_unselected_by_player(&mut self, player: *mut HouseClass) {
        unsafe { ObjectClass::Set_Unselected_By_Player(&raw mut self.raw, player) }
    }
    pub fn revealed(&mut self, house: *mut HouseClass) -> bool {
        unsafe { ObjectClass::Revealed(&raw mut self.raw, house) }
    }
    pub fn detach_all(&mut self, all: bool) {
        unsafe { ObjectClass::Detach_All(&raw mut self.raw, all) }
    }
    pub fn receive_message(
        &mut self,
        message: RadioMessageType,
        param: *mut i64,
    ) -> RadioMessageType {
        unsafe {
            ObjectClass::Receive_Message(
                &raw mut self.raw,
                std::ptr::null_mut(),
                message,
                param as *mut i32,
            )
        }
    }
    pub fn take_damage(
        &mut self,
        damage: *mut i32,
        distance: i32,
        warhead: WarheadType,
        source: *mut TechnoClass,
    ) -> ResultType {
        unsafe { ObjectClass::Take_Damage(&raw mut self.raw, damage, distance, warhead, source) }
    }
    pub fn render(&mut self, forced: bool) -> bool {
        unsafe { ObjectClass::Render(&raw mut self.raw, forced) }
    }
    pub fn debug_dump(&self, mono: *mut MonoClass) {
        unsafe { ObjectClass::Debug_Dump(&self.raw, mono) }
    }
    pub fn repair(&mut self, v: i32) {
        unsafe { ObjectClass::Repair(&raw mut self.raw, v) }
    }
    pub fn sell_back(&mut self, v: i32) {
        unsafe { ObjectClass::Sell_Back(&raw mut self.raw, v) }
    }
    pub fn fire_out(&mut self) {
        unsafe { ObjectClass::Fire_Out(&raw mut self.raw) }
    }
    pub fn hidden(&mut self) {
        unsafe { ObjectClass::Hidden(&raw mut self.raw) }
    }
    pub fn look(&mut self, v: bool) {
        unsafe { ObjectClass::Look(&raw mut self.raw, v) }
    }
    pub fn do_shimmer(&mut self) {
        unsafe { ObjectClass::Do_Shimmer(&raw mut self.raw) }
    }
    pub fn scatter(&mut self, c: u32, a: bool, b: bool) {
        unsafe { ObjectClass::Scatter(&raw mut self.raw, c, a, b) }
    }
    pub fn active_click_with_cell(&mut self, a: ActionType, cell: i16) {
        unsafe { ObjectClass::Active_Click_With_45(&raw mut self.raw, a, cell) }
    }
    pub fn clicked_as_target(&mut self, house: HousesType, v: i32) {
        unsafe { ObjectClass::Clicked_As_Target(&raw mut self.raw, house, v) }
    }
}

impl Default for GameObject {
    fn default() -> Self {
        GameObject::new()
    }
}

/// A techno recorder object (the `(TechnoClass *)this` casts).
pub struct GameTechno {
    raw: TechnoClass,
}

impl GameTechno {
    pub fn new() -> Self {
        unsafe {
            let mut raw: TechnoClass = std::mem::zeroed();
            ObjectClass::construct(&raw mut *(&raw mut raw as *mut ObjectClass));
            raw.TechnoOverride = 1;
            GameTechno { raw }
        }
    }
    pub fn object(&mut self) -> *mut ObjectClass {
        &raw mut self.raw as *mut ObjectClass
    }
    pub fn set_is_loaner(&mut self, v: bool) {
        self.raw.set_IsALoaner(v as u32);
    }
    pub fn set_risk(&mut self, v: i32) {
        self.raw.RiskValue = v;
    }
    pub fn set_owner(&mut self, v: HousesType) {
        self.raw.TechnoOwnerHouse = v;
    }
    pub fn set_strength(&mut self, v: i16) {
        self.raw.Strength = v;
    }
    pub fn set_coord(&mut self, v: u32) {
        self.raw.Coord = v;
    }
    pub fn set_class_of(&mut self, ty: *const ObjectTypeClass) {
        self.raw.ClassOf = ty;
    }
    pub fn set_is_down(&mut self, v: bool) {
        self.raw.set_IsDown(v as u32);
    }
    pub fn set_is_active(&mut self, v: bool) {
        self.raw.set_IsActive(v as u32);
    }
    pub fn set_is_in_limbo(&mut self, v: bool) {
        self.raw.set_IsInLimbo(v as u32);
    }
    pub fn set_is_to_display(&mut self, v: bool) {
        self.raw.set_IsToDisplay(v as u32);
    }
    pub fn mark(&mut self, mark: MarkType) -> bool {
        unsafe { ObjectClass::Mark(self.object(), mark) }
    }
    pub fn select(&mut self, allow_mixed: bool) -> bool {
        unsafe { ObjectClass::Select(self.object(), allow_mixed) }
    }
    pub fn risk(&self) -> i32 {
        self.raw.RiskValue
    }
}

/// A foot recorder object (the `(FootClass *)this` path cast in `Render`).
pub struct GameFoot {
    raw: FootClass,
}

impl GameFoot {
    pub fn new() -> Self {
        unsafe {
            let mut raw: FootClass = std::mem::zeroed();
            ObjectClass::construct(&raw mut *(&raw mut raw as *mut ObjectClass));
            raw.RTTIOverride = RTTIType_RTTI_INFANTRY as i32;
            for p in raw.Path.iter_mut() {
                *p = FacingType_FACING_NONE;
            }
            GameFoot { raw }
        }
    }
    pub fn object(&mut self) -> *mut ObjectClass {
        &raw mut self.raw as *mut ObjectClass
    }
    pub fn set_head(&mut self, v: u32) {
        self.raw.HeadToCoord = v;
    }
    pub fn set_path(&mut self, idx: usize, v: FacingType) {
        if idx < CONQUER_PATH_MAX {
            self.raw.Path[idx] = v;
        }
    }
    pub fn set_coord(&mut self, v: u32) {
        self.raw.Coord = v;
    }
    pub fn set_class_of(&mut self, ty: *const ObjectTypeClass) {
        self.raw.ClassOf = ty;
    }
    pub fn set_is_down(&mut self, v: bool) {
        self.raw.set_IsDown(v as u32);
    }
    pub fn set_is_to_display(&mut self, v: bool) {
        self.raw.set_IsToDisplay(v as u32);
    }
    pub fn set_is_selected_mask(&mut self, v: u16) {
        self.raw.IsSelectedMask = v;
    }
    pub fn set_is_in_limbo(&mut self, v: bool) {
        self.raw.set_IsInLimbo(v as u32);
    }
    pub fn render(&mut self, forced: bool) -> bool {
        unsafe { ObjectClass::Render(self.object(), forced) }
    }
}

// ---------------------------------------------------------------------------
// C ABI for the differential harness (`cpp/harness/object_td_diff.cpp`).
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_world_reset() {
    world_reset();
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_player_new(house: i32) -> *mut GameHouse {
    let boxed = Box::into_raw(Box::new(GameHouse::new(house as HousesType)));
    (*boxed).link_class();
    boxed
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_player_destroy(player: *mut GameHouse) {
    drop(Box::from_raw(player));
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_set_player(player: *mut GameHouse) {
    set_player_ptr((*player).ptr());
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_set_modify_damage(value: i32) {
    set_modify_damage_return(value);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_modify_damage_calls() -> i32 {
    modify_damage_calls()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_type_new(
    sentient: i32,
    flammable: i32,
    crushable: i32,
    stealthy: i32,
    selectable: i32,
    legal: i32,
    insignificant: i32,
    immune: i32,
    name: i32,
    ini: *const std::ffi::c_char,
    armor: i32,
    strength: i32,
) -> *mut ObjectType {
    Box::into_raw(Box::new(ObjectType::new(
        sentient != 0,
        flammable != 0,
        crushable != 0,
        stealthy != 0,
        selectable != 0,
        legal != 0,
        insignificant != 0,
        immune != 0,
        name,
        ini,
        armor as ArmorType,
        strength as u16,
    )))
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_type_destroy(ty: *mut ObjectType) {
    drop(Box::from_raw(ty));
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_type_name(ty: *const ObjectType) -> i32 {
    (*ty).name()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_type_ini_name(
    ty: *const ObjectType,
    out: *mut std::ffi::c_char,
) {
    let bytes = (*ty).ini_name();
    for i in 0..9 {
        *out.add(i) = bytes[i];
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_type_armor(ty: *const ObjectType) -> i32 {
    (*ty).armor() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_type_max_strength(ty: *const ObjectType) -> i32 {
    (*ty).max_strength() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_type_flags(ty: *const ObjectType) -> i32 {
    let mut flags: i32 = 0;
    if (*ty).is_sentient() != 0 {
        flags += 1;
    }
    if (*ty).is_flammable() != 0 {
        flags += 2;
    }
    if (*ty).is_crushable() != 0 {
        flags += 4;
    }
    if (*ty).is_stealthy() != 0 {
        flags += 8;
    }
    if (*ty).is_selectable() != 0 {
        flags += 16;
    }
    if (*ty).is_legal_target() != 0 {
        flags += 32;
    }
    if (*ty).is_insignificant() != 0 {
        flags += 64;
    }
    if (*ty).is_immune() != 0 {
        flags += 128;
    }
    flags
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_type_max_pips(ty: *const ObjectType) -> i32 {
    (*ty).max_pips()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_type_dimensions(
    ty: *const ObjectType,
    w: *mut i32,
    h: *mut i32,
) {
    let dims = (*ty).dimensions();
    *w = dims.0;
    *h = dims.1;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_type_cost(ty: *const ObjectType) -> i32 {
    (*ty).cost_of()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_type_time_to_build(
    ty: *const ObjectType,
    house: i32,
) -> i32 {
    (*ty).time_to_build(house as HousesType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_type_who_null(ty: *const ObjectType) -> i32 {
    if (*ty).who_can_build_me().is_null() {
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_type_cameo_null(ty: *const ObjectType) -> i32 {
    if (*ty).get_cameo_data().is_null() {
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_type_image_null(ty: *const ObjectType) -> i32 {
    if (*ty).get_image_data().is_null() {
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_type_occupy(ty: *const ObjectType, idx: i32) -> i32 {
    *(*ty).occupy_list().add(idx as usize) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_type_overlap(ty: *const ObjectType, idx: i32) -> i32 {
    *(*ty).overlap_list().add(idx as usize) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_object_new() -> *mut GameObject {
    Box::into_raw(Box::new(GameObject::new()))
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_object_destroy(obj: *mut GameObject) {
    drop(Box::from_raw(obj));
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_set_class_of(obj: *mut GameObject, ty: *mut ObjectType) {
    (*obj).set_class_of(&raw const (*ty).raw);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_coord(obj: *const GameObject) -> u32 {
    (*obj).coord()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_set_coord(obj: *mut GameObject, value: u32) {
    (*obj).set_coord(value);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_strength(obj: *const GameObject) -> i32 {
    (*obj).strength() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_set_strength(obj: *mut GameObject, value: i32) {
    (*obj).set_strength(value as i16);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_is_in_limbo(obj: *const GameObject) -> i32 {
    (*obj).is_in_limbo() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_is_down(obj: *const GameObject) -> i32 {
    (*obj).is_down() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_is_to_display(obj: *const GameObject) -> i32 {
    (*obj).is_to_display() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_set_is_active(obj: *mut GameObject, value: i32) {
    (*obj).set_is_active(value != 0);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_set_is_down(obj: *mut GameObject, value: i32) {
    (*obj).set_is_down(value != 0);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_set_can_enter(obj: *mut GameObject, value: i32) {
    (*obj).set_can_enter(value as MoveType);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_owner_house(obj: *const GameObject) -> i32 {
    (*obj).owner_house() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_target_coord(obj: *const GameObject) -> u32 {
    (*obj).target_coord()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_center_coord(obj: *const GameObject) -> u32 {
    (*obj).center_coord()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_render_coord(obj: *const GameObject) -> u32 {
    (*obj).render_coord()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_docking_coord(obj: *const GameObject) -> u32 {
    (*obj).docking_coord()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_sort_y(obj: *const GameObject) -> u32 {
    (*obj).sort_y()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_fire_coord(obj: *const GameObject, which: i32) -> u32 {
    (*obj).fire_coord(which)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_fire_distance(
    obj: *const GameObject,
    which: i32,
) -> i32 {
    (*obj).fire_data(which).Distance
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_get_mission(obj: *const GameObject) -> i32 {
    (*obj).get_mission() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_what_am_i(obj: *const GameObject) -> i32 {
    (*obj).what_am_i() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_is_techno(obj: *const GameObject) -> i32 {
    if (*obj).is_techno() {
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_in_which_layer(obj: *const GameObject) -> i32 {
    (*obj).in_which_layer() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_full_name(obj: *const GameObject) -> i32 {
    (*obj).full_name()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_health_ratio(obj: *const GameObject) -> u32 {
    (*obj).health_ratio()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_as_target(obj: *const GameObject) -> i32 {
    (*obj).as_target() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_weapon_range(obj: *const GameObject, which: i32) -> i32 {
    (*obj).weapon_range(which)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_set_techno_override(obj: *mut GameObject, value: i32) {
    (*obj).set_techno_override(value != 0);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_set_layer_override(obj: *mut GameObject, value: i32) {
    (*obj).set_layer_override(value);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_set_rtti_override(obj: *mut GameObject, value: i32) {
    (*obj).set_rtti_override(value);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_take_damage(
    obj: *mut GameObject,
    damage: *mut i32,
    distance: i32,
    warhead: i32,
    source: *mut GameTechno,
) -> i32 {
    let source_ptr: *mut TechnoClass = if source.is_null() {
        std::ptr::null_mut()
    } else {
        (*source).object() as *mut TechnoClass
    };
    (*obj).take_damage(damage, distance, warhead as WarheadType, source_ptr) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_limbo(obj: *mut GameObject) -> i32 {
    if (*obj).limbo() {
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_unlimbo(
    obj: *mut GameObject,
    coord: u32,
    dir: i32,
) -> i32 {
    if (*obj).unlimbo(coord, dir as DirType) {
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_debug_dump(obj: *mut GameObject, mono: *mut GameMono) {
    (*obj).debug_dump((*mono).ptr());
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_trigger_new() -> *mut GameTrigger {
    Box::into_raw(Box::new(GameTrigger::new()))
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_trigger_destroy(trigger: *mut GameTrigger) {
    drop(Box::from_raw(trigger));
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_obj_set_trigger(
    obj: *mut GameObject,
    trigger: *mut GameTrigger,
) {
    let trigger_ptr: *mut TriggerClass = if trigger.is_null() {
        std::ptr::null_mut()
    } else {
        &raw mut (*trigger).raw
    };
    (*obj).set_trigger(trigger_ptr);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_trigger_spring_calls(trigger: *const GameTrigger) -> i32 {
    (*trigger).spring_calls()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_trigger_last_event(trigger: *const GameTrigger) -> i32 {
    (*trigger).last_event() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_techno_new() -> *mut GameTechno {
    Box::into_raw(Box::new(GameTechno::new()))
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_techno_destroy(techno: *mut GameTechno) {
    drop(Box::from_raw(techno));
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_techno_set_risk(techno: *mut GameTechno, value: i32) {
    (*techno).set_risk(value);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_techno_risk(techno: *const GameTechno) -> i32 {
    (*techno).risk()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_techno_is_techno(techno: *mut GameTechno) -> i32 {
    if (*(*techno).object()).Is_Techno() {
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_mono_new() -> *mut GameMono {
    Box::into_raw(Box::new(GameMono::new()))
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_mono_destroy(mono: *mut GameMono) {
    drop(Box::from_raw(mono));
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_mono_text_calls() -> i32 {
    generated::object_td_mono_text_calls()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_mono_last_text_x() -> i32 {
    generated::object_td_mono_last_text_x()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_mono_last_text_y() -> i32 {
    generated::object_td_mono_last_text_y()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_mono_cursor_x() -> i32 {
    generated::object_td_mono_cursor_x()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_mono_cursor_y() -> i32 {
    generated::object_td_mono_cursor_y()
}
fn copy_cstr(src: *const std::ffi::c_char, out: *mut std::ffi::c_char, cap: i32) {
    if cap == 0 || out.is_null() || src.is_null() {
        return;
    }
    let limit = cap as usize;
    let mut i: usize = 0;
    while !i.ge(&(limit - 1)) {
        let byte = unsafe { *src.add(i) };
        unsafe {
            *out.add(i) = byte;
        }
        if byte == 0 {
            return;
        }
        i += 1;
    }
    unsafe {
        *out.add(limit - 1) = 0;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_mono_last_text(out: *mut std::ffi::c_char, cap: i32) {
    copy_cstr(generated::object_td_mono_last_text(), out, cap);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_mono_printf_buf(out: *mut std::ffi::c_char, cap: i32) {
    copy_cstr(generated::object_td_mono_printf_buf(), out, cap);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_foot_new() -> *mut GameFoot {
    Box::into_raw(Box::new(GameFoot::new()))
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_foot_destroy(foot: *mut GameFoot) {
    drop(Box::from_raw(foot));
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_td_foot_what_am_i(foot: *mut GameFoot) -> i32 {
    (*(*foot).object()).What_Am_I() as i32
}
