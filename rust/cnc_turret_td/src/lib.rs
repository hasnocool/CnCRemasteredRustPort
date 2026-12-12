//! `TurretClass` (Tiberian Dawn) -- `TIBERIANDAWN/TURRET.CPP`, translated.
//!
//! Measured with `tools/measure_units.py --defines shipped`: 233 own live
//! lines reaching `BulletClass`, `BulletTypeClass`, `DriveClass`,
//! `TurretClass` and `WeaponTypeClass`. The eleven shipped bodies are the
//! empty destructor/default constructor, the normal constructor
//! (`DriveClass(classid, house)` then `Reload = 0`), `Ok_To_Move`, `AI`,
//! `Fire_At`, `Can_Fire`, `Fire_Data`, `Fire_Coord`, `Unlimbo` and
//! `Fire_Direction`.
//!
//! This is a de-virtualised flattening over the closure in
//! `cpp/extracted/turret_td/turretstub.h`: `DriveClass` carries only the
//! members the unit reaches, `FacingClass`/`Coord_Move`/`Direction`/
//! `Fixed_To_Cardinal` keep their shipped bodies, and the reached
//! `DriveClass` methods plus `As_Coord`/`Target_Legal` are recorders with
//! harness-configurable returns (the `Weapons`/`BulletTypes` tables likewise).
//! The recorder layout mirrors `turretstub.cpp` field for field.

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

// ---------------------------------------------------------------------------
// Recorder + fixture tables (mirror `turretstub.cpp`)
// ---------------------------------------------------------------------------

/// The closure recorder, layout-identical to the C++ `CNC_TurretTd_Record`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Record {
    pub DriveAI_Calls: i32,
    pub DriveFireAt_Calls: i32,
    pub DriveFireAt_LastTarget: i32,
    pub DriveFireAt_LastWhich: i32,
    pub DriveFireAt_ReturnNull: i32,
    pub DriveCanFire_Calls: i32,
    pub DriveCanFire_LastTarget: i32,
    pub DriveCanFire_LastWhich: i32,
    pub DriveCanFire_Return: i32,
    pub DriveUnlimbo_Calls: i32,
    pub DriveUnlimbo_LastCoord: u32,
    pub DriveUnlimbo_LastDir: i32,
    pub DriveUnlimbo_Return: i32,
    pub Mark_Calls: i32,
    pub Mark_Last: i32,
    pub TargetLegal_Calls: i32,
    pub TargetLegal_Last: i32,
    pub TargetLegal_Return: i32,
    pub AsCoord_Calls: i32,
    pub AsCoord_Last: i32,
    pub AsCoord_Value: u32,
    pub DriveCtor_Calls: i32,
    pub DriveCtor_LastClassId: i32,
    pub DriveCtor_LastHouse: i32,
}

impl Default for Record {
    fn default() -> Self {
        Record {
            DriveAI_Calls: 0,
            DriveFireAt_Calls: 0,
            DriveFireAt_LastTarget: 0,
            DriveFireAt_LastWhich: 0,
            DriveFireAt_ReturnNull: 1,
            DriveCanFire_Calls: 0,
            DriveCanFire_LastTarget: 0,
            DriveCanFire_LastWhich: 0,
            DriveCanFire_Return: 0,
            DriveUnlimbo_Calls: 0,
            DriveUnlimbo_LastCoord: 0,
            DriveUnlimbo_LastDir: 0,
            DriveUnlimbo_Return: 1,
            Mark_Calls: 0,
            Mark_Last: 0,
            TargetLegal_Calls: 0,
            TargetLegal_Last: 0,
            TargetLegal_Return: 1,
            AsCoord_Calls: 0,
            AsCoord_Last: 0,
            AsCoord_Value: 0,
            DriveCtor_Calls: 0,
            DriveCtor_LastClassId: -1,
            DriveCtor_LastHouse: -1,
        }
    }
}

