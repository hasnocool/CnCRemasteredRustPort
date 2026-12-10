//! `LayerClass` from `TIBERIANDAWN/LAYER.CPP` / `LAYER.H` -- the Tiberian Dawn
//! rendering layer list.
//!
//! `LAYER.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **42 own live lines**, and its live
//! bodies are `Submit`, `Sort` and `Sorted_Add`. The two `*Class` names it
//! reaches are `LayerClass` (the module) and `ObjectClass` (the element type
//! its base vector stores). Its base, `DynamicVectorClass<ObjectClass *>`, is
//! supplied by `layerstub.h` with the shipped `VectorClass`/
//! `DynamicVectorClass` storage surface flattened to the closure the unit
//! actually reaches: `Length`, `Count`, `Clear`, `Resize`, `Add` and both
//! `operator[]` overloads. `ObjectClass` is reduced to the two comparison
//! operators the sort uses (`OBJECT.H:140-141`) and the `Sort_Y` key they
//! compare (`OBJECT.H:174`); the virtual dispatch is de-virtualised to a plain
//! key the caller supplies, because the game object hierarchy is not migrated.
//!
//! **The shipped values are the whole risk.** A fresh vector has
//! `ActiveCount` 0, `VectorMax` 0 and `IsAllocated` false; `Add` grows by
//! `Length()+GrowthStep` with the shipped `GrowthStep` of 10. `Submit(object,
//! true)` inserts at the position where the existing object is *greater*
//! (strictly), so equal keys land after their equals. `Sort` is a **single**
//! insertion pass, not a full sort: `[30, 20, 10]` becomes `[20, 10, 30]` and
//! needs a second pass. All of those are asserted in
//! `patch_layer_td_output.py` and pinned in `tests/parity.rs`.
//!
//! Width: `COORDINATE` is `DEFINES.H:1648`'s `unsigned long`, four bytes on the
//! Win32 target, so the sort key is `u32` and the comparisons are unsigned.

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

pub use generated::ObjectClass;

/// The storage bound of the de-virtualised vector. The shipped vector grows
/// without a fixed limit; a resize past this bound returns the shipped
/// allocation-failure value.
pub const LAYER_VECTOR_CAPACITY: usize = 256;

/// The shipped `DynamicVectorClass` constructor's growth step
/// (`VECTOR.CPP:400`).
pub const GROWTH_STEP: i32 = 10;

/// A layer list: the shipped `LayerClass` state and its three shipped methods.
pub struct Layer {
    raw: generated::LayerClass,
}

impl Layer {
    /// The implicit shipped constructor: the `DynamicVectorClass` default
    /// constructor with size 0 (`VECTOR.CPP:398-403`).
    pub fn new() -> Self {
        let mut raw: generated::LayerClass = unsafe { std::mem::zeroed() };
        unsafe {
            generated::LayerClass::construct(&mut raw, 0);
        }
        Self { raw }
    }

    /// The shipped inline `Init` (`LAYER.H:47`): `Clear()`.
    pub fn init(&mut self) {
        unsafe { generated::LayerClass::Init(&mut self.raw) }
    }

    /// `LayerClass::Submit`: append, or insert in sorted order
    /// (`LAYER.CPP:59-67`).
    /// # Safety
    /// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
    pub unsafe fn submit(&mut self, object: *const ObjectClass, sort: bool) -> bool {
        unsafe { generated::LayerClass::Submit(&mut self.raw, object, sort) }
    }

    /// `LayerClass::Sorted_Add`: grow by `Length()+GrowthStep` when needed,
    /// then insert where the existing object is strictly greater
    /// (`LAYER.CPP:118-155`).
    /// # Safety
    /// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
    pub unsafe fn sorted_add(&mut self, object: *const ObjectClass) -> bool {
        unsafe { generated::LayerClass::Sorted_Add(&mut self.raw, object) != 0 }
    }

    /// `LayerClass::Sort`: one incremental insertion pass (`LAYER.CPP:89-100`).
    pub fn sort(&mut self) {
        unsafe { generated::LayerClass::Sort(&mut self.raw) }
    }

    /// The shipped `ActiveCount` (`VECTOR.H:154`).
    pub fn count(&self) -> i32 {
        self.raw.ActiveCount
    }

    /// The shipped `Length()` (`VECTOR.H:101`).
    pub fn length(&self) -> u32 {
        self.raw.VectorMax
    }

    /// The shipped `GrowthStep` (`VECTOR.H:164`).
    pub fn growth_step(&self) -> i32 {
        self.raw.GrowthStep
    }

    /// The shipped `IsAllocated` flag (`VECTOR.H:105`).
    pub fn is_allocated(&self) -> bool {
        self.raw.IsAllocated != 0
    }

    /// The element at `index`, or null when `index` is outside
    /// `[0, ActiveCount)`.
    pub fn object_at(&self, index: i32) -> *mut ObjectClass {
        if index < 0 || index >= self.raw.ActiveCount {
            return std::ptr::null_mut();
        }
        self.raw.Vector[index as usize]
    }

    /// The de-virtualised `Sort_Y` key of the element at `index`, or 0 when the
    /// index is out of range.
    pub fn sort_y_at(&self, index: i32) -> u32 {
        let object = self.object_at(index);
        if object.is_null() {
            return 0;
        }
        unsafe { generated::ObjectClass::Sort_Y(object) }
    }
}

