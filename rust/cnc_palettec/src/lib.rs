//! The Red Alert palette unit, translated from `REDALERT/PALETTEC.CPP` (with
//! the two `RGBClass` bodies the palette arithmetic calls, from
//! `REDALERT/RGB.CPP`).
//!
//! Measured (`tools/measure_units.py --defines shipped REDALERT/PALETTEC.CPP`),
//! the unit is **102 own live lines** and its class set is
//! `['BitmapClass', 'CDTimerClass', 'NoInitClass', 'PaletteClass', 'RGBClass',
//! 'SystemTimerClass']`. The closure in `cpp/extracted/palettec/` supplies the
//! de-virtualised `WinTimerClass` (the fade's clock), the `CurrentPalette[768]`
//! storage `pal.asm` keeps, the shipped `Set_Palette` (its DirectDraw half is
//! the one thing the closure cannot carry, so the stub is the documented
//! first half: the 768 bytes, gun order R,G,B per entry) and `FTIMER.H` with
//! its dependent-base member uses qualified.
//!
//! The shipped arithmetic is pinned here:
//!
//! * `RGBClass` stores the **gun scale**: the constructor is
//!   `Red = red >> 2` (`RGB.CPP:53-58`), so a colour is stored in 0..63, and
//!   the component readers undo it with `(c << 2) | (c >> 6)`
//!   (`RGB.CPP:62-72`).
//! * `RGBClass::Adjust(ratio, rgb)` masks `ratio` to 255 (`RGB.CPP:73`) and
//!   moves each channel by `(value * ratio) / 256` (`RGB.CPP:79-86`).
//! * `RGBClass::Difference` is the squared metric `r*r + g*g + b*b`
//!   (`RGB.CPP:109-121`).
//! * `PaletteClass` is 256 `RGBClass` entries (`PALETTEC.H:77`,
//!   `COLOR_COUNT 256` at `:49`); `operator[]` indexes modulo
//!   `COLOR_COUNT` (`PALETTEC.H:55-56`), `operator ==` is the
//!   self-check-then-`memcmp` of `PALETTEC.CPP:151-155`, `operator =` the
//!   self-check-then-`memcpy` of `:174-180`.
//! * `Adjust(ratio)` fades toward `BlackColor` (`PALETTEC.CPP:200-205`),
//!   `Adjust(ratio, palette)` toward another palette (`:227-242`), and both
//!   `Partial_Adjust`s skip the entries the LUT does not name
//!   (`:265-272`, `:299-306`).
//! * `Closest_Color` is the linear scan with `value == -1 ||
//!   difference < value` (`PALETTEC.CPP:325-339`).
//! * `Set(time, callback)` is the fade (`PALETTEC.CPP:383-450`): under the
//!   shipped `WIN32` defines the clock is
//!   `WindowsTimer->Get_System_Tick_Count()`, the intermediate adjust is
//!   `((time - timer) * 256) / time`, `Set_Palette` copies each intermediate
//!   and the callback runs once per tick. **The caller must install a
//!   `WindowsTimer` and advance its tick from the callback** -- with the
//!   timer installed and no ticks, the shipped loop waits forever.
//! * `Set_Palette` is the stub's 768-byte copy into `CurrentPalette`
//!   (`palettecstub.cpp`); `CurrentPalette` is aliased as
//!   `PaletteClass::CurrentPalette` over its first byte
//!   (`PALETTEC.CPP:108-111`).
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code
)]

use std::ffi::c_char;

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

/// `PALETTEC.H:49`: the number of colour indices on the palette.
pub const COLOR_COUNT: usize = 256;
/// `RGB.H:53-54`'s `MAX_VALUE`, which the gun scale divides by.
pub const MAX_VALUE: i32 = 255;
/// The shipped palette storage `pal.asm` keeps: 256 RGB triples.
pub const CURRENT_PALETTE_BYTES: usize = 768;

/// `RGBClass` in the gun scale: every byte is 0..63.
pub fn rgb_new(red: i32, green: i32, blue: i32) -> RGBClass {
    unsafe {
        let mut v: RGBClass = std::mem::zeroed();
        generated::RGBClass::construct_1(&raw mut v, red as u8, green as u8, blue as u8);
        v
    }
}

/// `RGBClass::Adjust(ratio, rgb)` (`RGB.CPP:67-87`).
pub fn rgb_adjust(this: &mut RGBClass, ratio: i32, rgb: &RGBClass) {
    unsafe { generated::RGBClass::Adjust(this, ratio, rgb) }
}