static mut RECORD: Record = Record {
    DriveAI_Calls: 0,
    DriveFireAt_Calls: 0,
    DriveFireAt_LastTarget: 0,
    DriveFireAt_LastWhich: 0,
    DriveFireAt_ReturnNull: 1,
    DriveCanFire_Calls: 0,
    DriveCanFire_LastTarget: 0,
    DriveCanFire_LastWhich: 0,
    DriveCanFire_Return: 0,
    DriveUnlimbo_Calls: 0,
    DriveUnlimbo_LastCoord: 0,
    DriveUnlimbo_LastDir: 0,
    DriveUnlimbo_Return: 1,
    Mark_Calls: 0,
    Mark_Last: 0,
    TargetLegal_Calls: 0,
    TargetLegal_Last: 0,
    TargetLegal_Return: 1,
    AsCoord_Calls: 0,
    AsCoord_Last: 0,
    AsCoord_Value: 0,
    DriveCtor_Calls: 0,
    DriveCtor_LastClassId: -1,
    DriveCtor_LastHouse: -1,
};

static mut FRAME: i32 = 1000; // cnc_long pin: long -> i32
static mut UNIT_TYPE_TABLE: [UnitTypeClass; 64] = [UnitTypeClass {
    Type: 0,
    IsTurretEquipped: 0,
    IsLockTurret: 0,
    IsRadarEquipped: 0,
    ROT: 0,
    TurretOffset: 0,
    Primary: 0,
    Secondary: 0,
}; 64];
static mut WEAPONS: [WeaponTypeClass; 64] = [WeaponTypeClass { Fires: 0 }; 64];
static mut BULLET_TYPES: [BulletTypeClass; 64] = [BulletTypeClass { IsHoming: 0 }; 64];
static mut DUMMY_BULLET: BulletClass = BulletClass { Dummy: 77 };

pub fn record_reset() {
    unsafe { (&raw mut RECORD).write(Record::default()) }
}

pub fn record_get() -> Record {
    unsafe { *(&raw const RECORD) }
}

pub fn record_ptr() -> *const Record {
    &raw const RECORD
}

pub fn set_frame(value: i32) {
    unsafe { FRAME = value }
}

pub fn get_frame() -> i32 {
    unsafe { FRAME }
}

pub fn set_unit_type(
    index: usize,
    type_: UnitType,
    turret_equipped: u32,
    lock_turret: u32,
    radar_equipped: u32,
    rot: u8,
    turret_offset: i8,
    primary: WeaponType,
    secondary: WeaponType,
) {
    unsafe {
        let u = &mut (*(&raw mut UNIT_TYPE_TABLE))[index];
        u.Type = type_;
        u.IsTurretEquipped = turret_equipped;
        u.IsLockTurret = lock_turret;
        u.IsRadarEquipped = radar_equipped;
        u.ROT = rot;
        u.TurretOffset = turret_offset;
        u.Primary = primary;
        u.Secondary = secondary;
    }
}

pub fn set_weapon(index: usize, fires: BulletType) {
    unsafe { (*(&raw mut WEAPONS))[index].Fires = fires }
}

pub fn set_bullet_homing(index: usize, homing: u32) {
    unsafe { (*(&raw mut BULLET_TYPES))[index].IsHoming = homing }
}

pub fn set_record_drive_fire_at_return_null(value: i32) {
    unsafe { (*(&raw mut RECORD)).DriveFireAt_ReturnNull = value }
}

pub fn set_record_drive_can_fire_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).DriveCanFire_Return = value }
}

pub fn set_record_drive_unlimbo_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).DriveUnlimbo_Return = value }
}

pub fn set_record_as_coord_value(value: u32) {
    unsafe { (*(&raw mut RECORD)).AsCoord_Value = value }
}

pub fn dummy_bullet_ptr() -> *mut BulletClass {
    &raw mut DUMMY_BULLET
}

// -- hooks called from the generated code -----------------------------------

pub unsafe fn rec_frame() -> i32 {
    unsafe { *(&raw const FRAME) }
}

pub unsafe fn rec_unit_type_ptr(classid: UnitType) -> *const UnitTypeClass {
    if (classid as i32) < 0 || (classid as i32) >= 64 {
        return std::ptr::null();
    }
    unsafe { &raw const (*(&raw const UNIT_TYPE_TABLE))[classid as usize] }
}

pub unsafe fn rec_drive_construct(classid: UnitType, house: HousesType) {
    unsafe {
        (*(&raw mut RECORD)).DriveCtor_Calls += 1;
        (*(&raw mut RECORD)).DriveCtor_LastClassId = classid as i32;
        (*(&raw mut RECORD)).DriveCtor_LastHouse = house as i32;
    }
}

