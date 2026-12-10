//! `TarComClass` -- `TIBERIANDAWN/TARCOM.CPP`, translated.
//!
//! The Tiberian Dawn targeting computer is 65 own live lines: the empty
//! destructor and `TarComClass::AI` (the `Debug_Dump` is behind `CHEAT_KEYS`).
//! The AI body reads the unit descriptor, asks the turret base whether the
//! primary and secondary weapons can fire, fires with the turret base, plays
//! the weapon's sound, and steers the primary and secondary facings. The four
//! `*Class` names it reaches are `TarComClass` (the module), `TurretClass` (its
//! immediate base), `UnitClass` (the downcast in the fire-animation branch) and
//! `WeaponTypeClass` (the weapon's sound).
//!
//! This is a de-virtualised flattening, not a re-implementation:
//!
//! * `DriveClass` carries only the members the AI body reads (`Class`,
//!   `IsFiring`, `IsRotating`, `IsDriving`, `NavCom`, `TarCom`,
//!   `PrimaryFacing`, `Coord`);
//! * `TurretClass` adds `SecondaryFacing` and the three base calls `AI()`,
//!   `Can_Fire()` and `Fire_At()`;
//! * `UnitClass` is the identity up-cast: the only member the shipped
//!   `((UnitClass *)this)->Class` downcast reads is `Class`, which
//!   `TarComClass` already carries;
//! * the game services (`Direction`, `What_Am_I`, `Do_Uncloak`,
//!   `Target_Legal`, `Sound_Effect`, the turret base and the weapon table) are
//!   recorders fed by the same scenario struct the C++ harness writes.
//!
//! The shipped enumerators are pinned by `tools/prepare_tarcom_td.py` and the
//! differential harness: `UNIT_FTANK` 4, `UNIT_BIKE` 17, `HOUSE_NONE` -1,
//! `FIRE_OK`/`FIRE_FACING`/`FIRE_CLOAKED` 0/2/9, `RTTI_UNIT` 3,
//! `WEAPON_NONE` -1, `SPEED_TRACK` 1, `DIR_N`/`DIR_NE`/`DIR_E` 0/32/64.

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

pub use generated::*;

use std::ffi::{c_char, c_void};

/// `WEAPON_COUNT` (`DEFINES.H:1839`).
pub const WEAPON_COUNT: usize = 25;

/// The scenario descriptor and weapon table the C++ stub exposes as
/// `CNC_UnitType` / `Weapons`; the translated body addresses them through
/// `unit_type_ptr()` / `weapons_ptr()`.
static mut UNIT_TYPE: UnitTypeClass = UnitTypeClass {
    Type: -1,
    Primary: -1,
    Secondary: -1,
    IsFireAnim: 0,
    IsLockTurret: 0,
    IsTurretEquipped: 0,
    Speed: -1,
};

static mut WEAPONS: [WeaponTypeClass; WEAPON_COUNT] = [WeaponTypeClass { Sound: -1 }; WEAPON_COUNT];

pub(crate) fn unit_type_ptr() -> *mut UnitTypeClass {
    &raw mut UNIT_TYPE
}

pub(crate) fn weapons_ptr() -> *mut [WeaponTypeClass; WEAPON_COUNT] {
    &raw mut WEAPONS
}

/// The harness input, laid out identically to `CNC_TarCom_Config` in
/// `cpp/extracted/tarcom_td/tarcomstub.cpp`.
static mut CONFIG: CNC_TarCom_Config = CNC_TarCom_Config {
    WhatAmI: 3,
    DirectionTarCom: 0,
    DirectionNavCom: 0,
    TargetLegalTarCom: 0,
    TargetLegalNavCom: 0,
    FirePrimary: 0,
    FireSecondary: 0,
    FireAtResult: 0,
    UnitType: -1,
    Primary: -1,
    Secondary: -1,
    IsFireAnim: 0,
    IsLockTurret: 0,
    IsTurretEquipped: 0,
    Speed: -1,
    WeaponSound: [-1; WEAPON_COUNT],
};