/// `RGBClass::Difference(rgb)` (`RGB.CPP:109-121`).
pub fn rgb_difference(this: &RGBClass, rgb: &RGBClass) -> i32 {
    unsafe { generated::RGBClass::Difference(this, rgb) }
}

/// `RGBClass::operator HSVClass (void)` (`RGB.CPP:139-221`).
pub fn rgb_to_hsv(this: &RGBClass) -> HSVClass {
    unsafe { generated::RGBClass::to_HSVClass_3(this) }
}

/// The component readers, in the shipped `<< 2 | >> 6` spelling
/// (`RGB.CPP:62-72`).
pub fn rgb_components(this: &RGBClass) -> (i32, i32, i32) {
    unsafe {
        (
            generated::RGBClass::Red_Component(this),
            generated::RGBClass::Green_Component(this),
            generated::RGBClass::Blue_Component(this),
        )
    }
}

/// `RGBClass::Set(color)`: the compiled-out hardware prep followed by the
/// write into `PaletteClass::CurrentPalette[color % 256]`
/// (`RGB.CPP:239-245`).
///
/// # Safety
/// `color` is the palette index the shipped code never bounds-checks beyond
/// its modulo; it must be a sane index.
pub unsafe fn rgb_set(this: &RGBClass, color: i32) {
    generated::RGBClass::Set(this, color)
}

/// `HSVClass(hue, saturation, value)`, in the stored (gun-scale) form the
/// conversion returns (`RGB.CPP:220`).
pub fn hsv_new(hue: i32, saturation: i32, value: i32) -> HSVClass {
    unsafe {
        let mut v: HSVClass = std::mem::zeroed();
        generated::HSVClass::construct_1(&raw mut v, hue as u8, saturation as u8, value as u8);
        v
    }
}

/// The `HSVClass` component readers (`PALETTEC.H:64-67`).
pub fn hsv_components(this: &HSVClass) -> (i32, i32, i32) {
    unsafe {
        (
            generated::HSVClass::Hue_Component(this),
            generated::HSVClass::Saturation_Component(this),
            generated::HSVClass::Value_Component(this),
        )
    }
}

/// `PaletteClass::PaletteClass(RGBClass const & rgb)` (`PALETTEC.CPP:128-133`).
pub fn palette_new(rgb: &RGBClass) -> PaletteClass {
    unsafe {
        let mut v: PaletteClass = std::mem::zeroed();
        generated::PaletteClass::construct_1(&raw mut v, rgb);
        v
    }
}

/// `PaletteClass::operator ==` (`PALETTEC.CPP:151-155`).
pub fn palette_eq(this: &PaletteClass, palette: &PaletteClass) -> bool {
    unsafe { generated::PaletteClass::operator_eq(this, palette) != 0 }
}

/// `PaletteClass::operator !=` (`PALETTEC.CPP:208-211`).
pub fn palette_ne(this: &PaletteClass, palette: &PaletteClass) -> bool {
    unsafe { generated::PaletteClass::operator_ne(this, palette) != 0 }
}

/// `PaletteClass::operator []`, mutable, modulo `COLOR_COUNT`
/// (`PALETTEC.H:55`).
///
/// # Safety
/// The index is reduced modulo `COLOR_COUNT` exactly as shipped; any `u32`
/// is a valid index.
pub unsafe fn palette_index_mut(this: &mut PaletteClass, index: u32) -> &mut RGBClass {
    &mut *generated::PaletteClass::operator_index_3(this, index)
}

/// `PaletteClass::operator []`, const, modulo `COLOR_COUNT`
/// (`PALETTEC.H:56`).
pub fn palette_index(this: &PaletteClass, index: u32) -> &RGBClass {
    unsafe { &*generated::PaletteClass::operator_index_4(this, index) }
}

/// `PaletteClass::Adjust(ratio)`: fade toward `BlackColor`
/// (`PALETTEC.CPP:200-205`).
pub fn palette_adjust(this: &mut PaletteClass, ratio: i32) {
    unsafe { generated::PaletteClass::Adjust_10(this, ratio) }
}

/// `PaletteClass::Adjust(ratio, palette)`: fade toward another palette
/// (`PALETTEC.CPP:227-242`).
pub fn palette_adjust_to(this: &mut PaletteClass, ratio: i32, palette: &PaletteClass) {
    unsafe { generated::PaletteClass::Adjust_11(this, ratio, palette) }
}