pub unsafe fn rec_as_coord(target: u16) -> u32 {
    unsafe {
        (*(&raw mut RECORD)).AsCoord_Calls += 1;
        (*(&raw mut RECORD)).AsCoord_Last = target as i32;
        (*(&raw const RECORD)).AsCoord_Value
    }
}

pub unsafe fn rec_target_legal(target: u16) -> bool {
    unsafe {
        (*(&raw mut RECORD)).TargetLegal_Calls += 1;
        (*(&raw mut RECORD)).TargetLegal_Last = target as i32;
        (*(&raw const RECORD)).TargetLegal_Return != 0
    }
}

pub unsafe fn weapon_ptr(index: usize) -> *const WeaponTypeClass {
    unsafe { &raw const (*(&raw const WEAPONS))[index] }
}

pub unsafe fn bullet_type_ptr(type_: BulletType) -> *const BulletTypeClass {
    unsafe { &raw const (*(&raw const BULLET_TYPES))[type_ as usize] }
}

pub unsafe fn rec_drive_ai() {
    unsafe { (*(&raw mut RECORD)).DriveAI_Calls += 1 }
}

pub unsafe fn rec_drive_fire_at(target: u16, which: i32) -> *mut BulletClass {
    unsafe {
        let r = &mut *(&raw mut RECORD);
        r.DriveFireAt_Calls += 1;
        r.DriveFireAt_LastTarget = target as i32;
        r.DriveFireAt_LastWhich = which;
        if r.DriveFireAt_ReturnNull != 0 {
            std::ptr::null_mut()
        } else {
            &raw mut DUMMY_BULLET
        }
    }
}

pub unsafe fn rec_drive_can_fire(target: u16, which: i32) -> FireErrorType {
    unsafe {
        let r = &mut *(&raw mut RECORD);
        r.DriveCanFire_Calls += 1;
        r.DriveCanFire_LastTarget = target as i32;
        r.DriveCanFire_LastWhich = which;
        r.DriveCanFire_Return as FireErrorType
    }
}

pub unsafe fn rec_drive_unlimbo(coord: u32, dir: DirType) -> bool {
    unsafe {
        let r = &mut *(&raw mut RECORD);
        r.DriveUnlimbo_Calls += 1;
        r.DriveUnlimbo_LastCoord = coord;
        r.DriveUnlimbo_LastDir = dir as i32;
        r.DriveUnlimbo_Return != 0
    }
}

pub unsafe fn rec_drive_mark(mark: MarkType) -> bool {
    unsafe {
        let r = &mut *(&raw mut RECORD);
        r.Mark_Calls += 1;
        r.Mark_Last = mark as i32;
        true
    }
}

// ---------------------------------------------------------------------------
// Safe wrapper
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct Turret {
    inner: TurretClass,
}

impl Turret {
    pub fn new(classid: UnitType, house: HousesType) -> Self {
        let mut turret = Turret {
            inner: unsafe { std::mem::zeroed() },
        };
        unsafe { TurretClass::construct_1(&raw mut turret.inner, classid, house) }
        turret
    }

    pub fn new_default() -> Self {
        let mut turret = Turret {
            inner: unsafe { std::mem::zeroed() },
        };
        unsafe { TurretClass::construct(&raw mut turret.inner) }
        turret
    }

    pub fn set_coord(&mut self, coord: u32) {
        self.inner.Coord = coord;
    }
    pub fn set_primary_facing(&mut self, current: DirType, desired: DirType) {
        self.inner.PrimaryFacing.CurrentFacing = current;
        self.inner.PrimaryFacing.DesiredFacing = desired;
    }
    pub fn set_secondary_facing(&mut self, current: DirType, desired: DirType) {
        self.inner.SecondaryFacing.CurrentFacing = current;
        self.inner.SecondaryFacing.DesiredFacing = desired;
    }
    pub fn set_tarcom(&mut self, target: u16) {
        self.inner.TarCom = target;
    }
    pub fn set_navcom(&mut self, target: u16) {
        self.inner.NavCom = target;
    }
    pub fn set_is_rotating(&mut self, value: u32) {
        self.inner.IsRotating = value;
    }
    pub fn set_is_firing(&mut self, value: u32) {
        self.inner.IsFiring = value;
    }
    pub fn set_is_second_shot(&mut self, value: u32) {
        self.inner.IsSecondShot = value;
    }
    pub fn set_is_turret_locked_down(&mut self, value: u32) {
        self.inner.IsTurretLockedDown = value;
    }
    pub fn set_reload(&mut self, started: i32, delay: i32) {
        self.inner.Reload.Started = started;
        self.inner.Reload.DelayTime = delay;
    }