/// The observed calls, laid out identically to `CNC_TarCom_Record` in the C++
/// stub. Fixed slots, sentinel-filled on reset.
static mut RECORD: CNC_TarCom_Record = CNC_TarCom_Record {
    BaseConstructCalls: 0,
    BaseConstructClass: -1,
    BaseConstructHouse: -1,
    BaseAICalls: 0,
    CanFireCalls: 0,
    CanFireWhich: [-1; 16],
    CanFireResult: [-1; 16],
    FireAtCalls: 0,
    FireAtTarget: [-1; 16],
    FireAtWhich: [-1; 16],
    FireAtResult: [-1; 16],
    SoundCalls: 0,
    SoundVoc: [-1; 16],
    SoundCoord: [-1; 16],
    DirectionCalls: 0,
    DirectionTarget: [-1; 16],
    DirectionResult: [-1; 16],
    TargetLegalCalls: 0,
    TargetLegalTarget: [-1; 16],
    TargetLegalResult: [-1; 16],
    WhatAmICalls: 0,
    WhatAmIResult: -1,
    DoUncloakCalls: 0,
};

fn record() -> &'static mut CNC_TarCom_Record {
    unsafe { &mut *(&raw mut RECORD) }
}

fn config() -> &'static mut CNC_TarCom_Config {
    unsafe { &mut *(&raw mut CONFIG) }
}

/// Reset the scenario to the C++ stub's defaults.
pub fn config_reset() {
    let c = config();
    c.WhatAmI = 3;
    c.DirectionTarCom = 0;
    c.DirectionNavCom = 0;
    c.TargetLegalTarCom = 0;
    c.TargetLegalNavCom = 0;
    c.FirePrimary = 0;
    c.FireSecondary = 0;
    c.FireAtResult = 0;
    c.UnitType = -1;
    c.Primary = -1;
    c.Secondary = -1;
    c.IsFireAnim = 0;
    c.IsLockTurret = 0;
    c.IsTurretEquipped = 0;
    c.Speed = -1;
    for slot in c.WeaponSound.iter_mut() {
        *slot = -1;
    }
}

/// Clear the recorder and put a sentinel in every argument slot.
pub fn record_reset() {
    let r = record();
    r.BaseConstructCalls = 0;
    r.BaseConstructClass = -1;
    r.BaseConstructHouse = -1;
    r.BaseAICalls = 0;
    r.CanFireCalls = 0;
    r.FireAtCalls = 0;
    r.SoundCalls = 0;
    r.DirectionCalls = 0;
    r.TargetLegalCalls = 0;
    r.WhatAmICalls = 0;
    r.WhatAmIResult = -1;
    r.DoUncloakCalls = 0;
    for i in 0..16 {
        r.CanFireWhich[i] = -1;
        r.CanFireResult[i] = -1;
        r.FireAtTarget[i] = -1;
        r.FireAtWhich[i] = -1;
        r.FireAtResult[i] = -1;
        r.SoundVoc[i] = -1;
        r.SoundCoord[i] = -1;
        r.DirectionTarget[i] = -1;
        r.DirectionResult[i] = -1;
        r.TargetLegalTarget[i] = -1;
        r.TargetLegalResult[i] = -1;
    }
}

/// Copy the scenario into the descriptor and weapon table, the way
/// `CNC_TarCom_Apply` does on the C++ side.
pub fn config_apply() {
    let c = *config();
    unsafe {
        let unit = &mut *unit_type_ptr();
        unit.Type = c.UnitType as UnitType;
        unit.Primary = c.Primary as WeaponType;
        unit.Secondary = c.Secondary as WeaponType;
        unit.IsFireAnim = c.IsFireAnim as u32;
        unit.IsLockTurret = c.IsLockTurret as u32;
        unit.IsTurretEquipped = c.IsTurretEquipped as u32;
        unit.Speed = c.Speed as SpeedType;
        let weapons = &mut *weapons_ptr();
        for i in 0..WEAPON_COUNT {
            weapons[i].Sound = c.WeaponSound[i] as c_char;
        }
    }
}