/// `PaletteClass::Partial_Adjust(ratio, lut)`: fade only the entries the LUT
/// names, toward `BlackColor` (`PALETTEC.CPP:265-272`).
///
/// # Safety
/// `lut` must be readable for `COLOR_COUNT` bytes.
pub unsafe fn palette_partial_adjust(this: &mut PaletteClass, ratio: i32, lut: *mut c_char) {
    generated::PaletteClass::Partial_Adjust_12(this, ratio, lut)
}

/// `PaletteClass::Partial_Adjust(ratio, palette, lut)`: fade only the
/// entries the LUT names, toward another palette (`PALETTEC.CPP:299-306`).
///
/// # Safety
/// `lut` must be readable for `COLOR_COUNT` bytes.
pub unsafe fn palette_partial_adjust_to(
    this: &mut PaletteClass,
    ratio: i32,
    palette: &PaletteClass,
    lut: *mut c_char,
) {
    generated::PaletteClass::Partial_Adjust_13(this, ratio, palette, lut)
}

/// `PaletteClass::Closest_Color(rgb)` (`PALETTEC.CPP:325-339`).
pub fn palette_closest_color(this: &PaletteClass, rgb: &RGBClass) -> i32 {
    unsafe { generated::PaletteClass::Closest_Color(this, rgb) }
}

/// `PaletteClass::Set(time, callback)`: the fade (`PALETTEC.CPP:383-450`).
///
/// # Safety
/// The shipped loop runs until the countdown timer reads 0. With
/// `WindowsTimer` installed, the callback must advance its tick count
/// (`WinTimerClass::Update_Tick_Count`), or the loop waits forever -- exactly
/// the shipped contract, where the WM_TIMER event interrupts the game.
pub unsafe fn palette_set(
    this: &PaletteClass,
    time: i32,
    callback: Option<unsafe extern "C" fn()>,
) {
    generated::PaletteClass::Set(this, time, callback)
}

/// `Get_Data` (`PALETTEC.H`): the raw palette bytes.
pub fn palette_data(this: &PaletteClass) -> &[RGBClass; COLOR_COUNT] {
    &this.Palette
}

/// The shipped `PaletteClass::CurrentPalette`: a `PaletteClass` alias over
/// the first byte of the 768 `CurrentPalette` bytes (`PALETTEC.CPP:108-111`).
///
/// # Safety
/// The alias is the shipped static; no initialisation runs, it simply views
/// the palette bytes.
pub unsafe fn current_palette() -> &'static PaletteClass {
    &*(*generated::CurrentPalette_3_get())
}

/// The 768 `CurrentPalette` bytes the stub keeps, read-only view.
pub fn current_palette_bytes() -> &'static [u8; CURRENT_PALETTE_BYTES] {
    unsafe { generated::CurrentPalette_5_get() }
}

/// The 768 `CurrentPalette` bytes, mutable view.
pub fn current_palette_bytes_mut() -> &'static mut [u8; CURRENT_PALETTE_BYTES] {
    unsafe { generated::CurrentPalette_5_get_mut() }
}

/// `Set_Palette`: the stub's documented first half -- the 768-byte copy into
/// `CurrentPalette`, gun order R,G,B per entry (`palettecstub.cpp`).
pub fn set_palette(palette: &PaletteClass) {
    unsafe {
        generated::Set_Palette_6((&palette.Palette[0] as *const RGBClass) as *mut std::ffi::c_void)
    }
}

/// `BlackColor` (`RGB.CPP:44`): the black all fades run toward.
pub fn black_color() -> RGBClass {
    unsafe { *generated::BlackColor_1_get() }
}

/// The `WindowsTimer` pointer (`PALETTEC.CPP:91`): null until installed,
/// which is what makes a fade started before the timer system came up read
/// as time zero (`PALETTEC.CPP:98-99`).
pub fn windows_timer() -> *mut WinTimerClass {
    unsafe { *generated::WindowsTimer_4_get_mut() }
}

/// Install a `WindowsTimer` the unit owns (60 Hz default, as the shipped
/// constructor spells it). The caller owns the returned allocation and
/// retires it with [`free_windows_timer`].
pub fn install_windows_timer(freq: u32) -> *mut WinTimerClass {
    unsafe {
        let timer = Box::into_raw(Box::new(WinTimerClass {
            Frequency: freq,
            SysTicks: 0,
        }));
        *generated::WindowsTimer_4_get_mut() = timer;
        timer
    }
}

/// Retire a timer [`install_windows_timer`] returned and clear
/// `WindowsTimer` if it pointed at it.
///
/// # Safety
/// `timer` must have come from `install_windows_timer` and must not be
/// installed elsewhere.
pub unsafe fn free_windows_timer(timer: *mut WinTimerClass) {
    if *generated::WindowsTimer_4_get_mut() == timer {
        *generated::WindowsTimer_4_get_mut() = std::ptr::null_mut();
    }
    drop(Box::from_raw(timer));
}

