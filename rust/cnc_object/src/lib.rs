//! `ObjectClass` + `ObjectTypeClass` -- `REDALERT/OBJECT.CPP`, translated.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;
use std::ffi::c_void;
use std::os::raw::c_char;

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
    pub type KeyNumType = i32;
    use crate::fx::*;
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

// ---------------------------------------------------------------------------
// Foreign collaborators: same recorders as `objectstub.cpp`.
// ---------------------------------------------------------------------------

impl fixed {
    pub unsafe fn construct_4(this: *mut Self, numerator: i32, denominator: i32) {
        if denominator == 0 {
            *Self::Data_Raw_mut(this) = 0;
        } else {
            *Self::Data_Raw_mut(this) =
                (((numerator as i64) * 65536) / (denominator as i64)) as u32;
        }
    }
    pub unsafe fn Data_Raw(this: *const Self) -> u32 {
        unsafe { std::mem::transmute::<*const Self, *const u32>(this).read() }
    }
    pub unsafe fn Data_Raw_mut(this: *mut Self) -> *mut u32 {
        unsafe { std::mem::transmute::<*mut Self, *mut u32>(this) }
    }
}
impl PartialEq for fixed {
    fn eq(&self, other: &Self) -> bool {
        unsafe { Self::Data_Raw(self) == Self::Data_Raw(other) }
    }
}
impl PartialOrd for fixed {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Eq for fixed {}
impl Ord for fixed {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { Self::Data_Raw(self).cmp(&Self::Data_Raw(other)) }
    }
}

pub static mut ObjectTestClassOf: *const ObjectTypeClass = std::ptr::null();
pub static mut ObjectTestInst: std::cell::LazyCell<ObjectTypeClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut ObjectTestDrawItCount: i32 = 0;

impl ObjectClass {
    pub unsafe fn Class_Of(this: *const Self) -> *const ObjectTypeClass {
        let _ = this;
        let fixture = unsafe { ObjectTestClassOf };
        if !fixture.is_null() {
            fixture
        } else {
            unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTestInst) }
        }
    }
    pub unsafe fn Draw_It(_this: *const Self, _x: i32, _y: i32, _w: WindowNumberType) {
        unsafe {
            ObjectTestDrawItCount += 1;
        }
    }
}

impl AbstractClass {
    pub unsafe fn Debug_Dump(this: *const Self, mono: *mut MonoClass) {
        MonoClass::Set_Cursor(mono, 11, 5);
        MonoClass::Printf(
            mono,
            c"%08X".as_ptr(),
            Box::new([(AbstractClass::As_Target(this) as i32).into()]),
        );
        MonoClass::Set_Cursor(mono, 20, 1);
        MonoClass::Printf(
            mono,
            c"%08X".as_ptr(),
            Box::new([((*this).Coord as i32).into()]),
        );
        MonoClass::Set_Cursor(mono, 29, 1);
        MonoClass::Printf(mono, c"%3d".as_ptr(), Box::new([((*this).Height).into()]));
    }
}

impl AbstractTypeClass {
    pub unsafe fn Coord_Fixup(_this: *const Self, coord: u32) -> u32 {
        coord
    }
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        (*this).FullName
    }
    pub unsafe fn Get_Ownable(_this: *const Self) -> i32 {
        let m: i64 = (1 << HousesType_HOUSE_ENGLAND as i32)
            | (1 << HousesType_HOUSE_SPAIN as i32)
            | (1 << HousesType_HOUSE_GREECE as i32)
            | (1 << HousesType_HOUSE_USSR as i32)
            | (1 << HousesType_HOUSE_UKRAINE as i32)
            | (1 << HousesType_HOUSE_GERMANY as i32)
            | (1 << HousesType_HOUSE_FRANCE as i32)
            | (1 << HousesType_HOUSE_TURKEY as i32)
            | (1 << HousesType_HOUSE_GOOD as i32)
            | (1 << HousesType_HOUSE_BAD as i32)
            | (1 << HousesType_HOUSE_NEUTRAL as i32)
            | (1 << HousesType_HOUSE_JP as i32)
            | (1 << HousesType_HOUSE_MULTI1 as i32)
            | (1 << HousesType_HOUSE_MULTI2 as i32)
            | (1 << HousesType_HOUSE_MULTI3 as i32)
            | (1 << HousesType_HOUSE_MULTI4 as i32)
            | (1 << HousesType_HOUSE_MULTI5 as i32)
            | (1 << HousesType_HOUSE_MULTI6 as i32)
            | (1 << HousesType_HOUSE_MULTI7 as i32)
            | (1 << HousesType_HOUSE_MULTI8 as i32);
        m as i32
    }
}