    pub fn primary_current(&self) -> DirType {
        self.inner.PrimaryFacing.CurrentFacing
    }
    pub fn primary_desired(&self) -> DirType {
        self.inner.PrimaryFacing.DesiredFacing
    }
    pub fn secondary_current(&self) -> DirType {
        self.inner.SecondaryFacing.CurrentFacing
    }
    pub fn secondary_desired(&self) -> DirType {
        self.inner.SecondaryFacing.DesiredFacing
    }
    pub fn is_rotating(&self) -> u32 {
        self.inner.IsRotating
    }
    pub fn reload_time(&self) -> i32 {
        unsafe { TCountDownTimerClass::Time(&raw const self.inner.Reload) }
    }
    pub fn reload_started(&self) -> i32 {
        self.inner.Reload.Started
    }
    pub fn reload_delay(&self) -> i32 {
        self.inner.Reload.DelayTime
    }

    pub fn ok_to_move(&mut self, dir: DirType) -> bool {
        unsafe { TurretClass::Ok_To_Move(&mut self.inner, dir) }
    }
    pub fn ai(&mut self) {
        unsafe { TurretClass::AI(&mut self.inner) }
    }
    pub fn fire_at(&mut self, target: u16, which: i32) -> *mut BulletClass {
        unsafe { TurretClass::Fire_At(&raw mut self.inner, target, which) }
    }
    pub fn can_fire(&self, target: u16, which: i32) -> FireErrorType {
        unsafe { TurretClass::Can_Fire(&self.inner, target, which) }
    }
    pub fn fire_data(&self, which: i32) -> FireDataType {
        unsafe { TurretClass::Fire_Data(&self.inner, which) }
    }
    pub fn fire_coord(&self, which: i32) -> u32 {
        unsafe { TurretClass::Fire_Coord(&self.inner, which) }
    }
    pub fn unlimbo(&mut self, coord: u32, dir: DirType) -> bool {
        unsafe { TurretClass::Unlimbo(&mut self.inner, coord, dir) }
    }
    pub fn fire_direction(&self) -> DirType {
        unsafe { TurretClass::Fire_Direction(&self.inner) }
    }
}