/// Point `WindowsTimer` at an externally owned clock (the differential
/// harness shares its `WinTimerClass` object this way; the layout is the
/// shipped `TIMER.H`'s two `unsigned`s).
///
/// # Safety
/// `timer` must outlive every use the unit makes of it.
pub unsafe fn set_windows_timer(timer: *mut WinTimerClass) {
    *generated::WindowsTimer_4_get_mut() = timer;
}

/// Advance the installed timer one tick (`WinTimerClass::Update_Tick_Count`).
///
/// # Safety
/// `WindowsTimer` must be installed.
pub unsafe fn advance_tick() {
    if let Some(timer) = (*generated::WindowsTimer_4_get_mut()).as_mut() {
        timer.SysTicks += 1;
    }
}

/// The tick count the unit reads (`PALETTEC.CPP:98-99`).
pub fn tick_count() -> u32 {
    unsafe {
        match (*generated::WindowsTimer_4_get_mut()).as_mut() {
            Some(timer) => timer.SysTicks,
            None => 0,
        }
    }
}

/// The unit's observable record, for the differential harness to compare:
/// the `CurrentPalette` bytes, `BlackColor` and the timer state.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PalettecRecord {
    /// The 768 bytes `Set_Palette` writes and the fade pushes.
    pub current_palette: [u8; CURRENT_PALETTE_BYTES],
    /// `RGB.CPP:44`: the black all fades run toward.
    pub black_color: RGBClass,
    /// The installed timer's tick count, or 0 when `WindowsTimer` is null
    /// (the shipped guard at `PALETTEC.CPP:98-99`).
    pub sys_ticks: u32,
    /// Whether `WindowsTimer` is installed (`PALETTEC.CPP:91`).
    pub timer_installed: bool,
}

/// Snapshot the unit's record.
pub fn record() -> PalettecRecord {
    unsafe {
        PalettecRecord {
            current_palette: *generated::CurrentPalette_5_get(),
            black_color: *generated::BlackColor_1_get(),
            sys_ticks: match (*generated::WindowsTimer_4_get_mut()).as_mut() {
                Some(timer) => timer.SysTicks,
                None => 0,
            },
            timer_installed: !(*generated::WindowsTimer_4_get_mut()).is_null(),
        }
    }
}

