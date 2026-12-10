//! `LayerClass` from `REDALERT/LAYER.CPP` / `LAYER.H`.
//!
//! `LAYER.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **42 own live lines**, and its three
//! live bodies are `Submit`, `Sort` and `Sorted_Add`. The two `*Class` names it
//! reaches are `LayerClass` (the module) and `ObjectClass` (the elements). The
//! container between them is the shipped `DynamicVectorClass<ObjectClass *>`
//! (`LAYER.H:43`); `layerstub.h` flattens it onto one concrete class with the
//! shipped field order and the shipped bodies, de-virtualised the way
//! `chekliststub.h` flattens its own `DynamicVectorClass<char const *>`.
//!
//! **The values are the whole risk.** The growth step is **10**
//! (`VECTOR.H:455`), the default vector size is **0** (`VECTOR.H:451`), and
//! `Add`/`Sorted_Add` share the same admission test:
//! `ActiveCount >= Length()`, then `(IsAllocated || !VectorMax) &&
//! GrowthStep > 0` admits a `Resize(Length()+GrowthStep)`; anything else fails
//! without inserting (`VECTOR.H:539-570`, `LAYER.CPP:118-137`). Sorting is a
//! **single** bubble pass, not a full sort
//! (`LAYER.CPP:89-103`), and `Sorted_Add` inserts **after** equal elements
//! because it stops at the first `operator >` (`LAYER.CPP:146-153`,
//! `OBJECT.H:143`). The tests pin each of those.
//!
//! The element is only ever asked for its sorting coordinate: `Sort_Y`
//! (`OBJECT.CPP:612-619`) and the two comparison operators spelled over it
//! (`OBJECT.H:142-143`). The stub carries only `Coord` and those members.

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

    // `~DynamicVectorClass` is `Clear()`; the normaliser strips the destructor
    // lowering, and `Layer::drop` calls the same `Clear` through this wrapper
    // so the vector's own allocation is released exactly as the shipped
    // destructor releases it.
}

/// One element of a layer.
///
/// The shipped `ObjectClass` is the whole game object; this closure only needs
/// the sorting coordinate, `Coord`, and `Sort_Y`'s returned value
/// (`OBJECT.CPP:612-619`).
pub struct LayerObject {
    raw: generated::ObjectClass,
}

impl LayerObject {
    /// An object whose `Coord` is the sorting coordinate.
    pub fn new(coord: u32) -> Self {
        Self {
            raw: generated::ObjectClass { Coord: coord },
        }
    }

    /// The shipped `Sort_Y()` (`OBJECT.CPP:612-619`).
    pub fn sort_y(&self) -> u32 {
        self.raw.Coord
    }
}

/// A `LayerClass`: the shipped `DynamicVectorClass<ObjectClass *>` with the
/// three live members of `LAYER.CPP`.
pub struct Layer {
    raw: generated::LayerClass,
}

impl Default for Layer {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Layer {
    fn drop(&mut self) {
        // `~DynamicVectorClass` is `Clear()` (`VECTOR.CPP:125-128`); the
        // normaliser strips the destructor lowering, so it is re-emitted here
        // over the same `Clear` the original calls.
        unsafe { generated::LayerClass::Clear(&mut self.raw) }
    }
}

impl Layer {
    /// The default layer: size 0, growth step 10 (`VECTOR.H:451-457`).
    pub fn new() -> Self {
        Self::with_size(0)
    }

    /// A layer over `size` vector slots (`VectorClass(unsigned size)`).
    pub fn with_size(size: u32) -> Self {
        let mut raw = generated::LayerClass::default();
        unsafe { generated::LayerClass::construct(&mut raw, size) };
        Self { raw }
    }

    /// `Count()`: the number of active objects (`VECTOR.H:150`).
    pub fn count(&self) -> i32 {
        unsafe { generated::LayerClass::Count(&self.raw) }
    }

    /// `Length()`: the vector's maximum (`VECTOR.H:92`).
    pub fn length(&self) -> u32 {
        unsafe { generated::LayerClass::Length(&self.raw) }
    }

    /// The shipped `VectorMax` field, which `Length()` returns.
    pub fn vector_max(&self) -> u32 {
        unsafe { generated::LayerClass::VectorMax(&self.raw) }
    }