impl TechnoClass {
    pub unsafe fn Owner(this: *const Self) -> HousesType {
        let house = (*this).House.Ptr;
        if house.is_null() || (*house).Class.is_null() {
            HousesType_HOUSE_NONE
        } else {
            (*(*house).Class).House
        }
    }
    pub unsafe fn Risk(_this: *const Self) -> i32 {
        0
    }
}

impl AnimClass {
    pub unsafe fn construct_1(this: *mut Self, _type: AnimType, coord: u32) {
        (*this).Object = std::ptr::null_mut();
        (*this).Coord = coord;
        (*this).RTTI = RTTIType_RTTI_ANIM;
    }
    pub unsafe fn Attach_To(this: *mut Self, object: *mut ObjectClass) {
        (*this).Object = object;
    }
}

impl MapClass {
    pub unsafe fn Remove(_this: *mut Self, _o: *mut ObjectClass, _l: LayerType) {}
    pub unsafe fn Submit(_this: *mut Self, _o: *mut ObjectClass, _l: LayerType) {}
    pub unsafe fn Place_Down(_this: *mut Self, _c: i16, _o: *mut ObjectClass) {}
    pub unsafe fn Pick_Up(_this: *mut Self, _c: i16, _o: *mut ObjectClass) {}
    pub unsafe fn Detach(_this: *mut Self, _o: *mut ObjectClass) {}
    pub unsafe fn Overlap_Up(_this: *mut Self, _c: i16, _o: *mut ObjectClass) {}
    pub unsafe fn Overlap_Down(_this: *mut Self, _c: i16, _o: *mut ObjectClass) {}
    pub unsafe fn Coord_To_Pixel(_this: *const Self, coord: u32, x: *mut i32, y: *mut i32) -> bool {
        *x = ((coord >> 16) & 0xFFFF) as i32;
        *y = (coord & 0xFFFF) as i32;
        true
    }
    pub unsafe fn Flag_To_Redraw(_this: *mut Self, _redraw: bool) {}
}
impl RadarClass {
    pub unsafe fn Flag_To_Redraw(_this: *mut Self, _redraw: bool) {}
}
impl CellClass {
    pub unsafe fn Adjust_Threat(_this: *mut Self, _house: HousesType, _threat: i32) {}
}
impl HouseClass {
    pub unsafe fn As_Pointer(_house: HousesType) -> *mut HouseClass {
        unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_86) }
    }
    pub unsafe fn Can_Build(
        _this: *const Self,
        _t: *const ObjectTypeClass,
        _h: HousesType,
    ) -> bool {
        false
    }
}
impl MonoClass {
    pub unsafe fn Printf(
        this: *mut Self,
        _fmt: *const c_char,
        _args: Box<[crate::libcshim::CrtArg]>,
    ) {
        (*this).PrintCount += 1;
    }
    pub unsafe fn Set_Cursor(this: *mut Self, x: i32, y: i32) {
        (*this).CursorX = x;
        (*this).CursorY = y;
    }
    pub unsafe fn Text_Print(this: *mut Self, _text: *const c_char, x: i32, y: i32) {
        (*this).CursorX = x;
        (*this).CursorY = y;
        (*this).PrintCount += 1;
    }
    pub unsafe fn Fill_Attrib(this: *mut Self, _x: i32, _y: i32, _w: i32, _h: i32, a: i32) {
        (*this).FillCount += 1;
        (*this).LastAttrib = a;
    }
}
impl MFCD {
    pub unsafe fn Retrieve(_name: *const c_char) -> *const c_void {
        std::ptr::null()
    }
}