impl Default for Layer {
    fn default() -> Self {
        Self::new()
    }
}

/// Allocate a sort object reporting `sort_y` from its de-virtualised
/// `Sort_Y`.
pub fn create_object(sort_y: u32) -> *mut ObjectClass {
    Box::into_raw(Box::new(ObjectClass { SortY: sort_y }))
}

/// Free an object from [`create_object`].
///
/// # Safety
/// `object` must come from `create_object` and not be used after.
pub unsafe fn destroy_object(object: *mut ObjectClass) {
    if !object.is_null() {
        drop(Box::from_raw(object));
    }
}

/// Set the object's de-virtualised `Sort_Y` key.
///
/// # Safety
/// `object` must be a live object pointer.
pub unsafe fn set_object_sort_y(object: *mut ObjectClass, sort_y: u32) {
    if !object.is_null() {
        (*object).SortY = sort_y;
    }
}

/// Read the object's de-virtualised `Sort_Y` key.
///
/// # Safety
/// `object` must be a live object pointer.
pub unsafe fn object_sort_y(object: *const ObjectClass) -> u32 {
    if object.is_null() {
        0
    } else {
        (*object).SortY
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_layer_td_create() -> *mut Layer {
    Box::into_raw(Box::new(Layer::new()))
}

/// # Safety
/// `layer` must come from `cnc_layer_td_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_layer_td_destroy(layer: *mut Layer) {
    if !layer.is_null() {
        drop(Box::from_raw(layer));
    }
}

/// # Safety
/// `layer` must be a live layer pointer.
#[no_mangle]
pub unsafe extern "C" fn cnc_layer_td_init(layer: *mut Layer) {
    if !layer.is_null() {
        (*layer).init();
    }
}

#[no_mangle]
pub extern "C" fn cnc_layer_td_object_create(sort_y: u32) -> *mut ObjectClass {
    create_object(sort_y)
}

/// # Safety
/// `object` must come from `cnc_layer_td_object_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_layer_td_object_destroy(object: *mut ObjectClass) {
    destroy_object(object);
}

/// # Safety
/// `object` must be a live object pointer.
#[no_mangle]
pub unsafe extern "C" fn cnc_layer_td_object_set_sort_y(object: *mut ObjectClass, sort_y: u32) {
    set_object_sort_y(object, sort_y);
}

/// # Safety
/// `object` must be a live object pointer.
#[no_mangle]
pub unsafe extern "C" fn cnc_layer_td_object_sort_y(object: *const ObjectClass) -> u32 {
    object_sort_y(object)
}

/// # Safety
/// `layer` and `object` must be live pointers.
#[no_mangle]
pub unsafe extern "C" fn cnc_layer_td_submit(
    layer: *mut Layer,
    object: *const ObjectClass,
    sort: i32,
) -> i32 {
    if layer.is_null() {
        return 0;
    }
    (*layer).submit(object, sort != 0) as i32
}

/// # Safety
/// `layer` and `object` must be live pointers.
#[no_mangle]
pub unsafe extern "C" fn cnc_layer_td_sorted_add(
    layer: *mut Layer,
    object: *const ObjectClass,
) -> i32 {
    if layer.is_null() {
        return 0;
    }
    (*layer).sorted_add(object) as i32
}

/// # Safety
/// `layer` must be a live layer pointer.
#[no_mangle]
pub unsafe extern "C" fn cnc_layer_td_sort(layer: *mut Layer) {
    if !layer.is_null() {
        (*layer).sort();
    }
}

/// # Safety
/// `layer` must be a live layer pointer.
#[no_mangle]
pub unsafe extern "C" fn cnc_layer_td_count(layer: *const Layer) -> i32 {
    if layer.is_null() {
        return 0;
    }
    (*layer).count()
}

/// # Safety
/// `layer` must be a live layer pointer.
#[no_mangle]
pub unsafe extern "C" fn cnc_layer_td_length(layer: *const Layer) -> u32 {
    if layer.is_null() {
        return 0;
    }
    (*layer).length()
}

/// # Safety
/// `layer` must be a live layer pointer.
#[no_mangle]
pub unsafe extern "C" fn cnc_layer_td_growth_step(layer: *const Layer) -> i32 {
    if layer.is_null() {
        return 0;
    }
    (*layer).growth_step()
}

/// # Safety
/// `layer` must be a live layer pointer.
#[no_mangle]
pub unsafe extern "C" fn cnc_layer_td_is_allocated(layer: *const Layer) -> i32 {
    if layer.is_null() {
        return 0;
    }
    (*layer).is_allocated() as i32
}

/// # Safety
/// `layer` must be a live layer pointer.
#[no_mangle]
pub unsafe extern "C" fn cnc_layer_td_sort_y_at(layer: *const Layer, index: i32) -> u32 {
    if layer.is_null() {
        return 0;
    }
    (*layer).sort_y_at(index)
}

/// # Safety
/// `layer` must be a live layer pointer.
#[no_mangle]
pub unsafe extern "C" fn cnc_layer_td_object_at(
    layer: *const Layer,
    index: i32,
) -> *mut ObjectClass {
    if layer.is_null() {
        return std::ptr::null_mut();
    }
    (*layer).object_at(index)
}