    /// The shipped `GrowthStep` field (`VECTOR.H:455`).
    pub fn growth_step(&self) -> i32 {
        unsafe { generated::LayerClass::Growth_Step(&self.raw) }
    }

    /// `Set_Growth_Step(int)`: returns the new value (`VECTOR.H:162`).
    pub fn set_growth_step(&mut self, step: i32) -> i32 {
        unsafe { generated::LayerClass::Set_Growth_Step(&mut self.raw, step) }
    }

    /// `bool LayerClass::Submit(ObjectClass const *, bool sort=false)`
    /// (`LAYER.CPP:59-64`): sorted insert or append.
    pub fn submit(&mut self, object: &LayerObject, sort: bool) -> bool {
        unsafe { generated::LayerClass::Submit(&mut self.raw, &object.raw, sort) }
    }

    /// `void LayerClass::Sort(void)` (`LAYER.CPP:89-103`): one bubble pass.
    pub fn sort(&mut self) {
        unsafe { generated::LayerClass::Sort(&mut self.raw) }
    }

    /// `int LayerClass::Sorted_Add(ObjectClass const * const)`
    /// (`LAYER.CPP:118-158`).
    pub fn sorted_add(&mut self, object: &LayerObject) -> bool {
        unsafe { generated::LayerClass::Sorted_Add(&mut self.raw, &object.raw) != 0 }
    }

    /// `void LayerClass::Init(void)` (`LAYER.H:51`): `Clear()`.
    pub fn init(&mut self) {
        unsafe { generated::LayerClass::Init(&mut self.raw) }
    }

    /// The sorting coordinate stored at `index`, or `None` beyond the count.
    pub fn coord_at(&self, index: u32) -> Option<u32> {
        if index >= self.count() as u32 {
            return None;
        }
        unsafe {
            let object = generated::LayerClass::object_at(&self.raw, index);
            if object.is_null() {
                None
            } else {
                Some((*object).Coord)
            }
        }
    }
}

// --- the C ABI the differential harness drives ----------------------------

#[no_mangle]
pub extern "C" fn cnc_layer_create(size: u32) -> *mut Layer {
    Box::into_raw(Box::new(Layer::with_size(size)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_layer_destroy(layer: *mut Layer) {
    if !layer.is_null() {
        drop(Box::from_raw(layer));
    }
}

#[no_mangle]
pub extern "C" fn cnc_layer_object_create(coord: u32) -> *mut LayerObject {
    Box::into_raw(Box::new(LayerObject::new(coord)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_layer_object_destroy(object: *mut LayerObject) {
    if !object.is_null() {
        drop(Box::from_raw(object));
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_layer_object_coord(object: *const LayerObject) -> u32 {
    if object.is_null() {
        return 0;
    }
    (*object).sort_y()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_layer_submit(
    layer: *mut Layer,
    object: *const LayerObject,
    sort: i32,
) -> i32 {
    if layer.is_null() || object.is_null() {
        return 0;
    }
    (*layer).submit(&*object, sort != 0) as i32
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_layer_sorted_add(
    layer: *mut Layer,
    object: *const LayerObject,
) -> i32 {
    if layer.is_null() || object.is_null() {
        return 0;
    }
    (*layer).sorted_add(&*object) as i32
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_layer_sort(layer: *mut Layer) {
    if !layer.is_null() {
        (*layer).sort();
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_layer_init(layer: *mut Layer) {
    if !layer.is_null() {
        (*layer).init();
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_layer_count(layer: *const Layer) -> i32 {
    if layer.is_null() {
        return 0;
    }
    (*layer).count()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_layer_length(layer: *const Layer) -> u32 {
    if layer.is_null() {
        return 0;
    }
    (*layer).length()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_layer_growth_step(layer: *const Layer) -> i32 {
    if layer.is_null() {
        return 0;
    }
    (*layer).growth_step()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_layer_set_growth_step(layer: *mut Layer, step: i32) -> i32 {
    if layer.is_null() {
        return 0;
    }
    (*layer).set_growth_step(step)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_layer_coord_at(layer: *const Layer, index: u32) -> i32 {
    if layer.is_null() {
        return -1;
    }
    match (*layer).coord_at(index) {
        Some(coord) => coord as i32,
        None => -1,
    }
}