impl TriggerClass {
    pub unsafe fn Spring_3(
        _this: *mut Self,
        _event: TEventType,
        _object: *mut ObjectClass,
    ) -> bool {
        false
    }
}

// Free functions (fx)
pub unsafe fn Shorten_Attached_Anims_155(_o: *mut ObjectClass) {}
pub unsafe fn Adjacent_Cell_156(coord: u32, _f: FacingType) -> u32 {
    coord
}
pub unsafe fn Unselect_All_157() {}
pub unsafe fn Text_String_158(_s: i32) -> i32 {
    0
}
pub unsafe fn Is_Target_Trigger_159(target: u16) -> bool {
    ((target >> 12) as u8) == KindType_KIND_TRIGGER
}
pub unsafe fn Detach_This_From_All_160(_t: u16, _a: bool) {}
pub unsafe fn Modify_Damage_161(damage: i32, warhead: WarheadType, _a: ArmorType, _d: i32) -> i32 {
    if damage == 0 || warhead == WarheadType_WARHEAD_NONE {
        0
    } else {
        damage
    }
}
pub unsafe fn As_Object_162(_t: u16) -> *mut ObjectClass {
    std::ptr::null_mut()
}
pub unsafe fn Load_Alloc_Data_165(_f: *mut RawFileClass) -> *const c_void {
    std::ptr::null()
}
pub mod fx {
    pub use super::{
        Adjacent_Cell_156, As_Object_162, Detach_This_From_All_160, Is_Target_Trigger_159,
        Load_Alloc_Data_165, Modify_Damage_161, Shorten_Attached_Anims_155, Text_String_158,
        Unselect_All_157,
    };
}

// ---------------------------------------------------------------------------
// Typed wrapper + C ABI for harness/parity.
// ---------------------------------------------------------------------------
pub struct Object {
    pub raw: ObjectClass,
}
impl Object {
    pub fn new(rtti: RTTIType, id: i32) -> Self {
        let mut raw: ObjectClass = unsafe { std::mem::zeroed() };
        unsafe { ObjectClass::construct_2(&mut raw, rtti, id) };
        Object { raw }
    }
}
pub struct ObjectType {
    pub raw: ObjectTypeClass,
}
impl ObjectType {
    pub fn new(rtti: RTTIType, id: i32) -> Self {
        let mut raw: ObjectTypeClass = unsafe { std::mem::zeroed() };
        unsafe {
            ObjectTypeClass::construct_2(
                &mut raw,
                rtti,
                id,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                0,
                c"TEST".as_ptr(),
            )
        };
        ObjectType { raw }
    }
}