pub type TurretHandle = Turret;

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_create(classid: i8, house: i8) -> *mut TurretHandle {
    Box::into_raw(Box::new(Turret::new(
        classid as UnitType,
        house as HousesType,
    )))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_create_default() -> *mut TurretHandle {
    Box::into_raw(Box::new(Turret::new_default()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_destroy(turret: *mut TurretHandle) {
    if !turret.is_null() {
        drop(Box::from_raw(turret));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_ok_to_move(turret: *mut TurretHandle, dir: u8) -> u32 {
    (*turret).ok_to_move(dir) as u32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_ai(turret: *mut TurretHandle) {
    (*turret).ai()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_fire_at(
    turret: *mut TurretHandle,
    target: u16,
    which: i32,
) -> *mut BulletClass {
    (*turret).fire_at(target, which)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_can_fire(
    turret: *const TurretHandle,
    target: u16,
    which: i32,
) -> u8 {
    (*turret).can_fire(target, which)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_fire_data(
    turret: *const TurretHandle,
    which: i32,
    out_center: *mut u32,
    out_distance: *mut i32,
) {
    let data = (*turret).fire_data(which);
    *out_center = data.Center;
    *out_distance = data.Distance;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_fire_coord(turret: *const TurretHandle, which: i32) -> u32 {
    (*turret).fire_coord(which)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_unlimbo(
    turret: *mut TurretHandle,
    coord: u32,
    dir: u8,
) -> u32 {
    (*turret).unlimbo(coord, dir) as u32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_fire_direction(turret: *const TurretHandle) -> u8 {
    (*turret).fire_direction()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_set_coord(turret: *mut TurretHandle, coord: u32) {
    (*turret).set_coord(coord)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_set_primary_facing(
    turret: *mut TurretHandle,
    current: u8,
    desired: u8,
) {
    (*turret).set_primary_facing(current, desired)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_set_secondary_facing(
    turret: *mut TurretHandle,
    current: u8,
    desired: u8,
) {
    (*turret).set_secondary_facing(current, desired)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_set_tarcom(turret: *mut TurretHandle, target: u16) {
    (*turret).set_tarcom(target)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_set_navcom(turret: *mut TurretHandle, target: u16) {
    (*turret).set_navcom(target)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_set_is_rotating(turret: *mut TurretHandle, value: u32) {
    (*turret).set_is_rotating(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_set_is_firing(turret: *mut TurretHandle, value: u32) {
    (*turret).set_is_firing(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_set_is_second_shot(turret: *mut TurretHandle, value: u32) {
    (*turret).set_is_second_shot(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_set_is_turret_locked_down(
    turret: *mut TurretHandle,
    value: u32,
) {
    (*turret).set_is_turret_locked_down(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_set_reload(
    turret: *mut TurretHandle,
    started: i32,
    delay: i32,
) {
    (*turret).set_reload(started, delay)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_get_reload_time(turret: *const TurretHandle) -> i32 {
    (*turret).reload_time()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_get_reload_started(turret: *const TurretHandle) -> i32 {
    (*turret).reload_started()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_get_reload_delay(turret: *const TurretHandle) -> i32 {
    (*turret).reload_delay()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_get_secondary_current(turret: *const TurretHandle) -> u8 {
    (*turret).secondary_current()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_get_secondary_desired(turret: *const TurretHandle) -> u8 {
    (*turret).secondary_desired()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_get_primary_current(turret: *const TurretHandle) -> u8 {
    (*turret).primary_current()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_turret_td_get_is_rotating(turret: *const TurretHandle) -> u32 {
    (*turret).is_rotating()
}

#[no_mangle]
pub extern "C" fn cnc_turret_td_record_reset() {
    record_reset()
}

#[no_mangle]
pub extern "C" fn cnc_turret_td_record_get() -> *const Record {
    record_ptr()
}

#[no_mangle]
pub extern "C" fn cnc_turret_td_set_frame(value: i32) {
    set_frame(value)
}

#[no_mangle]
pub extern "C" fn cnc_turret_td_get_frame() -> i32 {
    get_frame()
}

#[no_mangle]
pub extern "C" fn cnc_turret_td_set_unit_type(
    index: i32,
    type_: i8,
    turret_equipped: i32,
    lock_turret: i32,
    radar_equipped: i32,
    rot: i32,
    turret_offset: i32,
    primary: i8,
    secondary: i8,
) {
    set_unit_type(
        index as usize,
        type_ as UnitType,
        turret_equipped as u32,
        lock_turret as u32,
        radar_equipped as u32,
        rot as u8,
        turret_offset as i8,
        primary as WeaponType,
        secondary as WeaponType,
    )
}

#[no_mangle]
pub extern "C" fn cnc_turret_td_set_weapon(index: i32, fires: i8) {
    set_weapon(index as usize, fires as BulletType)
}

#[no_mangle]
pub extern "C" fn cnc_turret_td_set_bullet_homing(index: i32, homing: i32) {
    set_bullet_homing(index as usize, homing as u32)
}

#[no_mangle]
pub extern "C" fn cnc_turret_td_set_drive_fire_at_return_null(value: i32) {
    unsafe { (*(&raw mut RECORD)).DriveFireAt_ReturnNull = value }
}

#[no_mangle]
pub extern "C" fn cnc_turret_td_set_drive_can_fire_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).DriveCanFire_Return = value }
}

#[no_mangle]
pub extern "C" fn cnc_turret_td_set_drive_unlimbo_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).DriveUnlimbo_Return = value }
}

#[no_mangle]
pub extern "C" fn cnc_turret_td_set_target_legal_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).TargetLegal_Return = value }
}

#[no_mangle]
pub extern "C" fn cnc_turret_td_set_as_coord_value(value: u32) {
    unsafe { (*(&raw mut RECORD)).AsCoord_Value = value }
}

#[no_mangle]
pub extern "C" fn cnc_turret_td_dummy_bullet() -> *mut BulletClass {
    dummy_bullet_ptr()
}

#[no_mangle]
pub extern "C" fn cnc_turret_td_struct_size() -> usize {
    std::mem::size_of::<TurretClass>()
}
