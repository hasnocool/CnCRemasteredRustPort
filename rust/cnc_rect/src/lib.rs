//! The `Rect` class from `REDALERT/RECT.CPP` / `RECT.H`.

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
    use crate::postfix::*;
    include!("generated.rs");
}

/// An axis-aligned rectangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn size(&self) -> i32 {
        self.width * self.height
    }

    pub fn is_valid(&self) -> bool {
        self.width > 0 && self.height > 0
    }

    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::wrong_self_convention)]
    fn to_generated(&self) -> generated::Rect {
        let mut value = unsafe { std::mem::zeroed() };
        unsafe { generated::Rect::construct(&mut value, self.x, self.y, self.width, self.height) };
        value
    }

    fn from_generated(value: &generated::Rect) -> Self {
        Self {
            x: value.X,
            y: value.Y,
            width: value.Width,
            height: value.Height,
        }
    }

    /// Clip `other` to this rectangle.
    ///
    /// The `x`/`y` parameters are **adjusted in place**, exactly as the original
    /// does: each is decremented by the amount the other rectangle's origin was
    /// pulled in. They are left untouched when either rectangle is invalid, and
    /// may be null.
    pub fn intersect(&self, other: &Rect, x: Option<&mut i32>, y: Option<&mut i32>) -> Rect {
        let (mine, theirs) = (self.to_generated(), other.to_generated());
        let result = unsafe {
            generated::Rect::Intersect(
                &mine,
                &theirs,
                x.map_or(std::ptr::null_mut(), |p| p as *mut i32),
                y.map_or(std::ptr::null_mut(), |p| p as *mut i32),
            )
        };
        Self::from_generated(&result)
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_rect_size(x: i32, y: i32, w: i32, h: i32) -> i32 {
    Rect::new(x, y, w, h).size()
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_rect_is_valid(x: i32, y: i32, w: i32, h: i32) -> i32 {
    i32::from(Rect::new(x, y, w, h).is_valid())
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_rect_intersect(
    ax: i32,
    ay: i32,
    aw: i32,
    ah: i32,
    bx: i32,
    by: i32,
    bw: i32,
    bh: i32,
    out_x: *mut i32,
    out_y: *mut i32,
) -> CncRect {
    // Pass the raw pointers through: the generated function already accepts
    // null, and forming `&mut *null` here would be UB even though it is never
    // dereferenced.
    let mut a = Rect::new(ax, ay, aw, ah).to_generated();
    let mut b = Rect::new(bx, by, bw, bh).to_generated();
    let result = unsafe { generated::Rect::Intersect(&a, &b, out_x, out_y) };
    let result = Rect::from_generated(&result);
    let _ = (&mut a, &mut b);
    CncRect {
        x: result.x,
        y: result.y,
        width: result.width,
        height: result.height,
    }
}

#[repr(C)]
pub struct CncRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}