#[no_mangle]
pub extern "C" fn cnc_object_new(rtti: i32, id: i32) -> *mut Object {
    Box::into_raw(Box::new(Object::new(rtti as RTTIType, id)))
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_destroy(p: *mut Object) {
    drop(Box::from_raw(p));
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_get_strength(p: *const Object) -> i16 {
    (*p).raw.Strength
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_strength(p: *mut Object, v: i16) {
    (*p).raw.Strength = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_get_is_in_limbo(p: *const Object) -> u32 {
    (*p).raw.get_IsInLimbo()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_is_in_limbo(p: *mut Object, v: u32) {
    (*p).raw.set_IsInLimbo(v);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_get_is_down(p: *const Object) -> u32 {
    (*p).raw.get_IsDown()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_is_down(p: *mut Object, v: u32) {
    (*p).raw.set_IsDown(v);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_get_coord(p: *const Object) -> u32 {
    (*p).raw.Coord
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_coord(p: *mut Object, v: u32) {
    (*p).raw.Coord = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_get_height(p: *const Object) -> i32 {
    (*p).raw.Height
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_height(p: *mut Object, v: i32) {
    (*p).raw.Height = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_get_riser(p: *const Object) -> i32 {
    (*p).raw.Riser
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_riser(p: *mut Object, v: i32) {
    (*p).raw.Riser = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_get_is_falling(p: *const Object) -> u32 {
    (*p).raw.get_IsFalling()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_is_falling(p: *mut Object, v: u32) {
    (*p).raw.set_IsFalling(v);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_get_is_selected(p: *const Object) -> u32 {
    (*p).raw.get_IsSelected()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_get_is_selected_mask(p: *const Object) -> u32 {
    (*p).raw.IsSelectedMask
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_is_selected_mask(p: *mut Object, v: u32) {
    (*p).raw.IsSelectedMask = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_get_rtti(p: *const Object) -> i32 {
    (*p).raw.RTTI as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_rtti(p: *mut Object, v: i32) {
    (*p).raw.RTTI = v as RTTIType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_get_id(p: *const Object) -> i32 {
    (*p).raw.ID
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_get_is_active(p: *const Object) -> u32 {
    (*p).raw.get_IsActive()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_is_active(p: *mut Object, v: u32) {
    (*p).raw.set_IsActive(v);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_get_is_to_display(p: *const Object) -> u32 {
    (*p).raw.get_IsToDisplay()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_get_is_anim_attached(p: *const Object) -> u32 {
    (*p).raw.get_IsAnimAttached()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_is_anim_attached(p: *mut Object, v: u32) {
    (*p).raw.set_IsAnimAttached(v);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_type_new(rtti: i32, id: i32) -> *mut ObjectType {
    Box::into_raw(Box::new(ObjectType::new(rtti as RTTIType, id)))
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_type_destroy(p: *mut ObjectType) {
    drop(Box::from_raw(p));
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_attach_type(_p: *mut Object, t: *const ObjectType) {
    unsafe {
        ObjectTestClassOf = &(*t).raw;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_type_max_strength(p: *mut ObjectType, v: u16) {
    (*p).raw.MaxStrength = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_type_is_selectable(p: *mut ObjectType, v: u32) {
    (*p).raw.set_IsSelectable(v);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_type_is_footprint(p: *mut ObjectType, v: u32) {
    (*p).raw.set_IsFootprint(v);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_type_is_sentient(p: *mut ObjectType, v: u32) {
    (*p).raw.set_IsSentient(v);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_type_is_immune(p: *mut ObjectType, v: u32) {
    (*p).raw.set_IsImmune(v);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_type_armor(p: *mut ObjectType, v: i32) {
    (*p).raw.Armor = v as ArmorType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_type_is_leader(_p: *mut ObjectType, v: u32) {
    let _ = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_type_max_pips(p: *const ObjectType) -> i32 {
    ObjectTypeClass::Max_Pips(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_type_cost_of(p: *const ObjectType) -> i32 {
    ObjectTypeClass::Cost_Of(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_type_time_to_build(p: *const ObjectType) -> i32 {
    ObjectTypeClass::Time_To_Build(&raw const (*p).raw, 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_type_cameo_data(p: *const ObjectType) -> *const c_void {
    ObjectTypeClass::Get_Cameo_Data(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_type_occupy_at(p: *const ObjectType, idx: i32) -> i32 {
    let l = ObjectTypeClass::Occupy_List(&raw const (*p).raw, false);
    unsafe { *l.offset(idx as isize) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_type_overlap_at(p: *const ObjectType, idx: i32) -> i32 {
    let l = ObjectTypeClass::Overlap_List(&raw const (*p).raw);
    unsafe { *l.offset(idx as isize) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_type_dimensions(
    p: *const ObjectType,
    w: *mut i32,
    h: *mut i32,
) {
    ObjectTypeClass::Dimensions(&raw const (*p).raw, w, h)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_type_one_time(p: *const ObjectType) {
    let _ = p;
    ObjectTypeClass::One_Time()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_ai(p: *mut Object) {
    ObjectClass::AI(&raw mut (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_what_action_obj(p: *const Object) -> i32 {
    ObjectClass::What_Action_9(&raw const (*p).raw, std::ptr::null()) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_what_action_cell(p: *const Object, cell: i16) -> i32 {
    ObjectClass::What_Action_10(&raw const (*p).raw, cell) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_in_which_layer(p: *const Object) -> i32 {
    ObjectClass::In_Which_Layer(&raw const (*p).raw) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_get_ownable(p: *const Object) -> i32 {
    ObjectClass::Get_Ownable(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_can_repair(p: *const Object) -> bool {
    ObjectClass::Can_Repair(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_can_demolish(p: *const Object) -> bool {
    ObjectClass::Can_Demolish(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_can_demolish_unit(p: *const Object) -> bool {
    ObjectClass::Can_Demolish_Unit(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_can_capture(p: *const Object) -> bool {
    ObjectClass::Can_Capture(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_can_player_fire(p: *const Object) -> bool {
    ObjectClass::Can_Player_Fire(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_can_player_move(p: *const Object) -> bool {
    ObjectClass::Can_Player_Move(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_target_coord(p: *const Object) -> u32 {
    ObjectClass::Target_Coord(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_center_coord(p: *const Object) -> u32 {
    ObjectClass::Center_Coord(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_render_coord(p: *const Object) -> u32 {
    ObjectClass::Render_Coord(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_docking_coord(p: *const Object) -> u32 {
    ObjectClass::Docking_Coord(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_sort_y(p: *const Object) -> u32 {
    ObjectClass::Sort_Y(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_exit_coord(p: *const Object) -> u32 {
    ObjectClass::Exit_Coord(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_fire_coord(p: *const Object, which: i32) -> u32 {
    ObjectClass::Fire_Coord(&raw const (*p).raw, which)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_value(p: *const Object) -> i32 {
    ObjectClass::Value(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_get_mission(p: *const Object) -> i32 {
    ObjectClass::Get_Mission(&raw const (*p).raw) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_weapon_range(p: *const Object, which: i32) -> i32 {
    ObjectClass::Weapon_Range(&raw const (*p).raw, which)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_in_range(p: *const Object, coord: u32, dist: i32) -> bool {
    ObjectClass::In_Range(&raw const (*p).raw, coord, dist)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_catch_fire(p: *mut Object) -> bool {
    ObjectClass::Catch_Fire(&raw mut (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_health_ratio_raw(p: *const Object) -> u32 {
    let mut f: fixed = std::mem::zeroed();
    ObjectClass::Health_Ratio(&raw const (*p).raw, &mut f);
    fixed::Data_Raw(&f)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_full_name(p: *const Object) -> i32 {
    ObjectClass::Full_Name(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_name_ptr(p: *const Object) -> *const c_char {
    ObjectClass::Name(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_image_data(p: *const Object) -> *const c_void {
    ObjectClass::Get_Image_Data(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_occupy_at(p: *const Object, placement: bool, idx: i32) -> i32 {
    let l = ObjectClass::Occupy_List(&raw const (*p).raw, placement);
    unsafe { *l.offset(idx as isize) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_overlap_at(p: *const Object, idx: i32) -> i32 {
    let l = ObjectClass::Overlap_List(&raw const (*p).raw, false);
    unsafe { *l.offset(idx as isize) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_take_damage(
    p: *mut Object,
    damage: *mut i32,
    distance: i32,
    warhead: i32,
    source: *mut c_void,
    forced: bool,
) -> i32 {
    ObjectClass::Take_Damage(
        &raw mut (*p).raw,
        damage,
        distance,
        warhead as WarheadType,
        source as *mut TechnoClass,
        forced,
    ) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_mark(p: *mut Object, mark: i32) -> bool {
    ObjectClass::Mark(&raw mut (*p).raw, mark as MarkType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_limbo(p: *mut Object) -> bool {
    ObjectClass::Limbo(&raw mut (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_unlimbo(p: *mut Object, coord: u32, dir: i32) -> bool {
    ObjectClass::Unlimbo(&raw mut (*p).raw, coord, dir as DirType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_detach_all(p: *mut Object, all: bool) {
    ObjectClass::Detach_All(&raw mut (*p).raw, all)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_detach(p: *mut Object, target: u16, all: bool) {
    ObjectClass::Detach(&raw mut (*p).raw, target, all)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_receive_message(
    p: *mut Object,
    msg: i32,
    param: *mut i64,
) -> i32 {
    ObjectClass::Receive_Message(
        &raw mut (*p).raw,
        std::ptr::null_mut(),
        msg as RadioMessageType,
        param as *mut i32,
    ) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_render(p: *mut Object, forced: bool) -> bool {
    ObjectClass::Render(&raw const (*p).raw, forced)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_select(p: *mut Object, allow_mixed: bool) -> bool {
    ObjectClass::Select(&raw mut (*p).raw, allow_mixed)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_unselect(p: *mut Object) {
    ObjectClass::Unselect(&raw mut (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_unselect_all_players(p: *mut Object) {
    ObjectClass::Unselect_All_Players(&raw mut (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_unselect_all_except_owner(p: *mut Object) {
    ObjectClass::Unselect_All_Players_Except_Owner(&raw mut (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_init(_p: *mut Object) {
    ObjectClass::Init()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_revealed(p: *mut Object, house: *mut c_void) -> bool {
    ObjectClass::Revealed(&raw mut (*p).raw, house as *mut HouseClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_paradrop(p: *mut Object, coord: u32) -> bool {
    ObjectClass::Paradrop(&raw mut (*p).raw, coord)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_move(p: *mut Object, facing: i32) {
    ObjectClass::Move(&raw mut (*p).raw, facing as FacingType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_selected(p: *mut Object, player: *mut c_void) {
    ObjectClass::Set_Selected_By_Player(&raw mut (*p).raw, player as *mut HouseClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_unselected(p: *mut Object, player: *mut c_void) {
    ObjectClass::Set_Unselected_By_Player(&raw mut (*p).raw, player as *mut HouseClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_is_selected_by(p: *const Object, player: *mut c_void) -> bool {
    ObjectClass::Is_Selected_By_Player(&raw const (*p).raw, player as *mut HouseClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_attach_trigger(p: *mut Object, t: *mut c_void) -> bool {
    ObjectClass::Attach_Trigger(&raw mut (*p).raw, t as *mut TriggerClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_get_trigger_attach_count(t: *const c_void) -> i32 {
    (*(t as *const TriggerClass)).AttachCount
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_make_trigger() -> *mut c_void {
    Box::into_raw(Box::new(unsafe { std::mem::zeroed::<TriggerClass>() })) as *mut c_void
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_make_house(house: i32, is_player_control: u32) -> *mut c_void {
    let ht = Box::leak(Box::new(unsafe { std::mem::zeroed::<HouseTypeClass>() }));
    (*ht).House = house as HousesType;
    let hc = Box::leak(Box::new(unsafe { std::mem::zeroed::<HouseClass>() }));
    (*hc).Class = ht;
    (*hc).set_IsPlayerControl(is_player_control);
    hc as *mut HouseClass as *mut c_void
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_player_house(house: i32) {
    let h = cnc_object_make_house(house, 1);
    *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_86) = h as *mut HouseClass;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_game_active(v: bool) {
    *std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_81) = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_debug_map(v: bool) {
    *std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_50) = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_debug_unshroud(v: bool) {
    *std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_49) = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_scenario_init(v: i32) {
    *std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_88) = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_set_rule_gravity(v: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_89)).Gravity = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_current_count() -> i32 {
    SelectedObjectsClass::Count(
        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_80)),
    )
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_logic_count() -> i32 {
    LogicTrackerClass::Count(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_120)))
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_mono_new() -> *mut MonoClass {
    Box::into_raw(Box::new(unsafe { std::mem::zeroed::<MonoClass>() }))
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_mono_destroy(p: *mut MonoClass) {
    drop(Box::from_raw(p));
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_mono_fill_count(p: *const MonoClass) -> i32 {
    (*p).FillCount
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_mono_print_count(p: *const MonoClass) -> i32 {
    (*p).PrintCount
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_mono_cursor_x(p: *const MonoClass) -> i32 {
    (*p).CursorX
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_mono_cursor_y(p: *const MonoClass) -> i32 {
    (*p).CursorY
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_debug_dump(p: *const Object, mono: *mut MonoClass) {
    ObjectClass::Debug_Dump(p as *const ObjectClass, mono)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_draw_it_count() -> i32 {
    unsafe { ObjectTestDrawItCount }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_reset_draw_it_count() {
    unsafe {
        ObjectTestDrawItCount = 0;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_make_infantry_source(is_dog: u32, tarcom: u16) -> *mut c_void {
    let it = Box::leak(Box::new(unsafe { std::mem::zeroed::<InfantryTypeClass>() }));
    (*it).set_IsDog(is_dog);
    let inf = Box::leak(Box::new(unsafe { std::mem::zeroed::<InfantryClass>() }));
    (*inf).Class = it;
    (*inf).RTTI = RTTIType_RTTI_INFANTRY;
    (*inf).TarCom = tarcom;
    inf as *mut InfantryClass as *mut c_void
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_clear_buildings() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_94)).ActiveCount = 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_add_building(
    house: i32,
    tobuild: i32,
    actlike: i32,
    mission: i32,
    is_leader: u32,
    in_limbo: u32,
    struct_type: i32,
    in_radio: u32,
) {
    let bt = Box::leak(Box::new(unsafe { std::mem::zeroed::<BuildingTypeClass>() }));
    (*bt).ToBuild = tobuild as RTTIType;
    (*bt).Type = struct_type as StructType;
    let ht = Box::leak(Box::new(unsafe { std::mem::zeroed::<HouseTypeClass>() }));
    (*ht).House = house as HousesType;
    let hc = Box::leak(Box::new(unsafe { std::mem::zeroed::<HouseClass>() }));
    (*hc).Class = ht;
    let b = Box::leak(Box::new(unsafe { std::mem::zeroed::<BuildingClass>() }));
    (*b).Class = bt;
    (*b).House.Ptr = hc;
    (*b).ActLike = actlike as HousesType;
    (*b).Mission = mission as MissionType;
    (*b).MissionQueue = mission as MissionType;
    (*b).set_IsLeader(is_leader);
    (*b).set_IsInLimbo(in_limbo);
    (*b).set_IsActive(1);
    if in_radio != 0 {
        (*b).Radio = b as *mut BuildingClass as *mut RadioClass;
    }
    let vec = std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_94);
    (*vec).Items[(*vec).ActiveCount as usize] = b;
    (*vec).ActiveCount += 1;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_type_who_can_build(
    p: *const ObjectType,
    intheory: bool,
    legal: bool,
    house: i32,
) -> *mut c_void {
    ObjectTypeClass::Who_Can_Build_Me(&raw const (*p).raw, intheory, legal, house as HousesType)
        as *mut c_void
}
#[no_mangle]
pub unsafe extern "C" fn cnc_object_building_is_leader(b: *const c_void) -> u32 {
    (*(b as *const BuildingClass)).get_IsLeader()
}