/// A pointer to the shared scenario, for tests and the C ABI.
pub fn config_ref() -> &'static mut CNC_TarCom_Config {
    config()
}

/// A copy of the recorder, for tests and the C ABI read.
pub fn record_ref() -> &'static CNC_TarCom_Record {
    unsafe { &*(&raw const RECORD) }
}

// ---------------------------------------------------------------------------
// The recorded services the translated body calls.
// ---------------------------------------------------------------------------

pub(crate) fn rec_base_construct(classid: i32, house: i32) {
    let r = record();
    r.BaseConstructCalls += 1;
    r.BaseConstructClass = classid;
    r.BaseConstructHouse = house;
}

pub(crate) fn rec_base_ai() {
    record().BaseAICalls += 1;
}

pub(crate) fn rec_what_am_i() -> i32 {
    let r = record();
    r.WhatAmICalls += 1;
    r.WhatAmIResult = config().WhatAmI;
    config().WhatAmI
}

pub(crate) fn rec_direction(target: i32) -> i32 {
    let result = config().DirectionTarCom;
    let r = record();
    let i = r.DirectionCalls;
    if i >= 0 && i < 16 {
        r.DirectionTarget[i as usize] = target;
        r.DirectionResult[i as usize] = result;
    }
    r.DirectionCalls += 1;
    result
}

pub(crate) fn rec_do_uncloak() {
    record().DoUncloakCalls += 1;
}

pub(crate) fn rec_can_fire(target: i32, which: i32) -> i32 {
    let c = config();
    let result = if which == 0 {
        c.FirePrimary
    } else {
        c.FireSecondary
    };
    let r = record();
    let i = r.CanFireCalls;
    if i >= 0 && i < 16 {
        r.CanFireWhich[i as usize] = which;
        r.CanFireResult[i as usize] = result;
    }
    r.CanFireCalls += 1;
    let _ = target;
    result
}

pub(crate) fn rec_fire_at(target: i32, which: i32) -> *mut c_void {
    let result = config().FireAtResult;
    let r = record();
    let i = r.FireAtCalls;
    if i >= 0 && i < 16 {
        r.FireAtTarget[i as usize] = target;
        r.FireAtWhich[i as usize] = which;
        r.FireAtResult[i as usize] = result;
    }
    r.FireAtCalls += 1;
    if result != 0 {
        1 as *mut c_void
    } else {
        std::ptr::null_mut()
    }
}

pub(crate) fn rec_target_legal(target: i32) -> i32 {
    let c = config();
    let result = if target == 0x1111 {
        c.TargetLegalTarCom
    } else if target == 0x2222 {
        c.TargetLegalNavCom
    } else if target == 0 {
        0
    } else {
        1
    };
    let r = record();
    let i = r.TargetLegalCalls;
    if i >= 0 && i < 16 {
        r.TargetLegalTarget[i as usize] = target;
        r.TargetLegalResult[i as usize] = result;
    }
    r.TargetLegalCalls += 1;
    result
}

pub(crate) fn rec_sound_effect(voc: i32, coord: u32, variation: i32) {
    let r = record();
    let i = r.SoundCalls;
    if i >= 0 && i < 16 {
        r.SoundVoc[i as usize] = voc;
        r.SoundCoord[i as usize] = coord as i32;
    }
    r.SoundCalls += 1;
    let _ = variation;
}

// ---------------------------------------------------------------------------
// The safe wrapper.
// ---------------------------------------------------------------------------

/// A targeting computer with the flattened `DriveClass`/`TurretClass` prefix.
#[derive(Clone)]
pub struct TarCom {
    inner: TarComClass,
}

impl TarCom {
    /// `TarComClass(UnitType classid, HousesType house) : TurretClass(classid,
    /// house) {}` (`TARCOM.H:46`).
    pub fn new(classid: UnitType, house: HousesType) -> Self {
        let mut value = TarCom {
            inner: unsafe { std::mem::zeroed() },
        };
        unsafe {
            TarComClass::construct_1(&raw mut value.inner, classid, house);
        }
        value
    }