/// Put the unit's globals back into the shipped initial state: the palette
/// bytes zeroed, `BlackColor` black, `WindowsTimer` null (`PALETTEC.CPP:91`,
/// `RGB.CPP:44`).
pub fn reset() {
    unsafe {
        std::ptr::write_bytes(
            generated::CurrentPalette_5_get_mut().as_mut_ptr(),
            0,
            CURRENT_PALETTE_BYTES,
        );
        *generated::WindowsTimer_4_get_mut() = std::ptr::null_mut();
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_palettec_reset() {
    reset()
}

#[no_mangle]
pub extern "C" fn cnc_palettec_rgb_new(red: i32, green: i32, blue: i32) -> RGBClass {
    rgb_new(red, green, blue)
}

/// # Safety
/// Both pointers must be valid.
#[no_mangle]
pub unsafe extern "C" fn cnc_palettec_rgb_adjust(
    this_: *mut RGBClass,
    ratio: i32,
    rgb: *const RGBClass,
) {
    rgb_adjust(&mut *this_, ratio, &*rgb)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_palettec_rgb_difference(
    this_: *const RGBClass,
    rgb: *const RGBClass,
) -> i32 {
    rgb_difference(&*this_, &*rgb)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_palettec_rgb_to_hsv(this_: *const RGBClass) -> HSVClass {
    rgb_to_hsv(&*this_)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_palettec_rgb_components(this_: *const RGBClass) -> i32 {
    let (r, g, b) = rgb_components(&*this_);
    // Pack the three components so one call checks all: red in bits 0..8,
    // green in 8..16, blue in 16..24.
    (r & 0xFF) | ((g & 0xFF) << 8) | ((b & 0xFF) << 16)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_palettec_rgb_set(this_: *const RGBClass, color: i32) {
    rgb_set(&*this_, color)
}

#[no_mangle]
pub extern "C" fn cnc_palettec_hsv_new(hue: i32, saturation: i32, value: i32) -> HSVClass {
    hsv_new(hue, saturation, value)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_palettec_hsv_components(this_: *const HSVClass) -> i32 {
    let (h, s, v) = hsv_components(&*this_);
    (h & 0xFF) | ((s & 0xFF) << 8) | ((v & 0xFF) << 16)
}

/// # Safety
/// `rgb` must be valid.
#[no_mangle]
pub unsafe extern "C" fn cnc_palettec_palette_new(rgb: *const RGBClass) -> *mut PaletteClass {
    Box::into_raw(Box::new(palette_new(&*rgb)))
}

/// # Safety
/// `palette` must have come from `cnc_palettec_palette_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_palettec_palette_free(palette: *mut PaletteClass) {
    drop(Box::from_raw(palette))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_palettec_palette_eq(
    this_: *const PaletteClass,
    palette: *const PaletteClass,
) -> i32 {
    palette_eq(&*this_, &*palette) as i32
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_palettec_palette_ne(
    this_: *const PaletteClass,
    palette: *const PaletteClass,
) -> i32 {
    palette_ne(&*this_, &*palette) as i32
}

/// # Safety
/// `this_` must be a live palette; `index` is reduced modulo `COLOR_COUNT`.
#[no_mangle]
pub unsafe extern "C" fn cnc_palettec_palette_index(
    this_: *mut PaletteClass,
    index: u32,
) -> *mut RGBClass {
    palette_index_mut(&mut *this_, index)
}

/// # Safety
/// `this_` must be a live palette.
#[no_mangle]
pub unsafe extern "C" fn cnc_palettec_palette_adjust(this_: *mut PaletteClass, ratio: i32) {
    palette_adjust(&mut *this_, ratio)
}

/// # Safety
/// Both palettes must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_palettec_palette_adjust_to(
    this_: *mut PaletteClass,
    ratio: i32,
    palette: *const PaletteClass,
) {
    palette_adjust_to(&mut *this_, ratio, &*palette)
}

/// # Safety
/// `this_` must be live; `lut` readable for `COLOR_COUNT` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_palettec_palette_partial_adjust(
    this_: *mut PaletteClass,
    ratio: i32,
    lut: *mut c_char,
) {
    palette_partial_adjust(&mut *this_, ratio, lut)
}

/// # Safety
/// Both palettes must be live; `lut` readable for `COLOR_COUNT` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_palettec_palette_partial_adjust_to(
    this_: *mut PaletteClass,
    ratio: i32,
    palette: *const PaletteClass,
    lut: *mut c_char,
) {
    palette_partial_adjust_to(&mut *this_, ratio, &*palette, lut)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_palettec_palette_closest_color(
    this_: *const PaletteClass,
    rgb: *const RGBClass,
) -> i32 {
    palette_closest_color(&*this_, &*rgb)
}

/// The fade (`PALETTEC.CPP:383-450`). The callback must advance the shared
/// clock, or the shipped loop waits forever.
///
/// # Safety
/// `this_` must be live; the callback contract above.
#[no_mangle]
pub unsafe extern "C" fn cnc_palettec_palette_set(
    this_: *const PaletteClass,
    time: i32,
    callback: Option<unsafe extern "C" fn()>,
) {
    palette_set(&*this_, time, callback)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_palettec_set_palette(palette: *const PaletteClass) {
    set_palette(&*palette)
}

#[no_mangle]
pub extern "C" fn cnc_palettec_black_color() -> RGBClass {
    black_color()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_palettec_current_palette() -> *mut PaletteClass {
    current_palette() as *const PaletteClass as *mut PaletteClass
}

#[no_mangle]
pub extern "C" fn cnc_palettec_current_palette_bytes() -> *mut u8 {
    current_palette_bytes_mut().as_mut_ptr()
}

#[no_mangle]
pub extern "C" fn cnc_palettec_install_windows_timer(freq: u32) -> *mut WinTimerClass {
    install_windows_timer(freq)
}

/// # Safety
/// `timer` must outlive every use the unit makes of it.
#[no_mangle]
pub unsafe extern "C" fn cnc_palettec_set_windows_timer(timer: *mut WinTimerClass) {
    set_windows_timer(timer)
}

/// # Safety
/// `WindowsTimer` must be installed.
#[no_mangle]
pub unsafe extern "C" fn cnc_palettec_advance_tick() {
    advance_tick()
}

#[no_mangle]
pub extern "C" fn cnc_palettec_tick_count() -> u32 {
    tick_count()
}

#[no_mangle]
pub extern "C" fn cnc_palettec_record() -> PalettecRecord {
    record()
}

#[no_mangle]
pub extern "C" fn cnc_palettec_win_timer_size() -> usize {
    std::mem::size_of::<WinTimerClass>()
}
