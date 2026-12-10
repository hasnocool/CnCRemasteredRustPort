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
    include!("generated.rs");
}

/// The facing values, as `DEFINES.H`'s `DirType` spells them -- the Tiberian Dawn
/// spelling has `DIR_MAX=254` and the harvester specials `DIR_SW_X1` / `DIR_SW_X2`.
pub const DIR_MIN: u8 = 0;
/// North.
pub const DIR_N: u8 = 0;
/// North-east, which the game's direction set spells `1 << 5`.
pub const DIR_NE: u8 = 1 << 5;
/// East.
pub const DIR_E: u8 = 2 << 5;
/// South-east.
pub const DIR_SE: u8 = 3 << 5;
/// South.
pub const DIR_S: u8 = 4 << 5;
/// South-west.
pub const DIR_SW: u8 = 5 << 5;
/// Direction of harvester while unloading (first variant).
pub const DIR_SW_X1: u8 = (5 << 5) - 8;
/// Direction of harvester while unloading (second variant).
pub const DIR_SW_X2: u8 = (5 << 5) - 16;
/// West.
pub const DIR_W: u8 = 6 << 5;
/// North-west.
pub const DIR_NW: u8 = 7 << 5;
/// The largest facing the type can hold -- Tiberian Dawn is 254, not 255.
pub const DIR_MAX: u8 = 254;
/// `Facing_To_32(facing)`: the 0..31 value `CONST.CPP`'s live `Facing32` table maps
/// a facing onto. This is the Tiberian Dawn spelling (from `FUNCTION.H`).
pub fn facing_to_32(facing: u8) -> i32 {
    unsafe { generated::Facing32_4_get()[facing as usize] as i32 }
}

/// An object's facing: where it is pointed and where it is turning.
pub struct Facing {
    raw: generated::FacingClass,
}

impl Facing {
    /// `FacingClass(void)`: both facings at `DIR_N`.
    pub fn new() -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::FacingClass::construct(&mut raw) };
        Self { raw }
    }

    /// `FacingClass(DirType dir)`.
    #[allow(clippy::self_named_constructors)]
    pub fn facing(dir: u8) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::FacingClass::construct_1(&mut raw, dir as generated::DirType) };
        Self { raw }
    }

    /// `operator DirType()`: the current facing.
    pub fn as_dir(&self) -> u8 {
        unsafe { generated::FacingClass::to_DirType(&self.raw as *const _ as *mut _) }
    }

    /// `Current()`.
    pub fn current(&self) -> u8 {
        unsafe { generated::FacingClass::Current(&self.raw as *const _ as *mut _) }
    }

    /// `Desired()`.
    pub fn desired(&self) -> u8 {
        unsafe { generated::FacingClass::Desired(&self.raw as *const _ as *mut _) }
    }

    /// `Is_Rotating()`.
    pub fn is_rotating(&self) -> bool {
        unsafe { generated::FacingClass::Is_Rotating(&self.raw as *const _ as *mut _) != 0 }
    }

    /// `Difference()`: the signed turn still to make, as a `signed char`.
    pub fn difference(&self) -> i8 {
        unsafe { generated::FacingClass::Difference_11(&self.raw as *const _ as *mut _) as i8 }
    }

    /// `Difference(DirType)`: the same, against a facing given rather than the
    /// desired one.
    pub fn difference_to(&self, facing: u8) -> i8 {
        unsafe {
            let f: generated::DirType = facing;
            generated::FacingClass::Difference_12(&self.raw as *const _ as *mut _, f) as i8
        }
    }

    /// `Set_Desired`: report whether the desired facing moved.
    pub fn set_desired(&mut self, facing: u8) -> bool {
        unsafe { generated::FacingClass::Set_Desired(&mut self.raw, facing) != 0 }
    }

    /// `Set_Current`: report whether the current facing moved.
    pub fn set_current(&mut self, facing: u8) -> bool {
        unsafe { generated::FacingClass::Set_Current(&mut self.raw, facing) != 0 }
    }

    /// `Set`: current and desired together.
    pub fn set(&mut self, facing: u8) {
        self.set_current(facing);
        self.set_desired(facing);
    }

    /// `Rotation_Adjust`: one step of the turn, at a rate the shipped code clamps
    /// to 127. Reports whether the 32-valued facing this step produced differs
    /// from the one it started with -- which is how the game decides a sprite
    /// needs redrawing.
    pub fn rotation_adjust(&mut self, rate: i32) -> bool {
        unsafe { generated::FacingClass::Rotation_Adjust(&mut self.raw, rate) != 0 }
    }

    /// The 32-valued facing `Facing_To_32` maps the current facing onto.
    pub fn current_32(&self) -> i32 {
        facing_to_32(self.current())
    }
}

impl Default for Facing {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// `FacingClass(void)`.
#[no_mangle]
pub extern "C" fn cnc_facing_td_create() -> *mut Facing {
    Box::into_raw(Box::new(Facing::new()))
}

/// `FacingClass(DirType)`.
///
/// # Safety
/// `dir` must be a facing the type can hold.
#[no_mangle]
pub unsafe extern "C" fn cnc_facing_td_create_facing(dir: u8) -> *mut Facing {
    Box::into_raw(Box::new(Facing::facing(dir)))
}

/// # Safety
/// `handle` must come from one of the constructors, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_facing_td_destroy(handle: *mut Facing) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `operator DirType()`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_facing_td_as_dir(handle: *const Facing) -> u8 {
    handle.as_ref().map_or(0, |f| f.as_dir())
}

/// `Is_Rotating()`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_facing_td_is_rotating(handle: *const Facing) -> i32 {
    handle.as_ref().map_or(0, |f| i32::from(f.is_rotating()))
}

/// `Difference()`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_facing_td_difference(handle: *const Facing) -> i32 {
    handle.as_ref().map_or(0, |f| f.difference() as i32)
}

/// `Difference(DirType)`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_facing_td_difference_to(handle: *const Facing, facing: u8) -> i32 {
    handle
        .as_ref()
        .map_or(0, |f| f.difference_to(facing) as i32)
}

/// `Set_Desired`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_facing_td_set_desired(handle: *mut Facing, facing: u8) -> i32 {
    handle
        .as_mut()
        .map_or(0, |f| i32::from(f.set_desired(facing)))
}

/// `Set_Current`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_facing_td_set_current(handle: *mut Facing, facing: u8) -> i32 {
    handle
        .as_mut()
        .map_or(0, |f| i32::from(f.set_current(facing)))
}

/// `Rotation_Adjust`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_facing_td_rotation_adjust(handle: *mut Facing, rate: i32) -> i32 {
    handle
        .as_mut()
        .map_or(0, |f| i32::from(f.rotation_adjust(rate)))
}

/// `Current`, after the setters and the turn.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_facing_td_current(handle: *const Facing) -> u8 {
    handle.as_ref().map_or(0, |f| f.current())
}

/// `Desired`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_facing_td_desired(handle: *const Facing) -> u8 {
    handle.as_ref().map_or(0, |f| f.desired())
}

/// `Facing_To_32`.
#[no_mangle]
pub extern "C" fn cnc_facing_td_facing_to_32(facing: u8) -> i32 {
    facing_to_32(facing)
}