    /// The empty shipped default constructor over the zeroing base.
    pub fn new_default() -> Self {
        let mut value = TarCom {
            inner: unsafe { std::mem::zeroed() },
        };
        unsafe {
            TarComClass::construct(&raw mut value.inner);
        }
        value
    }

    /// `TarComClass::AI` (`TARCOM.CPP:74-172`).
    pub fn ai(&mut self) {
        unsafe { self.inner.AI() };
    }

    pub fn is_firing(&self) -> u32 {
        self.inner.IsFiring
    }

    pub fn set_is_firing(&mut self, value: u32) {
        self.inner.IsFiring = value;
    }

    pub fn is_rotating(&self) -> u32 {
        self.inner.IsRotating
    }

    pub fn set_is_rotating(&mut self, value: u32) {
        self.inner.IsRotating = value;
    }

    pub fn is_driving(&self) -> u32 {
        self.inner.IsDriving
    }

    pub fn set_is_driving(&mut self, value: u32) {
        self.inner.IsDriving = value;
    }

    pub fn navcom(&self) -> u16 {
        self.inner.NavCom
    }

    pub fn set_navcom(&mut self, value: u16) {
        self.inner.NavCom = value;
    }

    pub fn tarcom(&self) -> u16 {
        self.inner.TarCom
    }

    pub fn set_tarcom(&mut self, value: u16) {
        self.inner.TarCom = value;
    }

    pub fn coord(&self) -> u32 {
        self.inner.Coord
    }

    pub fn set_coord(&mut self, value: u32) {
        self.inner.Coord = value;
    }

    pub fn primary_current(&self) -> DirType {
        unsafe { FacingClass::Current(&raw const self.inner.PrimaryFacing) }
    }

    pub fn primary_desired(&self) -> DirType {
        unsafe { FacingClass::Desired(&raw const self.inner.PrimaryFacing) }
    }

    pub fn set_primary_current(&mut self, value: DirType) {
        unsafe { FacingClass::Set_Current(&raw mut self.inner.PrimaryFacing, value) };
    }

    pub fn set_primary_desired(&mut self, value: DirType) {
        unsafe { FacingClass::Set_Desired(&raw mut self.inner.PrimaryFacing, value) };
    }

    pub fn secondary_current(&self) -> DirType {
        unsafe { FacingClass::Current(&raw const self.inner.SecondaryFacing) }
    }

    pub fn secondary_desired(&self) -> DirType {
        unsafe { FacingClass::Desired(&raw const self.inner.SecondaryFacing) }
    }

    pub fn set_secondary_current(&mut self, value: DirType) {
        unsafe { FacingClass::Set_Current(&raw mut self.inner.SecondaryFacing, value) };
    }

    pub fn set_secondary_desired(&mut self, value: DirType) {
        unsafe { FacingClass::Set_Desired(&raw mut self.inner.SecondaryFacing, value) };
    }

    fn unit_type(&self) -> &UnitTypeClass {
        unsafe { &*self.inner.Class }
    }

    pub fn class_type(&self) -> UnitType {
        self.unit_type().Type
    }

    pub fn class_primary(&self) -> WeaponType {
        self.unit_type().Primary
    }

    pub fn class_secondary(&self) -> WeaponType {
        self.unit_type().Secondary
    }

    pub fn class_is_fire_anim(&self) -> u32 {
        self.unit_type().IsFireAnim
    }

    pub fn class_is_lock_turret(&self) -> u32 {
        self.unit_type().IsLockTurret
    }

    pub fn class_is_turret_equipped(&self) -> u32 {
        self.unit_type().IsTurretEquipped
    }

    pub fn class_speed(&self) -> SpeedType {
        self.unit_type().Speed
    }
}

impl Default for TarCom {
    fn default() -> Self {
        Self::new_default()
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

pub type TarComHandle = TarCom;

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_create(classid: i8, house: i8) -> *mut TarComHandle {
    Box::into_raw(Box::new(TarCom::new(
        classid as UnitType,
        house as HousesType,
    )))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_create_default() -> *mut TarComHandle {
    Box::into_raw(Box::new(TarCom::new_default()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_destroy(value: *mut TarComHandle) {
    if !value.is_null() {
        drop(Box::from_raw(value));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_ai(value: *mut TarComHandle) {
    if !value.is_null() {
        (*value).ai();
    }
}

#[no_mangle]
pub extern "C" fn cnc_tarcom_td_config() -> *mut CNC_TarCom_Config {
    config()
}

#[no_mangle]
pub extern "C" fn cnc_tarcom_td_record() -> *const CNC_TarCom_Record {
    &raw const RECORD
}

#[no_mangle]
pub extern "C" fn cnc_tarcom_td_config_reset() {
    config_reset();
}

#[no_mangle]
pub extern "C" fn cnc_tarcom_td_record_reset() {
    record_reset();
}

#[no_mangle]
pub extern "C" fn cnc_tarcom_td_apply() {
    config_apply();
}

#[no_mangle]
pub extern "C" fn cnc_tarcom_td_config_size() -> usize {
    std::mem::size_of::<CNC_TarCom_Config>()
}

#[no_mangle]
pub extern "C" fn cnc_tarcom_td_record_size() -> usize {
    std::mem::size_of::<CNC_TarCom_Record>()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_get_is_firing(value: *const TarComHandle) -> u32 {
    (*value).is_firing()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_get_is_rotating(value: *const TarComHandle) -> u32 {
    (*value).is_rotating()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_get_is_driving(value: *const TarComHandle) -> u32 {
    (*value).is_driving()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_get_navcom(value: *const TarComHandle) -> u16 {
    (*value).navcom()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_get_tarcom(value: *const TarComHandle) -> u16 {
    (*value).tarcom()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_get_coord(value: *const TarComHandle) -> u32 {
    (*value).coord()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_get_primary_current(value: *const TarComHandle) -> u8 {
    (*value).primary_current()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_get_primary_desired(value: *const TarComHandle) -> u8 {
    (*value).primary_desired()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_get_secondary_current(value: *const TarComHandle) -> u8 {
    (*value).secondary_current()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_get_secondary_desired(value: *const TarComHandle) -> u8 {
    (*value).secondary_desired()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_set_is_firing(value: *mut TarComHandle, v: u32) {
    (*value).set_is_firing(v);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_set_is_rotating(value: *mut TarComHandle, v: u32) {
    (*value).set_is_rotating(v);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_set_is_driving(value: *mut TarComHandle, v: u32) {
    (*value).set_is_driving(v);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_set_navcom(value: *mut TarComHandle, v: u16) {
    (*value).set_navcom(v);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_set_tarcom(value: *mut TarComHandle, v: u16) {
    (*value).set_tarcom(v);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_set_coord(value: *mut TarComHandle, v: u32) {
    (*value).set_coord(v);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_set_primary_current(value: *mut TarComHandle, v: u8) {
    (*value).set_primary_current(v);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_set_primary_desired(value: *mut TarComHandle, v: u8) {
    (*value).set_primary_desired(v);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_set_secondary_current(value: *mut TarComHandle, v: u8) {
    (*value).set_secondary_current(v);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_set_secondary_desired(value: *mut TarComHandle, v: u8) {
    (*value).set_secondary_desired(v);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_get_class_type(value: *const TarComHandle) -> i8 {
    (*value).class_type()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_get_class_primary(value: *const TarComHandle) -> i8 {
    (*value).class_primary()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_get_class_secondary(value: *const TarComHandle) -> i8 {
    (*value).class_secondary()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_get_class_is_fire_anim(value: *const TarComHandle) -> u32 {
    (*value).class_is_fire_anim()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_get_class_is_lock_turret(value: *const TarComHandle) -> u32 {
    (*value).class_is_lock_turret()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_get_class_is_turret_equipped(
    value: *const TarComHandle,
) -> u32 {
    (*value).class_is_turret_equipped()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tarcom_td_get_class_speed(value: *const TarComHandle) -> i8 {
    (*value).class_speed()
}
